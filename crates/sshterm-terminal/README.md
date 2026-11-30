# sshterm-terminal

GPUI terminal view vendored from [kivutar/zzy](https://github.com/kivutar/zzy)
(MIT, Copyright (c) 2026 Jean-André Santoni — see `LICENSE`).

Vendored modules: `terminal/{mod,input,mouse,render,hyperlink,context}.rs`,
`colors.rs`, `theme.rs`, and the data part of `settings.rs`.

Local changes:

- `pty.rs` (alacritty `EventLoop` + local shell) is replaced by `backend.rs`:
  a `TerminalIo` trait for input/resize and an `OutputSink` the app feeds with
  session bytes (SSH or local shells via sshterm-core) on a background thread.
- `settings.rs` keeps only terminal options; upstream's settings UI and
  app-wide preferences are not vendored.
- i18n calls go through `i18n.rs`, a small English shim.
- Default terminal font is Consolas (Windows) instead of Adwaita Mono.