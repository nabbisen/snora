//! A control's fixed parts keep their width; its text takes what is left and wraps; the control grows (0.68, finding 5; aaai,
//! 2026-12-02).
//!
//! > **A control's fixed parts (a chevron, a ×) keep their width. Its text takes what is left and wraps. The control grows to
//! > hold the wrapped text.**
//!
//! Until 0.68 a select's chevron and a removable chip's × came **after** their label in an iced `Row`, which measures its children in
//! order: a label wider than the room took all of it, and the part after it was laid out in no room at all (0 px), on both paths and
//! in both directions. aaai measured it (800 × 550, and 1280 × 720 at `Length::Fill`).
//!
//! What is read, and how:
//! - **A fixed part's width** is the laid-out bounds of its text run (`Operation::text`), at the control's natural width (a wide
//!   container) and squeezed (150 px). The squeezed run is compared with the natural one, read in the same test, so the font
//!   does not enter.
//! - **The text stays inside** is read twice: the label's laid-out run lies inside the control's bounds, and a **ring of pixels
//!   just outside** the control's bounds draws nothing (a wrapped label that spilled over its own border would put ink there).
//! - **The chip's corner radius does not grow with its height** ("a wrapped chip is a rounded rectangle, not an ever-larger
//!   stadium"): the pixels of the label pill's outer corner, when it wraps, equal those of the one-line pill.
//! - **`Shrink` stays `Shrink`**: in a container three times as wide as the control, the control's width is the same as with no
//!   container. (A row takes the `Fill` of a child pushed into it, so a fix that made the label `Fill` would fail this.)

#![cfg(all(feature = "widgets", feature = "design"))]
mod common;
use common::removal::Rig;

use iced::widget::{column, container};
use iced::{Element, Length, Rectangle};
use snora::LayoutDirection::{self, Ltr, Rtl};
use snora::design::{Tokens, chip};

#[derive(Debug, Clone, PartialEq)]
enum M {
    Go,
    Pick(String),
}

fn t() -> &'static Tokens {
    use std::sync::OnceLock;
    static T: OnceLock<Tokens> = OnceLock::new();
    T.get_or_init(Tokens::light)
}

const LONG: &str =
    "Replace the placeholder with the project's actual title and a longer description";
const WIDE: f32 = 760.0;
const NARROW: f32 = 150.0;
const W: usize = 800;

fn boxed(width: Option<f32>, inner: Element<'static, M>) -> Element<'static, M> {
    let c = container(inner);
    let c = match width {
        Some(w) => c.width(Length::Fixed(w)),
        None => c,
    };
    container(column![c].padding(12)).into()
}

fn select(
    engine: bool,
    label: &str,
    width: Option<f32>,
    d: LayoutDirection,
) -> Element<'static, M> {
    let l = label.to_owned();
    let s: Element<'static, M> = if engine {
        snora::select(vec![l.clone()], Some(&l), M::Pick, d)
            .on_open_change(|_| M::Go)
            .into()
    } else {
        snora::design::select(t(), vec![l.clone()], Some(&l), M::Pick, d)
            .on_open_change(|_| M::Go)
            .into()
    };
    boxed(width, s)
}

fn removable(label: &str, width: Option<f32>, d: LayoutDirection) -> Element<'static, M> {
    removable_with(t(), label, width, d)
}

fn removable_with(
    tokens: &'static Tokens,
    label: &str,
    width: Option<f32>,
    d: LayoutDirection,
) -> Element<'static, M> {
    boxed(
        width,
        chip::removable(tokens, label.to_owned(), false, M::Go, M::Go, d).into(),
    )
}

/// Tokens with the target floor raised to `min` px and/or the label text scaled by `scale`.
fn raised(min: Option<f32>, scale: f32) -> &'static Tokens {
    let mut tokens = Tokens::light();
    if let Some(min) = min {
        tokens.targets = snora::design::TargetTokens::new(min);
    }
    tokens.typography.label.size *= scale;
    Box::leak(Box::new(tokens))
}

/// The pill's outer top corner, 10 x 10 px: how many of its pixels are not the page's, the pill's bounds, and **where the pill's
/// edges really are in that window** (`x` the start edge, in window pixels, `y` the top edge): the window starts on a whole pixel and
/// the pill's edge does not, so a reference that assumed they coincide is off by the anti-aliasing of half a pixel, and by a different
/// amount on a renderer whose font gives the pill another fractional width.
fn corner(rig: &mut Rig<M>, d: LayoutDirection) -> (usize, Rectangle, (f32, f32)) {
    let pill = rig.targets()[0].bounds;
    let frame = rig.frame();
    let page = frame[0..4].to_vec();
    let edge = if d == Ltr {
        pill.x
    } else {
        pill.x + pill.width
    };
    let x0 = (if d == Ltr { edge } else { edge - 10.0 }).round() as usize;
    let y0 = pill.y.round() as usize;
    let covered = (0..10)
        .flat_map(|dy| (0..10).map(move |dx| (dy, dx)))
        .filter(|(dy, dx)| {
            let at = ((y0 + dy) * W + x0 + dx) * 4;
            frame[at..at + 4] != page[..]
        })
        .count();
    (covered, pill, (edge - x0 as f32, pill.y - y0 as f32))
}

/// How many of the corner's 100 pixel centres lie inside a pill whose start edge is at `edge.0` and top edge at `edge.1` (window
/// pixels, from `corner`) and whose corner has radius `r`.
fn stadium_corner(r: f32, edge: (f32, f32), d: LayoutDirection) -> usize {
    let (ex, ey) = edge;
    let cx = if d == Ltr { ex + r } else { ex - r };
    let cy = ey + r;
    (0..10)
        .flat_map(|dy| (0..10).map(move |dx| (dy as f32 + 0.5, dx as f32 + 0.5)))
        .filter(|(y, x)| {
            let on = if d == Ltr { *x >= ex } else { *x <= ex } && *y >= ey;
            let past = if d == Ltr { *x >= cx } else { *x <= cx };
            on && (past || *y >= cy || (x - cx).powi(2) + (y - cy).powi(2) <= r * r)
        })
        .count()
}

fn run(rig: &mut Rig<M>, glyph: &str) -> Rectangle {
    rig.text_runs()
        .into_iter()
        .find(|(s, _)| s == glyph)
        .unwrap_or_else(|| panic!("no text run {glyph:?}"))
        .1
}

fn inside(inner: Rectangle, outer: Rectangle) -> bool {
    inner.x >= outer.x - 0.5
        && inner.y >= outer.y - 0.5
        && inner.x + inner.width <= outer.x + outer.width + 0.5
        && inner.y + inner.height <= outer.y + outer.height + 0.5
}

fn union(a: Rectangle, b: Rectangle) -> Rectangle {
    let (x0, y0) = (a.x.min(b.x), a.y.min(b.y));
    let (x1, y1) = (
        (a.x + a.width).max(b.x + b.width),
        (a.y + a.height).max(b.y + b.height),
    );
    Rectangle {
        x: x0,
        y: y0,
        width: x1 - x0,
        height: y1 - y0,
    }
}

/// Pixels in the ring from 2 to 5 px outside `r` that are not the page's (the pixel at the frame's top-left corner). The first
/// pixel out is left alone: a rounded border at a fractional position anti-aliases one pixel beyond its bounds.
fn ink_outside(frame: &[u8], r: Rectangle) -> Vec<(usize, usize)> {
    let height = frame.len() / 4 / W;
    let px = |x: usize, y: usize| &frame[(y * W + x) * 4..(y * W + x) * 4 + 4];
    let page = px(0, 0).to_vec();
    let (x0, y0) = (
        (r.x - 3.0).floor().max(0.0) as usize,
        (r.y - 3.0).floor().max(0.0) as usize,
    );
    let (x1, y1) = (
        ((r.x + r.width + 3.0).ceil() as usize).min(W - 1),
        ((r.y + r.height + 3.0).ceil() as usize).min(height - 1),
    );
    let mut n = Vec::new();
    for y in y0..=y1 {
        for x in x0..=x1 {
            let outside = (x as f32) < r.x - 2.0
                || (x as f32) >= r.x + r.width + 2.0
                || (y as f32) < r.y - 2.0
                || (y as f32) >= r.y + r.height + 2.0;
            if outside && px(x, y) != &page[..] {
                n.push((x, y));
            }
        }
    }
    n
}

/// **The select, on both paths and in both directions:** squeezed to 150 px, its chevron has the width it has at natural width, its
/// label lies inside the control, the control is taller than the one-line control (the label wrapped and the control grew), and
/// nothing is drawn outside it.
#[test]
fn a_squeezed_select_keeps_its_chevron_and_its_label_stays_inside() {
    let mut off = Vec::new();
    for engine in [true, false] {
        for d in [Ltr, Rtl] {
            let path = if engine { "engine" } else { "design" };
            let mut wide = Rig::new(select(engine, LONG, Some(WIDE), d));
            let mut narrow = Rig::new(select(engine, LONG, Some(NARROW), d));
            let (natural, squeezed) = (run(&mut wide, "▾"), run(&mut narrow, "▾"));
            let one_line = wide.targets()[0].bounds;
            let control = narrow.targets()[0].bounds;
            if (squeezed.width - natural.width).abs() > 0.01 {
                off.push(format!(
                    "{path} {d:?}: the chevron is {:.1} px squeezed, {:.1} px at natural width",
                    squeezed.width, natural.width
                ));
            }
            if control.width > NARROW + 0.5 {
                off.push(format!(
                    "{path} {d:?}: the control is {:.1} px wide in {NARROW} px",
                    control.width
                ));
            }
            if control.height <= one_line.height + 1.0 {
                off.push(format!(
                    "{path} {d:?}: the control did not grow ({:.1} px, one line is {:.1})",
                    control.height, one_line.height
                ));
            }
            let label = narrow
                .text_runs()
                .into_iter()
                .filter(|(s, _)| s != "▾")
                .map(|(_, b)| b)
                .fold(None, |acc: Option<Rectangle>, b| {
                    Some(acc.map_or(b, |a| union(a, b)))
                })
                .expect("the label's runs");
            if !inside(label, control) || !inside(squeezed, control) {
                off.push(format!("{path} {d:?}: the label {label:?} or the chevron {squeezed:?} is not inside the control {control:?}"));
            }
            let outside = ink_outside(&narrow.frame(), control);
            if !outside.is_empty() {
                off.push(format!(
                    "{path} {d:?}: {} px drawn just outside the control {control:?}, at {outside:?}",
                    outside.len()
                ));
            }
        }
    }
    assert!(
        off.is_empty(),
        "{} row(s) off:\n  {}",
        off.len(),
        off.join("\n  ")
    );
}

/// **The removable chip, in both directions:** squeezed, its × keeps its natural width, the label wraps inside the label pill, the
/// pill grows taller than the one-line pill, and nothing is drawn outside the chip (the wrapped text does not spill over the border).
#[test]
fn a_squeezed_chip_keeps_its_cross_and_its_text_stays_inside_the_pill() {
    let mut off = Vec::new();
    for d in [Ltr, Rtl] {
        let mut wide = Rig::new(removable(LONG, Some(WIDE), d));
        let mut narrow = Rig::new(removable(LONG, Some(NARROW), d));
        let (natural, squeezed) = (run(&mut wide, "×"), run(&mut narrow, "×"));
        let targets = narrow.targets();
        let (label_pill, cross) = (targets[0].bounds, targets[1].bounds);
        let chip_bounds = union(label_pill, cross);
        let one_line = Rig::new(removable("Rust", None, d)).targets()[0].bounds;
        if (squeezed.width - natural.width).abs() > 0.01 {
            off.push(format!(
                "{d:?}: the × is {:.1} px squeezed, {:.1} px at natural width",
                squeezed.width, natural.width
            ));
        }
        if chip_bounds.width > NARROW + 0.5 {
            off.push(format!(
                "{d:?}: the chip is {:.1} px wide in {NARROW} px",
                chip_bounds.width
            ));
        }
        if label_pill.height <= one_line.height + 1.0 {
            off.push(format!(
                "{d:?}: the pill did not grow ({:.1} px, one line is {:.1})",
                label_pill.height, one_line.height
            ));
        }
        let label = narrow
            .text_runs()
            .into_iter()
            .filter(|(s, _)| s != "×")
            .map(|(_, b)| b)
            .fold(None, |acc: Option<Rectangle>, b| {
                Some(acc.map_or(b, |a| union(a, b)))
            })
            .expect("the label's runs");
        if !inside(label, label_pill) {
            off.push(format!(
                "{d:?}: the label {label:?} is not inside its pill {label_pill:?}"
            ));
        }
        let outside = ink_outside(&narrow.frame(), chip_bounds);
        if !outside.is_empty() {
            off.push(format!(
                "{d:?}: {} px drawn just outside the chip {chip_bounds:?}, at {outside:?}",
                outside.len()
            ));
        }
    }
    assert!(
        off.is_empty(),
        "{} row(s) off:\n  {}",
        off.len(),
        off.join("\n  ")
    );
}

/// **A wrapped chip keeps the one-line pill's corner radius.** In the 10 x 10 pixels at the pill's outer top corner (the start
/// edge's), the pixels that are not the page's are as many for the wrapped pill as for the one-line pill, give or take 3 (the
/// anti-aliasing of an edge at another fractional position). A radius that grew with the height leaves the page's colour where the
/// one-line pill has its border, and the count falls by tens.
#[test]
fn a_squeezed_chip_keeps_the_radius_of_the_unwrapped_pill() {
    for d in [Ltr, Rtl] {
        let covered = |label: &str, width: Option<f32>| {
            corner(&mut Rig::new(removable(label, width, d)), d).0
        };
        let (one, wrapped) = (covered("Rust", None), covered(LONG, Some(NARROW)));
        assert!(
            one > 10,
            "{d:?}: the premise: the one-line pill covers {one} of the 100 corner pixels"
        );
        assert!(
            one.abs_diff(wrapped) <= 3,
            "{d:?}: the wrapped pill covers {wrapped} of the corner's 100 pixels, the one-line pill {one}: its radius grew with its height"
        );
    }
}

/// **`Shrink` stays `Shrink`.** In a container three times as wide as the control, a select and a chip are as wide as with no
/// container at all: a fix that gave the label `Fill` would make them fill it.
#[test]
fn a_select_and_a_chip_stay_shrink() {
    let width = |view: Element<'static, M>| {
        let mut rig = Rig::new(view);
        let t = rig.targets();
        union(t[0].bounds, t[t.len() - 1].bounds).width
    };
    for d in [Ltr, Rtl] {
        for engine in [true, false] {
            let own = width(select(engine, "Apple", None, d));
            let in_wide = width(select(engine, "Apple", Some(own * 3.0), d));
            assert!(
                (own - in_wide).abs() < 0.5,
                "select ({engine}, {d:?}): {own:.1} px alone, {in_wide:.1} px in a container 3 times as wide"
            );
        }
        let own = width(removable("Rust", None, d));
        let in_wide = width(removable("Rust", Some(own * 3.0), d));
        assert!(
            (own - in_wide).abs() < 0.5,
            "chip ({d:?}): {own:.1} px alone, {in_wide:.1} px in a container 3 times as wide"
        );
    }
}

/// **A one-line chip keeps its stadium where the control floor is the taller thing** (the architect's review of finding 5, 2026-12-03).
/// The pill's one-line height is the control floor, `max(24, 1.5 x text, targets.min)`, not the label's line plus its padding: with
/// `targets.min` at 44 or 60, or the label text at x4, a one-line chip is 44, 60 or 84 px tall and `radius.pill` made it a
/// stadium (a radius of half its height). A radius worked out from the line alone (13.1) turns it into a rounded rectangle, in every
/// application that raises the floor, with nothing wrapped. Read: the corner's pixels against the analytic stadium of radius half the
/// pill's height (from 4 under to 16 over: the border's anti-aliasing only adds ink), and the pill's height against the floor, so the case is the one meant.
#[test]
fn a_one_line_chip_stays_a_stadium_where_the_floor_is_the_taller_thing() {
    // The border's anti-aliasing only ever adds ink, on the arc: 4 pixels under the analytic count, 16 over (the widest margin seen
    // was +8 here and +10 on CI's font, against the old reference). A radius worked out from the line alone is 47 and 68 over.
    const UNDER: usize = 4;
    const OVER: usize = 16;
    let mut off = Vec::new();
    for (name, tokens, floor) in [
        ("targets.min 44", raised(Some(44.0), 1.0), 44.0),
        ("targets.min 60", raised(Some(60.0), 1.0), 60.0),
        // The text's own floor, 1.5 x text, is the taller thing only above about 40 px of label text (below it the label's line
        // plus its padding is): x1.5 (21 px) is the line, 35.3 px, and x4 (56 px) is the floor, 84 px.
        ("label x1.5", raised(None, 1.5), 35.3),
        ("label x4", raised(None, 4.0), 84.0),
    ] {
        for d in [Ltr, Rtl] {
            let mut rig = Rig::new(removable_with(tokens, "Rust", None, d));
            let (covered, pill, edge) = corner(&mut rig, d);
            if (pill.height - floor).abs() > 0.5 {
                off.push(format!(
                    "{name} {d:?}: the premise: the pill is {:.1} px tall, the floor is {floor}",
                    pill.height
                ));
            }
            let want = stadium_corner(pill.height / 2.0, edge, d);
            let rect = stadium_corner(13.1, edge, d);
            if covered + UNDER < want || covered > want + OVER {
                off.push(format!(
                    "{name} {d:?}: the corner has {covered} of 100 pixels covered, a stadium of this height {want} (a radius of 13.1 would give {rect})"
                ));
            }
        }
    }
    assert!(
        off.is_empty(),
        "{} row(s) off:\n  {}",
        off.len(),
        off.join("\n  ")
    );
}
