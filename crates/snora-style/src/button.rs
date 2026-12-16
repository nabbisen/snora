//! Semantic button style functions for Snora Design tokens.
//!
//! Four variants are provided:
//!
//! * `primary` — filled accent button; the strongest call to action.
//! * `secondary` — outlined accent button; secondary action.
//! * `ghost` — no fill or border at rest; low-emphasis tertiary action.
//! * `danger` — filled danger/destructive button; uses `danger` / `danger_text`.
//!
//! # iced 0.14 focus limitation
//!
//! `iced::widget::button::Status` has `Active | Hovered | Pressed | Disabled`.
//! There is no `Focused` variant in iced 0.14. These functions map every
//! status iced exposes; they do **not** attempt to render a focus ring.
//! That is a documented limitation, not a bug.
//!
//! # Hovered and pressed (RFC-129)
//!
//! A hovered or pressed label is held to the palette's text level
//! ([`snora_design::Palette::text_contrast`]: 4.5:1 or 7:1) on every neutral surface, and the state
//! stays visibly different from rest. Each variant makes the shift it has always made
//! (`primary` and `danger` lighten when hovered and darken when pressed; `secondary` shifts its
//! label and border; `ghost` darkens its label when pressed), **keeps it where it holds that**, and
//! takes another from a fixed list where it does not (a hovered `primary` on `light_aaa`, for
//! example, darkens instead). The rule is one rule, shared with the chips ([`crate::chip`]).
//! **Disabled is not part of this rule, and is not exempt from reading** (RFC-151, from 0.74): it is one look for every variant:
//! no fill, `palette.border` as the edge (a ghost keeps none), a `text_muted` label, and no fade. The slash that completes it is
//! drawn by the control the style is given to, not by the style.
//!
//! # Usage
//!
//! **In an application, give these to `snora::design::control`**, which Tab reaches and Enter
//! and Space press. iced's own `button` takes no keyboard input in iced 0.14; the example below
//! uses it only because this crate sits under `snora` and cannot name `control`.
//!
//! ```rust,no_run
//! use snora_design::Tokens;
//! use snora_style::button;
//!
//! let tokens = Tokens::light();
//! let btn = iced::widget::button("Save")
//!     .style(move |_theme, status| button::primary(&tokens, status));
//! # let _: iced::widget::Button<'_, (), iced::Theme, iced::Renderer> = btn;
//! ```

use iced::{Border, Color, Shadow, widget::button};
use snora_design::Tokens;

use super::color::to_iced_color;
use super::state::{Knob, Pair, shifted};

// ---- internal helpers ----------------------------------------------------

/// A filled variant's hovered or pressed fill (RFC-129): `fill` shifted by the first candidate
/// that keeps `label` at the palette's text level on every neutral surface, `today` first.
fn fill_in_state(tokens: &Tokens, label: Color, fill: Color, today: f32) -> Color {
    let rest = Pair { label, fill };
    shifted(&tokens.palette, Knob::Fill, today, rest, rest).fill
}

/// A tinted variant's hovered or pressed look (RFC-129): `accent` at `alpha` behind the label,
/// and the label (which `secondary` also draws its border in) shifted the same way.
fn tint_in_state(tokens: &Tokens, accent: Color, alpha: f32, today: f32) -> Pair {
    let rest = Pair {
        label: accent,
        fill: Color::TRANSPARENT,
    };
    let state = Pair {
        label: accent,
        fill: Color { a: alpha, ..accent },
    };
    shifted(&tokens.palette, Knob::Label, today, rest, state)
}

/// The one look a disabled button has (RFC-151 L-1): **no fill, the palette's `border` as the edge, and a `text_muted` label**,
/// all at full strength, so it can be read. A disabled control keeps the boundary it had: `primary`, `secondary` and `danger`
/// have the edge (`edge`), and `ghost` has none. **The slash is the control's:** it draws it, beside the label, in the edge's color
/// (see `snora-interaction`'s `SlashFace`).
fn disabled(tokens: &Tokens, edge: bool) -> button::Style {
    button::Style {
        background: Some(Color::TRANSPARENT.into()),
        text_color: to_iced_color(tokens.palette.text_muted),
        border: Border {
            color: to_iced_color(tokens.palette.border),
            width: if edge { 1.0 } else { 0.0 },
            radius: border_radius(tokens),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

fn border_radius(tokens: &Tokens) -> iced::border::Radius {
    crate::sound::length(tokens.radius.md).into()
}

// ---- public style functions -----------------------------------------------

/// Filled accent button (solid `accent` background, `accent_text` foreground).
///
/// The strongest call to action on a surface; use sparingly.
#[must_use]
pub fn primary(tokens: &Tokens, status: button::Status) -> button::Style {
    let accent = to_iced_color(tokens.palette.accent);
    let text = to_iced_color(tokens.palette.accent_text);
    let radius = border_radius(tokens);

    let (bg, text_color) = match status {
        button::Status::Active => (accent, text),
        button::Status::Hovered => (fill_in_state(tokens, text, accent, 0.06), text),
        button::Status::Pressed => (fill_in_state(tokens, text, accent, -0.06), text),
        button::Status::Disabled => return disabled(tokens, true),
    };

    button::Style {
        background: Some(bg.into()),
        text_color,
        border: Border::default().rounded(radius),
        shadow: Shadow::default(),
        snap: true,
    }
}

/// Outlined accent button (transparent background, `accent`-colored border and text).
///
/// Use for secondary actions on a surface where a `primary` button is present.
#[must_use]
pub fn secondary(tokens: &Tokens, status: button::Status) -> button::Style {
    let accent = to_iced_color(tokens.palette.accent);
    let radius = border_radius(tokens);

    let (bg, text_color, border_color) = match status {
        button::Status::Active => (Color::TRANSPARENT, accent, accent),
        button::Status::Hovered => {
            let p = tint_in_state(tokens, accent, 0.08, 0.06);
            (p.fill, p.label, p.label)
        }
        button::Status::Pressed => {
            let p = tint_in_state(tokens, accent, 0.14, -0.06);
            (p.fill, p.label, p.label)
        }
        button::Status::Disabled => return disabled(tokens, true),
    };

    button::Style {
        background: Some(bg.into()),
        text_color,
        border: Border::default()
            .rounded(radius)
            .color(border_color)
            .width(1.0),
        shadow: Shadow::default(),
        snap: true,
    }
}

/// Ghost button (no fill or border at rest; subtle tint on hover/press).
///
/// Use for tertiary or low-emphasis actions.
#[must_use]
pub fn ghost(tokens: &Tokens, status: button::Status) -> button::Style {
    let accent = to_iced_color(tokens.palette.accent);
    let radius = border_radius(tokens);

    let (bg, text_color) = match status {
        button::Status::Active => (Color::TRANSPARENT, accent),
        button::Status::Hovered => {
            let p = tint_in_state(tokens, accent, 0.08, 0.0);
            (p.fill, p.label)
        }
        button::Status::Pressed => {
            let p = tint_in_state(tokens, accent, 0.14, -0.06);
            (p.fill, p.label)
        }
        button::Status::Disabled => return disabled(tokens, false),
    };

    button::Style {
        background: Some(bg.into()),
        text_color,
        border: Border::default().rounded(radius),
        shadow: Shadow::default(),
        snap: true,
    }
}

/// Filled danger/destructive button (`danger` background, `danger_text` foreground).
///
/// The `danger_text on danger` contrast pair is mandatory and is
/// verified by the `snora-design` automated contrast tests.
///
/// Reserve for irreversible actions (delete, revoke, reset).
#[must_use]
pub fn danger(tokens: &Tokens, status: button::Status) -> button::Style {
    let bg_color = to_iced_color(tokens.palette.danger);
    let text = to_iced_color(tokens.palette.danger_text);
    let radius = border_radius(tokens);

    let (bg, text_color) = match status {
        button::Status::Active => (bg_color, text),
        button::Status::Hovered => (fill_in_state(tokens, text, bg_color, 0.06), text),
        button::Status::Pressed => (fill_in_state(tokens, text, bg_color, -0.06), text),
        button::Status::Disabled => return disabled(tokens, true),
    };

    button::Style {
        background: Some(bg.into()),
        text_color,
        border: Border::default().rounded(radius),
        shadow: Shadow::default(),
        snap: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use snora_design::Tokens;

    fn all_statuses() -> [button::Status; 4] {
        [
            button::Status::Active,
            button::Status::Hovered,
            button::Status::Pressed,
            button::Status::Disabled,
        ]
    }

    #[test]
    fn primary_returns_valid_style_for_all_statuses() {
        let t = Tokens::light();
        for s in all_statuses() {
            let style = primary(&t, s);
            assert!(
                style.background.is_some(),
                "primary {s:?}: background must be set"
            );
        }
    }

    #[test]
    fn secondary_active_has_transparent_background() {
        let t = Tokens::dark();
        let style = secondary(&t, button::Status::Active);
        // Secondary at rest is outline-only; background fully transparent.
        assert!(
            matches!(style.background, Some(iced::Background::Color(c)) if c.a < 0.01),
            "secondary active should be transparent, got {:?}",
            style.background
        );
    }

    #[test]
    fn ghost_active_has_transparent_background() {
        let t = Tokens::high_contrast_light();
        let style = ghost(&t, button::Status::Active);
        assert!(
            matches!(style.background, Some(iced::Background::Color(c)) if c.a < 0.01),
            "ghost active should be transparent"
        );
    }

    /// **`danger` paints `danger_text` on `danger`** (the 0.63 audit's B-016; 0.68 tranche 1). This replaces
    /// `danger_all_statuses_compile_and_produce_background`, which asked only that a background exist: a `danger` that drew
    /// `text_primary` on it, or the `primary` fill, passed. Per preset, with the expected colors **read from the palette
    /// roles written out here**, not from the style's own helpers: at rest the fill is exactly `palette.danger` and the label
    /// exactly `palette.danger_text`; hovered and pressed move the **fill** (it differs from rest) and keep the label exactly
    /// `danger_text`. (Disabled is held by `a_disabled_button_..` below.)
    #[test]
    fn danger_paints_danger_text_on_danger_in_every_state_and_preset() {
        let rgba = |c: snora_design::Color| iced::Color::from_rgba(c.r, c.g, c.b, c.a);
        for (name, t) in Tokens::presets() {
            let (danger_fill, danger_text) = (rgba(t.palette.danger), rgba(t.palette.danger_text));
            let fill_of = |s: &button::Style| match s.background {
                Some(iced::Background::Color(c)) => c,
                other => panic!("{name}: danger's background is {other:?}, not a color"),
            };
            let active = danger(&t, button::Status::Active);
            assert_eq!(
                fill_of(&active),
                danger_fill,
                "{name}: danger at rest is not `palette.danger`"
            );
            assert_eq!(
                active.text_color, danger_text,
                "{name}: danger at rest is not `palette.danger_text`"
            );
            for status in [button::Status::Hovered, button::Status::Pressed] {
                let style = danger(&t, status);
                assert_eq!(
                    style.text_color, danger_text,
                    "{name} {status:?}: the label is not `palette.danger_text`"
                );
                assert_ne!(
                    fill_of(&style),
                    danger_fill,
                    "{name} {status:?}: the fill did not move from rest"
                );
            }
        }
    }

    /// **Each variant at rest is drawn in the roles its doc names**, in every preset (the register's V2-083, V2-086, V2-087,
    /// V2-088; `danger` is held by `danger_paints_danger_text_on_danger_in_every_state_and_preset`). The expected colors are
    /// **the palette roles, converted here**, not the style's own helpers:
    ///
    /// * `primary`: the fill is `accent` and the label `accent_text`, with no border;
    /// * `secondary`: a transparent fill, and the label and a 1 px border both `accent`;
    /// * `ghost`: a transparent fill, no border (width 0), and the label `accent`; **hovered and pressed, a tint of `accent` at
    ///   alpha 0.08 and 0.14** behind the label ("a subtle tint": the alpha is the part that can be checked).
    ///
    /// **What it does not hold:** the hovered and pressed *labels* and fills of `primary` and `secondary`, which RFC-129's rule
    /// moves by a search (`state/tests.rs` holds the rule), and `ghost`'s hovered and pressed label, which the same rule may shift.
    #[test]
    fn each_variant_at_rest_is_drawn_in_its_named_roles_in_every_preset() {
        let rgba = |c: snora_design::Color| iced::Color::from_rgba(c.r, c.g, c.b, c.a);
        let fill_of = |name: &str, what: &str, s: &button::Style| match s.background {
            Some(iced::Background::Color(c)) => c,
            other => panic!("{name}: {what}'s background is {other:?}, not a color"),
        };
        let mut checked = 0;
        for (name, t) in Tokens::presets() {
            let (accent, accent_text) = (rgba(t.palette.accent), rgba(t.palette.accent_text));

            let p = primary(&t, button::Status::Active);
            assert_eq!(
                fill_of(name, "primary", &p),
                accent,
                "{name}: primary's fill is not `accent`"
            );
            assert_eq!(
                p.text_color, accent_text,
                "{name}: primary's label is not `accent_text`"
            );
            assert_eq!(p.border.width, 0.0, "{name}: primary draws a border");

            let s = secondary(&t, button::Status::Active);
            assert_eq!(
                fill_of(name, "secondary", &s).a,
                0.0,
                "{name}: secondary's fill is not transparent"
            );
            assert_eq!(
                s.text_color, accent,
                "{name}: secondary's label is not `accent`"
            );
            assert_eq!(
                s.border.color, accent,
                "{name}: secondary's border is not `accent`"
            );
            assert_eq!(
                s.border.width, 1.0,
                "{name}: secondary's border is not 1 px"
            );

            let g = ghost(&t, button::Status::Active);
            assert_eq!(
                fill_of(name, "ghost", &g).a,
                0.0,
                "{name}: ghost's fill is not transparent"
            );
            assert_eq!(
                g.text_color, accent,
                "{name}: ghost's label is not `accent`"
            );
            assert_eq!(g.border.width, 0.0, "{name}: ghost draws a border at rest");
            for (status, alpha) in [
                (button::Status::Hovered, 0.08),
                (button::Status::Pressed, 0.14),
            ] {
                let tint = fill_of(name, "ghost", &ghost(&t, status));
                assert_eq!(
                    [tint.r, tint.g, tint.b],
                    [accent.r, accent.g, accent.b],
                    "{name} {status:?}: ghost's tint is not `accent`"
                );
                assert!(
                    (tint.a - alpha).abs() < 1e-6,
                    "{name} {status:?}: ghost's tint is at alpha {}, not {alpha}",
                    tint.a
                );
            }
            checked += 1;
        }
        assert!(checked >= 8, "only {checked} presets");
    }

    /// The palette roles a disabled button is drawn in, converted here (not the style's own helpers).
    fn disabled_roles(t: &Tokens) -> (iced::Color, iced::Color) {
        let rgba = |c: snora_design::Color| iced::Color::from_rgba(c.r, c.g, c.b, c.a);
        (rgba(t.palette.border), rgba(t.palette.text_muted))
    }

    fn fill_alpha(s: &button::Style) -> f32 {
        match s.background {
            Some(iced::Background::Color(c)) => c.a,
            None => 0.0,
            other => panic!("a background that is not a color: {other:?}"),
        }
    }

    /// **A disabled `primary`, `secondary` and `danger` draw one look: no fill, the palette's `border` as a 1 px edge, and a
    /// `text_muted` label** (RFC-151 L-1: "a disabled control keeps the boundary it had", and `primary` and `danger` turn their
    /// fill into the edge). Per preset, the expected colors are the palette roles written out here, exactly (alpha included).
    ///
    /// **What it does not hold:** that the label and edge are *readable* (4.5:1 and 3:1: the drawn sweeps hold that, from
    /// pixels), nor the slash, which the control draws.
    #[test]
    fn a_disabled_primary_secondary_and_danger_are_one_look_with_no_fill_a_border_edge_and_a_muted_label()
     {
        type Variant = fn(&Tokens, button::Status) -> button::Style;
        let variants: [(&str, Variant); 3] = [
            ("primary", primary),
            ("secondary", secondary),
            ("danger", danger),
        ];
        let mut checked = 0;
        for (name, t) in Tokens::presets() {
            let (border, muted) = disabled_roles(&t);
            for (variant, style) in variants {
                let off = style(&t, button::Status::Disabled);
                assert_eq!(
                    fill_alpha(&off),
                    0.0,
                    "{name} {variant}: a disabled button has a fill"
                );
                assert_eq!(
                    off.border.color, border,
                    "{name} {variant}: the edge is not `palette.border`"
                );
                assert_eq!(
                    off.border.width, 1.0,
                    "{name} {variant}: the edge is not 1 px"
                );
                assert_eq!(
                    off.text_color, muted,
                    "{name} {variant}: the label is not `text_muted`"
                );
                checked += 1;
            }
        }
        assert!(checked >= 24, "only {checked} cells");
    }

    /// **A disabled `ghost` keeps no edge**: a muted word and the slash, so a disabled ghost is never louder than an enabled
    /// one (RFC-151 L-1). No fill, no border (width 0), and a `text_muted` label.
    ///
    /// **What it does not hold:** the slash (the control draws it).
    #[test]
    fn a_disabled_ghost_has_no_fill_no_edge_and_a_muted_label() {
        for (name, t) in Tokens::presets() {
            let (_, muted) = disabled_roles(&t);
            let off = ghost(&t, button::Status::Disabled);
            assert_eq!(fill_alpha(&off), 0.0, "{name}: a disabled ghost has a fill");
            assert_eq!(
                off.border.width, 0.0,
                "{name}: a disabled ghost draws an edge"
            );
            assert_eq!(
                off.text_color, muted,
                "{name}: the label is not `text_muted`"
            );
        }
    }

    /// **A disabled button is not faded**: every color it draws is at full alpha (the 0.45 factor, `disabled_alpha`, is gone,
    /// RFC-151 L-1). A fill, where there is one, is transparent outright, not translucent.
    #[test]
    fn a_disabled_button_is_not_faded() {
        type Variant = fn(&Tokens, button::Status) -> button::Style;
        let variants: [(&str, Variant); 4] = [
            ("primary", primary),
            ("secondary", secondary),
            ("ghost", ghost),
            ("danger", danger),
        ];
        for (name, t) in Tokens::presets() {
            for (variant, style) in variants {
                let off = style(&t, button::Status::Disabled);
                assert_eq!(
                    off.text_color.a, 1.0,
                    "{name} {variant}: the label is faded"
                );
                assert!(
                    off.border.width == 0.0 || off.border.color.a == 1.0,
                    "{name} {variant}: the edge is faded"
                );
                let fill = fill_alpha(&off);
                assert!(
                    fill == 0.0 || fill == 1.0,
                    "{name} {variant}: the fill is translucent ({fill})"
                );
            }
        }
    }

    #[test]
    fn all_variants_use_all_presets() {
        // RFC-118: every preset, from the one public source.
        for (_name, tokens) in Tokens::presets() {
            for status in all_statuses() {
                let _ = primary(&tokens, status);
                let _ = secondary(&tokens, status);
                let _ = ghost(&tokens, status);
                let _ = danger(&tokens, status);
            }
        }
    }
}
