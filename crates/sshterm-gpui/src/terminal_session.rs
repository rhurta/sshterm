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
    sessions: Arc<SessionManager>,
    id: String,
    rt: Handle,
    log_tx: tokio_mpsc::UnboundedSender<ScreenLogMessage>,
    log_finished: AtomicBool,
}

enum ScreenLogMessage {
    Text(String),
    Finish,
}

impl SessionIo {
    pub fn new(sessions: Arc<SessionManager>, id: String, rt: Handle) -> Self {
        let (log_tx, mut log_rx) = tokio_mpsc::unbounded_channel();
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
            sessions,
            id,
            rt,
            log_tx,
            log_finished: AtomicBool::new(false),
        }
    }

    pub fn finish_log(&self, text: &str) {
        if self.log_finished.swap(true, Ordering::AcqRel) {
            return;
        }
        if !text.is_empty() {
            let _ = self.log_tx.send(ScreenLogMessage::Text(text.to_string()));
        }
        let _ = self.log_tx.send(ScreenLogMessage::Finish);
    }
}

impl TerminalIo for SessionIo {
    fn write(&self, bytes: &[u8]) {
        let sessions = Arc::clone(&self.sessions);
        let id = self.id.clone();
        let bytes = bytes.to_vec();
        self.rt.spawn(async move {
            let _ = sessions.write(&id, &bytes).await;
        });
    }

    fn resize(&self, size: WindowSize) {
        let sessions = Arc::clone(&self.sessions);
        let id = self.id.clone();
        self.rt.spawn(async move {
            let _ = sessions.resize(&id, size.num_cols, size.num_lines).await;
        });
    }

    fn log_text(&self, text: &str) {
        if !text.is_empty() && !self.log_finished.load(Ordering::Acquire) {
            let _ = self.log_tx.send(ScreenLogMessage::Text(text.to_string()));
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
        while let Some(event) = rx.recv().await {
            match event {
                SessionEvent::Data(bytes) => sink.feed(&bytes),
                SessionEvent::Error(message) => {
                    let _ = error_tx.unbounded_send(message);
                }
                SessionEvent::Closed => {
                    sink.exit();
                    return;
                }
            }
        }
        // Receiver dropped without a Closed event (manager shut down).
        sink.exit();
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
