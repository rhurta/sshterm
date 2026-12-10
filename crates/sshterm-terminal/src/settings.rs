//! Terminal settings, vendored from zzy's `settings.rs` (data part only;
//! upstream's settings UI and app-wide preferences are not vendored).

use crate::render::DEFAULT_FONT_SIZE;
use gpui_kit::SharedString;
use serde::{Deserialize, Serialize};

/// Windows ships Consolas; the app overrides this with the user's choice.
pub const DEFAULT_FONT_FAMILY: &str = "Consolas";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct AppSettings {
    pub font_size: f32,
    pub cursor_blink: bool,
    pub cursor_shape: CursorShapeSetting,
    pub font_family: SharedString,
    pub bold_text: BoldText,
    pub scrollback: usize,
    pub scrollbar: ScrollbarVisibility,
    /// Space around the terminal content, in pixels.
    pub padding: f32,
    /// Multiplier for the font's natural line height.
    pub line_height: f32,
    pub bell: BellMode,
    /// Show the program name in tabs instead of titles set by programs.
    pub ignore_program_title: bool,
    /// Minimum APCA contrast between text and its background (0: off): text
    /// too close to it is made lighter or darker. Same measure and default as
    /// Zed's terminal.
    pub minimum_contrast: f32,
    pub copy_on_selection: bool,
    pub right_click_copy: bool,
    pub middle_click_copy: bool,
    pub right_click_paste: bool,
    pub middle_click_paste: bool,
    pub ctrl_c_copy: bool,
    pub confirm_multiline_paste: bool,
    /// Opacity of the terminal's default background over a configured image
    /// or transparent window.
    pub background_opacity: f32,
    pub zoom_in_shortcut: String,
    pub zoom_out_shortcut: String,
    pub zoom_reset_shortcut: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            font_size: DEFAULT_FONT_SIZE,
            cursor_blink: true,
            cursor_shape: CursorShapeSetting::Block,
            font_family: DEFAULT_FONT_FAMILY.into(),
            bold_text: BoldText::BoldFont,
            scrollback: 1000,
            scrollbar: ScrollbarVisibility::Auto,
            padding: 8.0,
            line_height: 1.0,
            bell: BellMode::Sound,
            ignore_program_title: false,
            minimum_contrast: 45.0,
            copy_on_selection: true,
            right_click_copy: true,
            middle_click_copy: true,
            right_click_paste: false,
            middle_click_paste: true,
            ctrl_c_copy: true,
            confirm_multiline_paste: true,
            background_opacity: 1.0,
            zoom_in_shortcut: "Ctrl+=".to_string(),
            zoom_out_shortcut: "Ctrl+-".to_string(),
            zoom_reset_shortcut: "Ctrl+0".to_string(),
        }
    }
}

impl AppSettings {
    /// Clamp values (e.g. from a hand-edited file) to what the UI allows.
    pub fn sanitized(mut self) -> Self {
        let clamp =
            |v: f64, (min, max): (f64, f64)| if v.is_nan() { min } else { v.clamp(min, max) };
        self.font_size = clamp(self.font_size as f64, FONT_SIZE_RANGE) as f32;
        self.padding = clamp(self.padding as f64, PADDING_RANGE) as f32;
        self.minimum_contrast = clamp(self.minimum_contrast as f64, CONTRAST_RANGE) as f32;
        self.line_height = clamp(self.line_height as f64, LINE_HEIGHT_RANGE) as f32;
        self.scrollback = clamp(self.scrollback as f64, SCROLLBACK_RANGE) as usize;
        self.background_opacity = clamp(self.background_opacity as f64, (0.2, 1.0)) as f32;
        for (shortcut, default) in [
            (&mut self.zoom_in_shortcut, "Ctrl+="),
            (&mut self.zoom_out_shortcut, "Ctrl+-"),
            (&mut self.zoom_reset_shortcut, "Ctrl+0"),
        ] {
            let value = shortcut.trim();
            if value.is_empty() || value.len() > 32 || value.chars().any(char::is_control) {
                *shortcut = default.to_string();
            } else if value != shortcut.as_str() {
                *shortcut = value.to_string();
            }
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_background_opacity_is_clamped() {
        assert_eq!(
            AppSettings {
                background_opacity: 0.1,
                ..AppSettings::default()
            }
            .sanitized()
            .background_opacity,
            0.2
        );
        assert_eq!(
            AppSettings {
                background_opacity: 1.5,
                ..AppSettings::default()
            }
            .sanitized()
            .background_opacity,
            1.0
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CursorShapeSetting {
    Block,
    Beam,
    Underline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ScrollbarVisibility {
    Always,
    Auto,
    Never,
}

/// What happens when a program rings the bell (BEL).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BellMode {
    Sound,
    /// Briefly tint the terminal.
    Flash,
    SoundAndFlash,
    Off,
}

impl BellMode {
    pub fn sound(self) -> bool {
        matches!(self, Self::Sound | Self::SoundAndFlash)
    }

    pub fn flash(self) -> bool {
        matches!(self, Self::Flash | Self::SoundAndFlash)
    }
}

/// How text with the bold attribute (SGR 1) is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BoldText {
    BoldFont,
    /// The 8 base colors switch to their bright variant, regular weight.
    BrightColors,
    BoldFontAndBrightColors,
    Normal,
}

impl BoldText {
    pub fn bold_font(self) -> bool {
        matches!(self, Self::BoldFont | Self::BoldFontAndBrightColors)
    }

    pub fn bright_colors(self) -> bool {
        matches!(self, Self::BrightColors | Self::BoldFontAndBrightColors)
    }
}

pub(crate) const FONT_SIZE_RANGE: (f64, f64) = (8.0, 72.0);
const PADDING_RANGE: (f64, f64) = (0.0, 48.0);
const CONTRAST_RANGE: (f64, f64) = (0.0, 100.0);
const LINE_HEIGHT_RANGE: (f64, f64) = (1.0, 2.0);
const SCROLLBACK_RANGE: (f64, f64) = (0.0, 50_000.0);
