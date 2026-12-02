//! Development-only lock-screen shortcut.
//!
//! A debug build submits a master password once, when the lock screen first
//! draws: the vault is created when none exists and unlocked when one does. The
//! password comes from `SSHTERM_DEV_PASSWORD`, or from `dev-password` inside the
//! portable `config/` directory beside the executable. It is taken once per
//! process, so the Lock action still works after the first unlock.
//!
//! This module is compiled only into development builds, and a launch without
//! either source behaves exactly like the shipped app. Both sources sit in the
//! development environment of this process (the variable is also inherited by
//! the processes it spawns, such as `ssh.exe`), so keep them to a development
//! machine and never point them at a real vault.

use std::sync::atomic::{AtomicBool, Ordering};

/// Optional password file inside the exe's portable `config/` directory.
const PASSWORD_FILE: &str = "dev-password";

/// The password to try, or `None` when neither source is present, both are
/// empty, or it was already used in this process.
pub fn take_password() -> Option<String> {
    static TAKEN: AtomicBool = AtomicBool::new(false);
    if TAKEN.swap(true, Ordering::AcqRel) {
        return None;
    }
    if let Some(password) = std::env::var("SSHTERM_DEV_PASSWORD")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    {
        return Some(password);
    }
    let path = sshterm_core::paths::config_dir().join(PASSWORD_FILE);
    std::fs::read_to_string(path)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}
