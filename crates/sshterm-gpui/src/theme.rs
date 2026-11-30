//! Maps sshterm's persisted `AppTheme` to the vendored terminal palette and
//! the gpui-component chrome tokens. Values mirror the Svelte reference
//! (`src/lib/theme.ts` and the theme blocks in `src/routes/+page.svelte`) so
//! both frontends paint the same seven themes.

use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::{rgb, App, Hsla};
use sshterm_core::config::AppTheme;
use sshterm_terminal::ThemeChoice;

/// Selector order, same as `THEMES` in src/lib/theme.ts.
pub const ALL_THEMES: [AppTheme; 7] = [
    AppTheme::Dark,
    AppTheme::Light,
    AppTheme::Nord,
    AppTheme::Mocha,
    AppTheme::Macchiato,
    AppTheme::Frappe,
    AppTheme::Latte,
];

pub fn theme_label(theme: AppTheme) -> &'static str {
    match theme {
        AppTheme::Dark => "Dark",
        AppTheme::Light => "Light",
        AppTheme::Nord => "Nord",
        AppTheme::Mocha => "Mocha",
        AppTheme::Macchiato => "Macchiato",
        AppTheme::Frappe => "Frappé",
        AppTheme::Latte => "Latte",
    }
}

pub fn terminal_theme(theme: AppTheme) -> ThemeChoice {
    match theme {
        AppTheme::Dark => ThemeChoice::SshTermDark,
        AppTheme::Light => ThemeChoice::SshTermLight,
        AppTheme::Nord => ThemeChoice::Nord,
        AppTheme::Mocha => ThemeChoice::CatppuccinMocha,
        AppTheme::Macchiato => ThemeChoice::CatppuccinMacchiato,
        AppTheme::Frappe => ThemeChoice::CatppuccinFrappe,
        AppTheme::Latte => ThemeChoice::CatppuccinLatte,
    }
}

pub fn ui_theme_mode(theme: AppTheme) -> ThemeMode {
    match theme {
        AppTheme::Light | AppTheme::Latte => ThemeMode::Light,
        _ => ThemeMode::Dark,
    }
}

/// Chrome surfaces plus the six ANSI hues the chrome reuses for icons and
/// badges. `raised` is the dialog/active-tab surface, `deep` the recessed one.
struct Palette {
    app_bg: Hsla,
    surface: Hsla,
    raised: Hsla,
    hover: Hsla,
    deep: Hsla,
    border: Hsla,
    text: Hsla,
    muted: Hsla,
    accent: Hsla,
    danger: Hsla,
    warning: Hsla,
    success: Hsla,
    ansi_red: Hsla,
    ansi_green: Hsla,
    ansi_yellow: Hsla,
    ansi_blue: Hsla,
    ansi_magenta: Hsla,
    ansi_cyan: Hsla,
}

fn color(hex: u32) -> Hsla {
    rgb(hex).into()
}

fn shade(base: Hsla, delta: f32) -> Hsla {
    Hsla { l: (base.l + delta).clamp(0., 1.), ..base }
}

#[allow(clippy::too_many_arguments)]
fn palette(
    app_bg: u32,
    surface: u32,
    raised: u32,
    hover: u32,
    deep: u32,
    border: u32,
    text: u32,
    muted: u32,
    accent: u32,
    danger: u32,
    warning: u32,
    success: u32,
    ansi: [u32; 6],
) -> Palette {
    Palette {
        app_bg: color(app_bg),
        surface: color(surface),
        raised: color(raised),
        hover: color(hover),
        deep: color(deep),
        border: color(border),
        text: color(text),
        muted: color(muted),
        accent: color(accent),
        danger: color(danger),
        warning: color(warning),
        success: color(success),
        ansi_red: color(ansi[0]),
        ansi_green: color(ansi[1]),
        ansi_yellow: color(ansi[2]),
        ansi_blue: color(ansi[3]),
        ansi_magenta: color(ansi[4]),
        ansi_cyan: color(ansi[5]),
    }
}

fn palette_for(theme: AppTheme) -> Palette {
    match theme {
        AppTheme::Dark => palette(
            0x161a22, 0x1a1f29, 0x1f2530, 0x222a36, 0x171d26, 0x2f3847, 0xdfe4ec, 0x8d97a8,
            0x8fb4e8, 0xf08a7a, 0xd7a56b, 0x5dcaa5,
            [0xf08a7a, 0x78bfa5, 0xe3b341, 0x8fb4e8, 0xc49bd2, 0x75c6d1],
        ),
        AppTheme::Light => palette(
            0xf5f7fb, 0xeaf0f7, 0xffffff, 0xe2eaf4, 0xedf2f8, 0xcbd5e2, 0x253247, 0x6b788c,
            0x356bb3, 0xb42336, 0x976200, 0x237a55,
            [0xbd3c45, 0x267a52, 0x946200, 0x356bb3, 0x8752a1, 0x1e7f8e],
        ),
        AppTheme::Nord => palette(
            0x2e3440, 0x3b4252, 0x434c5e, 0x4c566a, 0x353c49, 0x596579, 0xeceff4, 0xa3b0c2,
            0x88c0d0, 0xbf616a, 0xebcb8b, 0xa3be8c,
            [0xbf616a, 0xa3be8c, 0xebcb8b, 0x81a1c1, 0xb48ead, 0x88c0d0],
        ),
        AppTheme::Mocha => palette(
            0x1e1e2e, 0x181825, 0x313244, 0x45475a, 0x11111b, 0x45475a, 0xcdd6f4, 0xa6adc8,
            0x89b4fa, 0xf38ba8, 0xf9e2af, 0xa6e3a1,
            [0xf38ba8, 0xa6e3a1, 0xf9e2af, 0x89b4fa, 0xf5c2e7, 0x94e2d5],
        ),
        AppTheme::Macchiato => palette(
            0x24273a, 0x1e2030, 0x363a4f, 0x494d64, 0x181926, 0x494d64, 0xcad3f5, 0xa5adcb,
            0x8aadf4, 0xed8796, 0xeed49f, 0xa6da95,
            [0xed8796, 0xa6da95, 0xeed49f, 0x8aadf4, 0xf5bde6, 0x8bd5ca],
        ),
        AppTheme::Frappe => palette(
            0x303446, 0x292c3c, 0x414559, 0x51576d, 0x232634, 0x51576d, 0xc6d0f5, 0xa5adce,
            0x8caaee, 0xe78284, 0xe5c890, 0xa6d189,
            [0xe78284, 0xa6d189, 0xe5c890, 0x8caaee, 0xf4b8e4, 0x81c8be],
        ),
        AppTheme::Latte => palette(
            0xeff1f5, 0xe6e9ef, 0xffffff, 0xccd0da, 0xdce0e8, 0xbcc0cc, 0x4c4f69, 0x5f6278,
            0x1e66f5, 0xd20f39, 0x8a5a0a, 0x26741a,
            [0xd20f39, 0x40a02b, 0xdf8e1d, 0x1e66f5, 0xea76cb, 0x179299],
        ),
    }
}

/// Paints the gpui-component chrome with sshterm's palette. The bundled
/// "Default Dark" theme leaves `accent` unset (transparent), which would make
/// every selection tint, checked icon and active label invisible, so the
/// tokens are always written explicitly. Call after `Theme::change`.
pub fn apply_ui_colors(cx: &mut App, theme: AppTheme) {
    let p = palette_for(theme);
    let dark = ui_theme_mode(theme).is_dark();
    // Text on a solid accent: dark flavors put the recessed near-black on the
    // pastel accent, light flavors put white on the saturated one.
    let on_accent = if dark { p.deep } else { color(0xffffff) };
    let transparent = Hsla { a: 0., ..p.app_bg };

    Theme::update(cx, |theme| {
        let c = &mut theme.colors;
        c.background = p.app_bg;
        c.foreground = p.text;
        c.border = p.border;
        c.input = p.border;
        c.caret = p.text;
        c.ring = p.accent;
        c.accent = p.accent;
        c.accent_foreground = on_accent;
        c.selection = p.accent.opacity(0.35);
        c.drag_border = p.accent;
        c.drop_target = p.accent.opacity(0.25);
        c.window_border = p.border;

        c.muted = p.raised;
        c.muted_foreground = p.muted;
        c.secondary = p.surface;
        c.secondary_foreground = p.text;
        c.secondary_hover = p.hover;
        c.secondary_active = p.border;

        c.primary = p.accent;
        c.primary_foreground = on_accent;
        c.primary_hover = shade(p.accent, 0.06);
        c.primary_active = shade(p.accent, -0.06);
        c.button = p.raised;
        c.button_foreground = p.text;
        c.button_hover = p.hover;
        c.button_active = p.border;
        c.button_primary = p.accent;
        c.button_primary_foreground = on_accent;
        c.button_primary_hover = shade(p.accent, 0.06);
        c.button_primary_active = shade(p.accent, -0.06);
        c.button_secondary = p.raised;
        c.button_secondary_foreground = p.text;
        c.button_secondary_hover = p.hover;
        c.button_secondary_active = p.border;

        c.danger = p.danger;
        c.danger_foreground = on_accent;
        c.danger_hover = shade(p.danger, 0.06);
        c.danger_active = shade(p.danger, -0.06);
        c.warning = p.warning;
        c.warning_foreground = on_accent;
        c.warning_hover = shade(p.warning, 0.06);
        c.warning_active = shade(p.warning, -0.06);
        c.success = p.success;
        c.success_foreground = on_accent;
        c.success_hover = shade(p.success, 0.06);
        c.success_active = shade(p.success, -0.06);
        c.info = p.ansi_cyan;
        c.info_foreground = on_accent;
        c.info_hover = shade(p.ansi_cyan, 0.06);
        c.info_active = shade(p.ansi_cyan, -0.06);

        c.popover = p.raised;
        c.popover_foreground = p.text;
        c.group_box = p.surface;
        c.group_box_foreground = p.text;
        c.skeleton = p.raised;
        c.link = p.accent;
        c.link_hover = shade(p.accent, 0.08);
        c.link_active = p.accent;
        c.progress_bar = p.accent;
        c.slider_bar = p.accent;
        c.slider_thumb = p.text;
        c.switch = p.border;
        c.switch_thumb = p.text;

        c.list = p.surface;
        c.list_even = p.surface;
        c.list_head = p.raised;
        c.list_hover = p.hover;
        c.list_active = p.accent.opacity(0.15);
        c.list_active_border = p.accent;
        c.list_highlight_foreground = p.accent;
        c.table = p.app_bg;
        c.table_even = p.surface;
        c.table_head = p.surface;
        c.table_head_foreground = p.muted;
        c.table_hover = p.hover;
        c.table_active = p.accent.opacity(0.15);
        c.table_active_border = p.accent;
        c.table_row_border = p.border;

        c.sidebar = p.surface;
        c.sidebar_foreground = p.text;
        c.sidebar_border = p.border;
        c.sidebar_accent = p.raised;
        c.sidebar_accent_foreground = p.text;
        c.sidebar_primary = p.accent;
        c.sidebar_primary_foreground = on_accent;

        c.tab = transparent;
        c.tab_foreground = p.muted;
        // Dark raised surfaces sit only a few percent above the tab bar, so
        // the active tab gets an extra lift to stay unmistakable; light
        // themes already peak at white.
        c.tab_active = if dark { shade(p.raised, 0.07) } else { p.raised };
        c.tab_active_foreground = p.text;
        c.tab_bar = p.surface;
        c.tab_bar_segmented = p.surface;
        c.title_bar = p.surface;
        c.title_bar_border = p.border;
        c.status_bar = p.surface;
        c.status_bar_border = p.border;

        c.scrollbar = transparent;
        c.scrollbar_thumb = p.border;
        c.scrollbar_thumb_hover = p.muted;

        c.red = p.ansi_red;
        c.green = p.ansi_green;
        c.blue = p.ansi_blue;
        c.yellow = p.ansi_yellow;
        c.magenta = p.ansi_magenta;
        c.cyan = p.ansi_cyan;
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_maps_to_a_distinct_terminal_palette() {
        let mut seen = std::collections::HashSet::new();
        for theme in ALL_THEMES {
            assert!(seen.insert(terminal_theme(theme) as usize), "{theme:?}");
            assert_eq!(ui_theme_mode(theme).is_dark(), terminal_theme(theme).is_dark());
        }
    }

    #[test]
    fn light_themes_use_the_light_chrome_mode() {
        assert!(!ui_theme_mode(AppTheme::Light).is_dark());
        assert!(!ui_theme_mode(AppTheme::Latte).is_dark());
        assert!(ui_theme_mode(AppTheme::Nord).is_dark());
        assert!(ui_theme_mode(AppTheme::Frappe).is_dark());
    }
}