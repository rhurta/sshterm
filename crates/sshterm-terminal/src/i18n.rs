//! English strings for the terminal's context menu and link hint.
//! Upstream zzy uses rust-i18n with locale files; the app supplies its own
//! localization elsewhere, so this shim keeps the vendored code unchanged.

use gpui_kit::SharedString;

pub(crate) fn tr(key: &str) -> SharedString {
    match key {
        "menu.open_link" => "Open Link",
        "menu.copy_link" => "Copy Link",
        "menu.copy" => "Copy",
        "menu.paste" => "Paste",
        "menu.select_all" => "Select All",
        "menu.select_none" => "Select None",
        other => other,
    }
    .into()
}

pub(crate) fn link_open_hint(key: &str) -> String {
    format!("{key}+click to open")
}