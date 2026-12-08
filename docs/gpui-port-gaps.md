# GPUI port — remaining work register

A single, checkable list of everything still missing from the Rust + GPUI rewrite
(`crates/sshterm-gpui`) relative to the Tauri/Svelte app (`src/`, `src-tauri/`)
and relative to the project roadmap's own milestone claims.

This register was produced by comparing three sources:

- `docs/gpui-rewrite.md` and `docs/gpui-tauri-parity-checklist.md` (what the
  port already claims),
- the Svelte UI under `src/lib/` and the Tauri commands under `src-tauri/src/`
  (the reference behavior),
- the current code under `crates/` (what the port actually does).

Items are grouped by status, not by milestone. Each row names the evidence so a
reader can confirm the gap without re-auditing the tree.

**Legend:** `P1` = user-visible correctness/security, `P2` = parity feature,
`P3` = polish / follow-up. Check a box only after the behavior is verified in a
running build (see *How to verify*).

---

## 1. High-priority items (1.1 implemented; live verification pending)

### 1.1 Vault lock action — implemented

`Workspace::lock` is reachable from the title-bar **Lock** button, the Windows
tray menu and `Ctrl+Alt+L`. It removes terminal/SFTP panels unless the matching
preference keeps them, stops independent tunnels unless configured otherwise,
then drops the vault with `vault_service::lock` and closes the scripts library
before showing `LockScreen` again. Re-unlock refreshes tree/console/favorites
but does **not** rebuild the dock, so kept panels and their sessions survive.

Settings > Application behavior exposes three independent opt-ins (all default
off, matching the previous secure behavior):

- Keep terminal sessions open when locking the vault.
- Keep independent tunnels running when locking the vault (the positive UI for
  the existing `stop_tunnels_on_lock` config key; no second, conflicting field).
- Keep SFTP sessions open when locking the vault.

Keeping any of them open leaves the corresponding credentials or processes alive
in memory while the vault is locked. `stop_tunnels_on_lock` and the two new
`keep_*_on_lock` keys are written to `config.toml` and default safely for older
configs. `src-tauri/src/config.rs` carries the same fields for TOML parity, but
the Tauri app still closes SFTP and its frontend tabs on lock — this behavior is
GPUI-only for now.

- [ ] Verify live: unlock → open a session, SFTP tab and tunnel → Lock with each
      keep-open combination → confirm the surviving processes and that unlock
      works without restart and without dropping kept tabs.
- [ ] Idle lock (ROADMAP M9) now builds on this action but is still unimplemented.

Reference: Tauri title-bar Lock button, `src/lib/TitleBar.svelte:191`; lock flow
`src/routes/+page.svelte:91-95`.

### 1.2 Independent tunnel manager + title-bar status — `P1`/`P2`

Independent tunnel processes now use one non-interactive `ssh -N` process per
connection, with start/stop/stop-all controls, a GPUI manager and title-bar
indicator. The manager lists every configured forward, including disabled ones,
and shows each forward's description, endpoint and runtime state. Descriptions
are saved with the tunnel and remain optional for existing vault entries.

- [x] Port the independent tunnel lifecycle and wire the core OpenSSH process
      helpers.
- [x] Add start / stop / stop-all controls and the Tunnel Manager.
- [x] Show the running tunnel count in the GPUI title bar.
- [x] Stop tunnel process trees on app exit and report stopped state after a
      process is taken by the stop path.
- [ ] Verify local/reverse/SOCKS start and stop against live SSH servers.

### 1.3 Pane keyboard navigation — `P1` — ✅ done

> **Done (Phase A).** `workspace.rs` now handles `Ctrl+Alt+Left/Right/Up/Down`
> (focus neighbor), `Ctrl+Alt+,` / `Ctrl+Alt+.` (cycle panes) and
> `Ctrl+Alt+Shift+Arrows` (move the active tab) in the existing AltGr-aware
> `intercept_keystrokes` closure. Neighbor detection lives in the unit-tested
> `pane_nav.rs` (rect-overlap over the dock's `PaneTree`). Verified live: 2-pane
> focus moves and a tab move. The Settings claim at `settings_dialog.rs:275`
> is now accurate.

- [x] Implement `Ctrl+Alt+Left/Right/Up/Down` → focus the neighboring pane.
- [x] Implement `Ctrl+Alt+,` / `Ctrl+Alt+.` → previous / next pane (wrap-around).
- [x] Implement `Ctrl+Alt+Shift+Arrows` → move the active tab to the neighbor pane.
- [x] Respect AltGr: do not swallow keystrokes that carry a produced `key_char`.
- [x] Keep the Settings shortcut row (now implemented).
- [x] Verify keyboard-only navigation across a 2-pane layout.

Reference: `src/lib/Workspace.svelte:858-885`, docs `docs/pane-targets.md`.

### 1.4 Per-tab broadcast-protection toggle — `P2` — ✅ done

> **Done (Phase A).** Saved-connection tabs render a lock/unlock control in
> `TerminalPanel::title`; clicking it calls `workspace.toggle_protection`,
> which flips `protected` through `store::conn_upsert`, persists, and pushes the
> value to every open tab for that connection. Verified live: toggling updated
> the tab icon and the properties grid ("Broadcast protected: Yes") and
> persisted across a restart.

Svelte renders a lock/unlock control on every session tab that flips
`Connection.protected` through the store, updating all open tabs for that
connection (`src/lib/Workspace.svelte:1199-1204`, handler at `:940-950`). GPUI
only edits `protected` from the properties pane; the tab has no toggle, though
ROADMAP M6 claims "Each open session tab has a quick lock/unlock control."

- [x] Add a protect/unprotect control to the GPUI terminal tab title row
      (`terminal_panel.rs`), shown only for saved connections.
- [x] On toggle: `store::conn_upsert` with the new `protected` value, persist,
      then refresh every open panel whose connection matches.
- [x] Reflect the state visually (lock vs open icon, warning tint) and keep the
      console's protected filtering (`console.rs:104-116`) in sync.
- [x] Verify: toggling updated the tab icon and properties grid, and persisted.

### 1.5 Tab context menu — `P2` — ✅ done

> **Done (Phase A).** Terminal and SFTP tabs open a **right-click context
> menu** on the tab title with "Close all but this tab" and "Close all tabs in
> this pane" — matching Svelte. The dock's own ellipsis `dropdown_menu`/`context_menu`
> only renders in single-panel title mode, but a `context_menu` attached to the
> tab title itself works: the base `Tab` only stops propagation for **left**
> mouse-down (`gpui-base-0.11.0/src/tabs.rs`), so a right-click bubbles to the
> `ContextMenu`. `workspace.close_other_tabs` / `close_pane_tabs` resolve
> siblings from the dock `PaneTree` and reuse `remove_panels`. The Welcome `+`
> tab is not closable and survives. Verified live: right-click opened the menu
> and "Close all but this tab" closed the sibling tab.

Svelte offers "Close all but this tab" and "Close all tabs in this pane"
(`src/lib/Workspace.svelte:1296-1312`, handlers `:1113-1120`). GPUI's dock tab
strip only has the component's built-in Close (`gpui-component tab_panel.rs:367`).

- [x] Add a right-click context menu on terminal and SFTP tab titles.
- [x] "Close all but this tab".
- [x] "Close all tabs in this pane" — reuses the normal close path
      (`remove_panels`), dropping panels closes their sessions.
- [x] Keep the Welcome/`+` tab pinning behavior intact (not closable).
- [x] Verified live: menu opens on right-click; "Close all but this tab" works.

### 1.6 Jump-route indicator on tabs — `P3` — ✅ done

> **Done (Phase A).** `open_terminal_inner` resolves the jump chain via
> `store::resolve_jump_chain` and passes hop names to
> `TerminalPanel::set_jump_route`; the tab title renders a compact `↗ hop +N`
> badge in the accent color. The full route is available as the tab-menu tooltip.

Svelte shows `↗ hop +N` on tabs and the full `hop1 → hop2 → target` route as the
tab title (`src/lib/Workspace.svelte:1177-1183`). GPUI tab titles render only a
status dot and the name (`terminal_panel.rs:222-252`), even though ROADMAP M5 says
"Session tabs show the expanded route."

- [x] Resolve the jump chain route per connection when opening a tab.
- [x] Render a compact jump badge on the tab (`↗ hop +N` in accent color).
- [ ] Verify with a saved 2-hop chain (badge renders only when hops exist).

---

## 2. Gaps already tracked in the parity checklist

These are listed in `docs/gpui-tauri-parity-checklist.md`; repeated here so this
register is the single place to track progress.

### 2.1 English / Spanish localization — `P2`

`Config.language` is now loaded at startup (`i18n::init`), applied immediately
when changed in Settings (`i18n::set_locale`), and routed through
`rust-i18n` catalogs in `crates/sshterm-gpui/locales/{en,es}.yml`. The lock
screen, settings dialog, workspace title bar, connection tree, terminal
panel/tab menus, connection editor, properties pane, command console, SFTP
panel, scripts dialog, highlighting tester and tray menu use the translations.
The lock screen also offers a compact language selector. Svelte's
`src/lib/i18n/en.ts` / `es.ts` (~600 keys) remain the reference for the
remaining GPUI literals.

- [x] Introduce a GPUI string layer (`rust-i18n` + `crate::i18n::tr`).
- [x] Port `en.yml`/`es.yml` keys used by the lock screen, settings, workspace,
      connection tree, terminal panel, terminal context menu and paste
      confirmation, tunnel manager, import/export dialogs, editor, properties
      pane, console, SFTP, scripts, highlight and tray.
- [x] Translate the remaining GPUI surfaces, including file-picker titles.
      Theme names intentionally stay in English, and the native tray menu picks
      up a language switch on the next launch.
- [x] Add a language selector to Settings; apply immediately and persist.
- [x] Add a language selector to the lock screen (Svelte: `LockScreen.svelte:62`).
- [x] Remove the stale Settings hint at `settings_dialog.rs:186` once live.
- [ ] Rebuild the native tray menu when the language changes; the `tray-icon`
      menu is created once at startup, so a live switch only reaches it on the
      next launch.
- [ ] Verify every screen after switching to Spanish and restarting.

### 2.2 Terminal diagnostics: buffer & redraw events — `P3`

Core logs typed events (`logger/mod.rs`): session start/end, PTY resize
request/result/failure, terminal size and font metrics, and layout bounds.
Metrics are sampled in paint callbacks but deduplicated per source on the
size-related fields only, so `debug.log` is written when sizes change, not on
every refresh. Tauri also emits `terminal.created`, `terminal.buffer.change`,
and `terminal.csi.erase_display` from `TerminalPane.svelte:112-174`.

- [ ] Add allowlisted `DebugEvent` variants for buffer change and screen erase
      (reuse the `terminal.rs` snapshot machinery that already feeds highlighting).
- [x] Emit only while `debug_logging` is enabled; never log terminal text,
      commands, credentials, or keys (keep the typed-event guarantee).
- [x] Log terminal-view bounds, dock-panel bounds and the workspace row wrapper
      bounds, plus `bounds.height`, `cell_height`, `rows`, `screen_lines`,
      `grid_height`, font size and line height, to isolate clipping upstream
      from cell-metric mismatches.
- [x] Deduplicate metric lines by size so screen refreshes do not rewrite the log.
- [x] Update the Settings hint to match the new coverage.
- [ ] Verify `logs/debug.log` content on connect / scroll / resize / erase.

### 2.3 Connection import / export — `P2`

The core import/export APIs and GPUI dialogs are implemented. The connection
tree header now has icon-only New connection, New folder, Import, and Export
actions. Import uses the native file chooser where a source file is needed,
previews candidates/skips/warnings/notices before applying, and supports `skip`
or `copy` duplicate handling. Sources are OpenSSH `~/.ssh/config`, PuTTY
(Windows registry), WinSSHTerm `connections.xml`, and SSH Term JSON exports.
Export supports JSON (the full decrypted payload, including plaintext secrets,
with a warning) and OpenSSH config (no passwords or private-key contents), using
the native save chooser. Dialogs and file work are wired through GPUI and
worker tasks.

Manual verification is complete, including export → JSON import round-trips,
malformed input and the plaintext-secret warning. JSON import restores
connections, their folder hierarchy and per-connection settings (auth, tunnels,
highlights, colors); it deliberately does not carry the exporting machine's
`known_hosts` trust. The core APIs are:
`store::import_preview` (`store/mod.rs:725`), `store::import_apply` (`:732`),
`conn_export` (`:569`), `conn_export_ssh_config` (`:585`). Import parsers for
`~/.ssh/config`, PuTTY, WinSSHTerm and JSON are in
`crates/sshterm-core/src/store/import/`.

- [x] Verify round-trip export→import and a malformed sample.
- [x] Manually verify each import source, skipped/warning reasons, duplicate
      policy, source-file cancellation, and JSON's plaintext-secret warning.
- [x] Verify both export formats, save-dialog cancellation, JSON round-trip,
      and that OpenSSH config contains no secrets.

### 2.4 WSL distribution selection — `P3` — ✅ code done, live check pending

> **Done (Phase A).** `workspace.open_terminal` intercepts
> `OpenRequest::Local(Wsl)`, runs `session::wsl_distros()` on the tokio runtime,
> and shows a picker dialog when several distros exist; one/zero/error opens the
> default (`OpenRequest::WslDistro` threads the name into `open_local`). Live
> verification needs a machine with more than one installed distribution.

`session::wsl_distros()` exists; GPUI opened the default distro via
`open_local(shell, None, …)`. Tauri has a picker dialog
(`src/lib/Workspace.svelte:1437`).

- [x] Show a distribution picker before opening WSL when more than one exists
      (reuse `wsl_distros()`, handle no-distro and error states).
- [x] Pass the chosen distro through `open_local` (`OpenRequest::WslDistro`).
- [x] Keep the default-distro and drag-to-pane paths working.
- [ ] Verify with multiple distros, a single distro, and WSL absent (needs a
      multi-distro machine).

### 2.5 Scripts library with its own password — `P3`

Implemented: the GPUI scripts dialog shows a masked password field and an
**Unlock** button when `status == "needs_password"`, calls
`script_store::unlock` on the tokio runtime, reports wrong-password/empty
errors inline, and refreshes the console favorites on success. Tauri's
equivalent is `src/lib/ScriptsDialog.svelte:340-373`.

- [ ] Verify wrong password, cancel, vault lock, and relaunch against a real
      scripts vault with its own password.

### 2.6 Window size & position persistence — `P3` (scope decision needed)

Tauri saves/restores physical geometry (`src-tauri/src/lib.rs:70-118`). GPUI's
`Config` (`crates/sshterm-core/src/config.rs:184-206`) has no geometry fields and
`main.rs` never restores.

- [ ] Decide whether native window geometry persistence is in scope for GPUI.
- [ ] If yes: add non-secret config fields, restore on startup (clamped to the
      visible desktop), save on move/resize.
- [ ] Verify restore within desktop bounds and on multi-monitor setups.

---

## 3. Doc / code contradictions to fix in the same commits

- [ ] `settings_dialog.rs:275` — remove or implement the pane-navigation shortcut claim (1.3).
- [ ] `ROADMAP.md` M6 — "Each open session tab has a quick lock/unlock control" (1.4).
- [ ] `ROADMAP.md` M5 — "Session tabs show the expanded route" (1.6).
- [ ] `docs/gpui-rewrite.md:351-361` — add the vault lock, tab protection, tab
      context menu, and pane keyboard navigation to "Deferred / not yet ported".
- [ ] `.agents/skills/sshterm-gpui-ui/SKILL.md:132-139` — add the missing lock
      action and the false shortcut claim to "Known deviations".
- [ ] `docs/gpui-tauri-parity-checklist.md` — link this register and fold these
      items in (or mark it as the checklist that this register supersedes).

---

## 4. Roadmap M9 / M10 items (both apps lack these)

Not Tauri parity — they are still-open roadmap work.

- [ ] **Per-connection `fg`/`bg` colors** applied to the terminal theme and tab
      accent. Editable and stored in GPUI (`connection_dialog.rs:1006-1199`,
      `properties_panel.rs:816-856`) but never applied; `set_identity_tint` covers
      only the identity color. (ROADMAP M9.)
- [ ] **Host-key change confirmation UI** with old and new fingerprints.
      SFTP already detects changes (`sftp.rs:156-180`); the terminal path relies on
      `accept-new` and surfaces only failure text.
- [ ] **Auto-reconnect with exponential backoff**, shown in the tab title.
- [ ] **Idle lock**: configurable timeout; sessions stay open, new connections need
      the password. The lock action in 1.1 is now available as its foundation.
- [ ] **Release packaging / signing**: code-stripped binary, installer.
- [ ] **M10 native `russh` transport** reaching parity with the OpenSSH phase-1
      engine, with a per-connection `engine` selector.

---

## 5. Suggested order

1. **Vault lock (1.1)** — implemented; verify the keep-open combinations live,
   then build idle lock on it.
2. **Pane keyboard navigation (1.3)** — small, and removes a false claim.
3. **Jump-route tab indicator (1.6)** — small parity win.
4. **Per-tab protection toggle (1.4)** and **tab context menu (1.5)**.
5. **Import/export (2.3)** and **WSL picker (2.4)** — core is already done.
6. **Localization (2.1)** and **diagnostic coverage (2.2)**.
7. **Window geometry (2.6)** — after a scope decision.
8. **M9/M10 items (section 4)** as the roadmap dictates.

---

## 6. How to verify

- Build and run: `cargo run -p sshterm-gpui`; tests `cargo test --workspace --locked`;
  release `cargo build --workspace --locked --release`.
- Use a disposable vault and non-production credentials. The development
  lock-screen shortcut (`SSHTERM_DEV_PASSWORD` or `config/dev-password`) speeds up
  iteration; it compiles out of release builds.
- Walk each checked item in a running build, including keyboard-only operation,
  focus return, empty states, and persistence after restart.
- Run the Windows CI GPUI job (`.github/workflows/windows.yml`,
  `validate-and-build-gpui`) and fix regressions before declaring an item done.
- Keep `docs/gpui-rewrite.md`, `docs/gpui-tauri-parity-checklist.md`, and this
  register consistent in the same commit that changes behavior.
