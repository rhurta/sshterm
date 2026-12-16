---
name: sshterm-gpui-ui
description: UI/UX and implementation rules for the GPUI rewrite of SSHTerm (crates/sshterm-gpui on gpui-kit 0.11). Use for any new or changed GPUI panel, control, dialog, theme token, keyboard behavior or layout work.
---

# SSHTerm GPUI UI guide

## 0. Scope

- This file is the source of truth for the **GPUI app** (`crates/sshterm-gpui`). The
  Svelte guide (`.agents/skills/sshterm-ui-design/SKILL.md`) stays the reference for
  the Tauri app and for the shared visual language (tokens, themes, typography).
- When behaviour is shared by both apps, change both or note the difference in
  `docs/workspace-panels.md` / `docs/gpui-rewrite.md` in the same commit.
- If code and this file disagree, fix one of them in the same commit.

## 1. Stack and constraints

| Need | Use | Do not |
| --- | --- | --- |
| Everything visual | `gpui-kit` (`gpui_kit::*`, `component::*`, `base::*`) | raw GPUI drawing for controls, any second UI kit |
| Buttons/labels | `component::button::Button` (+ `ButtonVariants`, `Sizable`) | hand-built clickable divs that look like buttons |
| Text fields | `component::input::{Input, InputState}` | custom `div().on_key_down` editors |
| Pick-one | `component::combobox::{Combobox, ComboboxState}` with `SearchableVec<String>` | dropdown menus pretending to be selects |
| Pick-many | the same combobox with `.multiple(true).searchable(true)` | checkbox lists |
| Booleans | `component::checkbox::Checkbox` | switches or toggles for saved settings |
| Colors | `component::color_picker::{ColorPicker, ColorPickerState}` + the shared `IDENTITY_PRESETS` | a hex text field for identity colors |
| Native dialogs | `rfd` behind `file_picker::open` | a second file-browser UI |
| Icons | `IconName` (component enum; `gpui_kit::assets::IconName` for extras such as `X`) | mixed icon sets |

- The app is portable and offline: no CDN assets, no runtime downloads. Every new
  dependency needs a reason in the commit (only `rfd` has one: the OS file chooser).
- Layout state, panel visibility, console height and window preferences persist in
  `config/config.toml` beside the executable; secrets live only in the vault.

## 2. Theme tokens

- All colors come from the active gpui component `Theme` (`cx.theme()`):
  `background`, `secondary` (panel), `muted`/`raised`, `border`, `foreground`,
  `muted_foreground`, `accent`, `danger`, `popover`, `tokens.*`, `radius`.
  Never hardcode a color, not even in an xterm palette.
- **Every token a control draws with must be assigned in `theme.rs::apply_ui_colors`**
  for all seven themes. gpui-component leaves unknown tokens at their built-in
  default, which is how the properties grid's label column once rendered as solid
  black: `description_list_label` / `description_list_label_foreground` now map to
  the raised surface and muted text.
- Surfaces over a background image or a see-through window keep the opacity rules
  in `theme.rs` (`panel_alpha`, `raised_alpha >= 0.85`); do not paint an opaque
  panel color. Dialog surfaces are the exception: always set
  `.bg(theme::opaque_surface(cx.theme().popover))` (or
  `cx.theme().popover.opacity(1.0)` in `sshterm-terminal`), including alert
  dialogs such as the multi-line paste confirmation.
- Adding a theme touches `AppTheme` (core), `palette_for` in `theme.rs`, the Svelte
  side and both guides. Theme ids are persisted: never rename them.
- **Text and icon sizes are tokens too, never literals**: `theme::text::{HERO,
  SECTION, BODY, CONTROL, META}` (28 / 14 / 13 / 12 / 11 px) and
  `theme::ICON_ROW` (16 px) / `theme::ICON_TOOLBAR` (20 px). HERO is the
  lock-screen wordmark only; SECTION titles a panel or dialog, BODY is
  descriptive copy, CONTROL covers inputs, buttons, labels and dense rows, META
  covers hints and errors. Nothing renders below 11 px.


## 3. Layout

- Vertical toolbar: 48 px wide, full height, square 32 px hit targets, ghost
  `Button::size(px(32.))` with a 20 px `theme::ICON_TOOLBAR` glyph passed as a
  child and a tooltip; toggles use `.selected(...)`. Panel-header actions use the
  same shape at `px(24.)` with a 16 px `theme::ICON_ROW` glyph.
- Icon-only buttons: the kit takes its square layout only when the button has no
  children; a glyph passed as a child gets the normal layout, which pads by
  `size * 0.2` inside a `size_full().overflow_hidden()` content box and clips
  the glyph (20 px in 32, 16 px in 24). Either pass the glyph with `.icon(...)`
  (kit sizes it to `0.75 *`) or keep the explicit child and add `.px_0()` so the
  glyph gets the full square. Never shrink the glyph or the hit area to fix a
  clipped icon: the button size stays 32 / 24 and the icon keeps its token.
- Panels sit in `h_resizable` / `v_resizable` slots: tree 200–400 px, properties
  250–450 px, console 110–400 px with `.flex_none()`.
- Panel header: 32 px tall — the same height as the dock's tab strip and the
  command-console header — `px_3`, `theme::text::SECTION` semibold title, 1 px
  bottom border (`theme.border`). Keep the tree, properties and console headers
  identical.
- Property grid: label column 104 px (`LABEL_WIDTH`), value column `flex_1()` with
  `min_w_0()`, 1 px gap between cells, 2 px between rows,
  `theme::text::CONTROL` values, `theme::text::META` hints, everything on the
  4 px spacing grid.
- Dialog size: `theme::dialog_size(window.viewport_size())` (see Dialogs below);
  the connection editor is a dialog too, not a one-off width.
- Settings sections are sorted (Language, Appearance, Terminal, Keyboard,
  Behavior, Diagnostics) and joined with `Separator::horizontal()`. Keep the
  search box; every section/row label must be searchable. Use gpui-kit `Label`,
  `Checkbox`, `Input`, `Slider`, `DropdownButton` and `.outline()` `Button`s for
  clickable controls so they have visible borders.
- Layout-related debug events (`terminal.metrics`, `layout.bounds`) are typed
  numbers only and deduplicated by size per source; do not log terminal text.

### Dialogs

- Size from `theme::dialog_size(window.viewport_size())`: 46 % of the viewport
  width and 74 % of its height, clamped to 380–820 px wide / 360–820 px tall and
  never more than 96 % of the viewport. `.centered()`, head and footer pinned,
  only the body scrolls.
- Surface: `.bg(theme::opaque_surface(cx.theme().popover))` — a dialog is never
  see-through, even over a backdrop image. Title via `dialog.title(...)`,
  actions through `DialogFooter`.
- Focus the primary input on open and hand focus back to the opener on close;
  Escape closes only while nothing is in flight (guard while a save, import or
  transfer is running).

## 4. Controls

- **Editable value**: `Input` in the value cell. Commit on `InputEvent::PressEnter`
  and `InputEvent::Blur`; the whole node is validated and written through the same
  store path as the editor, and failures render above the grid.
- **Secrets**: masked `Input` + ghost `Button` with `Eye`/`EyeOff` calling
  `set_masked`; reset the mask and the value when the selection or the auth method
  changes. Never show a saved secret as plaintext by default, and never copy a
  passphrase into the password field (they are separate stored values).
- **Auth method**: single-select combobox in both the properties pane and the
  editor. The choice decides which rows exist (password field / key file +
  passphrase / neither). Never infer the method from which fields are filled; an
  incomplete choice is an error, not a silent fallback to the agent.
- **Highlights**: multi-select searchable combobox fed from
  `highlight::list(config/highlight)`; empty state is "None".
- **Booleans**: bare `Checkbox` with no caption (the row label names it),
  vertically centered in the value cell with a small left inset (`pl_2`).
- **Colors**: 16 px preset circles (`size_4`) ringed with `theme.foreground` when
  active, an `XSmall` `ColorPicker` with an accessibility label but no visible
  caption, and a bordered text action ("Clear", 20 px tall, `theme.border`, muted
  text, accent border on hover) that restores inheritance.
- **File paths**: `Input` + `Browse` button calling
  `file_picker::open(window, cx, rt, start, on_pick)`; it opens `rfd` on a blocking
  worker and applies the chosen path through the window handle.
- **Search**: `Input` with a `Search` prefix and `cleanable(true)`, filtering rows

## 5. Entity and event rules (read before touching state)

- Never `entity.update` an entity from inside its own update. The pane's colour and
  commit paths defer the workspace refresh with `cx.defer(...)`; do the same for
  anything that could re-enter the caller.
- Never read the entity that is emitting an event inside its handler: a combobox
  `Change` carries the new values, use the payload.
- Creating entities needs a `Window`: build controls in `new` / `set_selected`, and
  apply later changes with `set_value` through the stored `AnyWindowHandle`.
- `Workspace::refresh_tree` refreshes the properties pane; it must not be called
  from inside a `PropertiesPanel` update.
- Notifying an entity that a dialog renders (one of its fields) is what makes a
  `window.open_dialog` builder rebuild.
- Terminal and SFTP panels are never remounted when tabs move; sessions stay owned
  by their panel entities.

## 6. States and feedback

- Empty, loading and error states are text rows: muted 12 px for empty/loading,
  `theme.danger` for errors, with the same padding as the content around them.
- A failed save shows its message above the grid and leaves the typed value in
  place; it never silently reverts.
- Success is silent: the value simply becomes the saved one, and the tree and open
  tabs refresh on the next effect cycle.

## 7. Definition of done

- [ ] `cargo build -p sshterm-gpui`, `cargo test --workspace` and
      `cargo clippy -p sshterm-gpui --all-targets` are clean for the touched files.
- [ ] Ran the app once (`cargo run -p sshterm-gpui`); for stateful surfaces, walked
      the flow against a copy of a vault, not the working one.
- [ ] New tokens added in `theme.rs` for all seven themes; no hardcoded colors or
      sizes off the 4 px grid.
- [ ] Keyboard: reachable, operable, visible focus, sensible tab order.
- [ ] Secrets stay masked by default; logs and notifications never contain them.
- [ ] Docs updated (`docs/workspace-panels.md`, `docs/gpui-rewrite.md`,
      `docs/gpui-tauri-parity-checklist.md`) in the same commit.

## 8. Known deviations from the Svelte app

- Jump hosts and port forwards are edited in the full connection editor, not inline
  in the pane.
- The GPUI app ships English by default; Spanish is available through the
  rust-i18n catalogs in `crates/sshterm-gpui/locales/{en,es}.yml`. The lock
  screen (including its language selector), Settings dialog, workspace title
  bar, connection tree, terminal panel and its context menu/paste confirmation,
  tunnel manager, import/export dialogs, connection editor, properties pane,
  command console, SFTP panel, scripts dialog, highlighting tester and tray menu
  are translated. Use `crate::i18n::tr("key")` for any new user-visible string
  and add the key to both catalogs; `i18n::tr_code(prefix, code)` maps dynamic
  backend reason/warning codes. Theme names intentionally stay in English. The
  vendored `sshterm-terminal` crate looks strings up through
  `sshterm_terminal::i18n::set_translator`, installed by `i18n::init`. The native
  tray menu is built once at startup, so a live language switch reaches it on the
  next launch.
- The native file chooser is opened ownerless (a modal loop inside a GPUI update is
  a re-entrancy hazard); it appears above the window but is not strictly modal.
- Tab-level "close others / close all in pane" are a right-click `context_menu`
  on the tab title (matches Svelte). The base `Tab` only stops propagation for
  left clicks, so right-clicks bubble; do not route these through the dock's
  ellipsis menu, which only renders in single-panel title mode.
- Vault lock is available from the title bar, tray and Ctrl+Alt+L; Settings
  lets the user keep sessions, tunnels or SFTP sessions open while locked.
  Pane keyboard navigation and tab protection are ported (Phase A).

  by label and current value; always provide a "No … match “query”" state.
