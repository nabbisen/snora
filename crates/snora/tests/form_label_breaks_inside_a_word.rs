//! 0.67 follow-up, Unit 5b: **a form control's label breaks inside a word when the word cannot fit**, rather than being drawn past
//! the control and cut by the window's edge.
//!
//! `accessibility.md` says that caller text wraps between words everywhere (RFC-105) and that **an unbroken word also breaks inside itself
//! in "form-control labels"** (the sentence as corrected on 2026-12-19, RFC-155 A-048; before it the book said caller text "wraps and
//! is never clipped", which was wider than the guard, and which this file's first words quoted). A form control's label is caller text, and
//! until 0.67 it wrapped with iced's default, `Wrapping::Word`, which breaks between words and never inside one: a word wider than
//! the room was drawn past the control's own focus target and cut by the window. Unit 4's probe measured it on both paths and both
//! renderers (a 108-character label cut from 150 px down on the engine path's toggler, 130 for the checkbox and the radio group).
//! `Skin::label` now wraps with `WordOrGlyph`, as the toast, the notice and the tooltips do.
//!
//! What this asserts, for the four controls that have a label (a checkbox, a toggler, a radio group, a select), on both paths, in
//! windows of 120, 100, 80, 60 and 50 px, with two labels (a 108-character sentence, and **one 108-character word with no spaces**,
//! which spilled in every window that drew it at all):
//!
//! * **no ink in the window's last two pixel columns** (the window does not cut the text), and
//! * **no ink further right than the control's own focus target** (the text does not leave its control).
//!
//! The premise (a test that read an empty frame would pass): **at 120 px every control draws its label**, wrapped over more than one
//! line (the ink is taller than the same control with a one-word label).
//!
//! **What it does not assert.** Below about a mark's width plus a glyph (80 to 100 px, by control) the label has no room and
//! **draws nothing**: before this change as well as after it. That is not asserted either way here.
//!
//! Read from pixels (the frame at 2x). The renderer follows `ICED_TEST_BACKEND`.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::removal::Rig;
use common::removal_scenes::tokens;
use iced::widget::container;
use iced::{Element, Size};
use snora::LayoutDirection::Ltr;

#[derive(Clone, Debug, PartialEq)]
enum M {
    Hit,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Path {
    Engine,
    Design,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Checkbox,
    Toggler,
    Radio,
    Select,
}

const SENTENCE: &str = "Keep every one of my settings in step across all my devices and sessions, including the ones I no longer use";
const ONE_WORD: &str = "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefgh";
const SHORT: &str = "Sync";
const SCALE: u32 = 2;
const HEIGHT: f32 = 600.0;
const WINDOWS: [f32; 5] = [120.0, 100.0, 80.0, 60.0, 50.0];

fn control(path: Path, kind: Kind, label: &'static str) -> Element<'static, M> {
    let t = tokens();
    let body: Element<'static, M> = match (kind, path) {
        (Kind::Checkbox, Path::Engine) => snora::checkbox(true, Ltr)
            .label(label)
            .on_toggle(|_| M::Hit)
            .into(),
        (Kind::Checkbox, Path::Design) => snora::design::checkbox(t, true, Ltr)
            .label(label)
            .on_toggle(|_| M::Hit)
            .into(),
        (Kind::Toggler, Path::Engine) => snora::toggler(true, Ltr)
            .label(label)
            .on_toggle(|_| M::Hit)
            .into(),
        (Kind::Toggler, Path::Design) => snora::design::toggler(t, true, Ltr)
            .label(label)
            .on_toggle(|_| M::Hit)
            .into(),
        (Kind::Radio, Path::Engine) => {
            snora::radio_group(vec![label], None, |_| M::Hit, Ltr).into()
        }
        (Kind::Radio, Path::Design) => {
            snora::design::radio_group(t, vec![label], None, |_| M::Hit, Ltr).into()
        }
        (Kind::Select, Path::Engine) => snora::select(vec![label], Some(&label), |_| M::Hit, Ltr)
            .on_open_change(|_| M::Hit)
            .into(),
        (Kind::Select, Path::Design) => {
            snora::design::select(t, vec![label], Some(&label), |_| M::Hit, Ltr)
                .on_open_change(|_| M::Hit)
                .into()
        }
    };
    snora::render(snora::AppLayout::new(container(body).padding(16).into()).direction(Ltr))
}

fn theme(path: Path) -> iced::Theme {
    match path {
        Path::Engine => iced::Theme::Light,
        Path::Design => snora::design::theme(tokens()),
    }
}

struct Seen {
    /// Ink's extent, logical px: right edge and height.
    right: f32,
    height: f32,
    /// Ink in the window's last two pixel columns.
    at_edge: bool,
    /// The control's focus target's right edge, if it has one.
    target_right: Option<f32>,
}

fn draw(path: Path, kind: Kind, label: &'static str, window: f32) -> Option<Seen> {
    let mut rig = Rig::sized(control(path, kind, label), Size::new(window, HEIGHT));
    let frame = rig.frame_scaled(&theme(path), SCALE as f32);
    let target_right = rig.targets().first().map(|t| t.bounds.x + t.bounds.width);
    let (w, h) = (
        (window as u32 * SCALE) as usize,
        (HEIGHT as u32 * SCALE) as usize,
    );
    let px = |x: usize, y: usize| &frame[(y * w + x) * 4..(y * w + x) * 4 + 4];
    let bg = [px(0, 0)[0] as i32, px(0, 0)[1] as i32, px(0, 0)[2] as i32];
    let ink = |x: usize, y: usize| {
        let p = px(x, y);
        (p[0] as i32 - bg[0]).abs() + (p[1] as i32 - bg[1]).abs() + (p[2] as i32 - bg[2]).abs() > 36
    };
    let (mut right, mut top, mut bottom) = (None::<usize>, usize::MAX, 0usize);
    for y in 0..h {
        for x in 0..w {
            if ink(x, y) {
                right = Some(right.map_or(x, |r| r.max(x)));
                top = top.min(y);
                bottom = bottom.max(y);
            }
        }
    }
    let right = right?;
    let s = SCALE as f32;
    Some(Seen {
        right: (right + 1) as f32 / s,
        height: (bottom + 1 - top) as f32 / s,
        at_edge: (0..h).any(|y| ink(w - 1, y) || ink(w - 2, y)),
        target_right,
    })
}

#[test]
fn a_label_never_leaves_its_control_or_the_window() {
    let mut cells = 0;
    let mut bad = Vec::new();
    for path in [Path::Engine, Path::Design] {
        for kind in [Kind::Checkbox, Kind::Toggler, Kind::Radio, Kind::Select] {
            let one_line = draw(path, kind, SHORT, 800.0)
                .expect("the baseline draws")
                .height;
            for (name, label) in [("a sentence", SENTENCE), ("one word", ONE_WORD)] {
                for window in WINDOWS {
                    let Some(seen) = draw(path, kind, label, window) else {
                        continue; // nothing drawn: no ink to be out of place (see the module doc)
                    };
                    cells += 1;
                    if seen.at_edge {
                        bad.push(format!("{path:?} {kind:?}, {name}, {window} px: ink in the window's last two columns (cut by the edge)"));
                    }
                    if let Some(r) = seen.target_right
                        && seen.right > r + 1.0
                    {
                        bad.push(format!(
                            "{path:?} {kind:?}, {name}, {window} px: ink reaches {:.1}, past its own target's edge at {r:.1}",
                            seen.right
                        ));
                    }
                    // the premise, at 120 px: the label is drawn, and wrapped (a failure here is reported with the others)
                    if window == 120.0 && seen.height < one_line * 1.5 {
                        bad.push(format!(
                            "{path:?} {kind:?}, {name}, 120 px: the label is not drawn wrapped (ink {:.1} px tall, one line is {one_line:.1}): \
                             the test would pass on an empty frame",
                            seen.height
                        ));
                    }
                }
            }
        }
    }
    assert!(
        cells >= 60,
        "only {cells} cells drew anything: the probe is reading too little"
    );
    assert!(
        bad.is_empty(),
        "a label left its control or the window:\n{}",
        bad.join("\n")
    );
}
