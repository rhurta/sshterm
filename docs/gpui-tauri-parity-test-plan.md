# GPUI / Tauri parity test plan

This plan verifies GPUI behavior against the existing Tauri interface. Use a
disposable vault and non-production credentials. The app must be rebuilt after
code changes; restart the app for settings whose behavior is applied at startup.

## Connection identity colors

1. Assign an explicit identity color to a connection and open its terminal and
   SFTP panels. Confirm a slim color marker appears beside each tab title and
   both panel backgrounds show a restrained tint matching the connection-tree row.
2. Put an uncolored connection inside a colored folder and open it. Confirm the
   folder color is inherited by both tab markers and panel backgrounds. Add an
   explicit color to the connection and confirm it overrides the folder.
3. Move a live tab between dock groups. Confirm the marker, terminal tint,
   contents, scrollback, and running process remain intact.
4. Test all seven app themes with terminal opacity at 20%, 85%, and 100%, both
   with and without a configured background image. Confirm terminal and SFTP
   tints remain readable, terminal ANSI colors stay legible, and opacity follows
   the setting.
5. Open PowerShell and WSL tabs. Confirm local shells have no connection marker
   or terminal tint.

## Remaining parity checks

| Area | Manual verification |
| --- | --- |
| English / Spanish localization | Change language, then inspect every GPUI screen, dialog, empty state, validation message, and keyboard hint. Restart and confirm the choice persists. |
| Terminal diagnostics | Enable diagnostics, connect/disconnect, resize, produce scrolling output, and trigger redraws. Confirm lifecycle, buffer, and redraw events appear without terminal text or connection identifiers. |
| Independent tunnels | Add local, remote, and dynamic forwards; start, stop, restart, and fail each. Confirm lifecycle status and title-bar status update, and locking behavior follows the stop-on-lock setting. |
| Connection properties pane | Select a saved connection, search parameters, edit values inline, save/revert, and confirm validation, secret masking, focus, and persisted values. |
| Import / export | From the connection-tree header, test OpenSSH config, PuTTY (Windows registry), and WinSSHTerm imports. Verify source selection/file-picker cancel, preview candidates/skips/warnings/notices, malformed input, duplicate `skip`/`copy` behavior, apply result, and vault persistence. Export JSON and OpenSSH config; verify native save-picker cancel, JSON's plaintext-secrets warning and round trip, and that OpenSSH output omits passwords/private-key contents. |
| WSL selection | Discover multiple installed distributions, select each, open a shell, and verify the selected distribution persists. Cover no-distribution and discovery-error states. |
| Separate scripts password | Unlock a scripts library protected with a password different from the vault password; cover wrong password, cancel, lock, and relaunch. |
| Native window geometry | Resize and move the window, restart, and confirm dimensions and position restore within the visible desktop bounds, if this behavior remains in scope. |

## General interaction and regression checks

- Complete each flow with keyboard only, including dialogs, lists, search,
  errors, and empty states. Confirm focus is visible and returns to the opener.
- Confirm settings and vault-backed changes persist after restarting the app.
- Exercise the changed flows at minimum and maximum window sizes and in every
  supported theme.
- For connection-tree header actions, verify icon-only buttons have usable
  tooltips, keyboard focus/activation, and dialogs return focus appropriately.
- Run the repository CI workflows and inspect failed jobs after implementation
  is complete; fix regressions and rerun affected workflows.

The remaining parity items are tracked in
[`gpui-tauri-parity-checklist.md`](./gpui-tauri-parity-checklist.md).
