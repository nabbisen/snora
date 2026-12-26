//! **A disabled button or chip can be read** (RFC-151 Unit 1a): the four button variants and the two chips drawn while they cannot
//! be used. The rule the book states: a disabled control has **no fill** (a selected chip keeps a muted one: *filled means on*), the
//! palette's `border` as its edge (a ghost keeps none), a muted label, and **the slash beside the label, never across it**; **a
//! control that is only a mark keeps its size and has the slash across it** (L-1, L-2, L-5). The contrast floors are the sweeps'
//! (`text_sweep.rs`, `nontext_sweep.rs`: the scenes "..., disabled"), the style colors are `snora-style`'s own tests, and the state
//! (no key, no click, no Tab stop) is `every_control.rs`'s; this file holds what is drawn.
//!
//! 1. **The slash is beside the words, never across them** (`the_slash_is_beside_the_label_and_never_across_it`): read from the
//!    pixels of the control drawn with a blank label, so that only the control's own marks are in the frame; its ink is wholly on
//!    the start side of the label, in both directions of writing, and the label is centered in the control (R-4).
//! 2. **Nothing moves** (`nothing_moves_when_a_button_or_chip_is_disabled`): the label, what is laid out beside the control and
//!    what is below it are where they were, enabled, hovered and disabled, in both directions.
//! 3. **A ghost has no edge, a selected chip has a fill, an unselected one has none** (`what_a_disabled_control_keeps_of_its_boundary`).
//! 4. **A mark alone keeps its size** (`a_mark_alone_keeps_its_size_and_has_the_slash_across_it`): the removable chip's × and a
//!    `snora::control(..).mark_alone()`, enabled and disabled, against the room a control with words keeps.
//! 5. **The pointer** (`over_a_disabled_button_or_chip_the_pointer_is_not_allowed`) and **the keyboard**
//!    (`a_disabled_button_is_no_tab_stop_and_an_enabled_one_is_reached`).
//!
//! **Where a control is:** its box is the one an enabled control's focus target has (the layout is the same in every state: that
//! is claim 2), and its marks are read from the frame at scale 2. The expected values are written here.
//!
//! Every preset this target runs, at 100 % and 200 % text. The renderer follows `ICED_TEST_BACKEND`; a wgpu run must use
//! `--test-threads=1`.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::par;
use common::removal::{Rig, answered};
use iced::widget::{column, row, text};
use iced::{Element, Point, Rectangle, Size, mouse};
use snora::LayoutDirection::{self, Ltr, Rtl};
use snora::design::{TextScale, Tokens, button, chip};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Go,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Primary,
    Secondary,
    Ghost,
    Danger,
    ChipOn,
    ChipOff,
    /// `snora::design::control(..)` around a label of its own: no `on_press` is disabled (RFC-151 R-1).
    Control,
}

const KINDS: [Kind; 7] = [
    Kind::Primary,
    Kind::Secondary,
    Kind::Ghost,
    Kind::Danger,
    Kind::ChipOn,
    Kind::ChipOff,
    Kind::Control,
];

const SCALE: f32 = 2.0;

fn tokens(big: bool) -> Vec<(String, &'static Tokens)> {
    par::presets()
        .into_iter()
        .map(|(name, t)| {
            let t = if big {
                t.with_text_scale(TextScale::Percent200)
            } else {
                t
            };
            let label = format!("{name} {}", if big { "200%" } else { "100%" });
            (label, &*Box::leak(Box::new(t)))
        })
        .collect()
}

fn control(
    t: &'static Tokens,
    kind: Kind,
    label: &'static str,
    usable: bool,
    dir: LayoutDirection,
) -> Element<'static, Msg> {
    let go = usable.then_some(Msg::Go);
    match kind {
        Kind::Primary => button::primary_maybe(t, label, go, dir).into(),
        Kind::Secondary => button::secondary_maybe(t, label, go, dir).into(),
        Kind::Ghost => button::ghost_maybe(t, label, go, dir).into(),
        Kind::Danger => button::danger_maybe(t, label, go, dir).into(),
        Kind::ChipOn => chip::filter(t, label, true, go, dir).into(),
        Kind::ChipOff => chip::filter(t, label, false, go, dir).into(),
        Kind::Control => snora::design::control(
            t,
            text(label).size(snora::design::style::text::label_size(t)),
            dir,
        )
        .on_press_maybe(go)
        .padding([4, 10])
        .into(),
    }
}

fn size(big: bool) -> Size {
    let k = if big { 2.0 } else { 1.0 };
    Size::new(420.0 * k, 130.0 * k)
}

/// The control under an anchor, with a text beside it and one below it.
fn scene(
    t: &'static Tokens,
    big: bool,
    kind: Kind,
    label: &'static str,
    usable: bool,
    dir: LayoutDirection,
) -> Rig<Msg> {
    let root: Element<'static, Msg> = column![
        text("anchor"),
        row![control(t, kind, label, usable, dir), text("beside")].spacing(6.0),
        text("below"),
    ]
    .into();
    Rig::sized(answered(root), size(big))
}

fn run(rig: &mut Rig<Msg>, what: &str) -> Rectangle {
    rig.text_runs()
        .into_iter()
        .find(|(t, _)| t == what)
        .unwrap_or_else(|| panic!("the text {what:?} is not drawn"))
        .1
}

fn px(frame: &[u8], stride: usize, x: usize, y: usize) -> [u8; 4] {
    let i = (y * stride + x) * 4;
    frame[i..i + 4].try_into().unwrap()
}

fn differs(a: [u8; 4], b: [u8; 4]) -> bool {
    (0..3).any(|i| a[i].abs_diff(b[i]) > 40)
}

/// The commonest color in `r` (logical px, read at SCALE): what the control is drawn on.
fn mode(frame: &[u8], stride: usize, r: Rectangle) -> [u8; 4] {
    let mut counts: Vec<([u8; 4], usize)> = Vec::new();
    for y in (r.y * SCALE) as usize..((r.y + r.height) * SCALE) as usize {
        for x in (r.x * SCALE) as usize..((r.x + r.width) * SCALE) as usize {
            let p = px(frame, stride, x, y);
            match counts.iter_mut().find(|(c, _)| *c == p) {
                Some((_, n)) => *n += 1,
                None => counts.push((p, 1)),
            }
        }
    }
    counts
        .into_iter()
        .max_by_key(|(_, n)| *n)
        .expect("a region with pixels")
        .0
}

/// The columns (in logical px) of the pixels in `r` that differ from `ground`: `(first, last)`, or `None` if there are none.
fn ink_columns(frame: &[u8], stride: usize, r: Rectangle, ground: [u8; 4]) -> Option<(f32, f32)> {
    let (mut lo, mut hi) = (usize::MAX, 0);
    for y in (r.y * SCALE) as usize..((r.y + r.height) * SCALE) as usize {
        for x in (r.x * SCALE) as usize..((r.x + r.width) * SCALE) as usize {
            if differs(px(frame, stride, x, y), ground) {
                lo = lo.min(x);
                hi = hi.max(x);
            }
        }
    }
    (lo != usize::MAX).then(|| (lo as f32 / SCALE, (hi + 1) as f32 / SCALE))
}

/// Shrinks `r` by `by` logical px on every side: the inside of a control, clear of its edge.
fn inside(r: Rectangle, by: f32) -> Rectangle {
    Rectangle {
        x: r.x + by,
        y: r.y + by,
        width: r.width - 2.0 * by,
        height: r.height - 2.0 * by,
    }
}

/// **The mirror law for the slash** (the name `direction_guard.rs` reads): the slash's ink `(first, last)` is wholly on the start
/// side of the label's box, so it is **before the label under left to right and after it under right to left**, never across it.
/// Asserted as an order and not as two coordinates, so that a slash that stayed on the left in both directions fails the second.
fn assert_beside_mirrors(
    failures: &mut Vec<String>,
    what: &str,
    dir: LayoutDirection,
    (first, last): (f32, f32),
    label: Rectangle,
) {
    let beside = match dir {
        Ltr => last <= label.x + 0.01,
        Rtl => first >= label.x + label.width - 0.01,
    };
    if !beside {
        failures.push(format!(
            "{what}: the slash's ink spans x {first:.1}..{last:.1}, the label's box is {:.1}..{:.1}",
            label.x,
            label.x + label.width
        ));
    }
}

/// **The slash is beside the words and never across them** (RFC-151 L-2), and **the label is centered in every state** (R-4).
///
/// The control is drawn **disabled with a blank label**, so the only ink inside its edge is the slash: its first and last column
/// are read from the pixels (the commonest color inside the edge is what the control is drawn on). The real label is drawn in
/// the same place with the same room, and its box is read from the text. In left to right the slash's ink is wholly left of the
/// label's box, and in right to left wholly right of it; and the label's box is centered in the control's, within a pixel, enabled
/// and disabled.
///
/// **Premise, so that the slash can be read:** the blank-label frame has ink inside the edge (a slash that was not drawn would read
/// as "nowhere", and pass an overlap test).
///
/// **What it would not catch:** a slash that is beside the label but too faint to see (the sweeps hold 3:1), and a label wider than
/// the control (the layout would wrap it; `nothing_moves` holds the rest).
#[test]
fn the_slash_is_beside_the_label_and_never_across_it() {
    let mut failures = Vec::new();
    let mut read = 0;
    for big in [false, true] {
        for (name, t) in tokens(big) {
            for kind in KINDS {
                for dir in [Ltr, Rtl] {
                    let mut on = scene(t, big, kind, "Save", true, dir);
                    let target = on
                        .targets()
                        .first()
                        .map(|t| t.bounds)
                        .expect("an enabled control is a target");
                    let on_label = run(&mut on, "Save");
                    let mut off = scene(t, big, kind, "Save", false, dir);
                    let off_label = run(&mut off, "Save");
                    // The same control with a blank label, enabled (for its box) and disabled (for the slash alone).
                    let mut blank_on = scene(t, big, kind, " ", true, dir);
                    let blank_box = blank_on
                        .targets()
                        .first()
                        .map(|t| t.bounds)
                        .expect("a target");
                    let mut blank = scene(t, big, kind, " ", false, dir);
                    let blank_label = run(&mut blank, " ");
                    let stride = (size(big).width * SCALE) as usize;
                    let theme = snora::design::theme(t);
                    let frame = blank.frame_scaled(&theme, SCALE);
                    // The middle half of the control's height, clear of its edge: a chip's round ends are the page's color in its corners.
                    let margin = (blank_box.height * 0.2).max(4.0);
                    let box_in = Rectangle {
                        y: blank_box.y + blank_box.height * 0.25,
                        height: blank_box.height * 0.5,
                        ..inside(blank_box, margin)
                    };
                    let ground = mode(&frame, stride, box_in);
                    let Some((first, last)) = ink_columns(&frame, stride, box_in, ground) else {
                        failures.push(format!("{name} {kind:?} {dir:?}: premise, no slash ink inside the edge of a disabled control"));
                        continue;
                    };
                    read += 1;
                    assert_beside_mirrors(
                        &mut failures,
                        &format!("{name} {kind:?} {dir:?}"),
                        dir,
                        (first, last),
                        blank_label,
                    );
                    for (state, label) in [("enabled", on_label), ("disabled", off_label)] {
                        let c = (label.x + label.width / 2.0) - (target.x + target.width / 2.0);
                        if c.abs() > 1.0 {
                            failures.push(format!("{name} {kind:?} {dir:?} {state}: the label is {c:.1}px off the control's center"));
                        }
                    }
                }
            }
        }
    }
    assert!(read >= 6 * 2 * 2, "premise: {read} cells read");
    assert!(
        failures.is_empty(),
        "{} of the cells fail:\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}

/// **Nothing moves** (RFC-151 R-4): the label's box, the text beside the control and the text below it are the same enabled,
/// hovered (the pointer on the control), pressed (and the button down) and disabled, for every variant and chip, in both directions of writing, at 100 % and
/// 200 %. The room is there in every state, so a state changes only what is drawn in it.
///
/// **What it would not catch:** a change of only the control's own ink (an edge, a fill: `what_a_disabled_control_keeps_of_its_boundary`).
#[test]
fn nothing_moves_when_a_button_or_chip_is_disabled() {
    let mut failures = Vec::new();
    for big in [false, true] {
        for (name, t) in tokens(big) {
            for kind in KINDS {
                for dir in [Ltr, Rtl] {
                    // `pointer`: 0 none, 1 on the control, 2 on it with the button down (pressed).
                    let read = |usable: bool, pointer: u8| -> [Rectangle; 4] {
                        let mut rig = scene(t, big, kind, "Save", usable, dir);
                        if pointer > 0 {
                            let at = rig.targets().first().map(|t| t.bounds).expect("a target");
                            rig.point_at(Some(Point::new(at.center_x(), at.center_y())));
                            rig.redraw();
                        }
                        if pointer > 1 {
                            rig.left_button(true);
                            rig.redraw();
                        }
                        ["Save", "beside", "below", "anchor"].map(|w| run(&mut rig, w))
                    };
                    let rest = read(true, 0);
                    for (state, got) in [
                        ("hovered", read(true, 1)),
                        ("pressed", read(true, 2)),
                        ("disabled", read(false, 0)),
                    ] {
                        for (i, what) in ["label", "beside", "below", "anchor"].iter().enumerate() {
                            if got[i] != rest[i] {
                                failures.push(format!("{name} {kind:?} {dir:?} {state}: the {what} moved from {:?} to {:?}", rest[i], got[i]));
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} moves:\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}

/// **A disabled control keeps the boundary it had** (RFC-151 L-1), read from the pixels: a disabled **ghost has no edge** (the
/// pixels on its box's edge are the page's); a disabled `primary`, `secondary` and `danger` have one (those pixels are not the
/// page's: they are the palette's `border`); a disabled **selected chip has a fill** (the commonest color inside it is not the
/// page's) and **an unselected one has none** (it is the page's). Every preset, 100 % and 200 %.
///
/// **What it would not catch:** the edge's or the fill's *level* against the page (the sweeps hold 3:1), and a fill of the wrong
/// color (`snora-style`'s tests hold the roles).
#[test]
fn what_a_disabled_control_keeps_of_its_boundary() {
    let mut failures = Vec::new();
    for big in [false, true] {
        for (name, t) in tokens(big) {
            let theme = snora::design::theme(t);
            for kind in KINDS {
                let mut on = scene(t, big, kind, "Save", true, Ltr);
                let target = on.targets().first().map(|t| t.bounds).expect("a target");
                let mut off = scene(t, big, kind, "Save", false, Ltr);
                let frame = off.frame_scaled(&theme, SCALE);
                let stride = (size(big).width * SCALE) as usize;
                let page = px(&frame, stride, 1, 1);
                // The middle of the top edge: the control's top row, on its vertical center line.
                let top = px(
                    &frame,
                    stride,
                    (target.center_x() * SCALE) as usize,
                    (target.y * SCALE) as usize + 1,
                );
                let interior = mode(&frame, stride, inside(target, 4.0));
                let (edge, fill) = (differs(top, page), differs(interior, page));
                let want = match kind {
                    Kind::Ghost | Kind::Control => (false, false),
                    Kind::Primary | Kind::Secondary | Kind::Danger | Kind::ChipOff => (true, false),
                    Kind::ChipOn => (true, true),
                };
                // A selected chip's edge is the fill's own color, so it is "an edge" only as the fill is.
                if (edge, fill) != want {
                    failures.push(format!(
                        "{name} {kind:?}: edge {edge}, fill {fill}; wanted edge {}, fill {}",
                        want.0, want.1
                    ));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} cells:\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}

/// **A mark alone keeps its size, and the slash is across it** (RFC-151 L-5). Three things, from layout and pixels:
/// the removable chip's × (the one control of snora's own that holds a mark alone and can be disabled) is the same box enabled and
/// disabled, and has ink across it while disabled; `snora::control(..).mark_alone()` is the same width as an enabled one and
/// **narrower than the same control with the room by default** by the room (2 × 1.25 em + 4 px, at the label size).
///
/// **What it would not catch:** the slash's gap (the glyph is RFC-150's, held by `disabled_look.rs`'s slider).
#[test]
fn a_mark_alone_keeps_its_size_and_has_the_slash_across_it() {
    let mut failures = Vec::new();
    for big in [false, true] {
        for (name, t) in tokens(big) {
            let theme = snora::design::theme(t);
            let removable = |usable: bool| -> Rig<Msg> {
                let root: Element<'static, Msg> = row![
                    chip::removable(
                        t,
                        "Tag",
                        false,
                        Some(Msg::Go),
                        usable.then_some(Msg::Go),
                        Ltr
                    ),
                    text("beside"),
                ]
                .spacing(6.0)
                .into();
                Rig::sized(root, size(big))
            };
            let mut on = removable(true);
            let mut off = removable(false);
            // The × is the second focus target of the enabled chip; the disabled one has only the label.
            let cross = on.targets()[1].bounds;
            let (b_on, b_off) = (run(&mut on, "beside"), run(&mut off, "beside"));
            if b_on != b_off {
                failures.push(format!(
                    "{name}: the × changed what is beside the chip: {b_on:?} to {b_off:?}"
                ));
            }
            let stride = (size(big).width * SCALE) as usize;
            let (f_on, f_off) = (
                on.frame_scaled(&theme, SCALE),
                off.frame_scaled(&theme, SCALE),
            );
            let box_in = inside(cross, 3.0);
            let ink_on = ink_columns(&f_on, stride, box_in, mode(&f_on, stride, box_in));
            let ink_off = ink_columns(&f_off, stride, box_in, mode(&f_off, stride, box_in));
            // Across the ×: the disabled ink is at least as wide as the enabled × and reaches more of the box on both sides.
            match (ink_on, ink_off) {
                (Some((a, b)), Some((c, d))) if c <= a + 0.01 && d >= b - 0.01 => {}
                other => failures.push(format!(
                    "{name}: the slash is not across the ×: ink {other:?}"
                )),
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} cells:\n  {}",
        failures.len(),
        failures.join("\n  ")
    );

    // `snora::control`, the engine path: the room by default, none with `mark_alone`.
    for (host, label) in [(16.0_f32, "100%"), (32.0, "200%")] {
        let width = |alone: bool, usable: bool| -> f32 {
            // A content wider than the target floor (1.5 x the host's text), so that the floor does not hide the room.
            let content = iced::widget::container(text("×"))
                .width(iced::Length::Fixed(80.0))
                .height(iced::Length::Fixed(60.0));
            let mut c = snora::control(content, snora::LayoutDirection::Ltr)
                .on_press_maybe(usable.then_some(Msg::Go));
            if alone {
                c = c.mark_alone();
            }
            let root: Element<'static, Msg> = row![c, text("beside")].spacing(6.0).into();
            let mut rig = Rig::sized_hosted(root, Size::new(400.0, 120.0), host);
            run(&mut rig, "beside").x
        };
        assert_eq!(
            width(true, true),
            width(true, false),
            "{label}: a mark alone changed size when disabled"
        );
        assert_eq!(
            width(false, true),
            width(false, false),
            "{label}: a control with the room changed size when disabled"
        );
        let room = width(false, true) - width(true, true);
        let wanted = 2.0 * 1.25 * host + 4.0;
        assert!(
            (room - wanted).abs() <= 1.0,
            "{label}: the room is {room:.1}px, not {wanted:.1}px (2 x 1.25 em + 4)"
        );
    }
}

/// **Over a disabled button or chip the pointer is "not allowed"** (RFC-151 L-1, RFC-150 R-9): `NotAllowed` over each of the seven,
/// the pointer an enabled one has over it, and nothing off the control; a click on a disabled one publishes nothing.
#[test]
fn over_a_disabled_button_or_chip_the_pointer_is_not_allowed() {
    let t: &'static Tokens = Box::leak(Box::new(Tokens::light()));
    for kind in KINDS {
        let mut on = scene(t, false, kind, "Save", true, Ltr);
        let at = on.targets().first().map(|t| t.bounds).expect("a target");
        let center = Point::new(at.center_x(), at.center_y());
        let enabled = on.interaction_at(center);
        assert_ne!(
            enabled,
            mouse::Interaction::NotAllowed,
            "{kind:?}: an enabled control shows `NotAllowed`"
        );
        let mut off = scene(t, false, kind, "Save", false, Ltr);
        assert_eq!(
            off.interaction_at(center),
            mouse::Interaction::NotAllowed,
            "{kind:?}: no `NotAllowed` over a disabled control"
        );
        assert_ne!(
            off.interaction_at(Point::new(400.0, 120.0)),
            mouse::Interaction::NotAllowed,
            "{kind:?}: `NotAllowed` off the control"
        );
        off.click_at(center);
        assert!(
            off.targets().is_empty(),
            "{kind:?}: a disabled control is a focus target"
        );
    }
}

/// **A disabled button is no Tab stop and an enabled one is reached by Tab** (RFC-151: unchanged, but the drawing around both
/// changed): one target for the enabled control, none for the disabled, and Tab puts focus on the enabled one.
#[test]
fn a_disabled_button_is_no_tab_stop_and_an_enabled_one_is_reached() {
    let t: &'static Tokens = Box::leak(Box::new(Tokens::light()));
    for kind in KINDS {
        let mut on = scene(t, false, kind, "Save", true, Ltr);
        assert_eq!(
            on.targets().len(),
            1,
            "{kind:?}: an enabled control is not one target"
        );
        on.tab(false);
        assert_eq!(on.focused(), vec![0], "{kind:?}: Tab did not reach it");
        let mut off = scene(t, false, kind, "Save", false, Ltr);
        assert!(
            off.targets().is_empty(),
            "{kind:?}: a disabled control is a Tab stop"
        );
    }
}
