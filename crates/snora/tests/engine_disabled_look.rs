//! **A disabled `snora::control` on the engine path can be read** (RFC-151 Unit 1a, review R-2): the look it has with no `style` of
//! yours is **snora's, derived from the host's theme, by the same two derivations the five form controls use on the engine path**
//! (`snora_interaction::engine_unavailable_label` and `engine_outline`, which `form.rs` reads too), and not iced's half-strength
//! fade of `button::primary` (read from pixels: 1.41:1 on iced's `Light`, 3.22:1 on `Dark`). Only the disabled status changed:
//! enabled, hovered and pressed are still iced's `button::primary` (`control.rs`'s own test holds that, over every stock theme).
//!
//! **What is held, and on which themes: the set the five hold, no more and no less.**
//!
//! | what | the five hold it | this file holds it |
//! |---|---|---|
//! | the label, 4.5:1 | on iced's `Light` and `Dark`, at 100 % and 200 % text (`radio_unavailable.rs`) | the same: `light_and_dark_hold_the_label_and_the_edge_at_100_and_200` |
//! | the edge or mark, 3:1 | on iced's `Light` and `Dark` at 100 % and 200 %, **and on all 22 stock themes at 100 %**, at rest (`form_unstyled_drawn.rs`) | the same: that test, and `every_stock_theme_holds_the_edge` |
//! | the label on the other 20 stock themes | **not read by a test** (held by construction: the derivation keeps it at 4.6 against the page and both tints, or takes the stronger of black and white) | not read either |
//!
//! And **the slash is at the start edge**: in right to left it is at the right, read from the pixels on the engine path
//! (`the_slash_is_at_the_start_edge_on_the_engine_path`), so that the `direction` argument of `snora::control` is read by something.
//!
//! **What is read:** the label is the strongest pixel of its box against what it is drawn on (the commonest color of the box); the edge is the strongest pixel of a strip along
//! the control's top edge against the page, at scale 2. The control's box is the enabled twin's focus target (the layout is the same
//! in every state).
//!
//! The renderer follows `ICED_TEST_BACKEND`; a wgpu run must use `--test-threads=1`.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::removal::Rig;
use common::{color_of, contrast_ratio, par};
use iced::widget::{column, text};
use iced::{Color, Element, Rectangle, Size, Theme};
use snora::LayoutDirection::{self, Ltr, Rtl};

const SCALE: f32 = 2.0;
/// The floors: WCAG 1.4.3 for the label, 1.4.11 for the edge.
const LABEL: f32 = 4.5;
const EDGE: f32 = 3.0;

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Go,
}

fn control(usable: bool, dir: LayoutDirection) -> Element<'static, Msg> {
    column![
        text("anchor"),
        snora::control(text("Save"), dir).on_press_maybe(usable.then_some(Msg::Go)),
        text("below"),
    ]
    .spacing(6.0)
    .into()
}

fn size(host: f32) -> Size {
    let k = host / 16.0;
    Size::new(300.0 * k, 130.0 * k)
}

fn rig(usable: bool, dir: LayoutDirection, host: f32) -> Rig<Msg> {
    Rig::sized_hosted(control(usable, dir), size(host), host)
}

fn px(frame: &[u8], stride: usize, x: usize, y: usize) -> [u8; 4] {
    let i = (y * stride + x) * 4;
    frame[i..i + 4].try_into().unwrap()
}

/// The color in `r` (logical px, read at SCALE) furthest in contrast from `against`: for a thin or anti-aliased mark, a pixel the
/// renderer covered fully, which carries the style's own color.
fn peak_color_in(frame: &[u8], stride: usize, r: Rectangle, against: Color) -> Color {
    let mut best = (against, 1.0);
    let y0 = (r.y.max(0.0) * SCALE) as usize;
    let x0 = (r.x.max(0.0) * SCALE) as usize;
    for y in y0..((r.y + r.height) * SCALE) as usize {
        for x in x0..((r.x + r.width) * SCALE) as usize {
            let c = color_of(px(frame, stride, x, y));
            let q = contrast_ratio(c, against);
            if q > best.1 {
                best = (c, q);
            }
        }
    }
    best.0
}

/// The commonest color in `r` (logical px, read at SCALE): what a label is drawn on.
fn modal_color_in(frame: &[u8], stride: usize, r: Rectangle) -> Color {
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
    color_of(
        counts
            .into_iter()
            .max_by_key(|(_, n)| *n)
            .expect("a region with pixels")
            .0,
    )
}

struct Read {
    /// The label's strongest pixel against what it is drawn on (the commonest color of its box).
    label: f32,
    /// The top edge's strongest pixel against the page.
    edge: f32,
}

/// What a disabled control with this theme, direction and host text size draws.
fn read(theme: &Theme, dir: LayoutDirection, host: f32) -> Read {
    // The control's box is where its enabled twin's focus target is: the layout is the same in every state.
    let target = rig(true, dir, host)
        .targets()
        .first()
        .map(|t| t.bounds)
        .expect("the enabled twin is a focus target");
    let mut off = rig(false, dir, host);
    let label_box = off
        .text_runs()
        .into_iter()
        .find(|(t, _)| t == "Save")
        .expect("the label is drawn")
        .1;
    let frame = off.frame_scaled(theme, SCALE);
    let stride = (size(host).width * SCALE) as usize;
    let page = color_of(px(&frame, stride, 1, 1));
    // A strip along the top edge, 3 px tall (the edge is 1 px; a GPU draws a quad border as a rim, and the corner rounds), over
    // the middle third of the control's width.
    let strip = Rectangle {
        x: target.x + target.width / 3.0,
        y: target.y - 1.0,
        width: target.width / 3.0,
        height: 3.0,
    };
    Read {
        label: {
            let ground = modal_color_in(&frame, stride, label_box);
            contrast_ratio(peak_color_in(&frame, stride, label_box, ground), ground)
        },
        edge: contrast_ratio(peak_color_in(&frame, stride, strip, page), page),
    }
}

/// **A disabled `snora::control` holds its label at 4.5:1 and its edge at 3:1 on iced's `Light` and `Dark`, at 100 % and 200 %
/// text, in both directions of writing** (RFC-151 R-2). The two themes iced's own default disabled look failed on: 1.41:1 and
/// 3.22:1 for the label, and an edge that is not an edge.
///
/// **Premise:** the label and the edge are both found (the strongest pixel of each differs from the page), so that a ratio read
/// as passing is of something drawn.
///
/// **What it would not catch:** a label that is 4.5:1 at its strongest pixel and fainter in its strokes (anti-aliasing is not read),
/// and any theme but these two (the next test reads the edge on all 22).
#[test]
fn light_and_dark_hold_the_label_and_the_edge_at_100_and_200() {
    let mut failures = Vec::new();
    let mut read_cells = 0;
    for (name, theme) in [("Light", Theme::Light), ("Dark", Theme::Dark)] {
        for host in [16.0, 32.0] {
            for dir in [Ltr, Rtl] {
                let r = read(&theme, dir, host);
                read_cells += 1;
                println!(
                    "{name} {}% {dir:?}: label {:.2}:1, edge {:.2}:1",
                    (host / 16.0 * 100.0) as u32,
                    r.label,
                    r.edge
                );
                let what = format!("{name} {}% {dir:?}", (host / 16.0 * 100.0) as u32);
                if r.label < LABEL {
                    failures.push(format!(
                        "{what}: the label is {:.2}:1, under {LABEL}:1",
                        r.label
                    ));
                }
                if r.edge < EDGE {
                    failures.push(format!(
                        "{what}: the edge is {:.2}:1, under {EDGE}:1",
                        r.edge
                    ));
                }
                assert!(
                    r.label > 1.0 && r.edge > 1.0,
                    "premise, {what}: the label ({:.2}) or the edge ({:.2}) is the page's own color: nothing is drawn",
                    r.label,
                    r.edge
                );
            }
        }
    }
    assert_eq!(read_cells, 8, "premise: eight cells are read");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// **The edge holds 3:1 on every stock theme** (`Theme::ALL`, 22 of them), at 100 %, at rest: the set the five form controls' marks
/// hold in `form_unstyled_drawn.rs`. The label is **not** read here, because the five's is not read on these themes either.
#[test]
fn every_stock_theme_holds_the_edge() {
    let themes: Vec<&Theme> = Theme::ALL.iter().collect();
    let cells = par::map(&themes, |theme| {
        let theme: &Theme = theme;
        (theme.to_string(), read(theme, Ltr, 16.0).edge)
    });
    assert_eq!(
        cells.len(),
        Theme::ALL.len(),
        "premise: every stock theme is read"
    );
    let failures: Vec<String> = cells
        .iter()
        .filter(|(_, q)| *q < EDGE)
        .map(|(name, q)| format!("{name}: the edge is {q:.2}:1, under {EDGE}:1"))
        .collect();
    let lowest = cells.iter().map(|(_, q)| *q).fold(f32::MAX, f32::min);
    println!("{} themes; the lowest edge is {lowest:.2}:1", cells.len());
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// **The slash is at the start edge on the engine path** (the `direction` argument of `snora::control`, RFC-151 R-1): wholly on
/// the left of the label left to right, and wholly on the right right to left; read as ink (a pixel unlike what the control is
/// drawn on) in the control's room on each side of the label, clear of its edge.
///
/// **Premise:** the start side has ink in the disabled frame (a slash that was not drawn would read as "nowhere" and pass the other
/// side's test), and **the enabled twin has none on either side** (the room is empty until it is disabled).
#[test]
fn the_slash_is_at_the_start_edge_on_the_engine_path() {
    for theme in [Theme::Light, Theme::Dark] {
        for dir in [Ltr, Rtl] {
            let host = 16.0;
            let ink_of = |usable: bool| -> (bool, bool) {
                let mut r = rig(usable, dir, host);
                let target = rig(true, dir, host).targets()[0].bounds;
                let label = r
                    .text_runs()
                    .into_iter()
                    .find(|(t, _)| t == "Save")
                    .unwrap()
                    .1;
                let frame = r.frame_scaled(&theme, SCALE);
                let stride = (size(host).width * SCALE) as usize;
                let margin = 4.0;
                let band = |x0: f32, x1: f32| Rectangle {
                    x: x0,
                    y: target.y + margin,
                    width: (x1 - x0).max(0.0),
                    height: target.height - 2.0 * margin,
                };
                let left = band(target.x + margin, label.x - 1.0);
                let right = band(
                    label.x + label.width + 1.0,
                    target.x + target.width - margin,
                );
                let ground = color_of(px(
                    &frame,
                    stride,
                    ((target.x + margin) * SCALE) as usize,
                    ((target.y + target.height / 2.0) * SCALE) as usize,
                ));
                let has_ink = |r: Rectangle| {
                    let mut any = false;
                    for y in (r.y * SCALE) as usize..((r.y + r.height) * SCALE) as usize {
                        for x in (r.x * SCALE) as usize..((r.x + r.width) * SCALE) as usize {
                            let p = color_of(px(&frame, stride, x, y));
                            if (p.r - ground.r).abs()
                                + (p.g - ground.g).abs()
                                + (p.b - ground.b).abs()
                                > 0.4
                            {
                                any = true;
                            }
                        }
                    }
                    any
                };
                (has_ink(left), has_ink(right))
            };
            let (left_on, right_on) = ink_of(true);
            assert!(
                !left_on && !right_on,
                "premise, {dir:?}: the enabled control has ink in its room (left {left_on}, right {right_on})"
            );
            let (left, right) = ink_of(false);
            let want = match dir {
                Ltr => (true, false),
                Rtl => (false, true),
            };
            assert_eq!(
                (left, right),
                want,
                "{theme:?} {dir:?}: ink (left, right) of the disabled control"
            );
        }
    }
}
