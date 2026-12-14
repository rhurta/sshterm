//! Native text input (IME) for the terminal.
//!
//! Terminal input normally arrives as `on_key_down`, which is enough for Latin
//! layouts but not for input methods: a composed character (an accented letter
//! typed with a dead key, kana, pinyin, hangul, ...) is committed by the
//! platform's text service as text, not as a key event. This module registers a
//! text-input handler while the terminal has focus.
//!
//! GPUI uses that handler for two unrelated things, and both must be honoured:
//!
//! - **Text mirror** (`WM_CHAR` / IME composition). The platform calls
//!   `replace_text_in_range(None, text)` for *every* printable character and
//!   reads the focused element's text back with `text_for_range`. Treating
//!   bare `WM_CHAR`s as commits types each key twice (once here, once from
//!   `on_key_down`), and an empty mirror breaks dead-key composition.
//! - **Focus / geometry** (`accepts_text_input`, `bounds_for_range`). These
//!   enable the IME context and place the candidate window at the cursor.
//!
//! So the handler keeps a small mirror of what the terminal itself typed
//! (`note_typed_chars`, called from `write_bytes`). A lone character appended
//! to the end of that mirror is the platform's own copy of the key just typed
//! and is dropped; anything else (an IME composition result) is a real commit
//! and is sent once.
//!
//! Dead keys (acute + o -> ó) are *not* handled here: Windows composes them in
//! `TranslateMessage`, so the key-down that follows already carries the final
//! character in `key_char` and goes through the ordinary text path, and the
//! `WM_CHAR` copy that follows it is dropped like any other. The one rule is
//! that the dead key's own key-down must not be swallowed (see
//! `handle_key_down`), or `TranslateMessage` never runs for it.
//!
//! While a composition is in progress the composing text is kept in
//! `ime_preedit` and drawn at the cursor by `render.rs`; without it the user
//! sees nothing until the commit.

use super::TerminalView;
use gpui_kit::{
    App, Bounds, ClipboardItem, Context, ElementInputHandler, Entity, EntityInputHandler,
    Focusable, Pixels, Point, UTF16Selection, Window,
};
use sshterm_core::logger::{DebugEvent, append_debug_event, debug_logging_on};
use std::ops::Range;

/// Upper bound for the mirrored text (only ASCII is mirrored, so UTF-16 length
/// equals byte length).
const MAX_MIRROR: usize = 4096;

/// Register `view` as the focused window's text-input handler. Must be called
/// during paint (see `Window::handle_input`).
pub(crate) fn attach(view: &Entity<TerminalView>, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    let focus_handle = view.read(cx).focus_handle(cx);
    window.handle_input(&focus_handle, ElementInputHandler::new(bounds, view.clone()), cx);
}

impl TerminalView {
    /// Record bytes the terminal sent itself (typed keys, IME commits, paste)
    /// so a following bare `WM_CHAR` for the same key is not sent twice. Only
    /// ASCII is mirrored: it keeps UTF-16 offsets equal to byte offsets, and a
    /// composed character is never a bare ASCII append, so it is unaffected.
    pub(crate) fn note_typed_chars(&mut self, bytes: &[u8]) {
        record_typed(&mut self.ime_mirror, bytes)
    }
}

impl EntityInputHandler for TerminalView {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let len = self.ime_mirror.len();
        let start = range.start.min(len);
        let end = range.end.clamp(start, len);
        adjusted_range.replace(start..end);
        // `get` instead of indexing: a range that does not fall on a character
        // boundary must not panic the UI thread.
        Some(self.ime_mirror.get(start..end).unwrap_or_default().to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        // The caret sits at the end of the mirror.
        let end = self.ime_mirror.len();
        Some(UTF16Selection { range: end..end, reversed: false })
    }

    fn marked_text_range(&self, _window: &mut Window, _cx: &mut Context<Self>) -> Option<Range<usize>> {
        self.ime_marked.then_some(0..0)
    }

    fn unmark_text(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        self.ime_marked = false;
        self.clear_preedit(cx);
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Read the composition state *before* clearing it: `consume_commit`
        // needs to know whether this write ends a composition.
        let composing = self.ime_marked;
        if debug_logging_on() {
            let _ = append_debug_event(DebugEvent::InputReplaceText {
                range: range.clone().map(|r| (r.start, r.end)),
                text: text.to_string(),
                ime_marked: composing,
            });
        }
        self.ime_marked = false;
        self.clear_preedit(cx);
        self.consume_commit(range, text, composing, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _range: Option<Range<usize>>,
        new_text: &str,
        _new_selected_range: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Non-empty: a composition is in progress, so a following result is
        // new text. Empty: the composing text was removed and nothing is
        // committed.
        if debug_logging_on() {
            let _ = append_debug_event(DebugEvent::InputReplaceAndMark {
                new_text: new_text.to_string(),
            });
        }
        self.ime_marked = !new_text.is_empty();
        if self.ime_preedit != new_text {
            self.ime_preedit = new_text.to_string();
            cx.notify();
        }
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
        None
    }

    fn accepts_text_input(&self, _window: &mut Window, _cx: &mut Context<Self>) -> bool {
        !self.search_open && self.has_io() && self.is_visible
    }
}

impl TerminalView {
    /// Decide what a platform text write means for the terminal.
    fn consume_commit(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        composing: bool,
        cx: &mut Context<Self>,
    ) {
        // Keep the mirror in step with the platform before judging the write.
        let len = self.ime_mirror.len();
        let start = range.as_ref().map_or(len, |r| r.start.min(len));
        let end = range.as_ref().map_or(len, |r| r.end.clamp(start, len));
        let action = classify_commit(range.is_some(), start, end, len, text, composing);
        // Only printable ASCII is mirrored (see `record_typed`): a non-ASCII
        // character would make byte offsets differ from the UTF-16 offsets the
        // platform uses and break `text_for_range`.
        let mirrored: String = text
            .chars()
            .filter(|c| c.is_ascii_graphic() || *c == ' ')
            .collect();
        self.ime_mirror.replace_range(start..end, &mirrored);
        if self.ime_mirror.len() > MAX_MIRROR {
            let keep_from = self.ime_mirror.len() - MAX_MIRROR;
            self.ime_mirror.drain(..keep_from);
        }
        // Text the terminal did not type (a composition result, or a dead-key
        // follow-up that rewrites the tail) is sent once.
        if action == CommitAction::Send && text.chars().all(|c| !c.is_control()) {
            self.send_ime_commit(text, cx);
        }
    }
}

impl TerminalView {
    /// Drop the composing text drawn at the cursor.
    fn clear_preedit(&mut self, cx: &mut Context<Self>) {
        if !self.ime_preedit.is_empty() {
            self.ime_preedit.clear();
            cx.notify();
        }
    }
}

/// Grid cells the composing text occupies: 2 per East Asian wide character
/// (kana, kanji, hangul, fullwidth forms, emoji), 1 for everything else.
pub(crate) fn preedit_cells(text: &str) -> usize {
    text.chars()
        .map(|c| match c {
            '\u{1100}'..='\u{115f}'
            | '\u{2e80}'..='\u{a4cf}'
            | '\u{ac00}'..='\u{d7a3}'
            | '\u{f900}'..='\u{faff}'
            | '\u{fe30}'..='\u{fe6f}'
            | '\u{ff00}'..='\u{ff60}'
            | '\u{ffe0}'..='\u{ffe6}'
            | '\u{1f300}'..='\u{1faff}'
            | '\u{20000}'..='\u{3fffd}' => 2,
            _ => 1,
        })
        .sum()
}

/// Append the ASCII part of typed bytes to the mirror, keeping it bounded.
/// Only printable ASCII is recorded, so UTF-16 offsets equal byte offsets and
/// control/escape sequences sent to the PTY never enter the mirror.
fn record_typed(mirror: &mut String, bytes: &[u8]) {
    for &byte in bytes {
        if byte.is_ascii_graphic() || byte == b' ' {
            mirror.push(byte as char);
        }
    }
    if mirror.len() > MAX_MIRROR {
        let keep_from = mirror.len() - MAX_MIRROR;
        mirror.drain(..keep_from);
    }
}

/// What a platform text write represents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CommitAction {
    /// The platform's own `WM_CHAR` copy of a key the terminal already sent.
    Drop,
    /// Text the terminal did not type: forward it exactly once.
    Send,
}

/// Classify a platform text write. `len` is the mirror length before the
/// write, `start..end` its (already clamped) replace range, `composing` the
/// IME composition state. A bare single-character append is `WM_CHAR`, sent
/// for every key: the key already reached the PTY through `on_key_down`, so it
/// is dropped (inside a composition it is instead a committed result).
fn classify_commit(
    has_range: bool,
    start: usize,
    end: usize,
    len: usize,
    text: &str,
    composing: bool,
) -> CommitAction {
    let bare_char = !has_range && start == len && end == len && text.chars().count() == 1;
    if bare_char && !composing {
        CommitAction::Drop
    } else {
        CommitAction::Send
    }
}

#[cfg(test)]
mod tests {
    use super::{classify_commit, preedit_cells, record_typed, CommitAction, MAX_MIRROR};

    #[test]
    fn typed_ascii_is_mirrored_without_control_bytes() {
        let mut mirror = String::new();
        // `print ó`: the accent is UTF-8 bytes, the Enter is CR — none enter.
        record_typed(&mut mirror, b"print");
        record_typed(&mut mirror, "ó".as_bytes());
        record_typed(&mut mirror, b"\r");
        assert_eq!(mirror, "print");
        // Bounded: the mirror never grows past its cap.
        record_typed(&mut mirror, &vec![b'x'; MAX_MIRROR + 100]);
        assert_eq!(mirror.len(), MAX_MIRROR);
    }

    #[test]
    fn bare_char_appends_are_the_platforms_copy_of_a_typed_key() {
        // `h` typed: on_key_down sent it, then WM_CHAR appends it to the mirror.
        // The append must not be sent a second time.
        assert_eq!(classify_commit(false, 1, 1, 1, "h", false), CommitAction::Drop);
        assert_eq!(classify_commit(false, 0, 0, 0, " ", false), CommitAction::Drop);
    }

    #[test]
    fn composition_and_dead_key_commits_are_sent() {
        // A composition result (multi-character, or arriving while composing)
        // is new text the terminal did not type.
        assert_eq!(classify_commit(false, 2, 2, 2, "ó", true), CommitAction::Send);
        assert_eq!(classify_commit(true, 1, 2, 2, "ó", false), CommitAction::Send);
        // A multi-character composition result is new text.
        assert_eq!(classify_commit(false, 0, 0, 0, "\u{304b}\u{306a}", false), CommitAction::Send);
        // A single character appended outside a composition is still the
        // platform's copy of the next typed key, whatever its script.
        assert_eq!(classify_commit(false, 0, 0, 0, "\u{304b}", false), CommitAction::Drop);
        // The same character committed by an IME (one-kana word, one-hanzi
        // word) ends a composition and must be sent.
        assert_eq!(classify_commit(false, 0, 0, 0, "\u{304b}", true), CommitAction::Send);
        // Empty appends carry nothing to send, but are classified as non-bare.
        assert_eq!(classify_commit(false, 3, 3, 3, "", false), CommitAction::Send);
    }

    #[test]
    fn preedit_width_counts_wide_characters_as_two_cells() {
        assert_eq!(preedit_cells("abc"), 3);
        assert_eq!(preedit_cells("\u{304b}\u{306a}"), 4);
        assert_eq!(preedit_cells("a\u{6f22}"), 3);
        assert_eq!(preedit_cells(""), 0);
    }
}
