//! Wiring between sshterm-core sessions and the vendored terminal view.
//!
//! Input: `SessionIo` forwards keystrokes and resizes to the transport.
//! Output: a tokio task parses session bytes into the shared `Term` (off the
//! UI thread, like upstream zzy's PTY thread) and wakes the view; diagnostics
//! are routed back to the UI thread to be shown above the terminal content.

use std::sync::Arc;

use futures::StreamExt;
use gpui_kit::{App, WeakEntity};
use sshterm_core::session::{SessionEvent, SessionManager, SessionReceiver};
use sshterm_terminal::{OutputSink, TerminalIo, TerminalView, WindowSize};
use tokio::runtime::Handle;

pub struct SessionIo {
    sessions: Arc<SessionManager>,
    id: String,
    rt: Handle,
}

impl SessionIo {
    pub fn new(sessions: Arc<SessionManager>, id: String, rt: Handle) -> Self {
        Self { sessions, id, rt }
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
            if view.update(cx, |view, cx| view.set_error(Some(message), cx)).is_err() {
                break;
            }
        }
    })
    .detach();
}