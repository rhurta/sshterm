# GPUI / Tauri UI parity checklist

This checklist tracks user-visible Tauri features that are missing or
incomplete in the GPUI rewrite. Items are based on the current Svelte UI under
`src/lib/` and GPUI implementation under `crates/sshterm-gpui/src/`.

## Settings

- [ ] Translate all GPUI screens and controls for English and Spanish. The
  language setting currently saves the selection, but GPUI remains English.
- [x] Render the configured background image in the GPUI shell and apply
  interface and terminal opacity over it.
- [x] Apply the configured window backdrop (off, transparent, or Windows 11
  Mica) at startup, with a restart notice when the saved choice differs from
  the active backdrop.
- [x] Implement close-to-tray behavior and a tray icon/menu on Windows. The
  tray menu restores the window or exits the app; other platforms still close
  normally.
- [ ] Expand GPUI diagnostic coverage to match Tauri's terminal lifecycle,
  buffer, and redraw events. Session start/end and PTY resize request/result
  events are logged when enabled; terminal text and IDs are excluded.
- [ ] Make “Stop independent tunnels when locking the vault” effective once
  independent tunnel processes are ported; GPUI currently only supports
  forwards tied to terminal sessions.
- [x] Port the global highlight-rule tester. It lists available rule sets,
  tests sample text, and reports invalid rule sets; rule editing remains
  through the portable TOML files.

## Workspace and connection management

- [ ] Add the selected-connection properties pane with searchable, inline
  editing of all saved connection parameters; GPUI currently edits through a
  modal dialog.
- [ ] Add connection import and export flows, including WinSSHTerm, PuTTY, and
  OpenSSH config import, plus JSON and OpenSSH config export.
- [ ] Add WSL distribution discovery and selection; GPUI currently opens the
  default WSL distribution.

## Tunnels and application shell

- [ ] Port the independent tunnel manager, including per-forward lifecycle
  status and start/stop controls.
- [ ] Show live tunnel status in the title bar and expose the tunnel manager
  from the shell.
- [ ] Persist and restore native window size and position if this remains part
  of the Tauri experience; confirm desired GPUI behavior before implementation.

## Scripts and secondary workflows

- [ ] Support unlocking a scripts library protected by a password different
  from the vault password. The GPUI scripts save/load/favorites workflows are
  present, but this unlock path is not ported.

## Settings already working in GPUI

- Theme selection updates the application chrome and open terminals.
- Background-image rendering, interface/terminal opacity, and startup window
  backdrops are wired to GPUI.
- The global highlight-rule tester is available from Settings.
- Terminal clipboard, mouse, paste-confirmation, broadcast-confirmation, and
  disconnected-session preferences apply to terminal behavior.
- Session logging and log mode are read by the core when new sessions open.
- Settings search, keyboard-shortcut help, and config persistence are present.

## Verification before declaring parity

- [ ] Walk the checklist against the current Tauri UI and remove items that are
  intentionally out of scope.
- [ ] Verify each completed item in a running GPUI build, including persisted
  values after restart where applicable.
- [ ] Verify keyboard-only operation, focus behavior, errors, and empty states
  for newly ported controls.
