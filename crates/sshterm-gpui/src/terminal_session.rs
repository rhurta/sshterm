//! Wiring between sshterm-core sessions and the vendored terminal view.
//!
//! Input: `SessionIo` forwards keystrokes and resizes to the transport.
//! Output: a tokio task parses session bytes into the shared `Term` (off the
//! UI thread, like upstream zzy's PTY thread) and wakes the view; diagnostics
//! are routed back to the UI thread to be shown above the terminal content.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use futures::StreamExt;
use gpui_kit::{App, WeakEntity};
use sshterm_core::session::{SessionEvent, SessionManager, SessionReceiver};
use sshterm_terminal::{OutputSink, TerminalIo, TerminalView, WindowSize};
use tokio::runtime::Handle;
use tokio::sync::mpsc as tokio_mpsc;

pub struct SessionIo {
    log_tx: tokio_mpsc::Sender<ScreenLogMessage>,
    write_tx: tokio_mpsc::UnboundedSender<SessionOutput>,
    log_finished: AtomicBool,
    log_dropped: AtomicBool,
    rt: Handle,
    remote_session: bool,
}

enum SessionOutput {
    Write(Vec<u8>),
    Resize(WindowSize),
}

enum ScreenLogMessage {
    Text(String),
    Finish,
}

impl SessionIo {
    pub fn new(sessions: Arc<SessionManager>, id: String, rt: Handle, remote_session: bool) -> Self {
        // Keep screen-log backlog bounded. Each capture chunk is itself capped.\n        let (log_tx, mut log_rx) = tokio_mpsc::channel(8);
        let (write_tx, mut write_rx) = tokio_mpsc::unbounded_channel();
        let writer_sessions = Arc::clone(&sessions);
        let writer_id = id.clone();
        rt.spawn(async move {
            let mut pending = None;
            loop {
                let message = match pending.take() {
                    Some(message) => Some(message),
                    None => write_rx.recv().await,
                };
                let Some(message) = message else { break };
                match message {
                    SessionOutput::Write(bytes) => {
                        // Preserve FIFO ordering and split large pastes without
                        // allowing independent Tokio tasks to reorder chunks.
                        let mut failed = false;
                        for chunk in bytes.chunks(8 * 1024) {
                            if writer_sessions.write(&writer_id, chunk).await.is_err() {
                                failed = true;
                                break;
                            }
                        }
                        if failed {
                            // The session is gone; stop draining queued input
                            // rather than repeatedly issuing doomed writes.
                            break;
                        }
                    }
                    SessionOutput::Resize(mut size) => {
                        // Collapse adjacent resize events from a drag, but never
                        // move a resize across a write in the session's FIFO.
                        while let Ok(message) = write_rx.try_recv() {
                            match message {
                                SessionOutput::Resize(next) => size = next,
                                other => {
                                    pending = Some(other);
                                    break;
                                }
                            }
                        }
                        if writer_sessions.resize(&writer_id, size.num_cols, size.num_lines).await.is_err() {
                            break;
                        }
                    }
                }
            }
        });
        let logger_sessions = Arc::clone(&sessions);
        let logger_id = id.clone();
        rt.spawn(async move {
            while let Some(message) = log_rx.recv().await {
                match message {
                    ScreenLogMessage::Text(text) => {
                        logger_sessions.log_append(&logger_id, &text).await;
                    }
                    ScreenLogMessage::Finish => {
                        logger_sessions.log_close(&logger_id).await;
                        break;
                    }
                }
            }
        });
        Self {
            log_tx,
            write_tx,
            log_finished: AtomicBool::new(false),
            log_dropped: AtomicBool::new(false),
            rt: rt.clone(),
            remote_session,
        }
    }

    pub fn finish_log(&self, text: &str) {
        if self.log_finished.swap(true, Ordering::AcqRel) {
            return;
        }
        let tx = self.log_tx.clone();
        let text = text.to_string();
        let dropped = self.log_dropped.swap(false, Ordering::AcqRel);
        self.rt.spawn(async move {
            // Preserve a visible indication that intermediate screen-log chunks
            // were discarded when the bounded queue was full.
            if dropped {
                let _ = tx.send(ScreenLogMessage::Text(
                    "[... screen log messages dropped due to backpressure ...]\\n".into(),
                )).await;
            }
            if !text.is_empty() {
                let _ = tx.send(ScreenLogMessage::Text(text)).await;
            }
            let _ = tx.send(ScreenLogMessage::Finish).await;
        });
    }
}

impl TerminalIo for SessionIo {
    fn write(&self, bytes: &[u8]) {
        if !bytes.is_empty() {
            let _ = self.write_tx.send(SessionOutput::Write(bytes.to_vec()));
        }
    }

    fn resize(&self, size: WindowSize) {
        let _ = self.write_tx.send(SessionOutput::Resize(size));
    }

    fn is_remote_session(&self) -> bool {
        self.remote_session
    }

    fn log_text(&self, text: &str) {
        if !text.is_empty() && !self.log_finished.load(Ordering::Acquire) {
            if let Err(tokio_mpsc::error::TrySendError::Full(_)) = self
                .log_tx
                .try_send(ScreenLogMessage::Text(text.to_string()))
            {
                self.log_dropped.store(true, Ordering::Release);
            }
        }
    }

    fn finish_log(&self, text: &str) {
        SessionIo::finish_log(self, text);
    }
}

/// Feeds a session's output into the terminal until it ends. `TerminalExited`
/// is emitted by the view itself (the sink sends alacritty's `Event::Exit`).
pub fn pump(
    view: WeakEntity<TerminalView>,
    mut rx: SessionReceiver,
    mut sink: OutputSink,
    rt: &Handle,
    cx: &mut App,
) {
    let (error_tx, mut error_rx) = futures::channel::mpsc::unbounded::<String>();
    rt.spawn(async move {
        loop {
            // Alacritty buffers bytes during DECSET 2026 synchronized updates.
            // Its normal event loop calls stop_sync at this deadline; our
            // custom session pump must provide the equivalent timeout.
            let event = if let Some(deadline) = sink.sync_timeout() {
                tokio::select! {
                    event = rx.recv() => event,
                    _ = tokio::time::sleep_until(tokio::time::Instant::from_std(deadline)) => {
                        sink.stop_sync();
                        continue;
                    }
                }
            } else {
                rx.recv().await
            };

            let Some(event) = event else {
                // Receiver dropped without a Closed event (manager shut down).
                sink.stop_sync();
                sink.exit();
                return;
            };

            match event {
                SessionEvent::Data(bytes) => sink.feed(&bytes),
                SessionEvent::Error(message) => {
                    let _ = error_tx.unbounded_send(message);
                }
                SessionEvent::Closed => {
                    // Flush a partially completed synchronized update before
                    // notifying the view that the session has exited.
                    sink.stop_sync();
                    sink.exit();
                    return;
                }
            }
        }
    });
    cx.spawn(async move |cx| {
        while let Some(message) = error_rx.next().await {
            if view
                .update(cx, |view, cx| view.set_error(Some(message), cx))
                .is_err()
            {
                break;
            }
        }
    })
    .detach();
}
