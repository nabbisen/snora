//! The look of a form control's row: the checkbox, the toggle, the radio group, the slider and
//! the select's trigger (RFC-134).
//!
//! Each of the five is one `snora_interaction::Control` whose content is its mark and its
//! label. This is the style of that control: **nothing at rest** (the page shows through, so the
//! control sits on `background`, `surface` or `surface_raised` alike), and **a tint of the label's
//! own color** when hovered or pressed. The marks (the box, the switch, the dots, the bar and the
//! thumb) are drawn by the widgets from the palette's `border`, `accent` and their pairs.
//!
//! # Hovered and pressed (RFC-129)
//!
//! The label is held at the palette's [`text_contrast`](snora_design::Palette::text_contrast) on
//! every neutral surface, and the state is visibly different from rest (ΔE76 of at least 3), by the
//! rule the buttons use: the tint where it holds, another shift of the label where it does not.
//! **Disabled is not faded** (RFC-150): the five draw a disabled control legibly, as the widgets' own docs say, and the row's
//! disabled status is the label's colour at rest.

use iced::{Border, Color, Shadow, widget::button};
use snora_design::Tokens;

use super::color::to_iced_color;
use super::state::{Knob, Pair, shifted};

/// The row's hovered or pressed look: `text_primary` at `alpha` behind the label, and the label
/// shifted the way the buttons' is.
fn tint_in_state(tokens: &Tokens, ink: Color, alpha: f32, today: f32) -> Pair {
    let rest = Pair {
        label: ink,
        fill: Color::TRANSPARENT,
    };
    let state = Pair {
        label: ink,
        fill: Color { a: alpha, ..ink },
    };
    shifted(&tokens.palette, Knob::Label, today, rest, state)
}

/// The style of a form control's row, for one status.
///
/// ```rust,no_run
/// use snora_design::Tokens;
/// use snora_style::form;
///
/// let tokens = Tokens::light();
/// let _style = form::row(&tokens, iced::widget::button::Status::Hovered);
/// ```
#[must_use]
pub fn row(tokens: &Tokens, status: button::Status) -> button::Style {
    let ink = to_iced_color(tokens.palette.text_primary);
    let radius = iced::border::Radius::from(crate::sound::length(tokens.radius.md));
    let (background, text_color) = match status {
        button::Status::Active => (Color::TRANSPARENT, ink),
        button::Status::Hovered => {
            let p = tint_in_state(tokens, ink, 0.08, 0.0);
            (p.fill, p.label)
        }
        button::Status::Pressed => {
            let p = tint_in_state(tokens, ink, 0.14, -0.06);
            (p.fill, p.label)
        }
        // Not faded (RFC-150 R-4): a disabled form control draws its own label, at the muted level, and its marks in the
        // neutral colour; the row has no alpha of its own to give.
        button::Status::Disabled => (Color::TRANSPARENT, ink),
    };
    button::Style {
        background: Some(background.into()),
        text_color,
        border: Border::default().rounded(radius),
        shadow: Shadow::default(),
        snap: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use snora_design::{Color as DC, contrast::contrast_ratio};

    fn over(fill: Color, surface: DC) -> DC {
        let a = fill.a;
        DC::rgb(
            fill.r * a + surface.r * (1.0 - a),
            fill.g * a + surface.g * (1.0 - a),
            fill.b * a + surface.b * (1.0 - a),
        )
    }

    /// The label never sits under the palette's level, in any state but disabled, on any surface
    /// (RFC-129), for every preset.
    #[test]
    fn the_label_holds_its_level_hovered_and_pressed_on_every_surface() {
        let mut checked = 0;
        for (name, tokens) in Tokens::presets() {
            let level = tokens.palette.text_contrast.ratio();
            for status in [
                button::Status::Active,
                button::Status::Hovered,
                button::Status::Pressed,
            ] {
                let style = row(&tokens, status);
                let Some(iced::Background::Color(fill)) = style.background else {
                    panic!("{name}: no fill");
                };
                let label = DC::rgb(style.text_color.r, style.text_color.g, style.text_color.b);
                for surface in [
                    tokens.palette.background,
                    tokens.palette.surface,
                    tokens.palette.surface_raised,
                ] {
                    let ratio = contrast_ratio(label, over(fill, surface));
                    assert!(
                        ratio >= level - 0.02,
                        "{name} {status:?}: label {ratio:.2}:1 under {level}:1"
                    );
                    checked += 1;
                }
            }
        }
        assert!(checked >= 54, "only {checked} readings");
    }

    /// **A hovered or pressed row draws a tint, visibly different from rest** (audit D's T-4, N-2: the tint was held by
    /// nothing in this crate; with it planted to alpha 0, every test here passed). In every preset, hovered and pressed:
    /// the fill is **not transparent**, and composited over each of the three neutral surfaces it is **at least 3.0 in
    /// CIE76** from the surface alone, which is what the row at rest (transparent) shows. The ΔE76 is written out here (CIE
    /// Lab, D65), not called from `state`.
    ///
    /// **What it does not hold:** the tint's color (the label's) and its exact alpha. The label's own shift, which RFC-129's
    /// rule may make as well, does not count toward the 3.0: the fill alone must differ.
    #[test]
    fn a_hovered_or_pressed_row_draws_a_tint_visibly_different_from_rest() {
        fn lab(c: DC) -> [f64; 3] {
            let lin = |v: f32| {
                let v = f64::from(v);
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            let (r, g, b) = (lin(c.r), lin(c.g), lin(c.b));
            let (x, y, z) = (
                (0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / 0.95047,
                0.2126729 * r + 0.7151522 * g + 0.0721750 * b,
                (0.0193339 * r + 0.1191920 * g + 0.9503041 * b) / 1.08883,
            );
            let f = |t: f64| {
                if t > 216.0 / 24389.0 {
                    t.cbrt()
                } else {
                    (24389.0 / 27.0 * t + 16.0) / 116.0
                }
            };
            let (fx, fy, fz) = (f(x), f(y), f(z));
            [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
        }
        let de76 = |a: DC, b: DC| {
            let (p, q) = (lab(a), lab(b));
            ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt()
        };
        let mut least = f64::MAX;
        for (name, tokens) in Tokens::presets() {
            for status in [button::Status::Hovered, button::Status::Pressed] {
                let Some(iced::Background::Color(fill)) = row(&tokens, status).background else {
                    panic!("{name} {status:?}: no fill");
                };
                assert!(fill.a > 0.0, "{name} {status:?}: the tint is transparent");
                for surface in [
                    tokens.palette.background,
                    tokens.palette.surface,
                    tokens.palette.surface_raised,
                ] {
                    let step = de76(surface, over(fill, surface));
                    least = least.min(step);
                    assert!(
                        step >= 3.0,
                        "{name} {status:?}: the tint is {step:.2} from rest on {surface:?}, under 3.0"
                    );
                }
            }
        }
        println!("the least step: {least:.2}");
    }

    /// Disabled is not a stop, and draws no fill; and **it is not faded** (RFC-150 R-4): the label is drawn by the control at
    /// its own legible level, so the row gives no alpha.
    #[test]
    fn a_disabled_row_has_no_fill_and_no_alpha() {
        let tokens = Tokens::light();
        let style = row(&tokens, button::Status::Disabled);
        assert_eq!(style.background, Some(Color::TRANSPARENT.into()));
        assert!((style.text_color.a - 1.0).abs() < f32::EPSILON);
    }
}
