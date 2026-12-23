//! `snora::design::control` as a `snora::design::button` variant (the 0.62 audit: B-3, O-027).
//!
//! `overlays.md` said that `design::control` with a button variant's style "looks identical" to the
//! button. It does not, as written: `design::button::*` draw their label at the **label size**
//! (`Tokens::typography.label.size`, 14 px in the stock presets) and `text("Save")` is drawn at
//! iced's default (16 px), so the control is 4.3 × 2.6 px larger. **The padding is not the
//! difference**: both are `[5, 10]`, `iced::widget::button`'s own default, which is what the
//! button helpers set and what `design::control` starts from. With the label at that size the two
//! draw the same frames, in every variant and every state; this file asserts both halves.
//!
//! **Every preset this target runs** (`common::par::presets()`; light and dark only until tranche 4), and **`link` as a fifth
//! variant** (tranche 4, P28): a link is a `design::control` carrying snora's own underlined label, styled `ghost`, so it draws
//! as the ghost control does but for the underline's rows.
//!
//! Renderer follows `ICED_TEST_BACKEND` (default tiny-skia); wgpu needs `--test-threads=1`.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::removal::Rig;
use iced::Element;
use iced::widget::text;
use snora::design::Tokens;
use snora::design::style::button as variant;

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Press,
}

type Make = fn(&'static Tokens, Option<f32>) -> Element<'static, Msg>;

/// `design::control` carrying `text("Save")`, at `size` if given, styled as a button variant.
fn control_as(
    t: &'static Tokens,
    size: Option<f32>,
    style: fn(&Tokens, iced::widget::button::Status) -> iced::widget::button::Style,
    alone: bool,
) -> Element<'static, Msg> {
    let label = match size {
        Some(size) => text("Save").size(size),
        None => text("Save"),
    };
    let control = snora::design::control(t, label, snora::LayoutDirection::Ltr)
        .on_press(Msg::Press)
        .style(move |_theme, status| style(t, status));
    // A link keeps no room for the slash (it cannot be disabled), so the ghost it is held against keeps none either (RFC-151).
    if alone {
        control.mark_alone().into()
    } else {
        control.into()
    }
}

/// The five variants: each button, and the `design::control` that should draw as it. `link`'s control is the `ghost` one: the
/// link differs from it by its underline alone (the last field: `true` where the two frames may differ on the underline's rows).
fn variants() -> [(&'static str, Make, Make, bool); 5] {
    [
        (
            "primary",
            |t, _| snora::design::button::primary(t, "Save", Msg::Press).into(),
            |t, size| control_as(t, size, variant::primary, false),
            false,
        ),
        (
            "secondary",
            |t, _| snora::design::button::secondary(t, "Save", Msg::Press).into(),
            |t, size| control_as(t, size, variant::secondary, false),
            false,
        ),
        (
            "ghost",
            |t, _| snora::design::button::ghost(t, "Save", Msg::Press).into(),
            |t, size| control_as(t, size, variant::ghost, false),
            false,
        ),
        (
            "danger",
            |t, _| snora::design::button::danger(t, "Save", Msg::Press).into(),
            |t, size| control_as(t, size, variant::danger, false),
            false,
        ),
        (
            "link",
            |t, _| snora::design::button::link(t, "Save", Msg::Press).into(),
            |t, size| control_as(t, size, variant::ghost, true),
            true,
        ),
    ]
}

/// The frames of one element: idle, hovered, pressed (button down, not released), focused. Each
/// state is its own interface, so one never leaks into the next. Drawn in the preset's own theme
/// (`design::theme`), so the page is the preset's background: on `Theme::Light`'s white page a dark
/// preset's light focus ring would draw nothing visible (tranche 4 found that, with every preset).
fn frames(make: Make, t: &'static Tokens, size: Option<f32>) -> [(&'static str, Vec<u8>); 4] {
    let theme = snora::design::theme(t);
    let mut idle = Rig::new(make(t, size));
    let centre = idle.targets()[0].bounds.center();
    let a = idle.frame_scaled(&theme, 1.0);

    let mut hover = Rig::new(make(t, size));
    hover.point_at(Some(centre));
    hover.redraw();
    let b = hover.frame_scaled(&theme, 1.0);

    let mut press = Rig::new(make(t, size));
    press.point_at(Some(centre));
    press.left_button(true);
    press.redraw();
    let c = press.frame_scaled(&theme, 1.0);

    let mut focus = Rig::new(make(t, size));
    focus.focus_at(0);
    focus.redraw();
    let d = focus.frame_scaled(&theme, 1.0);

    [("idle", a), ("hovered", b), ("pressed", c), ("focused", d)]
}

fn differing(a: &[u8], b: &[u8]) -> usize {
    a.len().abs_diff(b.len()) + a.iter().zip(b).filter(|(x, y)| x != y).count()
}

/// Every preset this target runs on this renderer (`common::par::presets()`), leaked for the `'static` elements.
fn presets() -> Vec<(&'static str, &'static Tokens)> {
    common::par::presets()
        .into_iter()
        .map(|(name, t)| (name, &*Box::leak(Box::new(t))))
        .collect()
}

/// The rows (of an 800-wide frame at scale 1) where two frames differ, in order.
fn rows_differing(a: &[u8], b: &[u8]) -> Vec<usize> {
    let row = 800 * 4;
    assert_eq!(a.len(), b.len(), "two frames of one size");
    (0..a.len() / row)
        .filter(|y| a[y * row..(y + 1) * row] != b[y * row..(y + 1) * row])
        .collect()
}

/// **The five variants, on every preset** (P28: V2-066, V2-047): each button draws the same frames, idle, hovered, pressed and
/// focused, as `design::control` with that variant's style and the label at the label size. **`link` against the `ghost`
/// control: the frames differ on the underline's rows, one run of `u` rows (scale 1), and nowhere else.**
///
/// **What it would not catch:** a link's underline of the right thickness in the wrong row (`link.rs`'s P27 holds the row).
#[test]
fn a_control_whose_label_is_at_the_label_size_draws_the_same_frames_as_the_button_in_every_variant()
{
    let mut unequal = Vec::new();
    for (preset, t) in presets() {
        let label = t.typography.label.size;
        // The underline, written from the rule: 1/16 em of the label, rounded half up, never under 1 (scale 1: rows).
        let underline = (label / 16.0 + 0.5).floor().max(1.0) as usize;
        for (name, button, control, underlined) in variants() {
            let want = frames(button, t, None);
            let got = frames(control, t, Some(label));
            // Premise: the states are told apart, so equality is not four copies of one frame.
            assert!(
                differing(&want[0].1, &want[1].1) > 0,
                "{preset} {name}: hovering changes nothing, so the comparison could not tell it"
            );
            // **Pressed against hovered** (RFC-151 Unit 2): the pressed ring tells the two apart on every preset. Until then this
            // compared pressed with **rest**, on purpose: on `light_aaa` (primary, danger) and `dark_aaa` (danger) the shift that
            // holds 7:1 made pressed the same color as hovered, so the two frames could not differ, and the book promised only that
            // every state differs from rest (`buttons.md`, RFC-129). The ring makes the stronger statement true.
            assert!(
                differing(&want[1].1, &want[2].1) > 0,
                "{preset} {name}: pressing draws nothing that hovering did not"
            );
            assert!(
                differing(&want[0].1, &want[2].1) > 0,
                "{preset} {name}: pressing draws nothing"
            );
            assert!(
                differing(&want[0].1, &want[3].1) > 0,
                "{preset} {name}: focusing draws nothing"
            );
            for ((state, w), (_, g)) in want.iter().zip(&got) {
                if underlined && *state == "pressed" {
                    // **A pressed link and a pressed ghost control differ in the ring's place, on purpose** (RFC-151 Unit 2: a
                    // link's padding is under 4.5 px, so its ring is 1 px inside; the ghost control's is 3 px), and the link's
                    // underline sits in the band the link's ring is drawn in. So this state is compared **inside** the ring's
                    // band: the label's own pixels must be equal. The underline is read by the other three states, where the
                    // frames differ on its rows alone, and the ring's place by `pressed_ring.rs`.
                    let b = Rig::new(control(t, Some(label))).targets()[0].bounds;
                    let (x0, x1) = ((b.x + 6.0) as usize, (b.x + b.width - 6.0) as usize);
                    let (y0, y1) = ((b.y + 6.0) as usize, (b.y + b.height - 6.0) as usize);
                    let differ = (y0..y1)
                        .flat_map(|y| (x0..x1).map(move |x| (x, y)))
                        .filter(|(x, y)| {
                            let i = (y * 800 + x) * 4;
                            w[i..i + 4] != g[i..i + 4]
                        })
                        .count();
                    if differ != 0 {
                        unequal.push(format!(
                            "{preset} {name} {state}: {differ} pixels inside the ring's band differ between the link and the ghost control"
                        ));
                    }
                    continue;
                }
                if underlined {
                    // A link: the frames differ on the underline's rows, one run of them, and nowhere else.
                    let rows = rows_differing(w, g);
                    let one_run = rows.windows(2).all(|r| r[1] == r[0] + 1);
                    if rows.len() != underline || !one_run {
                        unequal.push(format!(
                            "{preset} {name} {state}: the frames differ on rows {rows:?}; the underline's {underline} only \
                             were expected"
                        ));
                    }
                    continue;
                }
                let n = differing(w, g);
                if n != 0 {
                    unequal.push(format!("{preset} {name} {state}: {n} bytes differ"));
                }
            }
        }
    }
    assert!(unequal.is_empty(), "{}", unequal.join("\n"));
}

#[test]
fn a_control_left_at_the_default_text_size_is_not_the_button_which_is_what_the_book_said_it_was() {
    // 14 px against 16: the button helpers set the label size, `text("Save")` does not.
    for (preset, t) in presets() {
        for (name, button, control, _) in variants() {
            let button_box = Rig::new(button(t, None)).targets()[0].bounds;
            let control_box = Rig::new(control(t, None)).targets()[0].bounds;
            assert!(
                control_box.width > button_box.width && control_box.height > button_box.height,
                "{preset} {name}: {control_box:?} vs {button_box:?}"
            );
        }
    }
}

#[test]
fn the_padding_is_the_same_so_it_is_not_what_differs() {
    // With the label at the same size the boxes are the same size: the padding cannot differ.
    for (preset, t) in presets() {
        let label = t.typography.label.size;
        for (name, button, control, _) in variants() {
            let a = Rig::new(button(t, None)).targets()[0].bounds;
            let b = Rig::new(control(t, Some(label))).targets()[0].bounds;
            assert_eq!((a.width, a.height), (b.width, b.height), "{preset} {name}");
        }
    }
}

/// **P29 (V2-065): a `design::control` with no `.style` draws as `ghost`, from its frames.** `design::control(t, text("Save")
/// .size(label))` with no style, against the same control with `.style(ghost)`: idle, hovered, pressed and focused frames
/// **byte-identical**, on every preset this target runs. Premise: a `primary` control's frames differ from the ghost's, so
/// "identical" is not "the style is never drawn". `control.rs`'s `the_design_default_is_ghost_and_style_replaces_it` reads the
/// stored style function; this reads what is drawn.
///
/// **What it would not catch:** a default that draws as ghost in these four states and not in another (there is no other
/// state a control draws).
#[test]
fn a_design_control_with_no_style_draws_as_ghost() {
    let mut unequal = Vec::new();
    for (preset, t) in presets() {
        let label = t.typography.label.size;
        let unstyled: Make = |t, size| {
            snora::design::control(
                t,
                text("Save").size(size.expect("a size")),
                snora::LayoutDirection::Ltr,
            )
            .on_press(Msg::Press)
            .into()
        };
        let ghost: Make = |t, size| control_as(t, size, variant::ghost, false);
        let primary: Make = |t, size| control_as(t, size, variant::primary, false);
        let want = frames(ghost, t, Some(label));
        let got = frames(unstyled, t, Some(label));
        let other = frames(primary, t, Some(label));
        assert!(
            differing(&want[0].1, &other[0].1) > 0,
            "{preset}: ghost and primary draw the same, so equality with ghost could not tell"
        );
        for ((state, w), (_, g)) in want.iter().zip(&got) {
            let n = differing(w, g);
            if n != 0 {
                unequal.push(format!(
                    "{preset} {state}: the unstyled control differs from ghost in {n} bytes"
                ));
            }
        }
    }
    assert!(unequal.is_empty(), "{}", unequal.join("\n"));
}
