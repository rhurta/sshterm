//! Restore and capture the main window's size and position.
//!
//! Geometry is stored as non-secret [`WindowGeometry`] in `config.toml`. On
//! startup a saved rect is clamped to a connected display so an unplugged
//! monitor or a hand-edited file cannot open the window off-screen.

use gpui_kit::{Bounds, WindowBounds, point, px, size};
use sshterm_core::config::WindowGeometry;

/// Matches `main.rs`'s window minimum size.
pub const MIN_WIDTH: f32 = 900.0;
pub const MIN_HEIGHT: f32 = 560.0;

/// A display's logical bounds, kept free of GPUI types so clamping is testable.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DisplayRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl DisplayRect {
    fn right(self) -> f32 {
        self.x + self.width
    }

    fn bottom(self) -> f32 {
        self.y + self.height
    }

    fn contains(self, x: f32, y: f32) -> bool {
        x >= self.x && x <= self.right() && y >= self.y && y <= self.bottom()
    }

    fn intersection(self, g: &WindowGeometry) -> f32 {
        let left = self.x.max(g.x);
        let top = self.y.max(g.y);
        let right = self.right().min(g.x + g.width);
        let bottom = self.bottom().min(g.y + g.height);
        (right - left).max(0.0) * (bottom - top).max(0.0)
    }

    fn distance_sq(self, x: f32, y: f32) -> f32 {
        let dx = (x - (self.x + self.width / 2.0)).abs();
        let dy = (y - (self.y + self.height / 2.0)).abs();
        dx * dx + dy * dy
    }
}

/// What to save when the window moves or resizes.
pub fn capture(bounds: WindowBounds) -> WindowGeometry {
    let inner = bounds.get_bounds();
    WindowGeometry {
        x: inner.origin.x.as_f32(),
        y: inner.origin.y.as_f32(),
        width: inner.size.width.as_f32(),
        height: inner.size.height.as_f32(),
        // Fullscreen also restores to a maximized-looking window; the saved
        // rect is the restore geometry in both cases.
        maximized: !matches!(bounds, WindowBounds::Windowed(_)),
    }
}

/// Where to open the main window, or `None` for the shell's centered default.
pub fn restore(geometry: &WindowGeometry, displays: &[DisplayRect]) -> Option<WindowBounds> {
    let saved = geometry.normalized();
    if !saved.is_valid() || displays.is_empty() {
        return None;
    }
    let display = choose_display(&saved, displays)?;

    let max_width = display.width.max(1.0);
    let max_height = display.height.max(1.0);
    let min_width = MIN_WIDTH.min(max_width);
    let min_height = MIN_HEIGHT.min(max_height);
    let width = saved.width.clamp(min_width, max_width);
    let height = saved.height.clamp(min_height, max_height);
    let x = saved
        .x
        .clamp(display.x, (display.right() - width).max(display.x));
    let y = saved
        .y
        .clamp(display.y, (display.bottom() - height).max(display.y));

    let bounds = Bounds {
        origin: point(px(x), px(y)),
        size: size(px(width), px(height)),
    };
    Some(if saved.maximized {
        WindowBounds::Maximized(bounds)
    } else {
        WindowBounds::Windowed(bounds)
    })
}

fn choose_display(geometry: &WindowGeometry, displays: &[DisplayRect]) -> Option<DisplayRect> {
    let center_x = geometry.x + geometry.width / 2.0;
    let center_y = geometry.y + geometry.height / 2.0;

    // Prefer the display containing the saved center, then the one overlapping
    // the saved rect the most, then the nearest one (monitor unplugged).
    displays
        .iter()
        .find(|display| display.contains(center_x, center_y))
        .copied()
        .or_else(|| {
            displays
                .iter()
                .filter(|display| display.intersection(geometry) > 0.0)
                .max_by(|a, b| {
                    a.intersection(geometry)
                        .total_cmp(&b.intersection(geometry))
                })
                .copied()
        })
        .or_else(|| {
            displays
                .iter()
                .min_by(|a, b| {
                    a.distance_sq(center_x, center_y)
                        .total_cmp(&b.distance_sq(center_x, center_y))
                })
                .copied()
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const DISPLAY: DisplayRect = DisplayRect {
        x: 0.0,
        y: 0.0,
        width: 1920.0,
        height: 1080.0,
    };
    const SECOND: DisplayRect = DisplayRect {
        x: 1920.0,
        y: 0.0,
        width: 2560.0,
        height: 1440.0,
    };

    #[test]
    fn missing_geometry_uses_the_shell_default() {
        assert!(restore(&WindowGeometry::default(), &[DISPLAY]).is_none());
    }

    #[test]
    fn saved_geometry_is_restored() {
        let geometry = WindowGeometry {
            x: 100.0,
            y: 60.0,
            width: 1200.0,
            height: 800.0,
            maximized: false,
        };
        let bounds = restore(&geometry, &[DISPLAY]).unwrap();
        assert_eq!(
            bounds,
            WindowBounds::Windowed(Bounds {
                origin: point(px(100.0), px(60.0)),
                size: size(px(1200.0), px(800.0)),
            })
        );
    }

    #[test]
    fn off_screen_geometry_is_clamped_to_a_display() {
        let geometry = WindowGeometry {
            x: 50_000.0,
            y: -400.0,
            width: 1200.0,
            height: 800.0,
            maximized: false,
        };
        let bounds = restore(&geometry, &[DISPLAY, SECOND]).unwrap();
        let inner = bounds.get_bounds();
        assert!(inner.origin.x.as_f32() >= SECOND.x);
        assert!(inner.origin.y.as_f32() >= SECOND.y);
        assert!(inner.right().as_f32() <= SECOND.right());
        assert!(inner.bottom().as_f32() <= SECOND.bottom());
    }

    #[test]
    fn unplugged_display_falls_back_to_the_nearest_one() {
        let geometry = WindowGeometry {
            x: 3000.0,
            y: 200.0,
            width: 1200.0,
            height: 800.0,
            maximized: false,
        };
        let bounds = restore(&geometry, &[DISPLAY]).unwrap();
        let inner = bounds.get_bounds();
        assert!(inner.origin.x.as_f32() >= 0.0);
        assert!(inner.right().as_f32() <= DISPLAY.right());
    }

    #[test]
    fn oversized_and_maximized_geometry_roundtrip() {
        let geometry = WindowGeometry {
            x: 0.0,
            y: 0.0,
            width: 9000.0,
            height: 6000.0,
            maximized: true,
        };
        let bounds = restore(&geometry, &[DISPLAY]).unwrap();
        assert!(matches!(bounds, WindowBounds::Maximized(_)));
        assert_eq!(
            capture(bounds),
            WindowGeometry {
                x: 0.0,
                y: 0.0,
                width: DISPLAY.width,
                height: DISPLAY.height,
                maximized: true,
            }
        );
    }
}
