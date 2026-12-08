#![forbid(unsafe_code)]
//! Thin adapter that exposes KATANG's typed visual system to AOI UI hosts.
//!
//! KATANG models visual intent; the Dioxus host translates these values into
//! renderer properties at the application boundary.

use katang_style::{Theme, ThemeVariant};
use katang_visual::Color;

/// Returns AOI's selected KATANG theme.
#[must_use]
pub fn theme(variant: ThemeVariant) -> Theme {
    Theme::for_variant(variant)
}

/// Converts a KATANG normalized color into a CSS-compatible RGBA value.
///
/// This conversion belongs at the web rendering boundary. Color channels are
/// normalized by KATANG to the inclusive range 0.0 through 1.0.
#[must_use]
pub fn color_to_rgba(color: Color) -> String {
    let red = (color.red * 255.0).round() as u8;
    let green = (color.green * 255.0).round() as u8;
    let blue = (color.blue * 255.0).round() as u8;
    format!("rgba({red}, {green}, {blue}, {})", color.alpha)
}

#[cfg(test)]
mod tests {
    use super::{color_to_rgba, theme};
    use katang_style::ThemeVariant;
    use katang_visual::Color;

    #[test]
    fn converts_katang_color_at_the_host_boundary() {
        assert_eq!(
            color_to_rgba(Color::new(1.0, 0.5, 0.0, 0.75)),
            "rgba(255, 128, 0, 0.75)"
        );
    }

    #[test]
    fn exposes_the_katang_dark_theme() {
        let selected = theme(ThemeVariant::Dark);
        assert_eq!(selected, katang_style::Theme::dark());
    }
}
