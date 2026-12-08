#![forbid(unsafe_code)]
//! Thin adapter exposing KATANG's typed visual values to AOI UI hosts.
//!
//! KATANG remains renderer-independent. This crate translates its normalized
//! colors and component-style intent at the Dioxus rendering boundary.

use katang_style::{CardStyle, ComponentStyle, Display, Style};
use katang_visual::Color;

/// AOI's supported visual themes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeVariant {
    /// Dark intelligence-console appearance.
    Dark,
    /// Light appearance.
    Light,
}

/// Semantic color tokens backed by KATANG's normalized color type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AoiPalette {
    /// Main application background.
    pub background: Color,
    /// Card and panel surface.
    pub surface: Color,
    /// Primary text.
    pub foreground: Color,
    /// Secondary text.
    pub muted: Color,
    /// Borders and separators.
    pub border: Color,
    /// Primary accent.
    pub primary: Color,
}

/// Returns AOI's palette for the selected theme.
#[must_use]
pub fn palette(variant: ThemeVariant) -> AoiPalette {
    match variant {
        ThemeVariant::Dark => AoiPalette {
            background: Color::new(0.035, 0.047, 0.075, 1.0),
            surface: Color::new(0.075, 0.09, 0.13, 1.0),
            foreground: Color::new(0.92, 0.94, 0.98, 1.0),
            muted: Color::new(0.58, 0.63, 0.72, 1.0),
            border: Color::new(0.18, 0.22, 0.29, 1.0),
            primary: Color::new(0.25, 0.82, 0.76, 1.0),
        },
        ThemeVariant::Light => AoiPalette {
            background: Color::new(0.96, 0.97, 0.98, 1.0),
            surface: Color::WHITE,
            foreground: Color::new(0.08, 0.10, 0.14, 1.0),
            muted: Color::new(0.36, 0.40, 0.47, 1.0),
            border: Color::new(0.82, 0.85, 0.89, 1.0),
            primary: Color::new(0.02, 0.48, 0.44, 1.0),
        },
    }
}

/// Returns a KATANG card style for AOI dashboard panels.
#[must_use]
pub fn dashboard_card_style() -> CardStyle {
    CardStyle::new(ComponentStyle::new().style(Style::new().display(Display::Block)))
}

/// Converts a KATANG normalized color into a CSS-compatible RGBA value.
#[must_use]
pub fn color_to_rgba(color: Color) -> String {
    let red = (color.red * 255.0).round() as u8;
    let green = (color.green * 255.0).round() as u8;
    let blue = (color.blue * 255.0).round() as u8;
    format!("rgba({red}, {green}, {blue}, {})", color.alpha)
}

#[cfg(test)]
mod tests {
    use super::{color_to_rgba, dashboard_card_style, palette, ThemeVariant};
    use katang_style::Display;
    use katang_visual::Color;

    #[test]
    fn converts_katang_color_at_the_host_boundary() {
        assert_eq!(
            color_to_rgba(Color::new(1.0, 0.5, 0.0, 0.75)),
            "rgba(255, 128, 0, 0.75)"
        );
    }

    #[test]
    fn exposes_the_katang_backed_dark_palette() {
        let selected = palette(ThemeVariant::Dark);
        assert_eq!(selected.background, Color::new(0.035, 0.047, 0.075, 1.0));
    }

    #[test]
    fn creates_dashboard_card_with_katang_style() {
        assert_eq!(
            dashboard_card_style()
                .component()
                .style_value()
                .and_then(|style| style.display_value()),
            Some(Display::Block)
        );
    }
}
