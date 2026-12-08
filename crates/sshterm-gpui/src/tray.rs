use futures::StreamExt;
use gpui_kit::{AnyWindowHandle, App, Global, WeakEntity, Window};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use tray_icon::{
    Icon, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem},
};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_RESTORE, ShowWindow};

use crate::i18n;
use crate::workspace::Workspace;

#[derive(Clone, Copy)]
enum TrayAction {
    Restore,
    Lock,
    Exit,
}

struct RetainedTrayIcon {
    _icon: TrayIcon,
}

impl Global for RetainedTrayIcon {}

pub fn install(cx: &mut App, main_window: AnyWindowHandle, workspace: WeakEntity<Workspace>) {
    let (sender, mut receiver) = futures::channel::mpsc::unbounded();
    MenuEvent::set_event_handler(Some({
        let sender = sender.clone();
        move |event: MenuEvent| {
            let action = match event.id.as_ref() {
                "open" => Some(TrayAction::Restore),
                "lock" => Some(TrayAction::Lock),
                "exit" => Some(TrayAction::Exit),
                _ => None,
            };
            if let Some(action) = action {
                let _ = sender.unbounded_send(action);
            }
        }
    }));
    TrayIconEvent::set_event_handler(Some(move |event| {
        if matches!(event, TrayIconEvent::DoubleClick { .. }) {
            let _ = sender.unbounded_send(TrayAction::Restore);
        }
    }));

    cx.spawn(async move |cx| {
        while let Some(action) = receiver.next().await {
            match action {
                TrayAction::Restore => {
                    match main_window.update(cx, |_, window, _| {
                        set_window_visible(window, true)?;
                        window.activate_window();
                        Ok::<_, String>(())
                    }) {
                        Ok(Ok(())) => {}
                        Ok(Err(error)) => {
                            eprintln!("Could not restore SSHTerm from the system tray: {error}");
                        }
                        Err(error) => {
                            eprintln!("Could not access SSHTerm to restore it: {error}");
                        }
                    }
                }
                TrayAction::Lock => {
                    match main_window.update(cx, |_, window, cx| {
                        workspace.update(cx, |workspace, cx| workspace.lock(window, cx))
                    }) {
                        Ok(Ok(())) => {}
                        Ok(Err(error)) => {
                            eprintln!("Could not access SSHTerm to lock it: {error}");
                        }
                        Err(error) => {
                            eprintln!("Could not lock SSHTerm from the system tray: {error}");
                        }
                    }
                }
                TrayAction::Exit => {
                    cx.update(|cx| cx.quit());
                    break;
                }
            }
        }
    })
    .detach();

    let icon_image = image::load_from_memory(include_bytes!("../../../src-tauri/icons/32x32.png"))
        .expect("failed to decode the system tray icon")
        .into_rgba8();
    let (width, height) = icon_image.dimensions();
    let icon = Icon::from_rgba(icon_image.into_raw(), width, height)
        .expect("failed to create the system tray icon");
    let open_item = MenuItem::with_id("open", i18n::tr("tray.open"), true, None);
    let lock_item = MenuItem::with_id("lock", i18n::tr("tray.lock"), true, None);
    let exit_item = MenuItem::with_id("exit", i18n::tr("tray.exit"), true, None);
    let menu = Menu::with_items(&[&open_item, &lock_item, &exit_item])
        .expect("failed to create the system tray menu");

    let tray_icon = TrayIconBuilder::new()
        .with_icon(icon)
        .with_tooltip(i18n::tr("tray.tooltip"))
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .build()
        .expect("failed to create the system tray icon");
    cx.set_global(RetainedTrayIcon { _icon: tray_icon });
}

pub fn set_window_visible(window: &Window, visible: bool) -> Result<(), String> {
    let handle = HasWindowHandle::window_handle(window)
        .map_err(|error| format!("could not access the native window handle: {error}"))?;
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return Err("the main window does not have a Win32 handle".to_string());
    };
    let command = if visible { SW_RESTORE } else { SW_HIDE };
    unsafe {
        let _ = ShowWindow(HWND(handle.hwnd.get() as _), command);
    }
    Ok(())
}
