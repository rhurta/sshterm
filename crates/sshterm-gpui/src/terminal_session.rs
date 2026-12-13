//! Wiring between sshterm-core sessions and the vendored terminal view.
//!
//! Input: `SessionIo` forwards keystrokes and resizes to the transport.
//! Output: a tokio task parses session bytes into the shared `Term` (off the
//! UI thread, like upstream zzy's PTY thread) and wakes the view; diagnostics
//! are routed back to the UI thread to be shown above the terminal content.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use futures::StreamExt;
use gpui_kit::{App, WeakEntity};
use sshterm_core::session::{SessionEvent, SessionManager, SessionReceiver};
use sshterm_terminal::{OutputSink, TerminalIo, TerminalView, WindowSize};
use tokio::runtime::Handle;
use tokio::sync::{mpsc as tokio_mpsc, Notify};

pub struct SessionIo {
    log_queue: Arc<Mutex<ScreenLogQueue>>,
    log_notify: Arc<Notify>,
    write_tx: tokio_mpsc::UnboundedSender<SessionOutput>,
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

const MAX_PENDING_SCREEN_LOG_BYTES: usize = 1024 * 1024;
/// Largest slice parsed in one go by the session pump before yielding.
const OUTPUT_PUMP_SLICE_BYTES: usize = 16 * 1024;
const SCREEN_LOG_DROPPED_MARKER: &str =
    "[... screen log messages dropped due to backpressure ...]\n";

#[derive(Default)]
struct ScreenLogQueue {
    messages: VecDeque<ScreenLogMessage>,
    pending_bytes: usize,
    truncated: bool,
    finished: bool,
}

impl ScreenLogQueue {
    fn push_text(&mut self, text: String) {
        if text.is_empty() || self.finished {
            return;
        }
        if !self.truncated
            && self.pending_bytes.saturating_add(text.len()) <= MAX_PENDING_SCREEN_LOG_BYTES
        {
            self.pending_bytes += text.len();
            self.messages.push_back(ScreenLogMessage::Text(text));
        } else {
            self.truncated = true;
        }
    }

    fn finish(&mut self, text: String) {
        if self.finished {
            return;
        }
        self.push_text(text);
        if self.truncated {
            self.messages.push_back(ScreenLogMessage::Text(
                SCREEN_LOG_DROPPED_MARKER.to_string(),
            ));
            self.pending_bytes += SCREEN_LOG_DROPPED_MARKER.len();
            self.truncated = false;
        }
        self.finished = true;
        self.messages.push_back(ScreenLogMessage::Finish);
    }

    fn pop(&mut self) -> Option<ScreenLogMessage> {
        let message = self.messages.pop_front()?;
        if let ScreenLogMessage::Text(text) = &message {
            self.pending_bytes = self.pending_bytes.saturating_sub(text.len());
        }
        if self.truncated
            && !self.finished
            && self.pending_bytes.saturating_add(SCREEN_LOG_DROPPED_MARKER.len())
                <= MAX_PENDING_SCREEN_LOG_BYTES
        {
            self.messages.push_back(ScreenLogMessage::Text(
                SCREEN_LOG_DROPPED_MARKER.to_string(),
            ));
            self.pending_bytes += SCREEN_LOG_DROPPED_MARKER.len();
            self.truncated = false;
        }
        Some(message)
    }
}

impl SessionIo {
    pub fn new(sessions: Arc<SessionManager>, id: String, rt: Handle, remote_session: bool) -> Self {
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
        let log_queue = Arc::new(Mutex::new(ScreenLogQueue::default()));
        let log_notify = Arc::new(Notify::new());
        let writer_queue = Arc::clone(&log_queue);
        let writer_notify = Arc::clone(&log_notify);
        rt.spawn(async move {
            loop {
                writer_notify.notified().await;
                loop {
                    let message = writer_queue
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner())
                        .pop();
                    match message {
                        Some(ScreenLogMessage::Text(text)) => {
                            logger_sessions.log_append(&logger_id, &text).await;
                        }
                        Some(ScreenLogMessage::Finish) => {
                            logger_sessions.log_close(&logger_id).await;
                            return;
                        }
                        None => break,
                    }
                }
            }
        });
        Self {
            log_queue,
            log_notify,
            write_tx,
            remote_session,
        }
    }

    pub fn finish_log(&self, text: &str) {
        self.log_queue
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .finish(text.to_string());
        self.log_notify.notify_one();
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
        self.log_queue
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push_text(text.to_string());
        self.log_notify.notify_one();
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
            // `sleep_until` is a fresh timer for every select: a pending
            // sync always keeps local output (keys, PtyWrite replies) flowing.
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
                // Feed in bounded slices and let the UI thread render between
                // them, so a flood (`cat bigfile`) cannot starve input.
                SessionEvent::Data(bytes) => {
                    for chunk in bytes.chunks(OUTPUT_PUMP_SLICE_BYTES) {
                        sink.feed(chunk);
                        tokio::task::yield_now().await;
                    }
                }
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

#[cfg(test)]
mod screen_log_queue_tests {
    use super::{
        ScreenLogMessage, ScreenLogQueue, MAX_PENDING_SCREEN_LOG_BYTES,
        SCREEN_LOG_DROPPED_MARKER,
    };

    #[test]
    fn bounded_screen_log_queue_marks_overflow_and_resumes_in_order() {
        let mut queue = ScreenLogQueue::default();
        let first = "x".repeat(MAX_PENDING_SCREEN_LOG_BYTES);
        queue.push_text(first.clone());
        queue.push_text("dropped while full".into());

        assert!(matches!(queue.pop(), Some(ScreenLogMessage::Text(text)) if text == first));
        assert!(matches!(
            queue.pop(),
            Some(ScreenLogMessage::Text(text)) if text == SCREEN_LOG_DROPPED_MARKER
        ));

        queue.push_text("capture resumed".into());
        assert!(matches!(
            queue.pop(),
            Some(ScreenLogMessage::Text(text)) if text == "capture resumed"
        ));
        assert!(queue.pop().is_none());
    }

    #[test]
    fn finish_is_ordered_after_final_text_and_overflow_marker() {
        let mut queue = ScreenLogQueue::default();
        queue.push_text("before".into());
        queue.finish("final".into());

        assert!(matches!(queue.pop(), Some(ScreenLogMessage::Text(text)) if text == "before"));
        assert!(matches!(queue.pop(), Some(ScreenLogMessage::Text(text)) if text == "final"));
        assert!(matches!(queue.pop(), Some(ScreenLogMessage::Finish)));
        assert!(queue.pop().is_none());

        queue.push_text("after finish".into());
        assert!(queue.pop().is_none());
    }
}
