//! Card and container style functions for Snora Design tokens.
//!
//! Three semantic variants:
//!
//! * `card_surface` — standard card on a `surface` background; the default
//!   card style.
//! * `card_raised` — elevated card on a `surface_raised` background with a
//!   drop shadow (none in the two high-contrast presets), for popovers or
//!   prominent panels.
//! * `card_selected` — card with an `accent`-colored border indicating
//!   selection.
//!
//! # iced 0.14 limitation
//!
//! `iced::widget::container` has **no interaction `Status`** in iced 0.14;
//! the style closure receives only `&Theme`. These functions therefore take
//! only `&Tokens`, not a status. Focus rings are not expressible here.

use iced::{Border, Color, Shadow, widget::container};
use snora_design::Tokens;

use super::color::to_iced_color;

/// Standard card on a `surface` background.
///
/// Use for most cards, panels, and content containers that sit on the
/// application background.
#[must_use]
pub fn card_surface(tokens: &Tokens) -> container::Style {
    container::Style {
        text_color: Some(to_iced_color(tokens.palette.text_primary)),
        background: Some(to_iced_color(tokens.palette.surface).into()),
        border: Border::default()
            .rounded(crate::sound::length(tokens.radius.lg))
            .color(to_iced_color(tokens.palette.border))
            .width(1.0),
        shadow: Shadow::default(),
        snap: true,
    }
}

/// The share of a raised card's shadow alpha (`Tokens::elevation.shadow_alpha`, RFC-144) that reaches the pixel just outside
/// its edge.
///
/// A blurred shadow is about half its alpha at the edge of the shape it is cast from, and the 2 px drop adds a
/// little under the bottom edge. **Measured on the drawn card: 0.49 of the alpha, on both renderers** (white
/// reads `#f0f0f0` there); 0.55 keeps margin.
const SHADOW_AT_THE_EDGE: f32 = 0.55;

/// The border a raised card draws (RFC-135): the `border` role, firmed toward the text just far enough to hold 3:1
/// against **each neutral surface darkened by the card's own shadow**, which is what lies beside the border's
/// bottom edge. Where the role already holds that (six of the eight presets), it is the role, to the float.
///
/// The `border` role holds 3:1 against the surfaces as they are (`Palette::usages`); the shadow darkens the page by
/// about 6% right at the edge, and on `light` and `light_aaa` that took it to 2.75:1. A preset with no shadow
/// (`elevation.shadow_alpha` of 0, the high-contrast pair) has nothing to firm against: it is the role. The other way to fix it, a
/// weaker shadow (alpha 0.12 to 0.037 on those two presets), would have taken the shadow nearly away; the border
/// moves less.
fn raised_border(tokens: &Tokens) -> Color {
    let p = &tokens.palette;
    let role = to_iced_color(p.border);
    let text = to_iced_color(p.text_primary);
    let under_shadow =
        1.0 - crate::sound::alpha(tokens.elevation.shadow_alpha) * SHADOW_AT_THE_EDGE;
    let surfaces = [p.background, p.surface, p.surface_raised].map(|c| {
        snora_design::Color::rgb(c.r * under_shadow, c.g * under_shadow, c.b * under_shadow)
    });
    let mix = |share: f32| Color {
        r: role.r + (text.r - role.r) * share,
        g: role.g + (text.g - role.g) * share,
        b: role.b + (text.b - role.b) * share,
        a: 1.0,
    };
    (0..=100)
        .map(|k| mix(k as f32 / 100.0))
        .find(|&c| {
            surfaces.iter().all(|&s| {
                snora_design::contrast::contrast_ratio(snora_design::Color::rgb(c.r, c.g, c.b), s)
                    >= 3.0
            })
        })
        .unwrap_or(text)
}

/// Elevated card on a `surface_raised` background with a soft drop shadow, at
/// `Tokens::elevation`'s alpha: none in the two high-contrast presets.
///
/// Use for popovers, floating panels, or cards that visually float above the
/// surrounding content.
///
/// **The border holds 3:1 against the page under the card's own shadow** (RFC-135). It is the `border` role where
/// that holds, and that role firmed toward the text where it does not (`light` and `light_aaa`: 7% toward the
/// text). A surface that draws this card without its shadow (the dialog) takes the plain role.
#[must_use]
pub fn card_raised(tokens: &Tokens) -> container::Style {
    container::Style {
        text_color: Some(to_iced_color(tokens.palette.text_primary)),
        background: Some(to_iced_color(tokens.palette.surface_raised).into()),
        border: Border::default()
            .rounded(crate::sound::length(tokens.radius.lg))
            .color(raised_border(tokens))
            .width(1.0),
        shadow: raised_shadow(tokens),
        snap: true,
    }
}

/// The raised card's shadow, from `Tokens::elevation.shadow_alpha`: black at that alpha, 2 px down, 8 px of blur. **None at all
/// when the alpha is 0** (the high-contrast presets, RFC-144 R-4): not a shadow drawn at no strength.
fn raised_shadow(tokens: &Tokens) -> Shadow {
    let alpha = crate::sound::alpha(tokens.elevation.shadow_alpha);
    if alpha > 0.0 {
        Shadow {
            color: Color {
                a: alpha,
                ..Color::BLACK
            },
            offset: iced::Vector { x: 0.0, y: 2.0 },
            blur_radius: 8.0,
        }
    } else {
        Shadow::default()
    }
}

/// Card with an `accent`-colored border indicating the selected/active state.
///
/// Use when multiple cards can be selected and one needs to be visually
/// distinguished as the active choice.
#[must_use]
pub fn card_selected(tokens: &Tokens) -> container::Style {
    container::Style {
        text_color: Some(to_iced_color(tokens.palette.text_primary)),
        background: Some(to_iced_color(tokens.palette.surface).into()),
        border: Border::default()
            .rounded(crate::sound::length(tokens.radius.lg))
            .color(to_iced_color(tokens.palette.accent))
            .width(2.0),
        shadow: Shadow::default(),
        snap: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use snora_design::Tokens;

    // RFC-118: every preset, from the one public source. A preset that
    // passed `snora-design`'s own suite and then failed a widget-level
    // style assertion is the obvious way for a new preset to go wrong,
    // and a hand-kept list is how one gets missed.
    fn all_presets() -> Vec<Tokens> {
        Tokens::presets().into_iter().map(|(_, t)| t).collect()
    }

    #[test]
    fn all_card_styles_produce_background_for_all_presets() {
        for t in all_presets() {
            assert!(
                card_surface(&t).background.is_some(),
                "card_surface no background"
            );
            assert!(
                card_raised(&t).background.is_some(),
                "card_raised no background"
            );
            assert!(
                card_selected(&t).background.is_some(),
                "card_selected no background"
            );
        }
    }

    #[test]
    fn card_selected_has_wider_border_than_surface() {
        let t = Tokens::light();
        assert!(
            card_selected(&t).border.width > card_surface(&t).border.width,
            "card_selected border should be wider than card_surface"
        );
    }

    /// **`card_surface` and `card_selected` are drawn in the roles their docs name**, in every preset (the register's
    /// V2-096, V2-098). The expected values are **the palette's roles and the radius token, converted here**:
    ///
    /// * `card_surface`: the fill `surface`, the text `text_primary`, a 1 px border in `border`, and the radius `radius.lg`
    ///   on every corner;
    /// * `card_selected`: the same fill and text, and a **2 px border in `accent`**, at the same radius.
    ///
    /// `card_selected_has_wider_border_than_surface` above asks only that the selected border is wider, on `light`: a
    /// selected card drawn in `border`, or at the wrong radius, passed it.
    #[test]
    fn the_surface_and_selected_cards_are_drawn_in_their_named_roles_in_every_preset() {
        let rgba = |c: snora_design::Color| iced::Color::from_rgba(c.r, c.g, c.b, c.a);
        let mut checked = 0;
        for (name, t) in Tokens::presets() {
            let radius = iced::border::Radius::from(t.radius.lg);
            for (card, style, border, width) in [
                ("card_surface", card_surface(&t), t.palette.border, 1.0),
                ("card_selected", card_selected(&t), t.palette.accent, 2.0),
            ] {
                assert_eq!(
                    style.background,
                    Some(iced::Background::Color(rgba(t.palette.surface))),
                    "{name}: {card}'s fill is not `surface`"
                );
                assert_eq!(
                    style.text_color,
                    Some(rgba(t.palette.text_primary)),
                    "{name}: {card}'s text is not `text_primary`"
                );
                assert_eq!(
                    style.border.color,
                    rgba(border),
                    "{name}: {card}'s border color"
                );
                assert_eq!(style.border.width, width, "{name}: {card}'s border width");
                assert_eq!(
                    style.border.radius, radius,
                    "{name}: {card}'s radius is not `radius.lg`"
                );
            }
            checked += 1;
        }
        assert!(checked >= 8, "only {checked} presets");
    }

    #[test]
    fn card_raised_has_shadow_offset() {
        let t = Tokens::dark();
        let s = card_raised(&t);
        assert!(
            s.shadow.blur_radius > 0.0,
            "card_raised should have a shadow"
        );
        // The offset the test is named for (0.63 audit): the shadow is cast down, not sideways, and by
        // 2 px; it was asserting only the blur.
        assert_eq!(
            (s.shadow.offset.x, s.shadow.offset.y),
            (0.0, 2.0),
            "card_raised casts its shadow 2 px down"
        );
        // And `card_surface` casts none, so the raised card is the one that rises.
        assert_eq!(card_surface(&t).shadow.blur_radius, 0.0);
    }

    /// **The raised card's shadow is the token's** (RFC-144 R-4): the alpha it is cast at is `elevation.shadow_alpha`, and **none at
    /// all** is drawn at 0. The two high-contrast presets are the ones that have none.
    #[test]
    fn a_raised_cards_shadow_follows_the_elevation_token() {
        let mut t = Tokens::light();
        t.elevation.shadow_alpha = 0.3;
        let s = card_raised(&t).shadow;
        assert_eq!(s.color.a, 0.3, "the alpha is the token's");
        assert_eq!((s.offset.x, s.offset.y, s.blur_radius), (0.0, 2.0, 8.0));

        t.elevation.shadow_alpha = 0.0;
        assert_eq!(
            card_raised(&t).shadow,
            Shadow::default(),
            "an alpha of 0 draws no shadow, not an invisible one"
        );
        for (name, t) in Tokens::presets() {
            let drawn = card_raised(&t).shadow.blur_radius > 0.0;
            assert_eq!(
                drawn,
                !name.starts_with("high_contrast"),
                "{name}: a shadow is drawn in every preset but the two high-contrast ones"
            );
        }
    }

    /// **With no shadow the border is the role itself**: there is no darkening to hold 3:1 against, so nothing is firmed. `light` is
    /// the preset that proves it: its role is firmed *because* of the shadow (the test below), so with the shadow taken away it is
    /// the role again.
    #[test]
    fn a_raised_cards_border_is_the_role_where_there_is_no_shadow() {
        let mut light = Tokens::light();
        let firmed = card_raised(&light).border.color;
        light.elevation.shadow_alpha = 0.0;
        assert_eq!(
            card_raised(&light).border.color,
            to_iced_color(light.palette.border),
            "light without its shadow: the `border` role"
        );
        assert_ne!(
            firmed,
            to_iced_color(light.palette.border),
            "premise: light's border is firmed by its shadow"
        );

        for name in ["high_contrast_light", "high_contrast_dark"] {
            let t = Tokens::presets()
                .into_iter()
                .find(|(n, _)| *n == name)
                .unwrap()
                .1;
            assert_eq!(
                card_raised(&t).border.color,
                to_iced_color(t.palette.border),
                "{name}: the border is the `border` role"
            );
        }
    }

    fn lum(c: Color) -> f64 {
        let f = |v: f32| {
            let v = f64::from(v);
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
    }

    /// WCAG's ratio, written out here.
    fn ratio(a: Color, b: Color) -> f32 {
        let (la, lb) = (lum(a), lum(b));
        let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
        ((hi + 0.05) / (lo + 0.05)) as f32
    }

    /// **A raised card's border holds 3:1 against the page under the card's own shadow** (RFC-135), on every neutral
    /// surface, in every preset. The shadow is taken at 0.55 of its alpha at the edge (measured 0.49 on the drawn card);
    /// the figures are computed here, not read from the function.
    #[test]
    fn a_raised_cards_border_holds_3_to_1_against_the_page_under_its_shadow() {
        for (name, t) in Tokens::presets() {
            let border = card_raised(&t).border.color;
            let dark = 1.0 - 0.12 * 0.55;
            for (surface_name, s) in [
                ("background", t.palette.background),
                ("surface", t.palette.surface),
                ("surface_raised", t.palette.surface_raised),
            ] {
                let under =
                    to_iced_color(snora_design::Color::rgb(s.r * dark, s.g * dark, s.b * dark));
                let r = ratio(border, under);
                assert!(
                    r >= 3.0,
                    "{name}: border {r:.2}:1 against {surface_name} under the shadow"
                );
            }
        }
    }

    /// **Nothing that passes moves** (RFC-135): six of the eight presets draw the `border` role exactly; only `light` and
    /// `light_aaa`, where the shadow took it to 2.75:1, firm it toward the text.
    #[test]
    fn only_light_and_light_aaa_firm_the_raised_cards_border() {
        for (name, t) in Tokens::presets() {
            let role = to_iced_color(t.palette.border);
            let drawn = card_raised(&t).border.color;
            if name == "light" || name == "light_aaa" {
                assert!(
                    lum(drawn) < lum(role),
                    "{name}: firmed toward the (dark) text"
                );
                assert!(
                    ratio(drawn, role) < 1.2,
                    "{name}: by a small step ({:.2})",
                    ratio(drawn, role)
                );
            } else {
                assert_eq!(drawn, role, "{name}: the plain role, to the float");
            }
        }
    }
}
