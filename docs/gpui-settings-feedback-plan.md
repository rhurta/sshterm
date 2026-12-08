# GPUI settings feedback plan

Use this checklist against a local GPUI build. Record **Pass**, **Fail**,
**Blocked**, or **Pending** for each case and include the actual result for
every failure.
Do not use production connection credentials or terminal contents in test logs.

## Test setup

- [ ] Launch the GPUI app with a disposable config directory or backed-up
  `config.toml`.
- [ ] Open Settings and note the build/commit being tested:
  `________________________________________`
- [ ] Confirm the app starts with the expected theme and saved language.

## Settings behavior

| Case | Action | Expected result | Result / notes |
| --- | --- | --- | --- |
| Search | Search for a section name, a setting label, then a nonsense value. | Section search shows its settings; label search filters to the matching row; no match shows an empty state. | |
| Settings layout | Open Settings and inspect section order, dividers and buttons. | Sections are ordered Language / Appearance / Terminal / Keyboard / Behavior / Diagnostics, separated by lines, with standard gpui-kit controls and bordered buttons; search still works. | **Pending visual verification.** |
| Scrollback | Change the scrollback-lines value, reconnect, and scroll a long output. | Open terminals honor the new limit immediately; 0 disables scrollback; invalid input shows an error. | **Pending live verification.** |
| Theme | Change theme while Settings is open, then close Settings. | Chrome and open terminals update immediately; selection persists after restart. | |
| Language | Switch English/Spanish and inspect Settings, lock screen, and workspace. | Settings, lock screen (and its own selector), tree headers, tab menus, connection editor, properties pane, command console, SFTP panel, scripts dialog, highlight tester, terminal context menu, multi-line paste confirmation, tunnel manager and import/export dialogs change immediately; selection persists after restart. | **Partial (as of 2026-12):** those screens switch; tunnel manager and debug logging verified; theme labels stay in English as names; tray menu updates on restart. |
| Background image | Apply a valid PNG/JPG/WebP/GIF/BMP under 20 MiB, then clear it. | Image appears behind the shell, clear removes it, and neither action requires a restart. | **Pass (clear):** user confirmed Remove now clears the image without an error and it stays cleared after reopening Settings. |
| Invalid image | Try a missing file, unsupported extension, and file over 20 MiB. | Clear error is shown; the prior saved image and appearance remain unchanged. | |
| Interface opacity | With a background image set, move opacity from low to high. | Shell surfaces visibly change opacity; text remains readable. Without an image or see-through window, UI remains opaque. | **Pass:** user confirmed the rebuilt dialog is opaque, the image remains visible around it, and workspace content no longer bleeds through. |
| Terminal opacity | With a background image or see-through window active, change terminal opacity. | Terminal and empty-pane backgrounds change independently; text remains fully opaque. | **Pass:** user confirmed the terminal pane became more opaque at 80% than at 20%, while the prompt remained visible. After the empty pane was updated, it also became visibly more opaque from 20% to 80% with Mica active and no image; its text stayed readable. Restored the saved value to 80%. |
| SFTP opacity | Open an SFTP tab with a background image set, then change terminal opacity. | SFTP panel background follows terminal opacity; SFTP text and controls remain fully opaque. | **Pass:** At 20%, more of the background image showed through; at 80%, the panel was more opaque while its contents remained readable. Restored the saved value to 80%; user confirmed this matched expectations. |
| Dialog surfaces | Open Settings, Edit connection, Save script, and Load script with a background image set. | Each dialog surface is opaque; the image remains visible around it, and workspace content does not show through. | **Pass (with note):** Settings stayed readable over live SFTP content. A faint trace of SFTP content was visible at 65% interface / 80% terminal opacity; the user judged it too subtle to fail. Edit connection appeared opaque in the rebuilt app, and Save/Load appeared opaque over the live SFTP pane. |
| Window backdrop | Select Off, See-through, and Mica where supported; restart after each change. | Current window uses the saved material; unsupported Mica degrades gracefully; restart notice reflects the active value. | **Pass with note:** See-through was selected and restarted; after the background image was removed, the user confirmed the desktop was visible through the window. Mica was then selected and restarted; the user confirmed the material looked right and the restart notice disappeared. The user noted that the tab bar itself did not appear to show Mica; Mica remains selected. |
| Diagnostic logging | Enable diagnostics, open and close a local or SSH session, resize the window, then disable it and repeat. | Session start/end, resize and size/layout metrics go to the bounded diagnostic log only while enabled; the log is written when sizes change, not on every refresh, and terminal text, commands, credentials, and keys are absent. | **Pass (previous scope):** user confirmed session events behaved as expected and no terminal content or secrets were recorded. Metrics/resize behavior pending live verification. |
| Highlight tester | Select a valid rule set and test a sample; include an invalid TOML file. | Matches, scopes, and colors are reported; invalid sets show an error and cannot be tested. | **Pass:** user confirmed matches were reported. Feedback to right-align each preview and show its configured foreground/background colors was implemented; a foreground color also supplies a subtle background tint when the rule has no background color. User confirmed the updated preview passes. |
| Session log settings | Toggle session logs and change log mode; open new sessions. | New sessions follow the selected setting; Screen mode logs rendered lines, Raw mode logs PTY bytes, and existing sessions are unchanged. | **Pass:** user confirmed Raw mode worked and, after the fix, Rendered screen mode logs the command/output instead of only the header. |
| Keep sessions open on lock | Open an SSH tab, lock with the option off then on, and unlock again. | Off closes the session and its tab; on keeps the shell and its tab alive with credentials in memory, and unlock does not drop it. | **Pending live verification.** |
| Keep tunnels running on lock | Start an independent tunnel and lock with "Keep independent tunnels running" off then on. | Off stops the tunnel process tree; on leaves it running and the title-bar count visible while locked. | **Pending live verification.** |
| Keep SFTP sessions open on lock | Open an SFTP tab, lock with the option off then on, and unlock again. | Off closes the session and cancels transfers; on keeps the authenticated session and its tab with credentials in memory. | **Pending live verification.** |
| Close to tray | Enable the option, close the window, restore it from the tray, then choose Exit. | Close hides the app; tray restore brings it back; Exit terminates the app and child processes. With the option off, close exits normally. | **Pass (Windows, rebuilt app at `45675f5`):** User confirmed close hid the window and showed the tray icon; tray-menu restore and double-click restore both worked; Exit removed the icon and shut down the app. After relaunch, the user disabled the setting and confirmed it stayed off after reopening Settings; closing then exited normally with no tray icon left. |

## Immediate feedback

For each **Fail** or **Blocked**, report:

1. Case name and result.
2. What you did and what happened instead.
3. Whether it reproduces after restarting.
4. Screenshot or relevant error text (redact hosts, usernames, paths, and secrets).

**Overall:** Pass / Fail / Blocked
**Most important issue:**
**Additional comments:**
