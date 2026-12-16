//! Tests for the chip style functions (RFC-032, M-4 contrast fix; moved here from `snora-widgets`,
//! RFC-129 Q-5).
//!
//! Contrast requirement: selected chip text over its composited background must meet WCAG AA
//! (≥4.5:1) for every status that is not `Disabled`; a disabled chip's label is read in the drawn sweeps (RFC-151). The
//! exact sweep of both chips at each preset's own level, hovered and pressed, and their visible
//! step from rest, is `state/tests.rs`, which holds every button and chip to one table.

use super::*;
use iced::widget::button::Status;
use snora_design::{Tokens, contrast};

fn all_statuses() -> [Status; 4] {
    [
        Status::Active,
        Status::Hovered,
        Status::Pressed,
        Status::Disabled,
    ]
}

#[test]
fn selected_all_statuses_all_presets() {
    for (_, t) in Tokens::presets() {
        for s in all_statuses() {
            let style = selected(&t, s);
            assert!(
                style.background.is_some(),
                "selected {s:?}: background must be set"
            );
        }
    }
}

#[test]
fn unselected_all_statuses_all_presets() {
    for (_, t) in Tokens::presets() {
        for s in all_statuses() {
            let style = unselected(&t, s);
            assert!(
                style.background.is_some(),
                "unselected {s:?}: background must be set"
            );
        }
    }
}

#[test]
fn selected_active_uses_accent_text_foreground() {
    // M-4: solid accent bg → accent_text foreground (not accent itself).
    for (_, t) in Tokens::presets() {
        let style = selected(&t, Status::Active);
        let expected = to_iced_color(t.palette.accent_text);
        assert_eq!(
            style.text_color, expected,
            "selected active must use accent_text for contrast"
        );
    }
}

/// Verifies that accent_text over the active (solid accent) background meets WCAG AA (≥4.5:1) for
/// every built-in preset.
///
/// Verifies: M-4 (chip selected contrast fix).
#[test]
fn chip_selected_text_over_accent_background_meets_aa_all_presets() {
    const AA: f32 = 4.5;
    for (name, t) in Tokens::presets() {
        let ratio = contrast::contrast_ratio(t.palette.accent_text, t.palette.accent);
        assert!(
            ratio >= AA,
            "{name}: accent_text/accent contrast {ratio:.2} < {AA} (WCAG AA)"
        );
    }
}

/// Verifies that the **hovered and pressed fills the chip draws** still yield passing contrast
/// against `accent_text`.
///
/// RFC-129: this test used to replicate the fixed darkening (`accent - 0.06` and `- 0.12`) and
/// check the replica, which is a model of the code and no longer what it draws (the shift is now
/// chosen per preset so the label holds its level). It reads the real style function instead. The
/// fill is opaque, so no compositing is needed. The floor here is AA for every preset; the
/// preset's own level (AAA on four of them) is held by `state/tests.rs`.
///
/// Verifies: M-4 (chip selected contrast — hover/pressed states).
#[test]
fn chip_selected_text_hover_pressed_meets_aa_all_presets() {
    const AA: f32 = 4.5;
    for (name, t) in Tokens::presets() {
        let accent_text = t.palette.accent_text;
        for (state, status) in [("hover", Status::Hovered), ("pressed", Status::Pressed)] {
            let style = selected(&t, status);
            let Some(iced::Background::Color(fill)) = style.background else {
                panic!("{name}: the selected chip's {state} fill is not a color");
            };
            let fill = snora_design::Color::rgb(fill.r, fill.g, fill.b);
            let ratio = contrast::contrast_ratio(accent_text, fill);
            assert!(
                ratio >= AA,
                "{name}: accent_text/{state} fill {ratio:.2} < {AA} (WCAG AA)"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Disabled treatment (RFC-151 L-1; it was RFC-106 Q-2's fade until 0.74)
// ---------------------------------------------------------------------------

fn rgba(c: snora_design::Color) -> iced::Color {
    iced::Color::from_rgba(c.r, c.g, c.b, c.a)
}

fn fill_of(name: &str, s: &iced::widget::button::Style) -> iced::Color {
    match s.background {
        Some(iced::Background::Color(c)) => c,
        other => panic!("{name}: a background that is not a color: {other:?}"),
    }
}

/// **A disabled unselected chip has no fill, the palette's `border` as its edge and a `text_muted` label** (RFC-151 L-1: an
/// unselected chip is "off", and "off" is empty). The expected colors are the palette roles written out here, exactly,
/// alpha included, in every preset.
///
/// **What it does not hold:** that the label and edge are readable (the drawn sweeps hold the levels, from pixels), nor the slash.
#[test]
fn a_disabled_unselected_chip_has_no_fill_a_border_edge_and_a_muted_label() {
    for (name, t) in Tokens::presets() {
        let off = unselected(&t, Status::Disabled);
        assert_eq!(
            fill_of(name, &off).a,
            0.0,
            "{name}: a disabled unselected chip has a fill"
        );
        assert_eq!(
            off.border.color,
            rgba(t.palette.border),
            "{name}: the edge is not `palette.border`"
        );
        assert_eq!(off.border.width, 1.0, "{name}: the edge is not 1 px");
        assert_eq!(
            off.text_color,
            rgba(t.palette.text_muted),
            "{name}: the label is not `text_muted`"
        );
    }
}

/// **A disabled selected chip keeps a muted fill, with the page's color on it** (RFC-151 L-1: for a chip, as for a checkbox, the
/// fill means "on"): the fill is `text_muted` and the label is `palette.background`, exactly, in every preset. This is what tells a
/// disabled selected chip from a disabled unselected one (`a_disabled_unselected_chip_..`), by shape and not only by color.
#[test]
fn a_disabled_selected_chip_keeps_a_muted_fill_with_the_pages_color_on_it() {
    for (name, t) in Tokens::presets() {
        let off = selected(&t, Status::Disabled);
        assert_eq!(
            fill_of(name, &off),
            rgba(t.palette.text_muted),
            "{name}: the fill is not `text_muted`"
        );
        assert_eq!(
            off.text_color,
            rgba(t.palette.background),
            "{name}: the label is not the page's color"
        );
        assert_ne!(
            fill_of(name, &off),
            fill_of(name, &unselected(&t, Status::Disabled)),
            "{name}: a disabled selected chip has the fill of a disabled unselected one"
        );
    }
}

/// **A disabled chip is not faded, and keeps the shape it had**: every color is at full strength (a fill, where it has one, is
/// opaque, and otherwise transparent outright), and the edge is 1 px with the pill's radius, as enabled.
#[test]
fn a_disabled_chip_is_not_faded_and_keeps_its_shape() {
    for (name, t) in Tokens::presets() {
        for (state, on, off) in [
            (
                "selected",
                selected(&t, Status::Active),
                selected(&t, Status::Disabled),
            ),
            (
                "unselected",
                unselected(&t, Status::Active),
                unselected(&t, Status::Disabled),
            ),
        ] {
            assert_eq!(off.text_color.a, 1.0, "{name}/{state}: the label is faded");
            assert_eq!(off.border.color.a, 1.0, "{name}/{state}: the edge is faded");
            let fill = fill_of(name, &off).a;
            assert!(
                fill == 0.0 || fill == 1.0,
                "{name}/{state}: the fill is translucent ({fill})"
            );
            assert_eq!(
                off.border.width, on.border.width,
                "{name}/{state}: the edge's width moved"
            );
            assert_eq!(
                off.border.radius, on.border.radius,
                "{name}/{state}: the radius moved"
            );
        }
    }
}

// ---- the tag (RFC-141) -----------------------------------------------------------------------------------------------------

/// **A tag is an unselected chip at rest**, field for field, in every preset: the label color, the fill, the border and
/// the rest. It cannot drift, and it is never the selected chip's fill.
#[test]
fn a_tag_is_an_unselected_chip_at_rest_in_every_preset() {
    for (name, t) in Tokens::presets() {
        let rest = unselected(&t, Status::Active);
        let tag = tag(&t);
        assert_eq!(tag.text_color, Some(rest.text_color), "{name}: label color");
        assert_eq!(tag.background, rest.background, "{name}: fill");
        assert_eq!(tag.border, rest.border, "{name}: border");
        assert_eq!(tag.shadow, rest.shadow, "{name}: shadow");
        assert_ne!(
            tag.background,
            selected(&t, Status::Active).background,
            "{name}: a tag must not be drawn with the selected chip's fill"
        );
    }
}

/// **The tag is not drawn disabled**: its label is `text_secondary`, not the `text_muted` a disabled chip's is (the recipe's
/// read-only chip once was drawn faded, 1.52 to 1.97:1).
#[test]
fn a_tag_is_not_drawn_disabled() {
    for (name, t) in Tokens::presets() {
        let tag = tag(&t);
        let disabled = unselected(&t, Status::Disabled);
        assert_ne!(tag.text_color, Some(disabled.text_color), "{name}: label");
        assert_eq!(
            tag.text_color.map(|c| c.a),
            Some(1.0),
            "{name}: the label is opaque"
        );
    }
}

/// **Both chips at rest are drawn in the roles their docs name**, in every preset (the register's V2-091, V2-092). The
/// expected colors are **the palette roles, converted here**, not read through `to_iced_color`:
///
/// * `selected`: the fill is `accent` and the label `accent_text` (`selected_active_uses_accent_text_foreground` holds the
///   label alone, and the facade test compares the drawn fill with the style's own, not with the palette);
/// * `unselected`: the fill is `surface`, the label `text_secondary`, and a 1 px border in `border`.
///
/// **What it does not hold:** hovered and pressed, which RFC-129's rule moves by a search (`state/tests.rs`), and the radius.
#[test]
fn both_chips_at_rest_are_drawn_in_their_named_roles_in_every_preset() {
    let rgba = |c: snora_design::Color| iced::Color::from_rgba(c.r, c.g, c.b, c.a);
    let fill_of = |name: &str, s: &button::Style| match s.background {
        Some(iced::Background::Color(c)) => c,
        other => panic!("{name}: a chip's background is {other:?}, not a color"),
    };
    let mut checked = 0;
    for (name, t) in Tokens::presets() {
        let on = selected(&t, Status::Active);
        assert_eq!(
            fill_of(name, &on),
            rgba(t.palette.accent),
            "{name}: a selected chip's fill is not `accent`"
        );
        assert_eq!(
            on.text_color,
            rgba(t.palette.accent_text),
            "{name}: a selected chip's label is not `accent_text`"
        );

        let off = unselected(&t, Status::Active);
        assert_eq!(
            fill_of(name, &off),
            rgba(t.palette.surface),
            "{name}: an unselected chip's fill is not `surface`"
        );
        assert_eq!(
            off.text_color,
            rgba(t.palette.text_secondary),
            "{name}: an unselected chip's label is not `text_secondary`"
        );
        assert_eq!(
            off.border.color,
            rgba(t.palette.border),
            "{name}: an unselected chip's border is not `border`"
        );
        assert_eq!(
            off.border.width, 1.0,
            "{name}: an unselected chip's border is not 1 px"
        );
        checked += 1;
    }
    assert!(checked >= 8, "only {checked} presets");
}
