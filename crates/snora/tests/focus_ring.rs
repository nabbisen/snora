//! The focus ring, read from the pixels that were drawn (RFC-116 Unit 0).
//!
//! # How the ring is found
//!
//! Not from its geometry. The ring is **whatever appears when the item
//! gains focus**: two frames are rendered, one with nothing focused and
//! one after the item has been clicked, and the region that changed is
//! the ring. That is the same technique RFC-108 used for the tooltip
//! body, and it keeps working if the ring's offset or width changes.
//!
//! **The cursor is moved away before both snapshots.** `control`'s fill
//! follows `cursor.is_over(bounds)`, so leaving the pointer on the item
//! after the click would put the hover fill into the diff and the "ring"
//! would be the whole item.
//!
//! # One background, because the ring sits on one thing
//!
//! The ring is drawn **outside** the item's bounds, on the rail, **whichever
//! item has focus**, and a band of the rail (the token's `ring_offset` less its
//! `ring_width`: 2 px on every preset) separates it from the item, as it does every
//! control (0.68: a ring never touches its control). So the ring's only neighbour on
//! each side is the rail, and it is measured against the rail: for the active item as
//! for a resting one, and the band's pixels must be the rail's own color.
//!
//! **Until 0.68 this read the active item's ring against the item's highlight**,
//! a color the ring was not on (its inner edge touched it, its outer edge was on
//! the rail), and passed while the ring was a black stroke on a near-black rail
//! (1.05:1 in Moonfly) or white on white (the light design preset): a keyboard
//! user could not see which item had focus. The sweep in `every_control.rs` read
//! what the ring covers, and was right.

#![cfg(feature = "widgets")]

use iced::widget::{row, space};
use iced::{Element, Length, Point, Rectangle, Theme};

use snora::widget::SideBarLabels;
use snora::{Icon, LayoutDirection, SideBar, SideBarItem};

mod common;
use common::tab_router::tab_router;
use common::{
    Frame, NON_TEXT_MIN, color_of, contrast_ratio, frame_pixels, peak_color, record_mark, simulator,
};

/// Where the cursor is parked for every snapshot, so no frame carries a
/// hover state.
const AWAY: Point = Point::new(900.0, 700.0);

const NAMES: [&str; 2] = ["Home", "Search"];
const GLYPHS: [&str; 2] = ["1", "2"];
/// The active item, whose ring sits on the highlight.
const ACTIVE: usize = 0;
/// A resting item, whose ring sits on the rail.
const RESTING: usize = 1;

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Go(u8),
}

fn rail() -> Element<'static, Msg> {
    let bar = SideBar {
        items: NAMES
            .iter()
            .enumerate()
            .map(|(i, name)| SideBarItem {
                view_id: i as u8,
                icon: Icon::Text(GLYPHS[i].to_owned()),
                tooltip: (*name).to_owned(),
                on_press: Msg::Go(i as u8),
            })
            .collect(),
        active: ACTIVE as u8,
    };
    row![
        snora::widget::app_side_bar_with(bar, LayoutDirection::Ltr, SideBarLabels::Beneath),
        space().width(Length::Fill)
    ]
    .into()
}

/// The design path's rail.
///
/// Gated, because `snora`'s default features do not include `design` —
/// and `cargo test -p snora` in CI's Rust quality job runs **default**
/// features, not `--all-features`. An ungated version of this compiled
/// fine under every `--all-features` run I had made locally and broke
/// that one job.
#[cfg(feature = "design")]
fn design_rail(tokens: &snora::design::Tokens) -> Element<'static, Msg> {
    let bar = SideBar {
        items: NAMES
            .iter()
            .enumerate()
            .map(|(i, name)| SideBarItem {
                view_id: i as u8,
                icon: Icon::Text(GLYPHS[i].to_owned()),
                tooltip: (*name).to_owned(),
                on_press: Msg::Go(i as u8),
            })
            .collect(),
        active: ACTIVE as u8,
    };
    row![
        snora::design::widget::app_side_bar_with(
            tokens,
            bar,
            LayoutDirection::Ltr,
            SideBarLabels::Beneath
        ),
        space().width(Length::Fill)
    ]
    .into()
}

/// Renders the rail, optionally focusing item `focus` by Tab (a click no
/// longer focuses, RFC-121), and returns the frame plus the bounds of item
/// `report`'s icon.
///
/// **`report` is a separate argument on purpose.** The first version
/// took one index and used it for both, so the unfocused frame reported
/// the *active* item's icon even when the resting item was the subject
/// — and "what the ring sits on" was then read from the active
/// highlight for a resting item. Tokyo Night Light duly came out at
/// 2.85:1 against a background the ring never touches.
fn frame(
    build: &dyn Fn() -> Element<'static, Msg>,
    theme: &Theme,
    focus: Option<usize>,
    report: usize,
    name: &str,
) -> (Frame, Rectangle) {
    let mut ui = simulator(tab_router(build()));
    let item_glyph = |ui: &mut iced_test::Simulator<'_, Msg>, i: usize| {
        ui.find(GLYPHS[i])
            .expect("the rail draws the item's icon")
            .visible_bounds()
            .expect("the icon is visible")
    };

    let glyph = item_glyph(&mut ui, report);

    if let Some(i) = focus {
        // Item `i` is the (i + 1)th focus target, so that many Tabs reach it.
        for _ in 0..=i {
            let _ = ui.tap_key(iced::keyboard::key::Named::Tab);
        }
    }
    // Park the cursor for both frames, so hover is never in the diff.
    ui.point_at(AWAY);

    let f = frame_pixels(&mut ui, theme, name);
    (f, glyph)
}

/// The item's own box (its focus target), in the simulator's layout: where the ring's band and stroke are counted from.
fn item_box(build: &dyn Fn() -> Element<'static, Msg>, index: usize) -> Rectangle {
    let mut boxes = Vec::new();
    let _ = simulator(tab_router(build())).find(|c: iced_test::selector::Candidate<'_>| {
        if let iced_test::selector::Candidate::Focusable { bounds, .. } = c {
            boxes.push(bounds);
        }
        None::<()>
    });
    boxes[index]
}

/// Whether any pixel inside `region` changed between the two frames.
///
/// Distinct from [`changed`], which returns a bounding box. **A ring
/// surrounds its item, so its bounding box always contains the item** —
/// asking "is the icon outside the changed box" can only ever answer
/// no, which is how the first version of
/// `the_ring_is_outside_the_item_it_marks` failed against a correct
/// ring.
fn any_changed_in(before: &Frame, after: &Frame, region: Rectangle) -> bool {
    let s = Frame::SCALE;
    let x0 = (region.x * s).floor().max(0.0) as u32;
    let x1 = ((region.x + region.width) * s).ceil() as u32;
    let y0 = (region.y * s).floor().max(0.0) as u32;
    let y1 = ((region.y + region.height) * s).ceil() as u32;

    for y in y0..y1.min(before.height.min(after.height)) {
        for x in x0..x1.min(before.width.min(after.width)) {
            if let (Some(a), Some(b)) = (before.pixel(x, y), after.pixel(x, y))
                && a[..3] != b[..3]
            {
                return true;
            }
        }
    }
    false
}

/// The bounding box of every physical pixel that differs between two
/// frames, in logical pixels.
fn changed(before: &Frame, after: &Frame) -> Option<Rectangle> {
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0u32, 0u32);
    let mut any = false;
    for y in 0..before.height.min(after.height) {
        for x in 0..before.width.min(after.width) {
            // `Frame::pixel` hands back the raw RGBA bytes, so the
            // comparison is exact: any differing channel is a changed
            // pixel. No tolerance is needed or wanted — a tolerance
            // here would let a faint ring count as "no change".
            let (a, b) = (before.pixel(x, y), after.pixel(x, y));
            if let (Some(a), Some(b)) = (a, b)
                && a[..3] != b[..3]
            {
                any = true;
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
    }
    if !any {
        return None;
    }
    let s = Frame::SCALE;
    Some(Rectangle {
        x: x0 as f32 / s,
        y: y0 as f32 / s,
        width: (x1 - x0 + 1) as f32 / s,
        height: (y1 - y0 + 1) as f32 / s,
    })
}

/// **The band of rail between an item and its ring, in logical px, written out** and not read from the token it guards: a token
/// whose `ring_offset` left no band would otherwise make this test's band loop empty and pass.
const BAND: f32 = 2.0;

/// Where the point `d` px out from a side of the item is.
type Side<'a> = Box<dyn Fn(f32) -> (f32, f32) + 'a>;

/// The ring's token width as the path draws it: what the unstyled rail uses (`ControlGeometry::unstyled`) and what a design
/// preset says. Its offset is not read: the ring is [`BAND`] off the item whatever the token says, and the test fails if it is not.
#[derive(Clone, Copy)]
struct RingShape {
    width: f32,
}

/// Measures the ring on one item against the rail it sits on, and the band of rail between the item and the ring.
fn assert_ring(
    failures: &mut Vec<String>,
    context: &str,
    build: &dyn Fn() -> Element<'static, Msg>,
    theme: &Theme,
    shape: RingShape,
    index: usize,
    what: &str,
) {
    let (plain, _) = frame(
        build,
        theme,
        None,
        index,
        &format!("ring-plain-{context}-{what}"),
    );
    let (focused, _) = frame(
        build,
        theme,
        Some(index),
        index,
        &format!("ring-focused-{context}-{what}"),
    );

    let Some(ring) = changed(&plain, &focused) else {
        failures.push(format!(
            "{context} / {what}: focusing the item changed no pixel at all — there is no ring"
        ));
        return;
    };

    // What the ring sits on, **the rail**, read from the frame that has no ring in the way: a
    // patch of the rail inside its own padding, left of the item (7 px out, past the ring's
    // outer edge at 4 to 5). Not the item's highlight: the ring is not on it.
    let item = item_box(build, index);
    let behind = color_of(plain.modal_color(Rectangle {
        x: item.x - 7.0,
        y: item.center().y - 3.0,
        width: 1.0,
        height: 6.0,
    }));

    // The ring is a thin mark, so the parity job records its
    // fully-covered pixel rather than the region's average — the mode
    // over a 2px ring's bounding box is whatever it surrounds.
    record_mark(
        &format!("focus-ring/{what}/{context}"),
        &focused,
        ring,
        behind,
    );

    let core = peak_color(&focused, ring, behind);
    let r = contrast_ratio(core, behind);

    println!(
        "focus-ring | {context:<30} | {what:<18} | {r:6.2} (floor {NON_TEXT_MIN:.1}) | \
         ring {:.0}x{:.0} on {behind:?}",
        ring.width, ring.height,
    );

    if r < NON_TEXT_MIN {
        failures.push(format!(
            "{context} / {what}: the focus ring is {r:.2} against the rail it sits on, \
             under {NON_TEXT_MIN} (ring {core:?} vs {behind:?})"
        ));
    }

    // **The band**: on each side, at the item's middle, the `offset - width` pixels next to the item are
    // the rail's own color in the focused frame (the ring does not touch the item), and the
    // `width` pixels beyond them are the ring, at best one of which clears the floor against the rail.
    let band = BAND;
    let s = Frame::SCALE;
    let at = |x: f32, y: f32| focused.pixel((x * s) as u32, (y * s) as u32);
    let centre = item.center();
    let sides: [(&str, Side); 4] = [
        ("left", Box::new(|d| (item.x - d, centre.y))),
        ("right", Box::new(|d| (item.x + item.width + d, centre.y))),
        ("top", Box::new(|d| (centre.x, item.y - d))),
        ("bottom", Box::new(|d| (centre.x, item.y + item.height + d))),
    ];
    // The pixels of the band that are whole pixels of rail: an item's edge is rarely on a physical
    // pixel (the rail centres it), so the first pixel past it is partly the highlight, and the last
    // before the ring is the ring's own snapped edge. One pixel is left off at each end.
    let step = 1.0 / s;
    for (side, point) in &sides {
        let mut d = 1.5 * step;
        while d < band - 0.5 * step {
            let (x, y) = point(d);
            let px = at(x, y).map(color_of);
            if px.map(|p| contrast_ratio(p, behind)) != Some(1.0) {
                failures.push(format!(
                    "{context} / {what}: the band of rail between the item and its ring is not the rail's color \
                     on the {side} side, {d:.1} px out: {px:?} against the rail {behind:?}"
                ));
                break;
            }
            d += step;
        }
        let mut d = band + step / 2.0;
        let mut weakest = f32::MAX;
        let mut best = 0.0_f32;
        while d < BAND + shape.width - step / 2.0 {
            let (x, y) = point(d);
            if let Some(p) = at(x, y) {
                let c = contrast_ratio(color_of(p), behind);
                weakest = weakest.min(c);
                best = best.max(c);
            }
            d += step;
        }
        if best < NON_TEXT_MIN {
            failures.push(format!(
                "{context} / {what}: the ring on the {side} side, {} to {} px from the item, is at best {best:.2} \
                 against the rail (under {NON_TEXT_MIN})",
                BAND,
                BAND + shape.width
            ));
        }
    }
}

fn assert_no_failures(failures: Vec<String>) {
    assert!(
        failures.is_empty(),
        "{} focus-ring failure(s):\n  {}",
        failures.len(),
        failures.join("\n  "),
    );
}

/// Every theme iced ships.
///
/// The ring's color goes through `readable_text`, whose fallback is at
/// least 4.58:1 against any opaque fill — so this sweep is here to
/// confirm that reasoning against drawn pixels, in the nineteen themes
/// a two-theme sweep would have said nothing about.
#[test]
fn the_focus_ring_clears_the_non_text_floor_unstyled() {
    let mut failures = Vec::new();
    for theme in Theme::ALL {
        for (index, what) in [(ACTIVE, "active highlight"), (RESTING, "resting rail")] {
            assert_ring(
                &mut failures,
                &format!("stock {theme}"),
                &rail,
                theme,
                RingShape { width: 2.0 },
                index,
                what,
            );
        }
    }
    assert_no_failures(failures);
}

#[cfg(feature = "design")]
#[test]
fn the_focus_ring_clears_the_non_text_floor_design() {
    let mut failures = Vec::new();
    for (preset, tokens) in common::par::presets() {
        let preset = format!("design {preset}");
        let shape = RingShape {
            width: tokens.focus.ring_width,
        };
        let theme = snora::design::theme(&tokens);
        for (index, what) in [(ACTIVE, "active highlight"), (RESTING, "resting rail")] {
            let tokens = tokens.clone();
            assert_ring(
                &mut failures,
                &preset,
                &move || design_rail(&tokens),
                &theme,
                shape,
                index,
                what,
            );
        }
    }
    assert_no_failures(failures);
}

/// The ring is drawn **outside** the item, so it cannot cover the
/// item's own content.
///
/// Without this, a ring drawn inside the bounds would still clear the
/// contrast floor while sitting on top of the icon and the name.
#[test]
fn the_ring_is_outside_the_item_it_marks() {
    let theme = Theme::Light;
    let (plain, glyph) = frame(&rail, &theme, None, ACTIVE, "ring-outside-plain");
    let (focused, _) = frame(&rail, &theme, Some(ACTIVE), ACTIVE, "ring-outside-focused");
    let ring = changed(&plain, &focused).expect("focusing draws a ring");

    assert!(
        !any_changed_in(&plain, &focused, glyph),
        "focusing the item changed pixels inside its own icon {glyph:?} — the ring is \
         drawn over the content rather than around it (changed region {ring:?})",
    );
}

/// A sanity check on the instrument: with nothing focused, two frames
/// of the same rail are identical.
///
/// If this failed, `changed` would be reporting noise and every figure
/// above would be measuring it.
#[test]
fn two_unfocused_frames_are_identical() {
    let theme = Theme::Light;
    let (a, _) = frame(&rail, &theme, None, ACTIVE, "ring-control-a");
    let (b, _) = frame(&rail, &theme, None, ACTIVE, "ring-control-b");
    assert!(
        changed(&a, &b).is_none(),
        "two frames of the same unfocused rail differ, so the ring measurement is \
         reading noise: {:?}",
        changed(&a, &b),
    );
}

/// The ring is only drawn for the item that has focus.
#[test]
fn only_the_focused_item_gets_a_ring() {
    let theme = Theme::Light;
    let (plain, other) = frame(&rail, &theme, None, RESTING, "ring-one-plain");
    let (focused, active) = frame(&rail, &theme, Some(ACTIVE), ACTIVE, "ring-one-focused");

    // The premise, asserted: the item that was focused *has* a ring. Without
    // this the test passes just as well when focusing did nothing (as it did
    // when this set-up was a click, from RFC-121 on).
    let ring = changed(&plain, &focused)
        .expect("focusing the active item changed nothing, so this test would pass for any reason");
    assert!(
        ring.contains(active.center()),
        "the change {ring:?} is not around the active item's icon {active:?}",
    );

    // Grown by the ring's offset and width, so a ring drawn around the
    // *other* item would fall inside this region.
    let around_other = Rectangle {
        x: other.x - 6.0,
        y: other.y - 6.0,
        width: other.width + 12.0,
        height: other.height + 12.0,
    };
    assert!(
        !any_changed_in(&plain, &focused, around_other),
        "focusing one item changed pixels around the other item's icon {around_other:?}, \
         so more than one ring was drawn",
    );
}

// ---- the ring is drawn above its neighbours (0.68 F7: B-013, V2-078) ----------------------------------------------------------

/// What sits next to the control whose ring is read.
#[cfg(feature = "design")]
#[derive(Clone, Copy, Debug)]
enum Neighbour {
    /// A box with a fill, in tree order after or before the control.
    Filled,
    /// The same, wrapped in `opaque`, which is a widget of its own in the tree.
    Opaque,
}

/// The pixels a focus changes inside `region`, as positions.
#[cfg(feature = "design")]
fn changed_positions(before: &Frame, after: &Frame, region: Rectangle) -> Vec<(u32, u32)> {
    let s = Frame::SCALE;
    let (x0, x1) = (
        (region.x * s).floor().max(0.0) as u32,
        ((region.x + region.width) * s).ceil() as u32,
    );
    let (y0, y1) = (
        (region.y * s).floor().max(0.0) as u32,
        ((region.y + region.height) * s).ceil() as u32,
    );
    let mut out = Vec::new();
    for y in y0..y1.min(before.height) {
        for x in x0..x1.min(before.width) {
            if let (Some(a), Some(b)) = (before.pixel(x, y), after.pixel(x, y))
                && a[..3] != b[..3]
            {
                out.push((x, y));
            }
        }
    }
    out
}

/// **A control's ring is drawn above the controls and boxes next to it**: the ring is outside the control, `ring_offset` away, so a
/// neighbour closer than that is under the ring's pixels, and a ring drawn in the control's own layer would be painted over by
/// whatever comes after it in the tree. Two design controls' worth of room with a gap smaller than the token: focus the first
/// and the pixels the focus changes are the ones it changes with nothing beside it, on all four sides; then the control after the
/// neighbour (the neighbour earlier in the tree), and the neighbour wrapped in `opaque`.
///
/// **The neighbour here is a plain magenta box, not a control**: a control beside it would add its own pixels to the diff only if
/// it changed, and it does not; a magenta fill is far from every preset's ring color, so a ring pixel is a changed pixel whether
/// it is on the page or on the box. The reference is the same tree with the neighbour replaced by empty space of the same size.
#[cfg(feature = "design")]
#[test]
fn a_focus_ring_is_drawn_above_a_neighbour_closer_than_its_offset() {
    use iced::widget::{container, opaque};
    use snora::design::{Tokens, button};

    const GAP: f32 = 1.0;
    const NEIGHBOUR: (f32, f32) = (80.0, 40.0);

    let mut failures = Vec::new();
    let mut compared = 0;
    for (preset, tokens) in common::par::presets() {
        assert!(
            tokens.focus.ring_offset > GAP,
            "{preset}: premise: the ring's offset ({}) must be wider than the gap ({GAP}), or no ring is under a neighbour",
            tokens.focus.ring_offset
        );
        let theme = snora::design::theme(&tokens);
        let tokens: &'static Tokens = Box::leak(Box::new(tokens));
        for neighbour in [Neighbour::Filled, Neighbour::Opaque] {
            for after in [true, false] {
                let pair = |with_neighbour: bool| -> Element<'static, Msg> {
                    let control = button::primary(tokens, "Open", Msg::Go(0));
                    let box_: Element<'static, Msg> = if with_neighbour {
                        let filled = container(
                            space()
                                .width(Length::Fixed(NEIGHBOUR.0))
                                .height(Length::Fixed(NEIGHBOUR.1)),
                        )
                        .style(|_| container::Style {
                            background: Some(iced::Color::from_rgb(1.0, 0.0, 1.0).into()),
                            ..Default::default()
                        });
                        match neighbour {
                            Neighbour::Filled => filled.into(),
                            Neighbour::Opaque => opaque(filled),
                        }
                    } else {
                        space()
                            .width(Length::Fixed(NEIGHBOUR.0))
                            .height(Length::Fixed(NEIGHBOUR.1))
                            .into()
                    };
                    let items: Vec<Element<'static, Msg>> = if after {
                        vec![control.into(), box_]
                    } else {
                        vec![box_, control.into()]
                    };
                    container(row(items).spacing(GAP).align_y(iced::Alignment::Center))
                        .padding(30)
                        .into()
                };
                let read = |with_neighbour: bool| {
                    let mut idle = simulator(tab_router(pair(with_neighbour)));
                    idle.point_at(AWAY);
                    let before = frame_pixels(&mut idle, &theme, "ring-neighbour-idle");
                    let mut focused = simulator(tab_router(pair(with_neighbour)));
                    let _ = focused.tap_key(iced::keyboard::key::Named::Tab);
                    focused.point_at(AWAY);
                    let after_frame = frame_pixels(&mut focused, &theme, "ring-neighbour-focused");
                    (before, after_frame, item_box(&|| pair(with_neighbour), 0))
                };
                let (b_lone, a_lone, control_box) = read(false);
                let (b_pair, a_pair, _) = read(true);
                let reach = tokens.focus.ring_offset + tokens.focus.ring_width + 1.0;
                let region = Rectangle {
                    x: control_box.x - reach,
                    y: control_box.y - reach,
                    width: control_box.width + 2.0 * reach,
                    height: control_box.height + 2.0 * reach,
                };
                let lone = changed_positions(&b_lone, &a_lone, region);
                let with = changed_positions(&b_pair, &a_pair, region);
                // Premise: the ring is drawn, on all four sides, with nothing beside it.
                let s = Frame::SCALE;
                let (cx, cy) = ((control_box.x * s) as u32, (control_box.y * s) as u32);
                let (cr, cb) = (
                    ((control_box.x + control_box.width) * s) as u32,
                    ((control_box.y + control_box.height) * s) as u32,
                );
                let sides = [
                    ("left", lone.iter().any(|&(x, _)| x < cx)),
                    ("right", lone.iter().any(|&(x, _)| x >= cr)),
                    ("top", lone.iter().any(|&(_, y)| y < cy)),
                    ("bottom", lone.iter().any(|&(_, y)| y >= cb)),
                ];
                for (side, drawn) in sides {
                    assert!(
                        drawn,
                        "{preset} {neighbour:?} after={after}: premise: the lone control has no ring on its {side}"
                    );
                }
                compared += 1;
                if lone != with {
                    failures.push(format!(
                        "{preset} {neighbour:?} neighbour after={after}: the ring changes {} pixels with a neighbour {GAP} px away and {} with none: it is drawn under the neighbour",
                        with.len(),
                        lone.len()
                    ));
                }
            }
        }
    }
    assert_eq!(
        compared,
        8 * 4,
        "every preset, both neighbour kinds, both tree orders"
    );
    assert_no_failures(failures);
}

// ---- P60 (audit 0.69 C, T-9): a ring of width 0 draws no ring ---------------------------------------------------

/// A control with a ring `width` px wide and 2 px out, padded away from the window's edge: the frame with nothing
/// focused, and the frame after one Tab (which focuses it), in iced's light theme.
fn ring_frames(width: f32) -> (Vec<u8>, Vec<u8>) {
    use iced::widget::{container, text};
    use snora_interaction::{Control, Ring};
    let build = || -> Element<'static, Msg> {
        container(
            Control::new(
                text("Go"),
                Box::new(|_theme, _status| iced::widget::button::Style::default()),
                Ring {
                    color: Box::new(|_| iced::Color::BLACK),
                    width,
                    offset: 2.0,
                },
            )
            .on_press(Msg::Go(0)),
        )
        .padding(40)
        .into()
    };
    let rest = common::removal::Rig::new(common::removal::answered(build())).frame();
    let mut rig = common::removal::Rig::new(common::removal::answered(build()));
    rig.tab(false);
    assert_eq!(
        rig.focused(),
        vec![0],
        "premise: one Tab focuses the control (width {width})"
    );
    rig.redraw();
    (rest, rig.frame())
}

/// **P60 (audit 0.69 C, T-9). A ring of width 0 draws no ring.** The sentence it holds (`Ring::width`'s rustdoc,
/// `snora-interaction/src/control.rs`): "The ring's stroke width, in logical pixels. `0` draws no ring."
///
/// A control with a black ring 0 px wide, focused by Tab: its frame is the frame with nothing focused, byte for byte.
/// The premise is the same control with a 2 px ring: focusing it changes the frame, so the focused frame is drawn
/// after the focus and a ring would show.
///
/// **What it would not catch:** a negative width (not documented, not read); the focus report's `reach` for a 0 px
/// ring (`into_view`'s, not drawn); a ring drawn in the page's own color (invisible either way, so the frames agree).
#[test]
fn a_ring_of_width_0_draws_no_ring() {
    let (rest, focused) = ring_frames(2.0);
    assert_ne!(
        rest, focused,
        "premise: a 2 px ring changes the focused frame"
    );
    let (rest, focused) = ring_frames(0.0);
    let changed = rest
        .chunks(4)
        .zip(focused.chunks(4))
        .filter(|(a, b)| a != b)
        .count();
    assert_eq!(
        changed, 0,
        "a focused control whose ring is 0 px wide changed {changed} pixels of the frame; `0` draws no ring"
    );
}
