//! Wire the translation catalogs to the configured language.
//!
//! The `rust_i18n::i18n!` macro (invoked at the crate root in `main.rs`)
//! compiles `locales/*.yml` into the binary. Strings are looked up with the
//! `rust_i18n::t!` macro in each module (`t!("key")`, `t!("key", name = v)`).
//! This module only handles loading, switching and persisting the locale.

use gpui_kit::component;
use rust_i18n::t;
use sshterm_core::config::Config;
use sshterm_core::paths;

/// Translate a key to the active locale as an owned string. Splitting every
/// lookup through this function (instead of using the `rust_i18n::t!` macro
/// directly) gives one consistent return type that gpui accepts everywhere a
/// string is rendered (`String` implements `Into<SharedString>`, `IntoElement`
/// and `AsRef<str>`).
pub fn tr(key: &str) -> String {
    t!(key).to_string()
}

/// Translate a key and fill one `%{name}` placeholder by manual substitution,
/// so the placeholder name can be dynamic.
pub fn tr_with(key: &str, name: &str, value: impl std::fmt::Display) -> String {
    tr(key).replace(&format!("%{{{name}}}"), &value.to_string())
}

/// Translate `prefix + code`; when the catalog has no such key, return the code
/// itself so unmapped backend reason/warning codes still show something.
pub fn tr_code(prefix: &str, code: &str) -> String {
    let key = format!("{prefix}{code}");
    let value = tr(&key);
    if value == key {
        code.to_string()
    } else {
        value
    }
}

/// Apply the saved language at startup. Called once, before the first window.
pub fn init() {
    // The vendored terminal crate cannot depend on this crate's rust-i18n
    // catalogs, so it looks strings up through this shared function.
    sshterm_terminal::i18n::set_translator(tr);
    let language = Config::load(&paths::config_path()).language;
    component::set_locale(&normalize(&language));
}

/// Switch the active language and persist the choice next to the executable.
pub fn set_locale(language: &str) -> Result<(), String> {
    let language = normalize(language);
    component::set_locale(&language);
    let mut config = Config::load(&paths::config_path());
    config.language = language.clone();
    config
        .save(&paths::config_path())
        .map_err(|error| error.to_string())
}

/// The currently selected language tag ("en" | "es").
pub fn current_language() -> &'static str {
    if component::locale().eq_ignore_ascii_case("es") {
        "es"
    } else {
        "en"
    }
}

fn normalize(language: &str) -> String {
    match language {
        "es" => "es".to_string(),
        _ => "en".to_string(),
    }
}
