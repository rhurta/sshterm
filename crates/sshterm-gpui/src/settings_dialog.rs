use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui_kit::component::button::{Button, ButtonVariants as _, DropdownButton};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::dialog::{DialogClose, DialogFooter};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::menu::PopupMenuItem;
use gpui_kit::component::notification::Notification;
use gpui_kit::component::slider::{Slider, SliderEvent, SliderState, SliderValue};
use gpui_kit::component::{ActiveTheme, Disableable as _, Sizable as _, WindowExt, h_flex, v_flex};
use gpui_kit::{
    AnyElement, App, AppContext as _, Entity, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, StatefulInteractiveElement as _, Styled, Subscription, WeakEntity, Window,
    div, px,
};
use sshterm_core::config::{Config, LogMode, WindowBackdrop};

use crate::appearance;
use crate::theme;
use crate::workspace::Workspace;

struct DialogState {
    workspace: WeakEntity<Workspace>,
    config: Config,
    active_backdrop: WindowBackdrop,
    search: Entity<InputState>,
    background: Entity<InputState>,
    panel_opacity: Entity<SliderState>,
    terminal_opacity: Entity<SliderState>,
    image_error: Option<String>,
    save_error: Option<String>,
    subscriptions: Vec<Subscription>,
}

pub fn open(
    window: &mut Window,
    cx: &mut App,
    workspace: WeakEntity<Workspace>,
    config: Config,
    active_backdrop: WindowBackdrop,
) {
    let search = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("Search settings")
            .default_value("")
    });
    let background = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("Path to an image file")
            .default_value(config.appearance.background_image.clone())
    });
    let panel_opacity = cx.new(|_| {
        SliderState::new()
            .min(20.)
            .max(100.)
            .step(5.)
            .default_value(config.appearance.panel_opacity as f32)
    });
    let terminal_opacity = cx.new(|_| {
        SliderState::new()
            .min(20.)
            .max(100.)
            .step(5.)
            .default_value(config.appearance.terminal_opacity as f32)
    });
    let state = Rc::new(RefCell::new(DialogState {
        workspace,
        config,
        active_backdrop,
        search: search.clone(),
        background: background.clone(),
        panel_opacity: panel_opacity.clone(),
        terminal_opacity: terminal_opacity.clone(),
        image_error: None,
        save_error: None,
        subscriptions: Vec::new(),
    }));

    for (slider, terminal) in [(panel_opacity, false), (terminal_opacity, true)] {
        let weak = Rc::downgrade(&state);
        let subscription = cx.subscribe(&slider, move |_, event: &SliderEvent, cx| {
            let SliderEvent::Release(SliderValue::Single(value)) = event else {
                return;
            };
            let Some(state) = weak.upgrade() else { return };
            let mut next = state.borrow().config.clone();
            if terminal {
                next.appearance.terminal_opacity = *value as u8;
            } else {
                next.appearance.panel_opacity = *value as u8;
            }
            commit_without_window(&state, next, cx);
        });
        state.borrow_mut().subscriptions.push(subscription);
    }
    let weak = Rc::downgrade(&state);
    let subscription = cx.subscribe(&background, move |_, event: &InputEvent, cx| {
        if !matches!(event, InputEvent::PressEnter { .. }) {
            return;
        }
        let Some(state) = weak.upgrade() else { return };
        apply_background(&state, cx);
    });
    state.borrow_mut().subscriptions.push(subscription);

    let focused_once = Rc::new(Cell::new(false));
    window.open_dialog(cx, move |dialog, window, cx| {
        if !focused_once.replace(true) {
            search.update(cx, |input, cx| input.focus(window, cx));
        }
        let viewport = window.viewport_size();
        let viewport_width: f32 = viewport.width.into();
        let viewport_height: f32 = viewport.height.into();
        let width = (viewport_width * 0.46)
            .clamp(380., 820.)
            .min(viewport_width * 0.96);
        let height = (viewport_height * 0.76)
            .clamp(360., 820.)
            .min(viewport_height * 0.96);
        let search_for_key = search.clone();
        dialog
            .title("Settings")
            .bg(theme::opaque_surface(cx.theme().popover))
            .width(px(width))
            .centered()
            .keyboard(false)
            .footer(
                DialogFooter::new()
                    .child(DialogClose::new().trigger(|button| button.label("Close"))),
            )
            .child(
                v_flex()
                    .id("settings-content")
                    .h(px((height - 120.).max(180.)))
                    .gap_3()
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        if event.keystroke.key != "escape" {
                            return;
                        }
                        if search_for_key.read(cx).value().is_empty() {
                            window.close_dialog(cx);
                        } else {
                            search_for_key.update(cx, |input, cx| input.set_value("", window, cx));
                        }
                        cx.stop_propagation();
                    })
                    .child(Input::new(&search).cleanable(true))
                    .child(settings_body(&state, cx)),
            )
    });
}

fn settings_body(state: &Rc<RefCell<DialogState>>, cx: &mut App) -> AnyElement {
    let query = state.borrow().search.read(cx).value().trim().to_lowercase();
    let mut body = v_flex()
        .id("settings-body")
        .flex_1()
        .min_h_0()
        .gap_3()
        .pr_1()
        .overflow_y_scroll();
    let mut any = false;
    if let Some(error) = state.borrow().save_error.clone() {
        body = body.child(
            div()
                .text_size(px(12.))
                .text_color(cx.theme().danger)
                .child(error),
        );
    }

    if section_matches("Language", &["Language"], &query) {
        any = true;
        let current_language = match state.borrow().config.language.as_str() {
            "es" => "es",
            _ => "en",
        };
        body = body.child(section("Language", vec![choice_row(
            state,
            "settings-language",
            "Language",
            &[("en", "English"), ("es", "Español")],
            current_language,
            |config, value| config.language = value.to_string(),
            cx,
        ), hint(
            "The selection is saved now; GPUI screens remain English until their translations are ported.",
            cx,
        )]));
    }

    if section_matches(
        "Appearance",
        &[
            "Theme",
            "Background image",
            "Window transparency",
            "Interface opacity",
            "Terminal opacity",
        ],
        &query,
    ) {
        any = true;
        let mut rows = Vec::new();
        if row_matches("Appearance", "Theme", &query) {
            rows.push(
                choice_row(
                    state,
                    "settings-theme",
                    "Theme",
                    &theme::ALL_THEMES.map(|value| (value, theme::theme_label(value))),
                    state.borrow().config.theme,
                    |config, value| config.theme = value,
                    cx,
                )
                .into_any_element(),
            );
        }
        if row_matches("Appearance", "Background image", &query) {
            rows.push(background_row(state, cx));
        }
        if row_matches("Appearance", "Window transparency", &query) {
            rows.push(
                choice_row(
                    state,
                    "settings-backdrop",
                    "Window transparency",
                    &[
                        (WindowBackdrop::Off, "Off"),
                        (WindowBackdrop::Transparent, "See-through"),
                        (WindowBackdrop::Mica, "Mica (Windows 11)"),
                    ],
                    state.borrow().config.appearance.window_backdrop,
                    |config, value| config.appearance.window_backdrop = value,
                    cx,
                )
                .into_any_element(),
            );
            if state.borrow().config.appearance.window_backdrop != state.borrow().active_backdrop {
                rows.push(hint(
                    "Restart SSHTerm to apply the selected window material.",
                    cx,
                ));
            }
        }
        if row_matches("Appearance", "Interface opacity", &query) {
            rows.push(opacity_row(state, false, cx));
        }
        if row_matches("Appearance", "Terminal opacity", &query) {
            rows.push(opacity_row(state, true, cx));
        }
        rows.push(hint(
            "Opacity applies while a background image or transparent window is visible.",
            cx,
        ));
        body = body.child(section("Appearance", rows));
    }

    if section_matches(
        "Keyboard shortcuts",
        &[
            "Command console",
            "Layout presets",
            "Pane focus and tab move",
            "Terminal input",
            "Send command",
        ],
        &query,
    ) {
        any = true;
        let rows = [
            "Ctrl+Alt+K — toggle the command console",
            "Ctrl+Alt+1…4 — single, columns, rows, or grid layout",
            "Ctrl+Alt+Arrow keys (or Ctrl+Alt+, / .) — focus another pane; Ctrl+Alt+Shift+Arrow keys — move the active tab",
            "Ctrl+Shift+C/V/A/D — copy, paste, select all, or clear selection",
            "Ctrl+Enter — send the console command",
        ]
        .into_iter()
        .filter(|label| row_matches("Keyboard shortcuts", label, &query))
        .map(|label| hint(label, cx))
        .collect();
        body = body.child(section("Keyboard shortcuts", rows));
    }

    if section_matches(
        "Application behavior",
        &[
            "Keep sessions open on lock",
            "Keep tunnels running on lock",
            "Keep SFTP sessions open on lock",
            "Close to tray",
        ],
        &query,
    ) {
        any = true;
        let mut rows = Vec::new();
        if row_matches("Application behavior", "Keep sessions open on lock", &query) {
            rows.push(toggle_row(
                state,
                "settings-keep-sessions-on-lock",
                "Keep terminal sessions open when locking the vault",
                state
                    .borrow()
                    .config
                    .app_behavior
                    .keep_sessions_open_on_lock,
                |config, value| config.app_behavior.keep_sessions_open_on_lock = value,
            ));
            rows.push(hint(
                "Open SSH shells stay connected while locked. Their credentials remain in memory until the sessions close.",
                cx,
            ));
        }
        if row_matches(
            "Application behavior",
            "Keep tunnels running on lock",
            &query,
        ) {
            rows.push(toggle_row(
                state,
                "settings-keep-tunnels-on-lock",
                "Keep independent tunnels running when locking the vault",
                state.borrow().config.app_behavior.keep_tunnels_on_lock(),
                |config, value| config.app_behavior.stop_tunnels_on_lock = !value,
            ));
            rows.push(hint(
                "Independent tunnel processes and their askpass helpers stay in memory while the vault is locked.",
                cx,
            ));
        }
        if row_matches(
            "Application behavior",
            "Keep SFTP sessions open on lock",
            &query,
        ) {
            rows.push(toggle_row(
                state,
                "settings-keep-sftp-on-lock",
                "Keep SFTP sessions open when locking the vault",
                state
                    .borrow()
                    .config
                    .app_behavior
                    .keep_sftp_sessions_open_on_lock,
                |config, value| config.app_behavior.keep_sftp_sessions_open_on_lock = value,
            ));
            rows.push(hint(
                "SFTP sessions keep their credentials in memory until they close.",
                cx,
            ));
        }
        if row_matches("Application behavior", "Close to tray", &query) {
            rows.push(toggle_row(
                state,
                "settings-close-to-tray",
                "Close the main window to the system tray",
                state.borrow().config.app_behavior.close_to_tray,
                |config, value| config.app_behavior.close_to_tray = value,
            ));
            rows.push(hint(
                "On Windows, closing the main window hides SSHTerm in the system tray; use the tray icon to restore or exit.",
                cx,
            ));
        }
        body = body.child(section("Application behavior", rows));
    }

    if section_matches(
        "Diagnostics",
        &["Debug logging", "Session logs", "Log mode"],
        &query,
    ) {
        any = true;
        let mut rows = Vec::new();
        if row_matches("Diagnostics", "Debug logging", &query) {
            rows.push(toggle_row(
                state,
                "settings-debug",
                "Enable application diagnostics",
                state.borrow().config.debug_logging,
                |config, value| config.debug_logging = value,
            ));
            rows.push(hint(
                "Writes session start/end and terminal resize events to logs/debug.log (rotated at 2 MiB). Terminal text, commands, passwords, and SSH keys are never recorded.",
                cx,
            ));
        }
        if row_matches("Diagnostics", "Session logs", &query) {
            rows.push(toggle_row(
                state,
                "settings-log-output",
                "Write a log file for each new session",
                state.borrow().config.log_output,
                |config, value| config.log_output = value,
            ));
        }
        if row_matches("Diagnostics", "Log mode", &query) {
            rows.push(
                choice_row(
                    state,
                    "settings-log-mode",
                    "Log mode",
                    &[
                        (LogMode::Screen, "Rendered screen"),
                        (LogMode::Raw, "Raw PTY output"),
                    ],
                    state.borrow().config.log_mode,
                    |config, value| config.log_mode = value,
                    cx,
                )
                .into_any_element(),
            );
        }
        body = body.child(section("Diagnostics", rows));
    }

    if section_matches(
        "Terminal",
        &[
            "Highlight rules",
            "Copy on selection",
            "Right-click copy",
            "Middle-click copy",
            "Right-click paste",
            "Middle-click paste",
            "Ctrl+C copy",
            "Confirm multi-line paste",
            "Confirm broadcast",
            "Keep disconnected sessions",
        ],
        &query,
    ) {
        any = true;
        let terminal = state.borrow().config.terminal;
        type TerminalRow = (
            &'static str,
            &'static str,
            &'static str,
            bool,
            fn(&mut Config, bool),
        );
        let definitions: [TerminalRow; 9] = [
            (
                "copy-selection",
                "Copy on selection",
                "Copy selected text automatically",
                terminal.copy_on_selection,
                |c, v| c.terminal.copy_on_selection = v,
            ),
            (
                "right-copy",
                "Right-click copy",
                "Right-click copies when text is selected",
                terminal.right_click_copy,
                |c, v| c.terminal.right_click_copy = v,
            ),
            (
                "middle-copy",
                "Middle-click copy",
                "Middle-click copies when text is selected",
                terminal.middle_click_copy,
                |c, v| c.terminal.middle_click_copy = v,
            ),
            (
                "right-paste",
                "Right-click paste",
                "Right-click pastes otherwise",
                terminal.right_click_paste,
                |c, v| c.terminal.right_click_paste = v,
            ),
            (
                "middle-paste",
                "Middle-click paste",
                "Middle-click pastes otherwise",
                terminal.middle_click_paste,
                |c, v| c.terminal.middle_click_paste = v,
            ),
            (
                "ctrl-c-copy",
                "Ctrl+C copy",
                "Ctrl+C copies a selection; without one it sends interrupt",
                terminal.ctrl_c_copy,
                |c, v| c.terminal.ctrl_c_copy = v,
            ),
            (
                "confirm-paste",
                "Confirm multi-line paste",
                "Confirm before pasting multiple lines",
                terminal.confirm_multiline_paste,
                |c, v| c.terminal.confirm_multiline_paste = v,
            ),
            (
                "confirm-broadcast",
                "Confirm broadcast",
                "Confirm before sending to multiple terminals",
                terminal.confirm_multi_terminal_send,
                |c, v| c.terminal.confirm_multi_terminal_send = v,
            ),
            (
                "keep-disconnected",
                "Keep disconnected sessions",
                "Keep terminal tabs after the session exits",
                terminal.keep_disconnected_sessions,
                |c, v| c.terminal.keep_disconnected_sessions = v,
            ),
        ];
        let mut rows = Vec::new();
        if row_matches("Terminal", "Highlight rules", &query) {
            rows.push(
                Button::new("settings-highlight-test")
                    .ghost()
                    .small()
                    .label("Open syntax-highlighting tester")
                    .on_click(|_, window, cx| crate::highlight_dialog::open(window, cx))
                    .into_any_element(),
            );
        }
        for (id, search_label, label, value, setter) in definitions {
            if row_matches("Terminal", search_label, &query) {
                rows.push(toggle_row(state, id, label, value, setter));
            }
        }
        body = body.child(section("Terminal", rows));
    }

    if !any {
        body = body.child(
            div()
                .w_full()
                .py_6()
                .text_center()
                .text_size(px(14.))
                .text_color(cx.theme().muted_foreground)
                .child(format!("No settings match “{}”.", query.trim())),
        );
    }
    body.into_any_element()
}

fn section_matches(title: &str, labels: &[&str], query: &str) -> bool {
    let query = query.trim().to_lowercase();
    query.is_empty()
        || title.to_lowercase().contains(&query)
        || labels
            .iter()
            .any(|label| label.to_lowercase().contains(&query))
}

fn row_matches(title: &str, label: &str, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    query.is_empty()
        || title.to_lowercase().contains(&query)
        || label.to_lowercase().contains(&query)
}

fn section(title: &'static str, rows: Vec<AnyElement>) -> AnyElement {
    v_flex()
        .gap_2()
        .child(
            div()
                .pt_1()
                .text_size(px(14.))
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .child(title),
        )
        .children(rows)
        .into_any_element()
}

fn hint(text: impl Into<String>, cx: &App) -> AnyElement {
    div()
        .text_size(px(12.))
        .text_color(cx.theme().muted_foreground)
        .child(text.into())
        .into_any_element()
}

fn toggle_row(
    state: &Rc<RefCell<DialogState>>,
    id: &'static str,
    label: &'static str,
    checked: bool,
    setter: fn(&mut Config, bool),
) -> AnyElement {
    let state = state.clone();
    Checkbox::new(id)
        .label(label)
        .checked(checked)
        .on_click(move |checked, window, cx| {
            let mut next = state.borrow().config.clone();
            setter(&mut next, *checked);
            commit(&state, next, window, cx);
        })
        .into_any_element()
}

fn choice_row<T: Copy + PartialEq + 'static>(
    state: &Rc<RefCell<DialogState>>,
    id: &'static str,
    label: &'static str,
    options: &[(T, &'static str)],
    current: T,
    setter: fn(&mut Config, T),
    cx: &App,
) -> AnyElement {
    let current_label = options
        .iter()
        .find(|(value, _)| *value == current)
        .map(|(_, label)| *label)
        .unwrap_or("Unknown");
    let options = options.to_vec();
    let menu_state = state.clone();
    v_flex()
        .gap_1()
        .child(
            div()
                .text_size(px(12.))
                .text_color(cx.theme().muted_foreground)
                .child(label),
        )
        .child(
            DropdownButton::new(id)
                .button(
                    Button::new((gpui_kit::ElementId::from(id), "button"))
                        .ghost()
                        .small()
                        .label(current_label),
                )
                .dropdown_menu(move |mut menu, _, _| {
                    for (value, option_label) in &options {
                        let state = menu_state.clone();
                        let value = *value;
                        menu = menu.item(
                            PopupMenuItem::new(*option_label)
                                .checked(value == current)
                                .on_click(move |_, window, cx| {
                                    let mut next = state.borrow().config.clone();
                                    setter(&mut next, value);
                                    commit(&state, next, window, cx);
                                }),
                        );
                    }
                    menu
                }),
        )
        .into_any_element()
}

fn opacity_row(state: &Rc<RefCell<DialogState>>, terminal: bool, cx: &App) -> AnyElement {
    let state_ref = state.borrow();
    let (label, slider) = if terminal {
        ("Terminal opacity", state_ref.terminal_opacity.clone())
    } else {
        ("Interface opacity", state_ref.panel_opacity.clone())
    };
    let SliderValue::Single(value) = slider.read(cx).value() else {
        unreachable!()
    };
    drop(state_ref);
    v_flex()
        .gap_1()
        .child(
            h_flex()
                .justify_between()
                .child(div().text_size(px(12.)).child(label))
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(cx.theme().muted_foreground)
                        .child(format!("{}%", value as u8)),
                ),
        )
        .child(Slider::new(&slider).horizontal().accessibility_label(label))
        .into_any_element()
}

fn background_row(state: &Rc<RefCell<DialogState>>, cx: &App) -> AnyElement {
    let apply_state = state.clone();
    let clear_state = state.clone();
    let error = state.borrow().image_error.clone();
    v_flex()
        .gap_1()
        .child(
            div()
                .text_size(px(12.))
                .text_color(cx.theme().muted_foreground)
                .child("Background image"),
        )
        .child(
            h_flex()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(Input::new(&state.borrow().background)),
                )
                .child(
                    Button::new("settings-background-apply")
                        .ghost()
                        .small()
                        .label("Apply")
                        .on_click(move |_, _, cx| apply_background(&apply_state, cx)),
                )
                .child(
                    Button::new("settings-background-clear")
                        .ghost()
                        .small()
                        .label("Remove")
                        .disabled(state.borrow().config.appearance.background_image.is_empty())
                        .on_click(move |_, window, cx| {
                            clear_state
                                .borrow()
                                .background
                                .update(cx, |input, cx| input.set_value("", window, cx));
                            apply_background(&clear_state, cx);
                        }),
                ),
        )
        .children(error.map(|error| {
            div()
                .text_size(px(12.))
                .text_color(cx.theme().danger)
                .child(error)
                .into_any_element()
        }))
        .child(hint(
            "PNG, JPG, WebP, GIF, or BMP, up to 20 MiB. Relative paths start in config/.",
            cx,
        ))
        .into_any_element()
}

fn apply_background(state: &Rc<RefCell<DialogState>>, cx: &mut App) {
    let path = state
        .borrow()
        .background
        .read(cx)
        .value()
        .trim()
        .to_string();
    if let Err(error) = appearance::background_image_path(&path) {
        state.borrow_mut().image_error = Some(match error {
            "background_format" => "Choose a PNG, JPG, WebP, GIF, or BMP image.".to_string(),
            "background_missing" => "The background image could not be found.".to_string(),
            "background_too_large" => "The background image must be 20 MiB or smaller.".to_string(),
            _ => "The background image could not be used.".to_string(),
        });
        refresh(state, cx);
        return;
    }
    let mut next = state.borrow().config.clone();
    next.appearance.background_image = path;
    commit_without_window(state, next, cx);
}

fn commit(state: &Rc<RefCell<DialogState>>, next: Config, window: &mut Window, cx: &mut App) {
    let workspace = state.borrow().workspace.clone();
    match workspace.update(cx, |workspace, cx| {
        workspace.apply_config(next.clone(), window, cx)
    }) {
        Ok(Ok(())) => {
            let mut state = state.borrow_mut();
            state.config = next;
            state.image_error = None;
            state.save_error = None;
        }
        Ok(Err(error)) => {
            state.borrow_mut().save_error = Some(format!("Could not save settings: {error}"));
            report_save_error(window, cx, &error);
        }
        Err(_) => {
            state.borrow_mut().save_error =
                Some("Could not apply settings because the workspace is unavailable.".to_string());
        }
    }
    refresh(state, cx);
}

fn commit_without_window(state: &Rc<RefCell<DialogState>>, next: Config, cx: &mut App) {
    let workspace = state.borrow().workspace.clone();
    match workspace.update(cx, |workspace, cx| {
        let result = workspace.apply_config_without_window(next.clone(), cx);
        if result.is_ok() {
            cx.notify();
        }
        result
    }) {
        Ok(Ok(())) => {
            let active_backdrop = state.borrow().active_backdrop;
            let mut state = state.borrow_mut();
            state.config = next;
            state.image_error = None;
            state.save_error = None;
            theme::apply_ui_colors(
                cx,
                state.config.theme,
                &state.config.appearance,
                active_backdrop,
            );
        }
        Ok(Err(error)) => {
            state.borrow_mut().save_error = Some(format!("Could not save settings: {error}"));
        }
        Err(_) => {
            state.borrow_mut().save_error =
                Some("Could not apply settings because the workspace is unavailable.".to_string());
        }
    }
    refresh(state, cx);
}

fn report_save_error(window: &mut Window, cx: &mut App, error: &str) {
    window.push_notification(
        Notification::error(format!("Could not save settings: {error}")).title("Settings"),
        cx,
    );
}

fn refresh(state: &Rc<RefCell<DialogState>>, cx: &mut App) {
    let search = state.borrow().search.clone();
    search.update(cx, |_, cx| cx.notify());
}

#[cfg(test)]
mod tests {
    use super::{row_matches, section_matches};

    #[test]
    fn section_match_shows_every_row() {
        assert!(section_matches("Terminal", &["Copy on selection"], "term"));
        assert!(row_matches("Terminal", "Unrelated label", "terminal"));
    }

    #[test]
    fn row_match_does_not_show_unrelated_sections() {
        assert!(section_matches("Terminal", &["Copy on selection"], "copy"));
        assert!(!section_matches("Diagnostics", &["Debug logging"], "copy"));
        assert!(row_matches("Terminal", "Copy on selection", "SELECTION"));
        assert!(!row_matches("Terminal", "Middle-click paste", "copy"));
    }

    #[test]
    fn lock_options_are_searchable() {
        let labels = [
            "Keep sessions open on lock",
            "Keep tunnels running on lock",
            "Keep SFTP sessions open on lock",
            "Close to tray",
        ];
        assert!(section_matches("Application behavior", &labels, "lock"));
        for label in labels.iter().take(3) {
            assert!(row_matches("Application behavior", label, "LOCK"));
        }
        assert!(!row_matches(
            "Application behavior",
            "Close to tray",
            "lock"
        ));
        assert!(!section_matches("Diagnostics", &["Debug logging"], "lock"));
    }
}
