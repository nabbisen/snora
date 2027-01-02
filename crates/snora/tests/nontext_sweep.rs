//! RFC-135: **every non-text element a reader needs in order to see a control or its state holds 3:1
//! against what is beside it, on the drawn pixels**: a glyph that is not a word, a boundary, a track, a
//! mark and a scrollbar. The non-text half of RFC-131's sweep, on the same scenes
//! (`common/sweep.rs`), in every preset, on every neutral surface, in each state, in both directions.
//!
//! * **A glyph** holds 3:1 if the pixel furthest in contrast from the background beside it, drawn at
//!   twice the pixel density, is at least 3:1 (RFC-131 M-2). The glyph rule lives here;
//!   `text_sweep.rs` keeps the classification (a glyph must be listed as one, so a label cannot dodge
//!   its level).
//! * **A boundary** is the component's visible extent: its **fill or its border, whichever is stronger**,
//!   against what is beside it, on the weakest side of its outline. It is read from a frame drawn at
//!   **4x**, because a 1 px rule is four solid pixels there and still two at 2x, and sampling a thin edge
//!   at a fractional offset is the one place anti-aliasing reaches a boundary.
//!
//! # What is not a gap, and why (RFC-135)
//!
//! Listed in [`EXCEPTIONS`], **each with its reason, and a check that the reason still holds**, so
//! nobody "fixes" a dialog border or a hover tint, and an exception that has stopped being needed fails
//! the test and is removed:
//!
//! * the dialog's and the sheet's **border** against the dimmed page: their **fill** against it is the
//!   boundary a reader sees, and holds 3:1 (the rule above takes the stronger of the two);
//! * a **hover or press tint**: WCAG 1.4.11 does not ask a hover tint for 3:1; RFC-129's cue (the label's
//!   color and a ΔE76 of 3, `text_floor.rs`) carries the state;
//! * the **drop shadow**: decorative;
//! * a **tooltip's border over colored content**: the tooltip floats over whatever is there and is
//!   content, not a control; its text holds its level (`text_sweep.rs`). Over the three neutral surfaces
//!   it is held to 3:1;
//! * **nothing disabled is exempt from 0.74**: **neither the five form controls, nor the text input (RFC-151 Unit 1b), nor a
//!   disabled button or chip is**: a disabled checkbox, toggle, radio group, select, slider and text input, and a disabled
//!   primary, secondary and danger button, filter chip and removable chip, are drawn here (their scenes are `common/sweep.rs`'s
//!   `..., disabled`) and held to 3:1 like an enabled one, the slash included; their labels are held to 4.5:1 by
//!   `text_sweep.rs` (RFC-150 R-8, RFC-151 R-10). **A disabled ghost has no boundary** (it keeps none, by design), so it has no
//!   subject here; its label is held to 4.5:1 like the others.
//!
//! # The tripwires
//!
//! The text sweep's three (`text_sweep.rs`) and a fourth, here: **a file that calls `fill_quad(` itself
//! draws something no `container` reports**, so it needs a finder in this file. Each has a plant.
//!
//! The renderer follows `ICED_TEST_BACKEND` (default tiny-skia); the rendered jobs run it on both.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::{Arc, Mutex};

use common::par;
use common::removal::Rig;
use common::sweep::{
    Kind, Msg, NON_TEXT, ON_MENU, SURFACES, Scene, State, apply_state, build, design_theme, hex,
    leak, menu, page, ratio, scenes, surface_color, sweep_of,
};
use iced::widget::text;
use iced::{Element, Length, Rectangle};
use iced_runtime::core::widget::{Id, Operation};
use snora::design::{Tokens, Tone, button, chip, notice::Notice, widget as dw};
use snora::{AppLayout, LayoutDirection};

/// The slack a 3:1 floor gets for 8-bit rounding of two colors (a ratio moves by about 0.02). Smaller than the
/// text sweep's 0.05: a boundary at 2.97 is under.
const TOLERANCE: f32 = 0.02;

/// The scale boundaries are read at.
const EDGE: usize = 4;

fn px(frame: &[u8], x: usize, y: usize) -> [u8; 3] {
    let i = (y * 800 * EDGE + x) * 4;
    [frame[i], frame[i + 1], frame[i + 2]]
}

// ---- elements --------------------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
enum El {
    Container,
    Target,
}

/// Every container and every focus target in the tree, with its bounds.
fn elements(rig: &mut Rig<Msg>) -> Vec<(El, Rectangle)> {
    struct Collect(Arc<Mutex<Vec<(El, Rectangle)>>>);
    impl Operation for Collect {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn container(&mut self, _id: Option<&Id>, bounds: Rectangle) {
            self.0.lock().unwrap().push((El::Container, bounds));
        }
    }
    let out = Arc::new(Mutex::new(Vec::new()));
    rig.run(Box::new(Collect(out.clone())));
    let mut v = out.lock().unwrap().clone();
    for t in rig.targets() {
        v.push((El::Target, t.bounds));
    }
    v
}

fn rect_of(els: &[(El, Rectangle)], kind: El, w: f32, h: f32) -> Option<Rectangle> {
    els.iter()
        .find(|(k, r)| *k == kind && (r.width - w).abs() < 0.6 && (r.height - h).abs() < 0.6)
        .map(|x| x.1)
}

/// A container of this height at least `min_width` wide (a rule).
fn rule(els: &[(El, Rectangle)], h: f32, min_width: f32, max_width: f32) -> Option<Rectangle> {
    els.iter()
        .find(|(k, r)| {
            *k == El::Container
                && (r.height - h).abs() < 0.6
                && r.width >= min_width
                && r.width <= max_width
        })
        .map(|x| x.1)
}

/// The first container whose size is in the given ranges.
fn sized(els: &[(El, Rectangle)], w: (f32, f32), h: (f32, f32)) -> Option<Rectangle> {
    els.iter()
        .find(|(k, r)| {
            *k == El::Container
                && r.width >= w.0
                && r.width <= w.1
                && r.height >= h.0
                && r.height <= h.1
        })
        .map(|x| x.1)
}

// ---- reading a boundary ------------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
enum Sides {
    All,
    Top,
    Bottom,
    Right,
    Left,
    /// Top and bottom only (a track whose left end is under its bar).
    Vertical,
}

impl Sides {
    fn list(self) -> Vec<u8> {
        match self {
            Sides::All => vec![0, 1, 2, 3],
            Sides::Top => vec![0],
            Sides::Bottom => vec![1],
            Sides::Left => vec![2],
            Sides::Vertical => vec![0, 1],
            Sides::Right => vec![3],
        }
    }
}

/// One side of a rectangle: the **stronger** of its border (the pixel just inside the edge) and its
/// fill (a pixel 3 logical px inside, when the element is thick enough to have one) against the pixel
/// just outside. `None` where the outside is off the window.
fn side(frame: &[u8], r: Rectangle, side: u8) -> Option<(f32, [u8; 3], [u8; 3])> {
    let s = EDGE as f32;
    let (x0, y0, x1, y1) = (
        (r.x * s) as i64,
        (r.y * s) as i64,
        ((r.x + r.width) * s) as i64,
        ((r.y + r.height) * s) as i64,
    );
    let (w, h) = (800 * EDGE as i64, 600 * EDGE as i64);
    let (mx, my) = ((x0 + x1) / 2, (y0 + y1) / 2);
    let depth = (3.0 * s) as i64;
    // (border inside, fill inside, outside), and the thickness of the element across this side.
    let (border, fill, out, thick) = match side {
        0 => ((mx, y0 + 1), (mx, y0 + depth), (mx, y0 - 2), r.height),
        1 => ((mx, y1 - 2), (mx, y1 - depth), (mx, y1 + 1), r.height),
        2 => ((x0 + 1, my), (x0 + depth, my), (x0 - 2, my), r.width),
        _ => ((x1 - 2, my), (x1 - depth, my), (x1 + 1, my), r.width),
    };
    let on = |p: (i64, i64)| p.0 >= 0 && p.1 >= 0 && p.0 < w && p.1 < h;
    if !on(out) || !on(border) {
        return None;
    }
    let outside = px(frame, out.0 as usize, out.1 as usize);
    let b = px(frame, border.0 as usize, border.1 as usize);
    let mut best = (ratio(b, outside), b);
    if thick >= 8.0 && on(fill) {
        let f = px(frame, fill.0 as usize, fill.1 as usize);
        let rf = ratio(f, outside);
        if rf > best.0 {
            best = (rf, f);
        }
    }
    Some((best.0, best.1, outside))
}

/// The weakest of the chosen sides: the whole outline must be seen.
fn boundary(frame: &[u8], r: Rectangle, sides: Sides) -> Option<(f32, [u8; 3], [u8; 3])> {
    let mut v: Vec<_> = sides
        .list()
        .into_iter()
        .filter_map(|s| side(frame, r, s))
        .collect();
    v.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    v.first().copied()
}

/// Border alone, ignoring the fill (the exceptions are about this reading).
fn border_only(frame: &[u8], r: Rectangle, sides: Sides) -> Option<f32> {
    let s = EDGE as f32;
    let mut worst: Option<f32> = None;
    for sd in sides.list() {
        let (x0, y0, x1, y1) = (
            (r.x * s) as i64,
            (r.y * s) as i64,
            ((r.x + r.width) * s) as i64,
            ((r.y + r.height) * s) as i64,
        );
        let (mx, my) = ((x0 + x1) / 2, (y0 + y1) / 2);
        let (b, o) = match sd {
            0 => ((mx, y0 + 1), (mx, y0 - 2)),
            1 => ((mx, y1 - 2), (mx, y1 + 1)),
            2 => ((x0 + 1, my), (x0 - 2, my)),
            _ => ((x1 - 2, my), (x1 + 1, my)),
        };
        if o.0 < 0 || o.1 < 0 || o.0 >= 800 * EDGE as i64 || o.1 >= 600 * EDGE as i64 {
            continue;
        }
        let q = ratio(
            px(frame, b.0 as usize, b.1 as usize),
            px(frame, o.0 as usize, o.1 as usize),
        );
        worst = Some(worst.map_or(q, |w: f32| w.min(q)));
    }
    worst
}

// ---- the subjects ------------------------------------------------------------------------------------------------------------------

/// What a subject picks out of a drawn scene: its rectangle, which sides count, and (for a control) the
/// focus target that the pointer states apply to.
struct Pick {
    rect: Rectangle,
    sides: Sides,
    target: Option<usize>,
}

type Picker = fn(&[(El, Rectangle)], &[Rectangle]) -> Option<Pick>;

struct Subject {
    name: &'static str,
    /// The inventory row (`audit-0-63-a/evidence/non-text-inventory.md`).
    row: &'static str,
    scene: &'static str,
    pick: Picker,
}

fn all(rect: Rectangle, target: Option<usize>) -> Option<Pick> {
    Some(Pick {
        rect,
        sides: Sides::All,
        target,
    })
}

// ---- finders for RFC-134's marks (what the form controls report as containers) ------------------------------------------------

/// The `n`-th square mark of about an em and a quarter (a checkbox's box, a radio's ring), top to bottom: a mark is
/// several nested containers of one size, so rectangles within a pixel of each other are one.
fn square(els: &[(El, Rectangle)], n: usize) -> Option<Rectangle> {
    let mut v: Vec<Rectangle> = els
        .iter()
        .filter(|(k, r)| {
            *k == El::Container
                && (r.width - r.height).abs() < 0.6
                && (16.5..19.0).contains(&r.width)
        })
        .map(|x| x.1)
        .collect();
    v.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    v.dedup_by(|a, b| (a.y - b.y).abs() < 1.0 && (a.x - b.x).abs() < 1.0);
    v.get(n).copied()
}

/// **The status mark's slot** (RFC-143): the square container of about an em that a toast or a notice reports for its mark
/// (`StatusMark` reports its slot as a container, as the slider bar reports its parts). The body text of the presets is 14 to 18
/// px, so the slot is a square of 12 to 20 px; no other container in a toast or a notice scene is.
fn status_slot(els: &[(El, Rectangle)]) -> Option<Rectangle> {
    els.iter()
        .find(|(k, r)| {
            *k == El::Container
                && (r.width - r.height).abs() < 0.6
                && (12.0..20.0).contains(&r.width)
        })
        .map(|x| x.1)
}

/// The mark's slot, as a pick whose every side counts: for the four marks whose outline reaches the slot's edges.
fn mark_outline(els: &[(El, Rectangle)], _t: &[Rectangle]) -> Option<Pick> {
    status_slot(els).and_then(|r| all(r, None))
}

/// The `Debug` mark is a dot in the middle of its slot (5 to 11 of 16), so its outline is the dot's box, not the slot's.
fn mark_dot(els: &[(El, Rectangle)], _t: &[Rectangle]) -> Option<Pick> {
    status_slot(els).and_then(|r| {
        let k = r.width / 16.0;
        all(
            Rectangle {
                x: r.x + 5.0 * k,
                y: r.y + 5.0 * k,
                width: 6.0 * k,
                height: 6.0 * k,
            },
            None,
        )
    })
}

/// **A tag's box** (RFC-141): a container a label's line plus a chip's padding tall (20 to 40 px at the presets' sizes) and
/// a few labels wide, which the tag scene holds one of (the page's containers are far larger).
fn tag_box(els: &[(El, Rectangle)]) -> Option<Rectangle> {
    els.iter()
        .find(|(k, r)| {
            *k == El::Container
                && (20.0..40.0).contains(&r.height)
                && (20.0..200.0).contains(&r.width)
        })
        .map(|x| x.1)
}

/// **A disabled button's or chip's box** (RFC-151): a disabled control is no focus target, so the box is taken from the
/// container an iced button reports. `n`-th by position, left to right (a removable chip has two); a button or a chip is a line
/// and its padding tall (20 to 60 px at the presets' sizes), where the page's containers are far larger.
fn disabled_box(els: &[(El, Rectangle)], n: usize) -> Option<Rectangle> {
    let mut v: Vec<Rectangle> = els
        .iter()
        .filter(|(k, r)| {
            *k == El::Container
                && (20.0..60.0).contains(&r.height)
                && (20.0..300.0).contains(&r.width)
        })
        .map(|x| x.1)
        .collect();
    v.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    v.dedup_by(|a, b| (a.y - b.y).abs() < 1.0 && (a.x - b.x).abs() < 1.0);
    v.get(n).copied()
}

/// A toggler's track: twice as wide as it is tall.
fn track_of_toggler(els: &[(El, Rectangle)]) -> Option<Rectangle> {
    els.iter()
        .find(|(k, r)| {
            *k == El::Container
                && (16.5..19.0).contains(&r.height)
                && (r.width - 2.0 * r.height).abs() < 1.0
        })
        .map(|x| x.1)
}

/// A toggler's thumb: the disc inside a slot, a little under an em.
fn thumb_of_toggler(els: &[(El, Rectangle)]) -> Option<Rectangle> {
    els.iter()
        .find(|(k, r)| {
            *k == El::Container
                && (r.width - r.height).abs() < 0.6
                && (10.5..12.5).contains(&r.width)
        })
        .map(|x| x.1)
}

/// A part of a slider's bar the bar reports: a container as thin as a track, that `keep` holds.
fn bar_part(els: &[(El, Rectangle)], keep: impl Fn(&Rectangle) -> bool) -> Option<Rectangle> {
    els.iter()
        .find(|(k, r)| *k == El::Container && r.height < 10.0 && r.height > 3.0 && keep(r))
        .map(|x| x.1)
}

/// The text input's box in its scenes: the one container of the width `common/sweep.rs` gives it.
fn field_box(els: &[(El, Rectangle)]) -> Option<Rectangle> {
    sized(
        els,
        (
            common::sweep::FIELD_WIDTH - 0.6,
            common::sweep::FIELD_WIDTH + 0.6,
        ),
        (20.0, 120.0),
    )
}

fn subjects() -> Vec<Subject> {
    vec![
        Subject {
            name: "primary button vs its surface",
            row: "1",
            scene: "button, primary",
            pick: |_, t| all(t[0], Some(0)),
        },
        Subject {
            name: "danger button vs its surface",
            row: "2",
            scene: "button, danger",
            pick: |_, t| all(t[0], Some(0)),
        },
        Subject {
            name: "secondary button border vs its surface",
            row: "3",
            scene: "button, secondary",
            pick: |_, t| all(t[0], Some(0)),
        },
        Subject {
            name: "selected chip vs its surface",
            row: "7",
            scene: "filter chip, selected",
            pick: |_, t| all(t[0], Some(0)),
        },
        Subject {
            name: "unselected chip outline vs its surface",
            row: "8",
            scene: "filter chip, unselected",
            pick: |_, t| all(t[0], Some(0)),
        },
        Subject {
            // RFC-141: a tag is not a control, so there is no focus target to take the box from: it is the one
            // container of a chip's size in the scene (a label's line and a chip's padding).
            name: "tag outline vs its surface",
            row: "141",
            scene: "tag",
            pick: |e, _| tag_box(e).and_then(|r| all(r, None)),
        },
        Subject {
            name: "notice tone bar vs the notice (info)",
            row: "12",
            scene: "notice, info",
            pick: |e, _| {
                rect_of(e, El::Container, 4.0, 59.0).map(|rect| Pick {
                    rect,
                    sides: Sides::Right,
                    target: None,
                })
            },
        },
        Subject {
            name: "notice tone bar vs the notice (neutral)",
            row: "12",
            scene: "notice, neutral",
            pick: |e, _| {
                rect_of(e, El::Container, 4.0, 59.0).map(|rect| Pick {
                    rect,
                    sides: Sides::Right,
                    target: None,
                })
            },
        },
        Subject {
            name: "notice outer border vs the page (info)",
            row: "13",
            scene: "notice, info",
            pick: |e, _| sized(e, (700.0, 790.0), (50.0, 70.0)).and_then(|r| all(r, None)),
        },
        Subject {
            name: "notice outer border vs the page (neutral)",
            row: "13",
            scene: "notice, neutral",
            pick: |e, _| sized(e, (700.0, 790.0), (50.0, 70.0)).and_then(|r| all(r, None)),
        },
        Subject {
            name: "toast fill vs the page (info)",
            row: "16",
            scene: "toast, info",
            pick: |e, _| rect_of(e, El::Container, 360.0, 72.0).and_then(|r| all(r, None)),
        },
        Subject {
            name: "toast fill vs the page (error)",
            row: "16",
            scene: "toast, error",
            pick: |e, _| rect_of(e, El::Container, 360.0, 72.0).and_then(|r| all(r, None)),
        },
        Subject {
            name: "toast fill vs the page (success)",
            row: "16",
            scene: "toast, success",
            pick: |e, _| rect_of(e, El::Container, 360.0, 72.0).and_then(|r| all(r, None)),
        },
        Subject {
            name: "toast fill vs the page (warning)",
            row: "16",
            scene: "toast, warning",
            pick: |e, _| rect_of(e, El::Container, 360.0, 72.0).and_then(|r| all(r, None)),
        },
        Subject {
            name: "toast fill vs the page (Debug)",
            row: "16",
            scene: "toast, debug",
            pick: |e, _| rect_of(e, El::Container, 360.0, 72.0).and_then(|r| all(r, None)),
        },
        Subject {
            name: "toast mark vs its fill (info)",
            row: "143",
            scene: "toast, info",
            pick: mark_outline,
        },
        Subject {
            name: "toast mark vs its fill (success)",
            row: "143",
            scene: "toast, success",
            pick: mark_outline,
        },
        Subject {
            name: "toast mark vs its fill (warning)",
            row: "143",
            scene: "toast, warning",
            pick: mark_outline,
        },
        Subject {
            name: "toast mark vs its fill (error)",
            row: "143",
            scene: "toast, error",
            pick: mark_outline,
        },
        Subject {
            name: "toast mark vs its fill (Debug)",
            row: "143",
            scene: "toast, debug",
            pick: mark_dot,
        },
        Subject {
            name: "notice mark vs the notice (info)",
            row: "143",
            scene: "notice, info",
            pick: mark_outline,
        },
        Subject {
            name: "notice mark vs the notice (success)",
            row: "143",
            scene: "notice, success",
            pick: mark_outline,
        },
        Subject {
            name: "notice mark vs the notice (warning)",
            row: "143",
            scene: "notice, warning",
            pick: mark_outline,
        },
        Subject {
            name: "notice mark vs the notice (danger)",
            row: "143",
            scene: "notice, danger",
            pick: mark_outline,
        },
        Subject {
            name: "tab bar rule vs the page",
            row: "18",
            scene: "tab bar",
            pick: |e, _| {
                rule(e, 1.0, 700.0, 800.0).map(|rect| Pick {
                    rect,
                    sides: Sides::Bottom,
                    target: None,
                })
            },
        },
        Subject {
            name: "active tab underline vs the bar",
            row: "19",
            scene: "tab bar",
            pick: |e, _| {
                rule(e, 2.0, 20.0, 200.0).map(|rect| Pick {
                    rect,
                    sides: Sides::Top,
                    target: None,
                })
            },
        },
        Subject {
            name: "breadcrumb ancestor rule vs the page",
            row: "21",
            scene: "breadcrumb",
            pick: |e, _| {
                rule(e, 1.0, 10.0, 200.0).map(|rect| Pick {
                    rect,
                    sides: Sides::Bottom,
                    target: None,
                })
            },
        },
        Subject {
            name: "active rail item vs the rail (names beneath)",
            row: "24",
            scene: "sidebar, names beneath",
            pick: |_, t| all(t[1], Some(1)),
        },
        Subject {
            name: "active rail item vs the rail (names beside)",
            row: "24",
            scene: "sidebar, names beside",
            pick: |_, t| all(t[1], Some(1)),
        },
        Subject {
            name: "header chrome border vs the page",
            row: "29",
            scene: "header",
            pick: |e, _| sized(e, (700.0, 790.0), (40.0, 50.0)).and_then(|r| all(r, None)),
        },
        Subject {
            name: "footer chrome border vs the page",
            row: "29",
            scene: "footer",
            pick: |e, _| sized(e, (700.0, 790.0), (30.0, 45.0)).and_then(|r| all(r, None)),
        },
        Subject {
            name: "menu dropdown card vs the page",
            row: "30",
            scene: "header with an open menu",
            pick: |e, _| {
                // The outermost container under the header that is not the window: the card.
                e.iter()
                    .filter(|(k, r)| {
                        *k == El::Container
                            && r.width < 400.0
                            && r.height >= 40.0
                            && r.height < 300.0
                            && r.y > 30.0
                    })
                    .max_by(|a, b| (a.1.width * a.1.height).total_cmp(&(b.1.width * b.1.height)))
                    .and_then(|x| all(x.1, None))
            },
        },
        Subject {
            name: "card::surface border vs the page",
            row: "37",
            scene: "card, surface",
            pick: |e, _| sized(e, (30.0, 200.0), (30.0, 80.0)).and_then(|r| all(r, None)),
        },
        Subject {
            name: "card::raised border vs the page, shadow beside it",
            row: "38",
            scene: "card, raised",
            pick: |e, _| sized(e, (30.0, 200.0), (30.0, 80.0)).and_then(|r| all(r, None)),
        },
        Subject {
            name: "card::selected 2 px border vs the page",
            row: "39",
            scene: "card, selected",
            pick: |e, _| sized(e, (30.0, 200.0), (30.0, 80.0)).and_then(|r| all(r, None)),
        },
        // ---- RFC-134: the five form controls ----------------------------------------------------------------------------------
        Subject {
            name: "checkbox box (checked) vs its surface",
            row: "134",
            scene: "checkbox, checked",
            pick: |e, _| square(e, 0).and_then(|r| all(r, Some(0))),
        },
        Subject {
            name: "checkbox box (unchecked) outline vs its surface",
            row: "134",
            scene: "checkbox, unchecked",
            pick: |e, _| square(e, 0).and_then(|r| all(r, Some(0))),
        },
        Subject {
            name: "toggler track (on) vs its surface",
            row: "134",
            scene: "toggler, on",
            pick: |e, _| track_of_toggler(e).and_then(|r| all(r, Some(0))),
        },
        Subject {
            name: "toggler track (off) outline vs its surface",
            row: "134",
            scene: "toggler, off",
            pick: |e, _| track_of_toggler(e).and_then(|r| all(r, Some(0))),
        },
        Subject {
            name: "toggler thumb (on) vs its track",
            row: "134",
            scene: "toggler, on",
            pick: |e, _| thumb_of_toggler(e).and_then(|r| all(r, Some(0))),
        },
        Subject {
            name: "toggler thumb (off) vs its track",
            row: "134",
            scene: "toggler, off",
            pick: |e, _| thumb_of_toggler(e).and_then(|r| all(r, Some(0))),
        },
        Subject {
            name: "radio dot ring (unselected) vs its surface",
            row: "134",
            scene: "radio group",
            pick: |e, _| square(e, 0).and_then(|r| all(r, Some(0))),
        },
        Subject {
            name: "radio dot ring (selected) vs its surface",
            row: "134",
            scene: "radio group",
            pick: |e, _| square(e, 1).and_then(|r| all(r, Some(0))),
        },
        Subject {
            name: "radio dot (selected) vs its ring",
            row: "134",
            scene: "radio group",
            pick: |e, _| {
                // The three options each hold a disc; the selected one is the second.
                let mut discs: Vec<Rectangle> = e
                    .iter()
                    .filter(|(k, r)| {
                        *k == El::Container
                            && (9.0..10.5).contains(&r.width)
                            && (9.0..10.5).contains(&r.height)
                    })
                    .map(|x| x.1)
                    .collect();
                discs.sort_by(|a, b| a.y.total_cmp(&b.y));
                discs.dedup_by(|a, b| (a.y - b.y).abs() < 1.0);
                discs.get(1).copied().and_then(|r| all(r, Some(0)))
            },
        },
        // RFC-138: the same marks of the group laid out in a row (the three options share a line, the selected one the middle).
        Subject {
            name: "radio dot ring (unselected), horizontal, vs its surface",
            row: "138",
            scene: "radio group, horizontal",
            pick: |e, _| square(e, 0).and_then(|r| all(r, Some(0))),
        },
        Subject {
            name: "radio dot ring (selected), horizontal, vs its surface",
            row: "138",
            scene: "radio group, horizontal",
            pick: |e, _| square(e, 1).and_then(|r| all(r, Some(0))),
        },
        Subject {
            name: "radio dot (selected), horizontal, vs its ring",
            row: "138",
            scene: "radio group, horizontal",
            pick: |e, _| {
                // The three options share a line and the selected one is the middle one, so by x it is the second disc
                // whichever way the line is mirrored.
                let mut discs: Vec<Rectangle> = e
                    .iter()
                    .filter(|(k, r)| {
                        *k == El::Container
                            && (9.0..10.5).contains(&r.width)
                            && (9.0..10.5).contains(&r.height)
                    })
                    .map(|x| x.1)
                    .collect();
                discs.sort_by(|a, b| a.x.total_cmp(&b.x));
                discs.dedup_by(|a, b| (a.y - b.y).abs() < 1.0 && (a.x - b.x).abs() < 1.0);
                discs.get(1).copied().and_then(|r| all(r, Some(0)))
            },
        },
        Subject {
            name: "slider track vs its surface",
            row: "134",
            scene: "slider",
            pick: |e, _| {
                bar_part(e, |r| r.width > 100.0).map(|r| Pick {
                    rect: r,
                    sides: Sides::Vertical,
                    target: Some(0),
                })
            },
        },
        Subject {
            name: "slider fill vs its surface",
            row: "134",
            scene: "slider",
            pick: |e, _| {
                // The filled part is the thin container that is not the track: shorter than it.
                let track = bar_part(e, |r| r.width > 100.0)?;
                bar_part(e, |r| r.width < track.width - 1.0 && r.width > 10.0).map(|r| Pick {
                    rect: r,
                    sides: Sides::Vertical,
                    target: Some(0),
                })
            },
        },
        Subject {
            name: "slider thumb vs what is beside it",
            row: "134",
            scene: "slider",
            pick: |e, _| {
                e.iter()
                    .find(|(k, r)| {
                        *k == El::Container
                            && (r.width - r.height).abs() < 0.6
                            && (16.0..19.0).contains(&r.width)
                    })
                    .and_then(|x| all(x.1, Some(0)))
            },
        },
        Subject {
            name: "select trigger outline vs its surface",
            row: "134",
            scene: "select, closed",
            pick: |e, _| {
                // The control reports its own box; the outline is the widest container inside it (the control's
                // padding is the sides'), then comes the face's own content. So: the widest that is narrower than
                // the widest.
                let of_size: Vec<Rectangle> = e
                    .iter()
                    .filter(|(k, r)| {
                        *k == El::Container
                            && (60.0..300.0).contains(&r.width)
                            && (20.0..40.0).contains(&r.height)
                    })
                    .map(|x| x.1)
                    .collect();
                let widest = of_size.iter().map(|r| r.width).fold(0.0, f32::max);
                of_size
                    .into_iter()
                    .filter(|r| r.width < widest - 1.0)
                    .max_by(|a, b| a.width.total_cmp(&b.width))
                    .and_then(|r| all(r, Some(0)))
            },
        },
        Subject {
            name: "select dropdown card vs the page",
            row: "134",
            scene: "select, open",
            pick: |e, t| {
                // The card opens **just under the trigger**: its top is found from the trigger's own bottom (the first focus
                // target), within a few px for the gap and the ring's reach, not from a literal y that a change of the control's
                // height or the gap would move (the list's room grew by 2 px at 0.68).
                let bottom = t[0].y + t[0].height;
                e.iter()
                    .filter(|(k, r)| {
                        *k == El::Container
                            && r.width < 400.0
                            && r.height >= 40.0
                            && r.height < 300.0
                            && r.y >= bottom - 2.0
                            && r.y < bottom + 10.0
                    })
                    .max_by(|a, b| (a.1.width * a.1.height).total_cmp(&(b.1.width * b.1.height)))
                    .and_then(|x| all(x.1, None))
            },
        },
        // ---- RFC-151 R-10: the buttons and chips while they cannot be used. Their edge is the palette's `border` and holds 3:1
        // as an enabled one's does (a selected chip's muted fill is its edge too); a ghost keeps no boundary, so it has no subject.
        Subject {
            name: "primary button (unavailable) edge vs its surface",
            row: "151",
            scene: "button, primary, disabled",
            pick: |e, _| disabled_box(e, 0).and_then(|r| all(r, None)),
        },
        Subject {
            name: "secondary button (unavailable) edge vs its surface",
            row: "151",
            scene: "button, secondary, disabled",
            pick: |e, _| disabled_box(e, 0).and_then(|r| all(r, None)),
        },
        Subject {
            name: "danger button (unavailable) edge vs its surface",
            row: "151",
            scene: "button, danger, disabled",
            pick: |e, _| disabled_box(e, 0).and_then(|r| all(r, None)),
        },
        Subject {
            name: "selected chip (unavailable) vs its surface",
            row: "151",
            scene: "filter chip, selected, disabled",
            pick: |e, _| disabled_box(e, 0).and_then(|r| all(r, None)),
        },
        Subject {
            name: "unselected chip (unavailable) outline vs its surface",
            row: "151",
            scene: "filter chip, unselected, disabled",
            pick: |e, _| disabled_box(e, 0).and_then(|r| all(r, None)),
        },
        Subject {
            // The two parts of a selected chip are one filled shape: the boundary is the outside of both, so the box is their
            // union (read part by part, the side where they meet is a fill against the same fill, 1.00:1, and no boundary).
            name: "removable chip, selected (unavailable) vs its surface",
            row: "151",
            scene: "removable chip, selected, disabled",
            pick: |e, _| {
                let (a, b) = (disabled_box(e, 0)?, disabled_box(e, 1)?);
                let (x, y) = (a.x.min(b.x), a.y.min(b.y));
                all(
                    Rectangle {
                        x,
                        y,
                        width: (a.x + a.width).max(b.x + b.width) - x,
                        height: (a.y + a.height).max(b.y + b.height) - y,
                    },
                    None,
                )
            },
        },
        Subject {
            name: "removable chip, unselected (unavailable) label part outline vs its surface",
            row: "151",
            scene: "removable chip, unselected, disabled",
            pick: |e, _| disabled_box(e, 0).and_then(|r| all(r, None)),
        },
        Subject {
            name: "removable chip, unselected (unavailable) remove part outline vs its surface",
            row: "151",
            scene: "removable chip, unselected, disabled",
            pick: |e, _| disabled_box(e, 1).and_then(|r| all(r, None)),
        },
        // ---- RFC-150 R-8: the five form controls while they cannot be used. Their marks are in the outline color and not
        // faded, so each holds 3:1 as an enabled one does; no control to point at, so no pointer state.
        Subject {
            name: "checkbox box (checked, disabled) vs its surface",
            row: "150",
            scene: "checkbox, checked, disabled",
            pick: |e, _| square(e, 0).and_then(|r| all(r, None)),
        },
        Subject {
            name: "checkbox box (unchecked, disabled) outline vs its surface",
            row: "150",
            scene: "checkbox, unchecked, disabled",
            pick: |e, _| square(e, 0).and_then(|r| all(r, None)),
        },
        Subject {
            name: "toggler track (on, disabled) vs its surface",
            row: "150",
            scene: "toggler, on, disabled",
            pick: |e, _| track_of_toggler(e).and_then(|r| all(r, None)),
        },
        Subject {
            name: "toggler track (off, disabled) outline vs its surface",
            row: "150",
            scene: "toggler, off, disabled",
            pick: |e, _| track_of_toggler(e).and_then(|r| all(r, None)),
        },
        Subject {
            name: "toggler thumb (on, disabled) vs its track",
            row: "150",
            scene: "toggler, on, disabled",
            pick: |e, _| thumb_of_toggler(e).and_then(|r| all(r, None)),
        },
        Subject {
            name: "toggler thumb (off, disabled) vs its track",
            row: "150",
            scene: "toggler, off, disabled",
            pick: |e, _| thumb_of_toggler(e).and_then(|r| all(r, None)),
        },
        Subject {
            name: "radio ring (not chosen, disabled) vs its surface",
            row: "150",
            scene: "radio group, disabled",
            pick: |e, _| square(e, 0).and_then(|r| all(r, None)),
        },
        Subject {
            name: "radio disc (chosen, disabled) vs its surface",
            row: "150",
            scene: "radio group, disabled",
            pick: |e, _| square(e, 1).and_then(|r| all(r, None)),
        },
        Subject {
            name: "slider track (disabled) vs its surface",
            row: "150",
            scene: "slider, disabled",
            pick: |e, _| {
                bar_part(e, |r| r.width > 100.0).map(|r| Pick {
                    rect: r,
                    sides: Sides::Vertical,
                    target: None,
                })
            },
        },
        Subject {
            name: "slider fill (disabled) vs its surface",
            row: "150",
            scene: "slider, disabled",
            pick: |e, _| {
                let track = bar_part(e, |r| r.width > 100.0)?;
                bar_part(e, |r| r.width < track.width - 1.0 && r.width > 10.0).map(|r| Pick {
                    rect: r,
                    sides: Sides::Vertical,
                    target: None,
                })
            },
        },
        Subject {
            name: "slider thumb (disabled) vs what is beside it",
            row: "150",
            scene: "slider, disabled",
            pick: |e, _| {
                e.iter()
                    .find(|(k, r)| {
                        *k == El::Container
                            && (r.width - r.height).abs() < 0.6
                            && (16.0..19.0).contains(&r.width)
                    })
                    .and_then(|x| all(x.1, None))
            },
        },
        Subject {
            name: "select trigger outline (disabled) vs its surface",
            row: "150",
            scene: "select, closed, disabled",
            pick: |e, _| {
                let of_size: Vec<Rectangle> = e
                    .iter()
                    .filter(|(k, r)| {
                        *k == El::Container
                            && (60.0..300.0).contains(&r.width)
                            && (20.0..40.0).contains(&r.height)
                    })
                    .map(|x| x.1)
                    .collect();
                let widest = of_size.iter().map(|r| r.width).fold(0.0, f32::max);
                of_size
                    .into_iter()
                    .filter(|r| r.width < widest - 1.0)
                    .max_by(|a, b| a.width.total_cmp(&b.width))
                    .and_then(|r| all(r, None))
            },
        },
        // RFC-151 Unit 1b (R-5): the text input's edge, at rest, hovered and (pressed: a press focuses it) focused, with a value and
        // with its hint, and while it cannot be used. The field is the one box of its width in the scene.
        Subject {
            name: "text input edge vs its surface",
            row: "151",
            scene: "text input",
            pick: |e, _| field_box(e).and_then(|r| all(r, Some(0))),
        },
        Subject {
            name: "text input edge (hint) vs its surface",
            row: "151",
            scene: "text input, hint",
            pick: |e, _| field_box(e).and_then(|r| all(r, Some(0))),
        },
        Subject {
            name: "text input edge (disabled) vs its surface",
            row: "151",
            scene: "text input, disabled",
            pick: |e, _| field_box(e).and_then(|r| all(r, None)),
        },
        Subject {
            name: "progress::card border vs the page",
            row: "41",
            scene: "progress card",
            pick: |e, _| sized(e, (700.0, 790.0), (50.0, 80.0)).and_then(|r| all(r, None)),
        },
    ]
}

/// Hover and press tints (rows 4, 20, 23, 25): an exception (RFC-135), measured so the exception is live.
fn tints() -> Vec<Subject> {
    vec![
        Subject {
            name: "hover tint: a ghost button",
            row: "4",
            scene: "button, ghost",
            pick: |_, t| all(t[0], Some(0)),
        },
        Subject {
            name: "hover tint: an inactive tab",
            row: "20",
            scene: "tab bar",
            pick: |_, t| all(t[0], Some(0)),
        },
        Subject {
            name: "hover tint: an ancestor crumb",
            row: "23",
            scene: "breadcrumb",
            pick: |_, t| all(t[0], Some(0)),
        },
        Subject {
            name: "hover tint: an inactive rail item",
            row: "25",
            scene: "sidebar, names beneath",
            pick: |_, t| all(t[0], Some(0)),
        },
    ]
}

/// The scenes this file adds to `common/sweep.rs`' (they hold no text of their own to name).
fn scene_named(name: &str) -> Scene {
    scenes()
        .into_iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("no scene {name:?}"))
}

#[derive(Debug, Clone)]
struct Cell {
    preset: &'static str,
    subject: String,
    row: &'static str,
    surface: &'static str,
    direction: LayoutDirection,
    state: &'static str,
    ratio: f32,
    inside: [u8; 3],
    outside: [u8; 3],
}

/// Every subject of `list`, in every preset, on every surface, in each state and each direction.
///
/// **Each frame is drawn once** (0.64 housekeeping, B-1 (i)): subjects are grouped by scene, and for a
/// scene, a preset, a surface and a direction the rest frame is drawn once, and the hovered and the
/// pressed frame of each control once, whatever number of subjects read it. The rig that found the
/// subjects' elements is the one the rest frame is drawn on, so no rig is built only to look.
fn sweep_list(list: Vec<Subject>) -> Vec<Cell> {
    // Scenes in the order they first appear, each with the subjects that read it.
    let mut by_scene: Vec<(&'static str, Vec<&Subject>)> = Vec::new();
    for sub in &list {
        match by_scene.iter_mut().find(|(name, _)| *name == sub.scene) {
            Some((_, subs)) => subs.push(sub),
            None => by_scene.push((sub.scene, vec![sub])),
        }
    }
    // The presets are drawn on threads of their own and put back in preset order (`common/par.rs`): the cells come out
    // exactly as they did when one thread drew them all.
    let parts = par::by_preset(|preset, tokens| {
        let mut cells = Vec::new();
        let t = leak(tokens);
        let theme = design_theme(t);
        for (scene_name, subs) in &by_scene {
            let sc = scene_named(scene_name);
            let dirs: &[LayoutDirection] = if sc.directional {
                &[LayoutDirection::Ltr, LayoutDirection::Rtl]
            } else {
                &[LayoutDirection::Ltr]
            };
            let surfaces: &[&'static str] = if sc.own_page {
                &["(own page)"]
            } else {
                &SURFACES
            };
            for &dir in dirs {
                for &surface in surfaces {
                    let mut rest = Rig::new(build(&sc, t, surface, dir));
                    let els = elements(&mut rest);
                    let targets: Vec<Rectangle> =
                        rest.targets().into_iter().map(|x| x.bounds).collect();
                    let firsts: Vec<Pick> = subs
                        .iter()
                        .map(|sub| {
                            (sub.pick)(&els, &targets).unwrap_or_else(|| {
                                panic!(
                                    "{preset} / {} / {surface} / {dir:?}: the subject's element was not found in the scene",
                                    sub.name
                                )
                            })
                        })
                        .collect();
                    // The frames to draw: the rest frame, and the hovered and the pressed frame of
                    // each control some subject's pointer states apply to.
                    let mut frames: Vec<(&'static str, Option<usize>, State)> =
                        vec![("rest", None, State::Rest)];
                    if sc.states {
                        for first in &firsts {
                            let Some(i) = first.target else { continue };
                            for (label, state) in
                                [("hovered", State::Hovered), ("pressed", State::Pressed)]
                            {
                                if !frames.iter().any(|f| f.1 == Some(i) && f.2 == state) {
                                    frames.push((label, Some(i), state));
                                }
                            }
                        }
                    }
                    let mut hot: Option<Rig<Msg>> = None;
                    for (label, target, state) in frames {
                        let rig: &mut Rig<Msg> = if state == State::Rest {
                            &mut rest
                        } else {
                            let mut r = Rig::new(build(&sc, t, surface, dir));
                            let tb =
                                r.targets()[target.expect("a pointer state has a control")].bounds;
                            apply_state(&mut r, tb, state);
                            hot.insert(r)
                        };
                        let els = elements(rig);
                        let targets: Vec<Rectangle> =
                            rig.targets().into_iter().map(|x| x.bounds).collect();
                        let frame = rig.frame_scaled(&theme, EDGE as f32);
                        for (sub, first) in subs.iter().zip(&firsts) {
                            // A subject reads the pointer states of its own control, and the rest frame.
                            if state != State::Rest && first.target != target {
                                continue;
                            }
                            let Some(p) = (sub.pick)(&els, &targets) else {
                                continue;
                            };
                            if let Some((r, a, b)) = boundary(&frame, p.rect, p.sides) {
                                cells.push(Cell {
                                    preset,
                                    subject: sub.name.to_owned(),
                                    row: sub.row,
                                    surface,
                                    direction: dir,
                                    state: label,
                                    ratio: r,
                                    inside: a,
                                    outside: b,
                                });
                            }
                        }
                    }
                }
            }
        }
        cells
    });
    parts.into_iter().flatten().collect()
}
fn under(cells: &[Cell]) -> Vec<String> {
    cells
        .iter()
        .filter(|c| c.ratio + TOLERANCE < NON_TEXT)
        .map(|c| {
            format!(
                "row {} | {} / {} / {} / {:?} / {}: {:.2}:1 ({} against {})",
                c.row,
                c.preset,
                c.subject,
                c.surface,
                c.direction,
                c.state,
                c.ratio,
                hex(c.inside),
                hex(c.outside)
            )
        })
        .collect()
}

// ---- the subjects that are not one container's edge -------------------------------------------------------------------------------

fn on(t: &'static Tokens, surface: &str, el: Element<'static, Msg>) -> Element<'static, Msg> {
    let c = surface_color(t, surface);
    let fill = iced::Color {
        r: c.r,
        g: c.g,
        b: c.b,
        a: c.a,
    };
    iced::widget::container(el)
        .padding(20)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| iced::widget::container::Style {
            background: Some(fill.into()),
            ..Default::default()
        })
        .into()
}

#[allow(clippy::too_many_arguments)] // a row of the table, built where it is measured
fn cell(
    preset: &'static str,
    subject: &str,
    row: &'static str,
    surface: &'static str,
    state: &'static str,
    r: f32,
    a: [u8; 3],
    b: [u8; 3],
) -> Cell {
    Cell {
        preset,
        subject: subject.to_owned(),
        row,
        surface,
        direction: LayoutDirection::Ltr,
        state,
        ratio: r,
        inside: a,
        outside: b,
    }
}

fn top_and_bottom() -> Sides {
    Sides::Vertical
}

/// **The progress bar** (rows 41, 42): the track against what it sits on (its outline, or its fill, whichever is
/// stronger, on its top and bottom edges: the left one is under the bar), the bar against the track, and the
/// bar against what it sits on. Six tones, on the three surfaces (the row) and inside the card (the card).
fn progress_cells(out: &mut Vec<Cell>) {
    const TONES: [(&str, Tone); 6] = [
        ("accent", Tone::Accent),
        ("success", Tone::Success),
        ("warning", Tone::Warning),
        ("danger", Tone::Danger),
        ("info", Tone::Info),
        ("neutral", Tone::Neutral),
    ];
    let parts = par::by_preset(|preset, tokens| {
        let mut part = Vec::new();
        let t = leak(tokens);
        let theme = design_theme(t);
        for (scene, surfaces) in [
            ("progress row", SURFACES.to_vec()),
            ("progress card", vec!["background"]),
        ] {
            for surface in surfaces {
                for (tn, tone) in TONES {
                    let el = if scene == "progress row" {
                        snora::design::progress::row(
                            t,
                            "Progress",
                            Some(0.5),
                            tone,
                            snora::LayoutDirection::Ltr,
                        )
                    } else {
                        snora::design::progress::card(
                            t,
                            "Progress",
                            Some(0.5),
                            tone,
                            snora::LayoutDirection::Ltr,
                        )
                    };
                    let mut rig = Rig::new(on(t, surface, el));
                    let els = elements(&mut rig);
                    let frame = rig.frame_scaled(&theme, EDGE as f32);
                    let rr = sized(&els, (700.0, 790.0), (30.0, 36.0)).expect("the progress row");
                    let s = EDGE as f32;
                    // the bar's rows: the bottom 8 logical px of the row
                    let bar = Rectangle {
                        x: rr.x,
                        y: rr.y + rr.height - 8.0,
                        width: rr.width,
                        height: 8.0,
                    };
                    let unfilled = Rectangle {
                        x: rr.x + rr.width * 0.5,
                        width: rr.width * 0.5,
                        ..bar
                    };
                    let mid = ((bar.y + 4.0) * s) as usize;
                    let above = ((bar.y - 3.0) * s) as usize;
                    let fill_x = ((rr.x + rr.width * 0.25) * s) as usize;
                    let track_x = ((rr.x + rr.width * 0.75) * s) as usize;
                    let (barc, trackc, pagec) = (
                        px(&frame, fill_x, mid),
                        px(&frame, track_x, mid),
                        px(&frame, track_x, above),
                    );
                    let name = |what: &str| format!("progress {what} ({tn})");
                    if let Some((r, a, b)) = boundary(&frame, unfilled, top_and_bottom()) {
                        part.push(cell(
                            preset,
                            &name("track vs what it sits on"),
                            "41",
                            scene_surface(scene, surface),
                            "rest",
                            r,
                            a,
                            b,
                        ));
                    }
                    part.push(cell(
                        preset,
                        &name("bar vs the track"),
                        "42",
                        scene_surface(scene, surface),
                        "rest",
                        ratio(barc, trackc),
                        barc,
                        trackc,
                    ));
                    part.push(cell(
                        preset,
                        &name("bar vs what it sits on"),
                        "42",
                        scene_surface(scene, surface),
                        "rest",
                        ratio(barc, pagec),
                        barc,
                        pagec,
                    ));
                }
            }
        }
        part
    });
    out.extend(parts.into_iter().flatten());
}

fn scene_surface(scene: &str, surface: &'static str) -> &'static str {
    if scene == "progress card" {
        "card on background"
    } else {
        surface
    }
}

/// **The link's underline** (row 6): the label's color, a rule under it, against the page; read as a run (ink against the
/// modal color) in the band under the label, at rest, hovered and pressed.
fn link_cells(out: &mut Vec<Cell>) {
    let parts = par::by_preset(|preset, tokens| {
        let mut part = Vec::new();
        let t = leak(tokens);
        let theme = design_theme(t);
        for surface in SURFACES {
            for (label, state) in [
                ("rest", State::Rest),
                ("hovered", State::Hovered),
                ("pressed", State::Pressed),
            ] {
                let mut rig = Rig::new(on(t, surface, button::link(t, "Open", Msg::Go).into()));
                let tb = rig.targets()[0].bounds;
                apply_state(&mut rig, tb, state);
                let frame = rig.frame_scaled(&theme, common::sweep::SCALE as f32);
                let band = Rectangle {
                    x: tb.x,
                    y: tb.y + tb.height - 6.0,
                    width: tb.width,
                    height: 6.0,
                };
                // A link with no underline ink in its band is the one rule for a blank run (RFC-155 A-2): a failure, not a skipped cell.
                match common::sweep::read_present_run(
                    &frame,
                    band,
                    preset,
                    &format!("link underline vs the page / {surface} / {label}"),
                    "the underline band under \"Open\"",
                ) {
                    Ok((ink, bg, r)) => part.push(Ok(cell(
                        preset,
                        "link underline vs the page",
                        "6",
                        surface,
                        label,
                        r,
                        ink,
                        bg,
                    ))),
                    Err(msg) => part.push(Err(msg)),
                }
            }
        }
        part
    });
    let (cells, blank): (Vec<_>, Vec<_>) = parts.into_iter().flatten().partition(Result::is_ok);
    let blank: Vec<String> = blank.into_iter().filter_map(Result::err).collect();
    assert!(
        blank.is_empty(),
        "link underline bands read blank (RFC-155 A-2):\n  {}",
        blank.join("\n  ")
    );
    out.extend(cells.into_iter().flatten());
}

/// The pixels that differ between two frames, as a box, outside `skip` (grown by 2 logical px).
fn changed_box(
    a: &[u8],
    b: &[u8],
    skip: Option<Rectangle>,
) -> Option<(usize, usize, usize, usize)> {
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0usize, 0usize);
    let ex = |v: f32| (v * EDGE as f32) as usize;
    for y in 0..600 * EDGE {
        for x in 0..800 * EDGE {
            if skip.is_some_and(|s| {
                x + 8 >= ex(s.x)
                    && x <= ex(s.x + s.width) + 8
                    && y + 8 >= ex(s.y)
                    && y <= ex(s.y + s.height) + 8
            }) {
                continue;
            }
            let i = (y * 800 * EDGE + x) * 4;
            if a[i..i + 3] != b[i..i + 3] {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
    }
    (x1 >= x0 && y1 >= y0).then_some((x0, y0, x1, y1))
}

/// The focus ring as a cell: the ring is what changes between `rest` and `hot`, read against what it covers.
fn ring_cell(
    preset: &'static str,
    name: &str,
    surface: &'static str,
    rest: &[u8],
    hot: &[u8],
) -> Cell {
    let (x0, y0, x1, y1) = changed_box(rest, hot, None).unwrap_or_else(|| {
        panic!("{preset} / {name} / {surface}: focusing the control drew no ring")
    });
    let mut counts: std::collections::HashMap<([u8; 3], [u8; 3]), usize> =
        std::collections::HashMap::new();
    for y in y0..=y1 {
        for x in x0..=x1 {
            let i = (y * 800 * EDGE + x) * 4;
            if rest[i..i + 3] != hot[i..i + 3] {
                *counts
                    .entry((
                        [hot[i], hot[i + 1], hot[i + 2]],
                        [rest[i], rest[i + 1], rest[i + 2]],
                    ))
                    .or_default() += 1;
            }
        }
    }
    let (ringc, under_) = counts
        .iter()
        .max_by_key(|(k, n)| (**n, k.0))
        .map(|(k, _)| *k)
        .unwrap();
    cell(
        preset,
        &format!("focus ring vs what it covers ({name})"),
        "10/11",
        surface,
        "focused",
        ratio(ringc, under_),
        ringc,
        under_,
    )
}

/// **The focus ring** (rows 10, 11): twelve controls, three surfaces: the ring is what changes when the control takes
/// focus, and it covers what the unfocused frame showed there.
fn ring_cells(out: &mut Vec<Cell>) {
    let rings: [(&str, usize); 12] = [
        ("button, primary", 0),
        ("button, secondary", 0),
        ("button, ghost", 0),
        ("button, link", 0),
        ("filter chip, unselected", 0),
        ("tab bar", 0),
        ("breadcrumb", 0),
        ("sidebar, names beneath", 0),
        ("header", 0),
        ("notice, info", 0),
        ("toast, info", 0),
        ("removable chip, selected", 1),
    ];
    let parts = par::by_preset(|preset, tokens| {
        let mut part = Vec::new();
        let t = leak(tokens);
        let theme = design_theme(t);
        for (name, idx) in rings {
            let sc = scene_named(name);
            let surfaces: &[&'static str] = if sc.own_page {
                &["(own page)"]
            } else {
                &SURFACES
            };
            for &surface in surfaces {
                let mut rig = Rig::new(build(&sc, t, surface, LayoutDirection::Ltr));
                let n = rig.targets().len();
                let idx = idx.min(n.saturating_sub(1));
                let rest = rig.frame_scaled(&theme, EDGE as f32);
                rig.focus_at(idx);
                rig.redraw();
                let hot = rig.frame_scaled(&theme, EDGE as f32);
                part.push(ring_cell(preset, name, surface, &rest, &hot));
            }
        }
        // RFC-169: a text that scrolls is a Tab stop, drawn with the ring of a control: Tab gives it, and it is read like the others.
        let page = || -> Element<'static, Msg> {
            snora::design::render(
                AppLayout::new(
                    iced::widget::scrollable(text(
                        "the quick brown fox jumps over the lazy dog and keeps running past the edge. ".repeat(120),
                    ))
                    .into(),
                ),
                t,
            )
        };
        let mut rig = Rig::new(page());
        let rest = rig.frame_scaled(&theme, EDGE as f32);
        rig.tab(false);
        rig.redraw();
        let hot = rig.frame_scaled(&theme, EDGE as f32);
        part.push(ring_cell(
            preset,
            "text that scrolls",
            "(own page)",
            &rest,
            &hot,
        ));
        part
    });
    out.extend(parts.into_iter().flatten());
}

/// **A tooltip's body border** (rows 26 to 28) against what it covers: found by what changes on hover. The sidebar's
/// tooltip floats over the page (a neutral surface), and is held to 3:1 there; the chip's and the notice's float over
/// their own, colored, content, and are an exception (RFC-135: the tooltip is content, not a control).
///
/// **Left as it is, on purpose (0.68 audit, item 4).** The border is read at the first fill pixel less two on the tooltip's
/// middle row, and `covered` is the pixel under it in the rest frame. What lies there is the page's text only if the tooltip's
/// left edge falls on a word; it does not today: the page's text row is y 0 to 21 and the tooltip's middle row is about 40
/// (a y-distance, which does not move with the fonts: `common::mod`'s note), and `snora-body` has no padding
/// (`render.rs:441`). If a layout change brought the two rows together the cell would read the page's text, and the numbers in
/// the table would move by a lot, not silently by a little.
fn tooltip_cells(out: &mut Vec<Cell>) {
    type MakeT = Box<dyn Fn(&'static Tokens) -> Element<'static, Msg> + Send + Sync>;
    let tips: Vec<(&str, &str, usize, MakeT)> = vec![
        (
            "tooltip border vs the page (the sidebar's)",
            "26/27",
            0,
            Box::new(|t| {
                dw::app_side_bar_with(
                    t,
                    common::sweep::rail(3),
                    LayoutDirection::Ltr,
                    dw::SideBarLabels::Tooltip,
                )
            }),
        ),
        (
            "tooltip border over content (the chip's)",
            "28",
            1,
            Box::new(|t| {
                chip::removable_with_tooltip(
                    t,
                    "Tag",
                    false,
                    Msg::Go,
                    Msg::Go,
                    "Remove tag",
                    snora::LayoutDirection::Ltr,
                )
                .into()
            }),
        ),
        (
            "tooltip border over content (the notice's)",
            "28",
            0,
            Box::new(|t| {
                Notice::new(t, Tone::Info, "Body", snora::LayoutDirection::Ltr)
                    .dismiss(Msg::Go)
                    .dismiss_tooltip("Dismiss")
                    .render()
            }),
        ),
    ];
    let parts = par::by_preset(|preset, tokens| {
        let mut part = Vec::new();
        let t = leak(tokens);
        let theme = design_theme(t);
        for (name, row, idx, make) in &tips {
            for surface in SURFACES {
                // The sidebar's rail is drawn in a window, where it has room for its tooltip (see `common/sweep.rs`).
                let el = if name.contains("sidebar") {
                    let rail = make(t);
                    snora::design::render(AppLayout::new(page()).side_bar(rail), t)
                } else {
                    on(t, surface, make(t))
                };
                let mut rig = Rig::new(el);
                let tb = rig.targets()[*idx].bounds;
                rig.redraw();
                let rest = rig.frame_scaled(&theme, EDGE as f32);
                rig.point_at(Some(tb.center()));
                rig.redraw();
                let hot = rig.frame_scaled(&theme, EDGE as f32);
                let Some((x0, y0, x1, y1)) = changed_box(&rest, &hot, Some(tb)) else {
                    panic!("{preset} / {name} / {surface}: hovering opened no tooltip");
                };
                let mut counts: std::collections::HashMap<[u8; 3], usize> =
                    std::collections::HashMap::new();
                for y in y0..=y1 {
                    for x in x0..=x1 {
                        *counts.entry(px(&hot, x, y)).or_default() += 1;
                    }
                }
                let fill = counts
                    .iter()
                    .max_by_key(|(c, n)| (**n, **c))
                    .map(|(c, _)| *c)
                    .unwrap();
                let my = (y0 + y1) / 2;
                let fx = (x0..=x1)
                    .find(|x| px(&hot, *x, my) == fill)
                    .expect("the tooltip body's fill");
                // The border pixel is the one just left of the fill; it covers what the unhovered frame showed there.
                let bx = fx.saturating_sub(2);
                let (border, covered) = (px(&hot, bx, my), px(&rest, bx, my));
                let surface: &'static str = if name.contains("sidebar") {
                    "(own page)"
                } else {
                    surface
                };
                part.push(cell(
                    preset,
                    name,
                    row,
                    surface,
                    "hovered",
                    ratio(border, covered),
                    border,
                    covered,
                ));
            }
        }
        part
    });
    out.extend(parts.into_iter().flatten());
}

/// **A scrollbar** (row 32), in a menu taller than the window: its thumb against the page it sits on (the dropdown
/// card) and against its track. The thumb is read where it is (the top of the rail), the track where it is not.
///
/// **Left as it is, on purpose (0.68 audit, item 8).** The offsets are fixed against the list's scroll area (the thumb at its
/// top + 15, the track at its top + 450, within 9.5 px of its right edge: the bar is beside the items, not over them, since
/// RFC-144 step 2). They depend on the card's height (the window's room, about 540 px,
/// so 90 px of margin at the bottom) and on its top (the header's height): both **vertical**, so font-independent, and a change
/// of either fails here first. The right-edge offset is the scrollbar's own width, not a text's.
fn scrollbar_cells(out: &mut Vec<Cell>) {
    let parts = par::by_preset(|preset, tokens| {
        let mut part = Vec::new();
        let t = leak(tokens);
        let theme = design_theme(t);
        let h = dw::app_header(
            t,
            "App",
            vec![menu(0, "File", 60)],
            &ON_MENU,
            Some(&0u8),
            None,
            LayoutDirection::Ltr,
        );
        let mut rig = Rig::new(snora::design::render(AppLayout::new(page()).header(h), t));
        rig.redraw();
        let frame = rig.frame_scaled(&theme, EDGE as f32);
        let card = rig
            .scrollable_viewports()
            .into_iter()
            .find(|r| r.width < 400.0 && r.height > 300.0 && r.y > 30.0)
            .expect("the scroll area of a menu taller than the window");
        let s = EDGE as f32;
        let page_color = px(
            &frame,
            ((card.x + 6.0) * s) as usize,
            ((card.y + 100.0) * s) as usize,
        );
        let strip = |y: f32| -> [u8; 3] {
            let mut best = (1.0f32, page_color);
            for x in (((card.x + card.width - 9.5) * s) as usize)
                ..(((card.x + card.width - 0.5) * s) as usize)
            {
                let c = px(&frame, x, (y * s) as usize);
                let r = ratio(c, page_color);
                if r > best.0 {
                    best = (r, c);
                }
            }
            best.1
        };
        let thumb = strip(card.y + 15.0);
        let track = strip(card.y + 450.0);
        part.push(cell(
            preset,
            "scrollbar thumb vs the page it sits on",
            "32",
            "(own page)",
            "rest",
            ratio(thumb, page_color),
            thumb,
            page_color,
        ));
        let against_track = if track == page_color {
            page_color
        } else {
            track
        };
        part.push(cell(
            preset,
            "scrollbar thumb vs its track",
            "32",
            "(own page)",
            "rest",
            ratio(thumb, against_track),
            thumb,
            against_track,
        ));
        part
    });
    out.extend(parts.into_iter().flatten());
}

/// **P58 (audit 0.69 C, T-7). The select's list and the sheet hold their scrollbar to the menu's rule**, beside the
/// menu's own cells above (row 32). The sentence it holds (`scrollbar_style`'s rustdoc,
/// `snora-interaction/src/scrollbar.rs`): the thumb is held at 3:1 against its track and against the surface, "for a
/// menu, a select's list and a sheet". Before this only the menu's was drawn and read (audit C's N-6).
///
/// Two scenes per preset, each taller than its room so that the bar is drawn:
/// - an **open select of 60 options** on the page (its list is the dropdown card, as the menu's is);
/// - a **sheet of 80 rows** (its own surface).
///
/// The scroll area is found from the tree (the select's is the one under 400 px wide; the sheet's the one over 400 px
/// tall). The surface is the color most of the area is drawn in (its items are short words on it); the thumb is read
/// at the top of the rail (the area's top + 15, at rest the thumb is there), the track at its bottom (the area's
/// bottom - 15, where the thumb is not), each as the pixel of the rail's 9 px strip furthest in contrast from the
/// surface. A track drawn in the surface's own color is read as the surface, as the menu's cells do.
///
/// **What it would not catch:** the hovered and dragged thumb (at rest only; `contrast_tests.rs` reads all three
/// states from the style, for the function the three share); a horizontal bar (none of the three scrolls sideways);
/// the right-to-left placement of the bar.
fn list_and_sheet_scrollbar_cells(out: &mut Vec<Cell>) {
    use snora::Sheet;
    let parts = par::by_preset(|preset, tokens| {
        let mut part = Vec::new();
        let t = leak(tokens);
        let theme = design_theme(t);
        let select: Element<'static, Msg> = iced::widget::column![
            snora::design::select(
                t,
                (0..60).map(|i| format!("Option {i}")).collect::<Vec<_>>(),
                None,
                |_| Msg::Go,
                LayoutDirection::Ltr,
            )
            .opened(true)
            .on_open_change(|_| Msg::Go)
        ]
        .into();
        let rows: Vec<Element<'static, Msg>> =
            (0..80).map(|i| text(format!("Row {i}")).into()).collect();
        let sheet = snora::design::render(
            AppLayout::new(page()).sheet(
                Sheet::new(iced::widget::Column::with_children(rows).into()),
                snora::Closes::OutsideOrEscape(Msg::Go),
            ),
            t,
        );
        for (what, scene, pick) in [
            (
                "select list",
                snora::design::render(AppLayout::new(select), t),
                (|r: &Rectangle| r.width < 400.0 && r.height > 150.0) as fn(&Rectangle) -> bool,
            ),
            ("sheet", sheet, |r: &Rectangle| r.height > 400.0),
        ] {
            let mut rig = Rig::new(scene);
            rig.redraw();
            let frame = rig.frame_scaled(&theme, EDGE as f32);
            let views = rig.scrollable_viewports();
            let area = views.iter().copied().find(pick).unwrap_or_else(|| {
                panic!("{preset} {what}: no scroll area taller than its room in {views:?}")
            });
            let s = EDGE as f32;
            let mut counts: BTreeMap<[u8; 3], usize> = BTreeMap::new();
            for y in ((area.y * s) as usize..((area.y + area.height) * s) as usize).step_by(3) {
                for x in
                    ((area.x * s) as usize..((area.x + area.width - 10.0) * s) as usize).step_by(3)
                {
                    *counts.entry(px(&frame, x, y)).or_default() += 1;
                }
            }
            let surface = counts
                .into_iter()
                .max_by_key(|(_, n)| *n)
                .expect("pixels")
                .0;
            let strip = |y: f32| -> [u8; 3] {
                let mut best = (1.0f32, surface);
                for x in (((area.x + area.width - 9.5) * s) as usize)
                    ..(((area.x + area.width - 0.5) * s) as usize)
                {
                    let c = px(&frame, x, (y * s) as usize);
                    let r = ratio(c, surface);
                    if r > best.0 {
                        best = (r, c);
                    }
                }
                best.1
            };
            let thumb = strip(area.y + 15.0);
            let track = strip(area.y + area.height - 15.0);
            let against_track = if track == surface { surface } else { track };
            part.push(cell(
                preset,
                &format!("scrollbar thumb ({what}) vs the page it sits on"),
                "32",
                "(own page)",
                "rest",
                ratio(thumb, surface),
                thumb,
                surface,
            ));
            part.push(cell(
                preset,
                &format!("scrollbar thumb ({what}) vs its track"),
                "32",
                "(own page)",
                "rest",
                ratio(thumb, against_track),
                thumb,
                against_track,
            ));
        }
        part
    });
    out.extend(parts.into_iter().flatten());
}

/// **A toast's scroll bar** (RFC-160, row 32): the thumb against the toast's own fill, for each of the five intents, on both paths: in every
/// preset on the design path, and in each of iced's own themes on the engine path. The bar is the only sign that a toast has more to read,
/// and `scrollbar_style`, which holds a thumb against the theme's *page*, does not hold it against a fill that is a status color. A toast
/// draws no track (its fill is the track), so the thumb has the one cell. At rest, as the other scrollbar cells (`contrast_tests.rs` reads the
/// hovered and the dragged thumb from the style).
///
/// A message of 400 words, in the 800 x 600 window of `Rig::new`: taller than the room, so the bar is drawn. The scroll area is found from the
/// tree (the one inside the toast's box), the fill is the toast's own pixel left of everything in its padding, and the thumb is the pixel of
/// the rail's 9 px strip, at the top of the rail, furthest in contrast from the fill.
fn toast_scrollbar_cells(out: &mut Vec<Cell>) {
    use common::toasts::{Kind, look, message};
    use snora::{Toast, ToastIntent};
    const INTENTS: [(&str, ToastIntent); 5] = [
        ("debug", ToastIntent::Debug),
        ("info", ToastIntent::Info),
        ("success", ToastIntent::Success),
        ("warning", ToastIntent::Warning),
        ("error", ToastIntent::Error),
    ];
    let toast = |intent: ToastIntent| {
        vec![
            Toast::new(
                0,
                intent,
                "Could not save the report",
                message(Kind::English, 400),
                Msg::Go,
            )
            .persistent(),
        ]
    };
    let read =
        |rig: &mut Rig<Msg>, theme: &iced::Theme, preset: &'static str, intent: &str| -> Cell {
            rig.redraw();
            let frame = rig.frame_scaled(theme, EDGE as f32);
            let found = look(rig);
            let (_, b) = found.boxes.first().cloned().expect("the toast");
            let area = found
                .scroll_in(b)
                .expect("the toast of 400 words has a scroll area")
                .view;
            let s = EDGE as f32;
            let fill = px(
                &frame,
                ((b.x + 5.0) * s) as usize,
                ((b.y + b.height / 2.0) * s) as usize,
            );
            let mut thumb = (1.0f32, fill);
            let y = ((area.y + 15.0) * s) as usize;
            for x in (((area.x + area.width - 9.5) * s) as usize)
                ..(((area.x + area.width - 0.5) * s) as usize)
            {
                let c = px(&frame, x, y);
                let r = ratio(c, fill);
                if r > thumb.0 {
                    thumb = (r, c);
                }
            }
            cell(
                preset,
                &format!("scrollbar thumb (toast, {intent}) vs the toast's fill"),
                "32",
                "(own page)",
                "rest",
                thumb.0,
                thumb.1,
                fill,
            )
        };
    // The design path: every preset.
    let parts = par::by_preset(|preset, tokens| {
        let t = leak(tokens);
        let theme = design_theme(t);
        INTENTS
            .iter()
            .map(|&(name, intent)| {
                let mut rig = Rig::new(snora::design::render(
                    AppLayout::new(page()).toasts(toast(intent)),
                    t,
                ));
                read(&mut rig, &theme, preset, name)
            })
            .collect::<Vec<_>>()
    });
    out.extend(parts.into_iter().flatten());
    // The engine path: each of iced's own themes.
    for theme in iced::Theme::ALL {
        let preset: &'static str = Box::leak(format!("iced {theme}").into_boxed_str());
        for (name, intent) in INTENTS {
            let mut rig = Rig::new(snora::render(AppLayout::new(page()).toasts(toast(intent))));
            out.push(read(&mut rig, theme, preset, name));
        }
    }
}

/// A scene with a modal over a page: the page's content, and the modal when `modal`.
fn modal_scene(kind: &'static str, modal: bool, t: &'static Tokens) -> Element<'static, Msg> {
    let body: Element<'static, Msg> =
        iced::widget::column![text("Page text"), button::ghost(t, "Under", Msg::Go)].into();
    let mut l = AppLayout::new(body);
    if modal {
        let content: Element<'static, Msg> =
            iced::widget::column![text("Modal body"), button::primary(t, "OK", Msg::Go)]
                .spacing(8)
                .into();
        l = match kind {
            "dialog" => l.dialog(snora::Dialog::new(content), snora::Closes::FromInside),
            _ => l.sheet(
                snora::Sheet::new(content)
                    .at(snora::SheetEdge::End)
                    .with_size(snora::SheetSize::OneThird),
                snora::Closes::FromInside,
            ),
        };
    }
    snora::design::render(l, t)
}

/// **The dim, the dialog and the sheet** (rows 33 to 36): the dimmed page against the page; and the dialog's and the
/// sheet's **boundary** (the stronger of fill and border) against the dimmed page, with the border alone beside it,
/// because the border alone is an exception (RFC-135): the fill is what a reader sees.
fn modal_cells(out: &mut Vec<Cell>) {
    let parts = par::by_preset(|preset, tokens| {
        let mut part = Vec::new();
        let t = leak(tokens);
        let theme = design_theme(t);
        for kind in ["dialog", "sheet"] {
            let mut plain = Rig::new(modal_scene(kind, false, t));
            let f0 = plain.frame_scaled(&theme, EDGE as f32);
            let mut rig = Rig::new(modal_scene(kind, true, t));
            let els = elements(&mut rig);
            let f1 = rig.frame_scaled(&theme, EDGE as f32);
            let at = (100 * EDGE, 400 * EDGE);
            let (a, b) = (px(&f1, at.0, at.1), px(&f0, at.0, at.1));
            part.push(cell(
                preset,
                &format!("modal dim vs the page ({kind})"),
                "33/34",
                "(own page)",
                "rest",
                ratio(a, b),
                a,
                b,
            ));
            let card = if kind == "dialog" {
                els.iter()
                    .filter(|(k, r)| {
                        *k == El::Container
                            && r.width > 80.0
                            && r.width < 400.0
                            && r.height > 60.0
                            && r.height < 300.0
                            && r.x < 400.0
                            && r.x + r.width > 400.0
                            && r.y < 300.0
                            && r.y + r.height > 300.0
                    })
                    .max_by(|a, b| (a.1.width * a.1.height).total_cmp(&(b.1.width * b.1.height)))
                    .map(|x| x.1)
            } else {
                rect_of(&els, El::Container, 264.0, 600.0)
            };
            let card = card.unwrap_or_else(|| panic!("{preset}: the {kind}'s card was not found"));
            let sides = if kind == "dialog" {
                Sides::All
            } else {
                Sides::Left
            };
            let (row, what) = if kind == "dialog" {
                ("35", "dialog card")
            } else {
                ("36", "sheet")
            };
            if let Some((r, a, b)) = boundary(&f1, card, sides) {
                part.push(cell(
                    preset,
                    &format!("{what} vs the dimmed page"),
                    row,
                    "(own page)",
                    "rest",
                    r,
                    a,
                    b,
                ));
            }
            if let Some(r) = border_only(&f1, card, sides) {
                part.push(cell(
                    preset,
                    &format!("{what} border alone vs the dimmed page"),
                    row,
                    "(own page)",
                    "rest",
                    r,
                    [0; 3],
                    [0; 3],
                ));
            }
        }
        part
    });
    out.extend(parts.into_iter().flatten());
}

/// **The drop shadow** (row 40), against the page it falls on: decorative, an exception, measured so the exception is live.
fn shadow_cells(out: &mut Vec<Cell>) {
    let parts = par::by_preset(|preset, tokens| {
        let mut part = Vec::new();
        let t = leak(tokens);
        let theme = design_theme(t);
        let sc = scene_named("card, raised");
        for surface in SURFACES {
            let mut rig = Rig::new(build(&sc, t, surface, LayoutDirection::Ltr));
            let els = elements(&mut rig);
            let f = rig.frame_scaled(&theme, EDGE as f32);
            let card = sized(&els, (30.0, 200.0), (30.0, 80.0)).expect("the raised card");
            let x = ((card.x + card.width / 2.0) * EDGE as f32) as usize;
            let below = ((card.y + card.height) * EDGE as f32) as usize + 6;
            let far = below + 40 * EDGE;
            let (a, b) = (px(&f, x, below), px(&f, x, far));
            part.push(cell(
                preset,
                "drop shadow vs the page",
                "40",
                surface,
                "rest",
                ratio(a, b),
                a,
                b,
            ));
        }
        part
    });
    out.extend(parts.into_iter().flatten());
}

/// A glyph's name in the table: the close mark is **one** subject in every feature combination CI builds (a plain `×`
/// in every build since RFC-139; it was lucide's `X` under the `lucide-icons` feature before), so one table holds in all.
fn glyph_name(why: &str, text: &str) -> String {
    if why == "close mark" {
        "close mark".to_owned()
    } else {
        format!("{text:?}")
    }
}

/// Glyphs that are not words (M-1): every one `text_sweep.rs`'s tables classify as a glyph, read at 2x (M-2).
fn glyph_cells(out: &mut Vec<Cell>) {
    let with_glyphs: Vec<Scene> = scenes()
        .into_iter()
        .filter(|s| s.runs.iter().any(|(_, k)| matches!(k, Kind::Glyph(_))))
        .collect();
    let s = sweep_of(with_glyphs, None);
    for c in s.cells {
        if let Some(Kind::Glyph(why)) = c.kind {
            out.push(Cell {
                preset: c.preset,
                subject: format!("glyph ({why}) {} in {}", glyph_name(why, &c.text), c.scene),
                row: "9/14/17/22/43",
                surface: c.surface,
                direction: c.direction,
                state: c.state,
                ratio: c.ratio,
                inside: c.ink,
                outside: c.bg,
            });
        }
    }
}

// ---- everything, the exceptions, and the checks ---------------------------------------------------------------------------------

/// Every non-text cell: the boundaries, the tints, the progress bar, the link's underline, the focus ring, the tooltips,
/// the scrollbar, the modals, the shadow and the glyphs. Drawn once and shared.
fn all_cells() -> &'static Vec<Cell> {
    static CELLS: std::sync::OnceLock<Vec<Cell>> = std::sync::OnceLock::new();
    CELLS.get_or_init(|| {
        let mut v = sweep_list(subjects());
        v.extend(sweep_list(tints()));
        progress_cells(&mut v);
        link_cells(&mut v);
        ring_cells(&mut v);
        tooltip_cells(&mut v);
        scrollbar_cells(&mut v);
        list_and_sheet_scrollbar_cells(&mut v);
        toast_scrollbar_cells(&mut v);
        modal_cells(&mut v);
        shadow_cells(&mut v);
        glyph_cells(&mut v);
        par::dump_cells(
            "nontext_sweep",
            v.iter().map(|c| {
                format!(
                    "{}\t{}\t{}\t{}\t{:?}\t{}\t{:?}\t{}\t{}",
                    c.preset,
                    c.subject,
                    c.row,
                    c.surface,
                    c.direction,
                    c.state,
                    c.ratio,
                    hex(c.inside),
                    hex(c.outside)
                )
            }),
        );
        v
    })
}

/// **What is not a gap, and why** (RFC-135). A cell whose subject starts with one of these is not held to 3:1, and the
/// exception must be **live**: at least one of its cells is under 3:1, or the exception is stale and is removed.
const EXCEPTIONS: [(&str, &str); 5] = [
    (
        "dialog card border alone",
        "the dialog's fill against the dimmed page is the boundary a reader sees, and holds 3:1 (the rule takes the stronger of fill and border)",
    ),
    (
        "sheet border alone",
        "the sheet's fill against the dimmed page is the boundary a reader sees, and holds 3:1 (the rule takes the stronger of fill and border)",
    ),
    (
        "hover tint",
        "WCAG 1.4.11 does not ask a hover tint for 3:1; RFC-129's cue (the label's color, a ΔE76 of 3) carries the state (text_floor.rs)",
    ),
    (
        "drop shadow",
        "decorative: no rule depends on it; the card's boundary is its border and its fill",
    ),
    (
        "tooltip border over content",
        "the tooltip floats over whatever is there and is content, not a control; its text holds its level (text_sweep.rs)",
    ),
];

fn exception_of(subject: &str) -> Option<usize> {
    EXCEPTIONS
        .iter()
        .position(|(prefix, _)| subject.starts_with(prefix))
}

/// **The sweep.** Every non-text subject, in every preset, on every surface, in each state and each direction, at 3:1:
/// before RFC-135 the progress track, a `Debug` toast, the menu's scrollbar and `card::raised`'s border were not.
#[test]
fn every_non_text_element_holds_3_to_1_as_drawn_in_both_directions() {
    let cells = all_cells();
    assert!(cells.len() > 3000, "premise: {} cells", cells.len());
    let held: Vec<&Cell> = cells
        .iter()
        .filter(|c| exception_of(&c.subject).is_none())
        .collect();
    let failures: Vec<String> = under(&held.iter().map(|c| (*c).clone()).collect::<Vec<_>>());
    let mut lowest: BTreeMap<String, (f32, String)> = BTreeMap::new();
    for c in &held {
        let e = lowest
            .entry(c.subject.clone())
            .or_insert((f32::MAX, String::new()));
        if c.ratio < e.0 {
            *e = (
                c.ratio,
                format!("{:.2}:1 on {} {} {}", c.ratio, c.preset, c.surface, c.state),
            );
        }
    }
    for (subject, (_, what)) in &lowest {
        println!("lowest | {subject:<70} | {what}");
    }
    println!(
        "{} non-text cells ({} held to 3:1), {} under",
        cells.len(),
        held.len(),
        failures.len()
    );
    assert!(
        failures.is_empty(),
        "{} of {} cells under 3:1:\n  {}",
        failures.len(),
        held.len(),
        failures.join("\n  ")
    );
}

/// Each exception has its reason in writing, and is **live**: a cell of it is under 3:1. An exception that stopped being
/// needed fails here and is removed, so the list stays the list of what is not a gap.
#[test]
fn the_exceptions_are_written_down_and_each_is_still_needed() {
    let cells = all_cells();
    for (i, (prefix, reason)) in EXCEPTIONS.iter().enumerate() {
        assert!(reason.len() > 20, "{prefix}: a reason in words");
        let mine: Vec<&Cell> = cells
            .iter()
            .filter(|c| exception_of(&c.subject) == Some(i))
            .collect();
        assert!(
            !mine.is_empty(),
            "{prefix}: no cell measured, so the exception names nothing"
        );
        let lowest = mine.iter().map(|c| c.ratio).fold(f32::MAX, f32::min);
        assert!(
            lowest + TOLERANCE < NON_TEXT,
            "{prefix}: its lowest cell is {lowest:.2}:1, so it is no longer an exception: remove it"
        );
    }
    // The cue the tints' exception leans on is still tested.
    let tf = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/text_floor.rs"),
    )
    .unwrap();
    assert!(
        tf.contains("fn hovered_and_pressed_each_differ_from_rest_by_a_visible_step"),
        "the hover tint exception leans on text_floor.rs' visible-step test"
    );
    // The dialog's and the sheet's reason: their boundary (fill or border) holds.
    for c in cells.iter().filter(|c| {
        c.subject.ends_with("vs the dimmed page") && !c.subject.contains("border alone")
    }) {
        assert!(
            c.ratio + TOLERANCE >= NON_TEXT,
            "{} / {}: {:.2}:1",
            c.preset,
            c.subject,
            c.ratio
        );
    }
}

// ---- tripwire 4 -----------------------------------------------------------------------------------------------------------------

/// The custom drawers of non-text elements: a file that calls `fill_quad(` itself draws something no `container` reports.
/// Today: the focus ring (`control.rs`), the ring of a text that scrolls (`tab_keys.rs`, RFC-169: `ring_cells`' "text that scrolls"), the link's underline (`underlined.rs`) and the slider's bar
/// (`slider_bar.rs`, RFC-134) and the status mark (`mark.rs`, RFC-143), each with its finder above (`ring_cells`,
/// `link_cells`, and the slider's three subjects, which read the track, the fill and the thumb the bar reports as
/// containers; and the mark's nine, which read the slot it reports as a container, `status_slot`).
const QUAD_DRAWERS: [&str; 5] = [
    "snora-interaction/src/control.rs",
    "snora-interaction/src/tab_keys.rs",
    "snora-interaction/src/mark.rs",
    "snora-interaction/src/slider_bar.rs",
    "snora-interaction/src/underlined.rs",
];

fn quad_drawers(files: &[(String, String)]) -> Vec<String> {
    files
        .iter()
        .filter(|(_, src)| src.contains("fill_quad("))
        .map(|(p, _)| {
            p.rsplit("crates/")
                .next()
                .unwrap_or(p)
                .trim_start_matches("snora/../")
                .to_owned()
        })
        .filter(|p| !QUAD_DRAWERS.contains(&p.as_str()))
        .collect()
}

fn source_files() -> Vec<(String, String)> {
    fn walk(dir: &std::path::Path, out: &mut Vec<(String, String)>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                let name = p.to_string_lossy().to_string();
                if name.contains("/tests") || name.ends_with("tests.rs") {
                    continue;
                }
                out.push((name, std::fs::read_to_string(&p).unwrap()));
            }
        }
    }
    let mut out = Vec::new();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for krate in [
        "snora",
        "snora-widgets",
        "snora-interaction",
        "snora-style",
        "snora-design",
        "snora-core",
    ] {
        walk(&root.join(krate).join("src"), &mut out);
    }
    out
}

/// **Tripwire 4.** A file that draws a quad itself has no finder in this sweep until one is written.
#[test]
fn tripwire_4_a_file_that_draws_a_quad_the_sweep_has_no_finder_for_fails() {
    let files = source_files();
    assert!(
        files.len() > 50,
        "premise: the sources were read ({} files)",
        files.len()
    );
    assert!(
        quad_drawers(&files).is_empty(),
        "these files draw a quad and have no finder: {:?}",
        quad_drawers(&files)
    );
    // THE PLANT: a widget drawing a rule with the renderer's primitive.
    let mut planted = files.clone();
    planted.push((
        "crates/snora-widgets/src/scratch_rule.rs".into(),
        "fn draw(r: &mut R) { r.fill_quad(q, bg); }".into(),
    ));
    assert_eq!(
        quad_drawers(&planted),
        vec!["snora-widgets/src/scratch_rule.rs".to_owned()]
    );
}

// ---- nothing that passes moves ---------------------------------------------------------------------------------------------------

/// The subjects RFC-135 changes **on purpose**, which the table of today's colors therefore leaves out: the four fixes
/// (the progress track, a `Debug` toast's border, the menu's scrollbar, `card::raised`'s border) and the tooltip bodies
/// that are `card_raised` too (the same defect: their border sits against the same shadow). Every other subject must draw
/// the colors it drew.
const CHANGED_ON_PURPOSE: [&str; 5] = [
    "toast fill vs the page (Debug)",
    "progress track",
    "scrollbar",
    "card::raised",
    "tooltip border vs the page",
];

/// **The pressed cells RFC-151 Unit 2 changes on purpose**, which the table leaves out: a pressed control now draws a ring inside its
/// edge, and these subjects are read where the ring is (the "fill" sample is 3 px inside the edge; the ring is 1 px in and 2 wide
/// on a chip). The read takes the stronger of the border and that fill, so the ring's anti-aliased edge makes it the border, which
/// is the chip's own accent. **12 cells moved** (the selected chip, pressed, on four presets and three surfaces); every other
/// pressed cell held. The cells still have to clear 3:1: `every_non_text_element_holds_3_to_1_as_drawn_in_both_directions` reads them as they are drawn.
const CHANGED_BY_THE_PRESSED_RING: [&str; 1] = ["selected chip vs its surface"];

/// **The hovered and pressed cells RFC-162 A-1 changes on purpose**, which the table leaves out: a menu's item now draws the highlight a
/// select's row has under the pointer and pressed, so the icon of an item in an open header menu is read against that fill and not the
/// page's. **12 cells moved** (the one subject, hovered and pressed, on the six presets that draw an icon there); every other cell held.
/// The cells still have to clear 3:1: `every_non_text_element_holds_3_to_1_as_drawn_in_both_directions` reads them as they are drawn.
const CHANGED_BY_THE_ROW_HIGHLIGHT: [&str; 1] = ["glyph (icon) \"@\" in header with an open menu"];

fn changed_by_the_row_highlight(subject: &str, state: &str) -> bool {
    (state == "hovered" || state == "pressed") && CHANGED_BY_THE_ROW_HIGHLIGHT.contains(&subject)
}

fn in_the_table(c: &Cell) -> bool {
    c.direction == LayoutDirection::Ltr
        && exception_of(&c.subject).is_none()
        && !CHANGED_ON_PURPOSE.iter().any(|p| c.subject.starts_with(p))
        && !(c.state == "pressed" && CHANGED_BY_THE_PRESSED_RING.contains(&c.subject.as_str()))
        && !changed_by_the_row_highlight(&c.subject, c.state)
}

fn key(c: &Cell) -> String {
    format!("{}\t{}\t{}\t{}", c.preset, c.subject, c.surface, c.state)
}

/// Writes the table (run once, on the code before the change):
/// `SNORA_NONTEXT_TABLE=path cargo test -p snora --all-features --test nontext_sweep record_the_table -- --ignored`.
#[test]
#[ignore = "records the table of today's colors; run by hand, on purpose"]
fn record_the_table() {
    let path = std::env::var("SNORA_NONTEXT_TABLE").expect("SNORA_NONTEXT_TABLE=path");
    let mut out = String::new();
    for c in all_cells().iter().filter(|c| in_the_table(c)) {
        let _ = writeln!(out, "{}\t{}\t{}", key(c), hex(c.inside), hex(c.outside));
    }
    std::fs::write(&path, out).unwrap();
}

fn unhex(s: &str) -> [u8; 3] {
    let v = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap();
    [(v >> 16) as u8, (v >> 8) as u8, v as u8]
}

/// **Nothing that passes moves** (RFC-135 R-2): the colors every passing subject drew **before** this RFC (recorded by
/// `record_the_table`, in `data/nontext_before_rfc135.tsv`), asserted again. The renderers round a blended edge pixel by
/// up to a unit, so a channel may differ by 3 of 255 and no more.
#[test]
fn nothing_that_passes_moves() {
    const TABLE: &str = include_str!("data/nontext_before_rfc135.tsv");
    let mut before: BTreeMap<String, ([u8; 3], [u8; 3])> = BTreeMap::new();
    for line in TABLE.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 6, "a row of the table: {line:?}");
        if (f[3] == "pressed" && CHANGED_BY_THE_PRESSED_RING.contains(&f[1]))
            || changed_by_the_row_highlight(f[1], f[3])
        {
            continue;
        }
        before.insert(
            format!("{}\t{}\t{}\t{}", f[0], f[1], f[2], f[3]),
            (unhex(f[4]), unhex(f[5])),
        );
    }
    assert!(
        before.len() > 1500,
        "premise: the table has {} rows",
        before.len()
    );
    let now: BTreeMap<String, &Cell> = all_cells()
        .iter()
        .filter(|c| in_the_table(c))
        .map(|c| (key(c), c))
        .collect();
    let near = |a: [u8; 3], b: [u8; 3]| {
        a.iter()
            .zip(b)
            .all(|(x, y)| (i32::from(*x) - i32::from(y)).abs() <= 3)
    };
    let mut moved = Vec::new();
    for (k, (i0, o0)) in &before {
        match now.get(k) {
            None => moved.push(format!("{k}: no longer drawn")),
            Some(c) if !(near(c.inside, *i0) && near(c.outside, *o0)) => moved.push(format!(
                "{k}: was {} against {}, is {} against {}",
                hex(*i0),
                hex(*o0),
                hex(c.inside),
                hex(c.outside)
            )),
            _ => {}
        }
    }
    assert!(
        moved.is_empty(),
        "{} cells moved:\n  {}",
        moved.len(),
        moved.join("\n  ")
    );
}

// ---- the selected card's border, as drawn (0.68 tranche 1, A13) ----------------------------------------------------------

/// The border of a card, read along its left edge at its middle: the number of physical pixels, over the three logical pixels
/// across the edge, that are the border's own color (to within one 8-bit step).
fn border_run(selected: bool, tokens: &Tokens, want: [u8; 3]) -> usize {
    let theme = snora::design::theme(tokens);
    let card: Element<'static, ()> = if selected {
        snora::design::card::selected(tokens, text("Card"))
    } else {
        snora::design::card::surface(tokens, text("Card"))
    };
    let mut ui = common::simulator(card);
    let word = ui
        .find("Card")
        .expect("the card draws its word")
        .visible_bounds()
        .expect("the word is visible");
    let mut holding: Vec<Rectangle> = common::containers(&mut ui)
        .into_iter()
        .filter(|r| r.contains(word.center()) && r.width > word.width + 8.0)
        .collect();
    holding.sort_by(|a, b| (a.width * a.height).total_cmp(&(b.width * b.height)));
    let card_box = *holding.first().expect("a container holds the card's word");
    let frame = common::frame_pixels(&mut ui, &theme, "card-border");
    let s = common::Frame::SCALE;
    let y = (card_box.center().y * s) as u32;
    let x0 = (card_box.x * s) as u32;
    (x0.saturating_sub(2)..x0 + (3.0 * s) as u32)
        .filter_map(|x| frame.pixel(x, y))
        .filter(|p| (0..3).all(|i| p[i].abs_diff(want[i]) <= 1))
        .count()
}

/// **The selected card's border is the accent and twice the width of an unselected card's, as drawn** (the 0.62 audit's B1-006 and
/// B1-014, the 0.63's B3-044; 0.68 tranche 1). The sweep above holds the border against the page at 3:1, which a selected card
/// drawn with the plain `border` color, or with a 1 px border, still passes: neither said **which** color or how wide. Here the
/// two cards are read side by side in every preset: the selected card's edge has exactly the accent for its 2 px (4 physical pixels
/// at the frame's scale) and the unselected card's has the border color for its 1 px (2 physical pixels).
#[test]
fn the_selected_card_border_is_the_accent_and_twice_as_wide() {
    let byte = |c: snora::design::Color| {
        [
            (c.r * 255.0).round() as u8,
            (c.g * 255.0).round() as u8,
            (c.b * 255.0).round() as u8,
        ]
    };
    let mut failures = Vec::new();
    for (preset, tokens) in common::par::presets() {
        let surface = border_run(false, &tokens, byte(tokens.palette.border));
        let selected = border_run(true, &tokens, byte(tokens.palette.accent));
        let scale = common::Frame::SCALE as usize;
        if surface != scale {
            failures.push(format!(
                "{preset}: the surface card's edge has {surface} border-colored pixels, expected {scale} (1 logical px)"
            ));
        }
        if selected != 2 * scale {
            failures.push(format!(
                "{preset}: the selected card's edge has {selected} accent pixels, expected {} (2 logical px)",
                2 * scale
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
