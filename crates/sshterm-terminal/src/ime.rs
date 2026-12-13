//! Native text input (IME) for the terminal.
//!
//! Terminal input normally arrives as `on_key_down`, which is enough for
//! Latin layouts but not for input methods: a composed character (an accented
//! letter typed with a dead key, kana, pinyin, hangul, ...) is committed by
//! the platform's text service as text, not as a key event. This module
//! registers such a text-input handler while the terminal has focus, so
//! committed text reaches the PTY and IME candidate windows anchor to the
//! terminal cursor.
//!
//! Composition happens entirely in the native text service; nothing is echoed
//! into the terminal grid. A non-empty composition (`replace_and_mark_text`)
//! is only remembered so the matching empty call can be ignored: GPUI's
//! contract calls it with an empty string to end a composition, and ignoring
//! every empty commit is what keeps dead keys quiet (the accent is never sent,
//! only the composed character is).
//!
//! Plain and Shift-modified text keys still flow through `handle_key_down`,
//! which keeps the kitty keyboard and modifyOtherKeys encodings authoritative;
//! only keys this terminal would not encode itself are left to the IME (GPUI
//! routes dead-key follow-ups and pending compositions here; see
//! `TerminalView::is_printable_text_key`).

use super::TerminalView;
use gpui_kit::{
    App, Bounds, ClipboardItem, Context, ElementInputHandler, Entity, EntityInputHandler,
    Focusable, Pixels, Point, UTF16Selection, Window,
};
use std::ops::Range;

/// Register `view` as the focused window's text-input handler. Must be called
/// during paint (see `Window::handle_input`), which is why it lives in the
/// canvas paint callback together with the bounds only paint knows.
pub(crate) fn attach(view: &Entity<TerminalView>, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    let focus_handle = view.read(cx).focus_handle(cx);
    window.handle_input(&focus_handle, ElementInputHandler::new(bounds, view.clone()), cx);
}

impl EntityInputHandler for TerminalView {
    fn text_for_range(
        &mut self,
        _range: Range<usize>,
        _adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        // The terminal grid is not a document the text service may read back.
        None
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        // There is no text field to select in; IME edits are always commits.
        None
    }

    fn marked_text_range(&self, _window: &mut Window, _cx: &mut Context<Self>) -> Option<Range<usize>> {
        self.ime_marked.then_some(0..0)
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {
        self.ime_marked = false;
    }

    fn replace_text_in_range(
        &mut self,
        _range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.ime_marked = false;
        // A platform paste (web) arrives the same way; route it through the
        // normal paste path so bracketed paste and confirmations still apply.
        self.send_ime_commit(text, window, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _range: Option<Range<usize>>,
        new_text: &str,
        _new_selected_range: Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        // Non-empty: a composition is in progress. Empty: the composition
        // ended (or a dead key was cancelled) with nothing to send.
        self.ime_marked = !new_text.is_empty();
    }

    fn paste(&mut self, item: ClipboardItem, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = item.text() {
            self.paste_text_with_confirmation(text, window, cx);
        }
    }

    fn bounds_for_range(
        &mut self,
        _range: Range<usize>,
        element_bounds: Bounds<Pixels>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        // Anchor the candidate window at the terminal cursor cell.
        let position = self.ime_cursor_position(element_bounds, cx);
        Some(Bounds::new(
            position,
            gpui_kit::size(gpui_kit::px(self.cell_width), gpui_kit::px(self.cell_height)),
        ))
    }

    fn character_index_for_point(
        &mut self,
        _point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        // No editable document to hit-test.
        None
    }

    fn accepts_text_input(&self, _window: &mut Window, _cx: &mut Context<Self>) -> bool {
        !self.search_open && self.has_io() && self.is_visible
    }
}