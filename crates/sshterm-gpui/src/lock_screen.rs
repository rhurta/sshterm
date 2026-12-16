//! Full-window vault gate: unlock an existing vault or create the first one.
//! No connection data is shown here. Argon2 runs on the tokio runtime so the
//! window stays responsive; success emits `LockScreenEvent`.

use std::sync::Arc;

use gpui_kit::component::button::{Button, ButtonVariants as _, DropdownButton};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::menu::PopupMenuItem;
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, AppContext as _, Context, Entity, EventEmitter, FocusHandle, Focusable,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, SharedString, Styled,
    Subscription, Window, div, px,
};
use rust_i18n::t;
use sshterm_core::script_store::ScriptsState;
use sshterm_core::vault_service::{self, VaultState};
use tokio::runtime::Handle;
use tokio::sync::oneshot;

use crate::i18n;
use crate::theme;

pub struct LockScreenEvent;

pub struct LockScreen {
    vault: Arc<VaultState>,
    scripts: Arc<ScriptsState>,
    rt: Handle,
    creating: bool,
    password: Entity<InputState>,
    confirm: Entity<InputState>,
    busy: bool,
    error: Option<SharedString>,
    focus_handle: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<LockScreenEvent> for LockScreen {}

impl LockScreen {
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        creating: bool,
        vault: Arc<VaultState>,
        scripts: Arc<ScriptsState>,
        rt: Handle,
    ) -> Self {
        let password = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("lock.master_password"))
                .masked(true)
        });
        let confirm = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("lock.confirm_password"))
                .masked(true)
        });
        let mut subscriptions = Vec::new();
        for input in [&password, &confirm] {
            subscriptions.push(cx.subscribe(input, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.submit(cx);
                }
            }));
        }
        password.update(cx, |input, cx| input.focus(window, cx));
        Self {
            vault,
            scripts,
            rt,
            creating,
            password,
            confirm,
            busy: false,
            error: None,
            focus_handle: cx.focus_handle(),
            _subscriptions: subscriptions,
        }
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let password = self.password.read(cx).value().to_string();
        if password.is_empty() {
            self.error = Some(t!("lock.error.enter").into());
            cx.notify();
            return;
        }
        if self.creating && self.confirm.read(cx).value().as_ref() != password.as_str() {
            self.error = Some(t!("lock.error.mismatch").into());
            cx.notify();
            return;
        }
        self.busy = true;
        self.error = None;
        cx.notify();

        let vault = Arc::clone(&self.vault);
        let scripts = Arc::clone(&self.scripts);
        let creating = self.creating;
        let (tx, rx) = oneshot::channel();
        self.rt.spawn(async move {
            let result = if creating {
                vault_service::create(&vault, &scripts, &password).await
            } else {
                vault_service::unlock(&vault, &scripts, &password).await
            };
            let _ = tx.send(result);
        });

        cx.spawn(async move |this, cx| {
            let Ok(result) = rx.await else { return };
            cx.update(|cx| {
                let _ = this.update(cx, |this, cx| {
                    this.busy = false;
                    match result {
                        Ok(()) => cx.emit(LockScreenEvent),
                        Err(code) => {
                            this.error = Some(message(&code).into());
                            cx.notify();
                        }
                    }
                });
            });
        })
        .detach();
    }
}

fn message(code: &str) -> String {
    match code {
        "wrong_password" => t!("lock.error.wrong").to_string(),
        "empty_password" => t!("lock.error.empty").to_string(),
        "already_exists" => t!("lock.error.exists").to_string(),
        "not_a_vault" => t!("lock.error.invalid").to_string(),
        "corrupted" => t!("lock.error.corrupt").to_string(),
        "not_found" => t!("lock.error.missing").to_string(),
        _ => t!("lock.error.open").to_string(),
    }
}

impl Focusable for LockScreen {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for LockScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Development builds only: `SSHTERM_DEV_PASSWORD` submits the master
        // password once, creating the vault on first use (see `dev_unlock`).
        #[cfg(debug_assertions)]
        if let Some(password) = crate::dev_unlock::take_password() {
            eprintln!("[dev] Unlocking the vault with the development password");
            self.password.update(cx, |input, cx| {
                input.set_value(password.clone(), window, cx)
            });
            if self.creating {
                self.confirm
                    .update(cx, |input, cx| input.set_value(password, window, cx));
            }
            self.submit(cx);
        }

        let theme = cx.theme();
        let error = self.error.clone();
        let busy = self.busy;
        let creating = self.creating;
        let confirm = self.confirm.clone();
        let weak = cx.entity().downgrade();
        let language_current = i18n::current_language();
        let language_options = [
            ("en", t!("settings.language.english").to_string()),
            ("es", t!("settings.language.spanish").to_string()),
        ];
        let language_label = language_options
            .iter()
            .find(|(value, _)| *value == language_current)
            .map(|(_, label)| label.clone())
            .unwrap_or_else(|| t!("settings.language.english").to_string());
        let language_weak = cx.entity().downgrade();

        div()
            .track_focus(&self.focus_handle)
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme.background)
            .child(
                v_flex()
                    .items_center()
                    .gap_4()
                    .w(px(360.))
                    .child(
                        Icon::new(gpui_kit::assets::IconName::Lock)
                            .size_8()
                            .text_color(theme.muted_foreground),
                    )
                    .child(
                        div()
                            .text_size(px(theme::text::HERO))
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(theme.foreground)
                            .child("SSHTerm"),
                    )
                    .child(
                        div()
                            .text_size(px(theme::text::BODY))
                            .text_color(theme.muted_foreground)
                            .text_center()
                            .child(if creating {
                                t!("lock.create.title")
                            } else {
                                t!("lock.unlock.title")
                            }),
                    )
                    .child(
                        v_flex()
                            .gap_2()
                            .w_full()
                            .child(Input::new(&self.password).mask_toggle().large())
                            .when(creating, |this| {
                                this.child(Input::new(&confirm).mask_toggle().large())
                            }),
                    )
                    .when_some(error, |this, error| {
                        this.child(
                            div()
                                .text_size(px(theme::text::META))
                                .text_color(theme.danger)
                                .child(error),
                        )
                    })
                    .child(
                        Button::new("unlock")
                            .primary()
                            .large()
                            .loading(busy)
                            .label(if creating {
                                t!("lock.button.create")
                            } else {
                                t!("lock.button.unlock")
                            })
                            .on_click(move |_, _, cx| {
                                let _ = weak.update(cx, |this, cx| this.submit(cx));
                            }),
                    )
                    .child(
                        DropdownButton::new("lock-language")
                            .button(
                                Button::new("lock-language-button")
                                    .ghost()
                                    .small()
                                    .label(language_label),
                            )
                            .dropdown_menu(move |mut menu, _, _| {
                                for (value, option_label) in &language_options {
                                    let value = *value;
                                    let language_weak = language_weak.clone();
                                    menu = menu.item(
                                        PopupMenuItem::new(option_label.clone())
                                            .checked(value == language_current)
                                            .on_click(move |_, _, cx| {
                                                if i18n::set_locale(value).is_ok() {
                                                    let _ = language_weak
                                                        .update(cx, |_, cx| cx.notify());
                                                }
                                            }),
                                    );
                                }
                                menu
                            }),
                    ),
            )
    }
}
