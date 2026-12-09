//! I/O boundary of the terminal view.
//!
//! Upstream zzy drives a local shell through alacritty's `EventLoop` + `tty`
//! (its `pty.rs`). Here the byte source is pluggable instead: the app feeds
//! output from an sshterm-core session (SSH via ConPTY, local shells) into an
//! [`OutputSink`] on a background thread, and implements [`TerminalIo`] to
//! receive input and resizes. Parsing stays off the UI thread, exactly as in
//! upstream; the UI only locks the shared `Term` to render.

use super::TerminalEventProxy;
use alacritty_terminal::{
    event::{Event, EventListener, WindowSize},
    sync::FairMutex,
    term::Term,
    vte::ansi,
};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

/// Input side of a session, implemented by the app over its transport.
pub trait TerminalIo: Send + Sync {
    fn write(&self, bytes: &[u8]);
    fn resize(&self, size: WindowSize);
    fn log_text(&self, _text: &str) {}
    fn finish_log(&self, text: &str) {
        self.log_text(text);
    }
    /// The PTY's foreground process group, when known (Linux only upstream).
    fn foreground_process_group(&self) -> Option<i32> {
        None
    }
}

/// Output side: parses session bytes into the shared `Term` and wakes the UI.
/// Cheap to hold on a pump thread; `feed` may be called from any thread.
pub struct OutputSink {
    term: Arc<FairMutex<Term<TerminalEventProxy>>>,
    proxy: TerminalEventProxy,
    parser: ansi::Processor,
    wakeup_pending: Arc<AtomicBool>,
}

impl OutputSink {
    pub(crate) fn new(
        term: Arc<FairMutex<Term<TerminalEventProxy>>>,
        proxy: TerminalEventProxy,
        wakeup_pending: Arc<AtomicBool>,
    ) -> Self {
        Self {
            term,
            proxy,
            parser: ansi::Processor::new(),
            wakeup_pending,
        }
    }

    pub fn feed(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(64 * 1024) {
            self.parser.advance(&mut *self.term.lock(), chunk);
        }
        if !self.wakeup_pending.swap(true, Ordering::AcqRel) {
            self.proxy.send_event(Event::Wakeup);
        }
    }

    /// The session ended; the view emits `TerminalExited`.
    pub fn exit(&self) {
        self.proxy.send_event(Event::Exit);
    }
}
