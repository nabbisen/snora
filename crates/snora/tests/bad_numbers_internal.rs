//! **No bad number panics or stalls snora's own widgets** (0.71, coverage tranche 4 §C.2; audit 0.69 C's T-4, its ruling 3
//! ("the facade's rule applies to snora's own types") and the §C.2 review). `snora-interaction` is not for applications, but its
//! numbers are public and `snora` and `snora-widgets` hand them on, so each is made safe where it is taken, by the rule a text
//! size from `Tokens` already has:
//!
//! * a size that is **not finite, 0 or below** is **the default**: what the widget draws when the number is not set;
//! * one **too large** is held to 1000 px.
//!
//! The bar's position is a fraction, not a size: one that is not finite is 0, and it is held to `0.0..=1.0`.
//!
//! **What these hold, item by item:** `SliderBar::new` and `unit`; `StatusMark::em`, `pixels` and `beside_line`;
//! `Underlined::size`; `Glyph::new` and `MarkGlyph::element`. The expected frame of each is written out here (the element with the
//! number not set, or set to 1000), not read from the code.
//!
//! **What they would not catch.** A size above 0 and very small: no rule is said for one, and none is tried. A number of another type (`EmBox`,
//! `YieldingRow`, `MenuAnchor`, `Ring`): snora hands those its own constants and tokens already made safe. Each draw runs on a
//! thread with a deadline, and the first hang ends the test: a stuck draw holds the text system, so every later one would hang too.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use std::sync::mpsc;
use std::time::Duration;

use common::removal::Rig;
use iced::widget::{column, text};
use iced::{Color, Element, Size, Theme};
use snora_interaction::{
    BarColors, Glyph, MarkGlyph, SliderBar, StatusKind, StatusMark, Underlined,
};

type El = Element<'static, ()>;

/// The window: large enough to hold a mark of 1000 px whole, so that the cap shows in the frame.
const WINDOW: Size = Size::new(1100.0, 1200.0);
/// The host's text size at 100 % and at 200 %: a number that is not set is read from it.
const HOSTS: [f32; 2] = [16.0, 32.0];
/// How long one frame may take, in **running** time (`common/deadline.rs`: a pause of the whole process is not counted), before it
/// counts as a hang (a frame takes well under a second).
const DEADLINE: Duration = Duration::from_secs(30);

fn page(e: impl Into<El>) -> El {
    column![text("above"), e.into(), text("below")].into()
}

fn bar_at(fraction: f32) -> SliderBar<'static, ()> {
    let colors = |_: &Theme| BarColors {
        outline: Color::BLACK,
        track: Color::from_rgb(0.9, 0.9, 0.9),
        fill: Color::from_rgb(0.2, 0.4, 0.9),
        thumb: Color::WHITE,
        thumb_outline: Color::BLACK,
    };
    SliderBar::new(fraction, false, colors, |_| None)
}

fn mark() -> StatusMark<'static> {
    StatusMark::new(StatusKind::Error, |_| (Color::BLACK, Color::WHITE))
}

/// Long enough to wrap in its 120 px, so that there is more than one line to underline.
fn under() -> Underlined {
    Underlined::new("Open the release notes for this version of the application").width(120)
}

fn glyph(pixels: Option<f32>, em: f32) -> El {
    MarkGlyph::Tick.element(em, pixels, None)
}

/// Builds `make()` in a window at `host` px text and returns the frame, or what went wrong: a panic (its first line) or a missed
/// deadline.
fn frame(make: impl FnOnce() -> El + Send + 'static, host: f32) -> Result<Vec<u8>, String> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let drawn = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            Rig::sized_hosted(make(), WINDOW, host).frame_scaled(&Theme::Light, 1.0)
        }))
        .map_err(|payload| {
            payload
                .downcast_ref::<&str>()
                .map(|s| (*s).to_owned())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_default()
        });
        let _ = tx.send(drawn);
    });
    match common::deadline::recv_running(&rx, DEADLINE) {
        Ok(Ok(f)) => Ok(f),
        Ok(Err(m)) => Err(format!("panicked: {}", m.lines().next().unwrap_or(""))),
        // The stuck thread holds the text system's lock: nothing drawn after it would mean anything.
        Err(_) => panic!(
            "a draw hung: no frame, {}",
            common::deadline::timed_out(DEADLINE)
        ),
    }
}

/// One number of one internal type: the element built with it, the element with the number not set, and one with another value
/// (the premise: the number shows in the frame, so that equality with the default is not vacuous).
struct Number {
    name: &'static str,
    with: fn(f32) -> El,
    unset: fn() -> El,
    other: fn() -> El,
}

fn numbers() -> Vec<Number> {
    vec![
        Number {
            // The fraction has no "unset": its default is 0, the start of the bar.
            name: "SliderBar::new",
            with: |v| page(bar_at(v)),
            unset: || page(bar_at(0.0)),
            other: || page(bar_at(0.5)),
        },
        Number {
            name: "SliderBar::unit",
            with: |v| page(bar_at(0.5).unit(v)),
            unset: || page(bar_at(0.5)),
            other: || page(bar_at(0.5).unit(40.0)),
        },
        Number {
            name: "StatusMark::em",
            with: |v| page(mark().em(v)),
            unset: || page(mark()),
            other: || page(mark().em(3.0)),
        },
        Number {
            name: "StatusMark::pixels",
            with: |v| page(mark().pixels(v)),
            unset: || page(mark()),
            other: || page(mark().pixels(40.0)),
        },
        Number {
            // `None` is the host's text size, the line a mark sits beside when no size is said.
            name: "StatusMark::beside_line",
            with: |v| page(mark().beside_line(Some(v))),
            unset: || page(mark().beside_line(None)),
            other: || page(mark().beside_line(Some(80.0))),
        },
        Number {
            name: "Underlined::size",
            with: |v| page(under().size(v)),
            unset: || page(under()),
            other: || page(under().size(24.0)),
        },
        Number {
            name: "Glyph::new",
            with: |v| page(Glyph::new("x", v)),
            unset: || page(Glyph::new("x", 1.0)),
            other: || page(Glyph::new("x", 3.0)),
        },
        Number {
            name: "MarkGlyph::element, em",
            with: |v| page(glyph(None, v)),
            unset: || page(glyph(None, 1.0)),
            other: || page(glyph(None, 3.0)),
        },
        Number {
            name: "MarkGlyph::element, pixels",
            with: |v| page(glyph(Some(v), 1.0)),
            unset: || page(glyph(None, 1.0)),
            other: || page(glyph(Some(40.0), 1.0)),
        },
    ]
}

/// A name, the element at `f32::MAX`, the element the cap says it is, and one short of the cap. Each is told the host's text size.
type Held = (&'static str, fn(f32) -> El, fn(f32) -> El, fn(f32) -> El);
/// A name, the element with a number, and the element with the number not set.
type Alone = (&'static str, fn(f32) -> El, fn() -> El);

fn assert_none(failed: &[String]) {
    assert!(
        failed.is_empty(),
        "{} of the draws are wrong (a draw panicked, or its frame differs from the one expected: the first line is the one to \
         read):\n{}",
        failed.len(),
        failed.join("\n")
    );
}

/// **NaN, +inf, -inf, `-f32::MAX`, -1 and 0 are the default** (ruling 3 and the review): each draws exactly the frame of the widget
/// with the number not set, at 100 % and 200 % text. Before the change tiny-skia panicked in its geometry (the bar, the marks, the
/// underline), the text system panicked on 0 and on the huge numbers, and -1 hung a glyph.
#[test]
fn a_number_that_is_no_size_is_the_default() {
    let mut failed = Vec::new();
    for host in HOSTS {
        for n in numbers() {
            let unset = frame(n.unset, host).unwrap_or_else(|e| panic!("{} unset: {e}", n.name));
            let other = frame(n.other, host).unwrap_or_else(|e| panic!("{} other: {e}", n.name));
            assert_ne!(
                unset, other,
                "premise: {} shows in the frame at {host} px text",
                n.name
            );
            for (value_name, value) in [
                ("NaN", f32::NAN),
                ("+inf", f32::INFINITY),
                ("-inf", f32::NEG_INFINITY),
                ("-f32::MAX", -f32::MAX),
                ("-1", -1.0),
                ("0", 0.0),
            ] {
                let with = n.with;
                match frame(move || with(value), host) {
                    Ok(f) if f == unset => {}
                    Ok(_) => failed.push(format!(
                        "{} = {value_name} at {host} px text: not the frame of the number left unset",
                        n.name
                    )),
                    Err(e) => failed.push(format!("{} = {value_name} at {host} px text: {e}", n.name)),
                }
            }
        }
    }
    assert_none(&failed);
}

/// **`f32::MAX` is held** (ruling 3: "a value too large is clamped to a size iced can lay out"): a fraction at 1, a size at
/// 1000 px, each drawing exactly the frame of that value, at 100 % and 200 % text. Before the change the marks, the bar's unit and
/// the underline panicked.
#[test]
fn a_number_too_large_is_held() {
    // The one short of the cap is the premise: the cap shows in the frame.
    let cases: Vec<Held> = vec![
        (
            "SliderBar::new (held at 1)",
            |_| page(bar_at(f32::MAX)),
            |_| page(bar_at(1.0)),
            |_| page(bar_at(0.5)),
        ),
        (
            "SliderBar::unit",
            |_| page(bar_at(0.5).unit(f32::MAX)),
            |_| page(bar_at(0.5).unit(1000.0)),
            |_| page(bar_at(0.5).unit(500.0)),
        ),
        (
            "StatusMark::em",
            |_| page(mark().em(f32::MAX)),
            |_| page(mark().pixels(1000.0)),
            |_| page(mark().pixels(500.0)),
        ),
        (
            "StatusMark::pixels",
            |_| page(mark().pixels(f32::MAX)),
            |_| page(mark().pixels(1000.0)),
            |_| page(mark().pixels(500.0)),
        ),
        (
            "StatusMark::beside_line",
            |_| page(mark().beside_line(Some(f32::MAX))),
            |_| page(mark().beside_line(Some(1000.0))),
            |_| page(mark().beside_line(Some(500.0))),
        ),
        (
            "Underlined::size",
            |_| page(under().size(f32::MAX)),
            |_| page(under().size(1000.0)),
            |_| page(under().size(500.0)),
        ),
        (
            // 1000 px is 62.5 em of 16 px text and 31.25 em of 32 px text.
            "Glyph::new",
            |_| page(Glyph::new("x", f32::MAX)),
            |host| page(Glyph::new("x", 1000.0 / host)),
            |host| page(Glyph::new("x", 500.0 / host)),
        ),
        (
            "MarkGlyph::element, em",
            |_| page(glyph(None, f32::MAX)),
            |_| page(glyph(Some(1000.0), 1.0)),
            |_| page(glyph(Some(500.0), 1.0)),
        ),
        (
            "MarkGlyph::element, pixels",
            |_| page(glyph(Some(f32::MAX), 1.0)),
            |_| page(glyph(Some(1000.0), 1.0)),
            |_| page(glyph(Some(500.0), 1.0)),
        ),
    ];
    let mut failed = Vec::new();
    for host in HOSTS {
        for &(name, huge, held, short) in &cases {
            let held =
                frame(move || held(host), host).unwrap_or_else(|e| panic!("{name} held: {e}"));
            let short =
                frame(move || short(host), host).unwrap_or_else(|e| panic!("{name} short: {e}"));
            assert_ne!(
                held, short,
                "premise: the cap of {name} shows in the frame at {host} px text"
            );
            match frame(move || huge(host), host) {
                Ok(f) if f == held => {}
                Ok(_) => failed.push(format!(
                    "{name} = f32::MAX at {host} px text: not the frame of the held value"
                )),
                Err(e) => failed.push(format!("{name} = f32::MAX at {host} px text: {e}")),
            }
        }
    }
    assert_none(&failed);
}

/// **As the window's only widget too.** A column or a row absorbs some bad numbers that the window itself does not: `-f32::MAX` in
/// the bar's unit or a mark's `em` panicked tiny-skia only when the widget was the whole window. Each draws the frame of the widget
/// with the number not set, alone.
#[test]
fn a_bad_number_draws_the_default_in_a_widget_that_is_the_whole_window() {
    let cases: Vec<Alone> = vec![
        (
            "SliderBar::new",
            |v| bar_at(v).into(),
            || bar_at(0.0).into(),
        ),
        (
            "SliderBar::unit",
            |v| bar_at(0.5).unit(v).into(),
            || bar_at(0.5).into(),
        ),
        ("StatusMark::em", |v| mark().em(v).into(), || mark().into()),
        (
            "StatusMark::pixels",
            |v| mark().pixels(v).into(),
            || mark().into(),
        ),
        (
            "StatusMark::beside_line",
            |v| mark().beside_line(Some(v)).into(),
            || mark().beside_line(None).into(),
        ),
        (
            "Underlined::size",
            |v| under().size(v).into(),
            || under().into(),
        ),
        (
            "Glyph::new",
            |v| Glyph::new("x", v).into(),
            || Glyph::new("x", 1.0).into(),
        ),
        (
            "MarkGlyph::element, em",
            |v| glyph(None, v),
            || glyph(None, 1.0),
        ),
        (
            "MarkGlyph::element, pixels",
            |v| glyph(Some(v), 1.0),
            || glyph(None, 1.0),
        ),
    ];
    let mut failed = Vec::new();
    for host in HOSTS {
        for &(name, with, unset) in &cases {
            let unset = frame(unset, host).unwrap_or_else(|e| panic!("{name} unset: {e}"));
            for (value_name, value) in [
                ("NaN", f32::NAN),
                ("-inf", f32::NEG_INFINITY),
                ("-f32::MAX", -f32::MAX),
                ("-1", -1.0),
                ("0", 0.0),
            ] {
                match frame(move || with(value), host) {
                    Ok(f) if f == unset => {}
                    Ok(_) => failed.push(format!(
                        "{name} = {value_name} alone at {host} px text: not the frame of the number left unset"
                    )),
                    Err(e) => failed.push(format!("{name} = {value_name} alone at {host} px text: {e}")),
                }
            }
        }
    }
    assert_none(&failed);
}
