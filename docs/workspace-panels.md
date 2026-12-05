# Workspace panels and connection properties

This document describes the connection workspace's side panels and the visual conventions shared by the tree, properties pane and command console.

## Side-panel visibility

The connection tree and selected-connection properties pane can be shown or hidden independently. Their visibility is stored outside the encrypted vault in `config/config.toml` beside the executable:

```toml
[workspace_panels]
tree_visible = true
properties_visible = true
expanded_folders = { "folder-id" = false }
```

Both panels are visible by default. Missing settings in an older `config.toml` use these defaults, so adding the preference does not require a migration. These preferences are non-secret and are available before the vault is unlocked.

The command console has its own independent persisted visibility and preferred height under `[command_console]`. Command drafts are intentionally kept in frontend memory only; they are not saved in configuration, the vault or logs.

Folder expansion preferences are stored in `[workspace_panels].expanded_folders`, keyed by stable folder ID. Newly created folders default to expanded; existing folder choices are restored on the next launch.

## Connection properties pane

When a connection or folder is selected, the properties pane displays its saved values in a compact property/value grid. The grid never shows the internal node id; it lists the name, endpoint, authentication method, jump-host route and enabled/disabled hops, keepalive, broadcast protection, port forwards, terminal color overrides, the SFTP port and start folder, and the assigned highlight rule sets.

Plain values are edited in the grid itself: type in the field and press Enter or leave it to save. The whole node is validated through the same store path as the editor, and a rejected value reports its message above the grid. The auth method is a gpui-kit combobox that decides which credential row exists: **Password** shows a masked password field, **Private key** shows the key-file path with a native Browse action plus an optional passphrase, and **SSH agent** shows neither. Switching the method reloads that method's saved secret, so a passphrase is never shown as a password. Switching method is never inferred from which fields are filled in: an empty password or key file is reported as an error instead of silently falling back to the agent. Highlight rule sets use a searchable multi-select combobox. **Broadcast protected** is a bare checkbox (the row label names it), vertically centered in its cell. Compound settings such as the jump chain and the port-forward list stay in the full connection editor, which Edit opens.

**Secrets are masked by default.** For password-authenticated connections the grid includes a Password row with an eye control on the right; for key authentication the same control guards the key passphrase. The saved secret is revealed only while the eye is enabled, and it is masked again when another node is selected.

With no connection selected, the pane displays its empty state. Loading and retrieval errors are shown in the pane rather than silently presenting stale values.

The independent Tunnel Manager lists every configured forward, including
disabled forwards, with its description and bind/destination details. Starting
uses only enabled forwards. Each connection groups its independent forwards in
one SSH process; stopping updates the per-forward state and releases the process
so the connection can be restarted.

## Connection and folder identity colors

Connections and folders can have an optional identity color configured from the
Properties pane or the connection editor's Colors tab. Folder colors are inherited
by descendants from the nearest ancestor folder with a color. A connection-level
color overrides the inherited folder color; clearing that override restores
inheritance. Clearing a folder color makes descendants resolve against the next
colored ancestor.

The resolved color is used as a restrained tint on the connection tree row, SSH/SFTP
workspace tab and terminal background. It is not a replacement for the terminal
theme: foreground text, ANSI palette, cursor and active-pane accent remain unchanged.
Color changes refresh the tree and already-open tabs. Color values are part of the
encrypted connection vault, not the plain config.toml.

The editor offers the same method combobox as the properties pane, so the stored
authentication is what the user picked and never an inference; its Advanced
section labels the protected checkbox **Broadcast protected**. The Properties pane
puts the state note on top of the color cell ("Custom color", "Inherited from
parent folder" or "No identity color"), shows the 16 px preset swatches beneath
it, and ends with an extra-small custom color picker next to a bordered "Clear"
text action that returns to inheritance. Label cells in the grid use the themed
description-list label tokens, which `theme.rs` sets for all seven themes so the
column reads as part of the surface instead of a black box. Folder properties also
show the folder's direct item count and configured highlight rules.

## Command-console send confirmation

The command console can target the active terminal, selected terminals or all
eligible connected terminals. When a send targets more than one terminal, the
application asks for confirmation by default. Confirm with **Shift+Enter** or
cancel with **Escape**. The confirmation can be disabled in
**Settings > Terminal > Warn before sending commands to multiple terminals**.

This preference is independent of the multiline-paste warning: disabling the
multi-terminal warning does not disable confirmation before sending a draft that
contains multiple lines. The console's **Shift+Enter** shortcut sends only the
line containing the caret; **Ctrl+Enter** sends the complete draft. After
confirmation or cancellation, focus and the caret/selection are restored to the
editor.

## Shared panel headers

The Connections tree, Properties pane and Command Console use the shared `workspace-panel-header` styling from `src/routes/+page.svelte`:

- Fixed 40 px height and flex basis, so all three panel titles align on the same horizontal line.
- 12 px horizontal inset and vertically centered contents.
- One-pixel themed bottom border.
- A 14 px semibold, sentence-case title using `--ui-font-section`; no uppercase transformation or component-specific title sizing.
- Header actions use the same compact action footprint so adding controls does not change the header geometry.

The Command Console body uses the same 12 px horizontal inset as the side-panel headings. The console's outer top border remains the separator from the terminal workspace; its header divider is the same as the side panels.

## Typography and spacing

Use the typography tokens defined on `.window-shell` in `src/routes/+page.svelte`, as documented in `.agents/skills/sshterm-ui-design/SKILL.md`:

| Token | Size | Use |
|---|---:|---|
| `--ui-font-display` | 28 px | Lock-screen / welcome hero only |
| `--ui-font-title` | 16 px | Dialog titles and primary panel titles |
| `--ui-font-section` | 14 px | Section headings and prominent panel labels |
| `--ui-font-body` | 13 px | Normal body and descriptive text |
| `--ui-font-control` | 12 px | Inputs, buttons, selects and form labels |
| `--ui-font-dense` | 12 px | Connection tree, tabs, properties grid and compact data |
| `--ui-font-meta` | 11 px | Hints, captions, secondary metadata and status details |

Use the existing 4 px spacing grid and theme variables. Do not introduce ad-hoc font sizes, hardcoded surface colors or uppercase styling as a substitute for hierarchy. Keep text at or above 11 px.

## Drag-and-drop and keyboard behavior

The panel refinement does not change the existing connection or tab drag-and-drop behavior:

- Connections can still be dragged from the tree onto a pane or pane edge.
- Tabs can still be reordered or moved between panes without recreating the terminal session; screen state and scrollback remain attached to the session.
- Panel visibility changes do not rewrite pane layout or session ownership.

The workspace remains keyboard-first. Search fields in lists and pickers receive focus when opened, and focus must not be stolen from a terminal merely because a panel rerenders. Keep visible focus indicators and accessible labels on icon-only actions.

## Implementation references

- Panel visibility settings: `WorkspacePanelSettings` in `src-tauri/src/config.rs`.
- Shared panel header and typography tokens: `src/routes/+page.svelte`.
- Connection property grid and inline editing: `src/lib/ConnectionPropertiesPane.svelte` and `src/lib/ConnectionEditor.svelte`.
- GPUI port: `crates/sshterm-gpui/src/properties_panel.rs` (searchable in-grid editing, gpui-kit auth and highlight comboboxes, identity-color swatches with inheritance plus a color picker and clear action, masked secrets with an eye control) and its toolbar toggle in `workspace.rs`. `crates/sshterm-gpui/src/file_picker.rs` hosts the themed local-file browser used by the key-file fields.
- Design rules and accessibility requirements: `.agents/skills/sshterm-ui-design/SKILL.md`.
