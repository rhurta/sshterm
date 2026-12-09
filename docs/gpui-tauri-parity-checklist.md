# GPUI / Tauri UI parity checklist

> The full, current gap register (including items not listed below, such as the
> missing vault-lock action, tab protection toggle, and pane keyboard
> navigation) lives in [`gpui-port-gaps.md`](./gpui-port-gaps.md). Keep both in
> sync when behavior changes.

This checklist tracks user-visible Tauri features that are missing or
incomplete in the GPUI rewrite. Items are based on the current Svelte UI under
`src/lib/` and GPUI implementation under `crates/sshterm-gpui/src/`.

## Settings

- [x] Translate GPUI screens and controls for English and Spanish, driven by
  rust-i18n catalogs in `crates/sshterm-gpui/locales/{en,es}.yml`. Switching the
  language in Settings applies immediately and persists; the lock screen has its
  own selector. The terminal context menu, link hint and multi-line paste
  confirmation use a translator hook from `sshterm-terminal`; Import, Export and
  Tunnel Manager dialogs are localized too. Theme names intentionally stay in
  English, and the native tray menu picks up a language switch on the next
  launch. Live-verified 2026-12: every screen checked in Spanish, the choice
  survived a restart and the tray menu came up in Spanish.
- [x] Render the configured background image in the GPUI shell and apply
  interface and terminal opacity over it.
- [x] Apply the configured window backdrop (off, transparent, or Windows 11
  Mica) at startup, with a restart notice when the saved choice differs from
  the active backdrop.
- [x] Implement close-to-tray behavior and a tray icon/menu on Windows. The
  tray menu restores the window or exits the app; other platforms still close
  normally. Manually verified on the rebuilt Windows app: close-to-tray,
  tray-menu restore, double-click restore, Exit, and close with the option off.
  Menu labels are built at startup, so a language change reaches the tray on the
  next launch.
- [ ] Expand GPUI diagnostic coverage to match Tauri's terminal lifecycle,
  buffer, and redraw events. Session start/end, PTY resize request/result,
  terminal metrics and layout bounds are logged when enabled, and metric lines
  are deduplicated by size so refreshes do not rewrite `debug.log`. Terminal
  text and IDs are excluded. Size/layout metric logging is manually verified
  for connect and resize; buffer-change and redraw events remain.
- [x] Lock the vault from the title bar, tray menu or `Ctrl+Alt+L`. On lock, stop
  independent tunnels unless the inverse "Keep independent tunnels running when
  locking the vault" option is set; drop the vault and scripts library; show the
  lock screen again without rebuilding kept tabs. GPUI also offers opt-ins to
  keep terminal and SFTP sessions open; the Tauri app still closes both.
  Live-verified with a session, SFTP tab and tunnel: all off, all on, and each
  option alone; kept tabs remain usable after unlock.
- [x] Port the global highlight-rule tester. It lists available rule sets,
  tests sample text, and reports invalid rule sets; rule editing remains
  through the portable TOML files.

## Workspace and connection management

- [x] Apply connection identity colors to workspace and SFTP tabs and panel
  backgrounds, including inherited folder colors, while preserving readable
  contrast and terminal opacity. GPUI resolves explicit or inherited colors
  when opening a connection, shows a slim color marker beside the tab title,
  and blends a subtle tint into terminal and SFTP backgrounds before applying
  opacity. Local shells have no marker or background tint.
- [x] Add the selected-connection properties pane: a searchable
  property/value grid for the selected connection or folder with every saved
  parameter, folder item count and rule sets, identity-color swatches that fall
  back to inherited folder colors, and a saved secret masked behind an eye
  control (masked again when another node is selected). The node id stays
  internal, plain values are edited in the grid (Enter or blur saves through the
  store), and the auth method is an explicit combobox in the pane **and** the
  editor: password auth shows the password field, key auth shows the key file
  (chosen in the operating system's file dialog) plus an optional passphrase, and
  agent auth shows neither — the method is never inferred from filled fields.
  Highlight rule sets are a searchable multi-select combobox, SFTP port and start
  folder are editable, and the identity-color cell offers the presets, a small
  color picker and a text Clear action. Jump chains and forwards stay in the
  editor behind Edit. Visibility persists in `config.toml` and the vertical
  toolbar toggles it.
- [x] Implement connection import/export in the GPUI connection-tree header.
  Import supports OpenSSH config, PuTTY (Windows registry), WinSSHTerm, and JSON
  exports produced by SSH Term, with preview and `skip`/`copy` duplicate
  handling. Export supports JSON (with an explicit plaintext-secrets warning)
  and OpenSSH config (without passwords or private-key contents), using native
  file choosers. Manually verified, including JSON round-trips; see the test plan
  and `gpui-port-gaps.md` §2.3.
- [x] Add WSL distribution discovery and selection. Opening a WSL row asks
  which distribution to use when more than one is installed and threads the
  choice into `open_local`; a single distro or a discovery error opens the
  default. Live-verified 2026-12 with three distros (picker, Ubuntu selection,
  cancel) and the drag-to-pane default path; the single-distro and WSL-absent
  paths need different hardware.

## Tunnels and application shell

- [x] Port the independent tunnel manager, including per-forward lifecycle
  status and start/stop controls. Tunnel descriptions are saved with
  backward-compatible defaults; the manager shows every configured forward, including
  disabled ones, with its description and endpoints. Start uses enabled forwards
  only, and stop completes the process lifecycle so the connection can restart.
- [x] Show live tunnel status in the title bar and expose the tunnel manager
  from the shell.
- [x] Verify local, reverse and SOCKS tunnel start/stop against live SSH servers.
  Verified: `-L`/`-D` accepted TCP on the client, `-R` listened on the server,
  and a stop closed all three ports and the process; restart after stop works.
- [x] Persist and restore native window size and position. GPUI stores
  `[window]` geometry in `config.toml`, restores it clamped to a connected
  display, saves on move/resize/maximize (debounced) and on close, and keeps the
  maximized state. Verified live: exact client-rect restore, off-screen clamping,
  and maximize round-trip.

## Scripts and secondary workflows

- [x] Unlock a scripts library protected by a different password: the GPUI
  dialog offers a masked password field and surfaces wrong-password errors.
  Live-verified 2026-12 (wrong password, empty password, cancel, unlock,
  favorites refresh, prompt after vault lock and after relaunch).

## Agreed implementation order

1. **Finish settings gaps:** English/Spanish localization is done and
   live-verified; terminal diagnostic coverage is done except buffer-change and
   redraw events. Vault locking and stop-on-lock are implemented and
   live-verified.
2. **Apply connection colors:** show identity colors beside tabs and in
   terminal backgrounds, with readable contrast and correct opacity behavior.
3. **Workspace and connection management:** add the selected-connection
   properties pane; import/export flows are implemented and manually verified;
   WSL distribution selection is implemented and live-verified.

Independent tunnel management and title-bar status are implemented and
live-verified. Native window size/position persistence is implemented and
live-verified.

## Settings already working in GPUI

- Theme selection updates the application chrome and open terminals.
- Background-image rendering, interface/terminal opacity, and startup window
  backdrops are wired to GPUI.
- The global highlight-rule tester is available from Settings.
- Terminal clipboard, mouse, paste-confirmation, broadcast-confirmation,
  disconnected-session and scrollback-size preferences apply to terminal
  behavior in both apps (0-50000 lines, default 5000).
- Session logging and log mode are read by the core when new sessions open.
- Settings search, keyboard-shortcut help, and config persistence are present.
  Sections are sorted with separators, use standard gpui-kit controls and
  outlined buttons, and the dialog surface is always opaque.

## Verification before declaring parity

- [ ] Walk the checklist against the current Tauri UI and remove items that are
  intentionally out of scope.
- [ ] Verify each completed item in a running GPUI build, including persisted
  values after restart where applicable.
- [ ] Verify keyboard-only operation, focus behavior, errors, and empty states
  for newly ported controls.
