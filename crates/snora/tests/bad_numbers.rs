//! **Bad numbers into controls** (0.71, the audit of 0.69, request B, finding 3). A range, a step or a progress value computed from
//! data can be NaN, infinite, zero or negative. None of them may panic, run a key backwards or silently do nothing:
//!
//! * a slider given a number it cannot show (a bound that is NaN or infinite, or a NaN value) is drawn disabled, and is disabled;
//! * a step that is not finite and greater than zero is as if no step had been given;
//! * a progress value that is NaN is an unknown value, and reads "…".
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::removal::Rig;
use iced::keyboard::key::Named;
use iced::widget::container;
use iced::{Element, Length, Point};
use snora::LayoutDirection;
use snora::design::{Tokens, Tone};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Moved(f32),
}

#[derive(Debug, Clone, Copy)]
enum Path {
    Engine,
    Design,
}

fn tokens() -> &'static Tokens {
    Box::leak(Box::new(Tokens::light()))
}

fn slider(
    path: Path,
    range: std::ops::RangeInclusive<f32>,
    value: f32,
) -> snora::Slider<'static, Msg> {
    let dir = LayoutDirection::Ltr;
    match path {
        Path::Engine => snora::slider(range, value, Msg::Moved, dir),
        Path::Design => snora::design::slider(tokens(), range, value, Msg::Moved, dir),
    }
    .width(Length::Fixed(300.0))
}

fn page(s: snora::Slider<'static, Msg>) -> Element<'static, Msg> {
    container(s).padding(10).into()
}

const UNUSABLE: [(&str, f32, f32); 7] = [
    ("a NaN start", f32::NAN, 100.0),
    ("a NaN end", 0.0, f32::NAN),
    ("NaN both", f32::NAN, f32::NAN),
    ("an infinite end", 0.0, f32::INFINITY),
    ("an infinite start", f32::NEG_INFINITY, 0.0),
    ("infinite both", f32::NEG_INFINITY, f32::INFINITY),
    // Both bounds finite, and the distance between them is not.
    ("a width past f32", f32::MIN, f32::MAX),
];

#[test]
fn a_slider_with_an_unusable_range_is_drawn_disabled_and_is_disabled() {
    for path in [Path::Engine, Path::Design] {
        // What a disabled slider with its thumb at the start looks like.
        let expected = Rig::new(page(slider(path, 0.0..=1.0, 0.0).disabled(true))).frame();
        let enabled = Rig::new(page(slider(path, 0.0..=1.0, 0.0))).frame();
        assert_ne!(
            expected, enabled,
            "{path:?}: the frame cannot tell disabled from enabled"
        );
        for (name, start, end) in UNUSABLE {
            for value in [50.0, f32::NAN, f32::INFINITY] {
                // `disabled(false)` does not make such a range usable.
                let mut rig = Rig::new(page(slider(path, start..=end, value).disabled(false)));
                assert_eq!(
                    rig.frame(),
                    expected,
                    "{path:?}, {name}, value {value}: not drawn as a disabled slider"
                );
                assert_eq!(rig.targets().len(), 0, "{path:?}, {name}: a focus target");
                rig.tab(false);
                for key in [Named::ArrowRight, Named::End, Named::PageUp] {
                    rig.key(key);
                }
                rig.click_at(Point::new(200.0, 24.0));
                assert_eq!(rig.messages, [], "{path:?}, {name}: it sent a value");
            }
        }
    }
}

/// A NaN value on a good range. Drawing one **panicked in the software renderer** (the thumb's circle has no place to be).
#[test]
fn a_slider_whose_value_is_nan_is_drawn_disabled_and_is_disabled() {
    for path in [Path::Engine, Path::Design] {
        let expected = Rig::new(page(slider(path, 0.0..=1.0, 0.0).disabled(true))).frame();
        let mut rig = Rig::new(page(slider(path, 0.0..=100.0, f32::NAN)));
        assert_eq!(
            rig.frame(),
            expected,
            "{path:?}: not drawn as a disabled slider"
        );
        assert_eq!(rig.targets().len(), 0, "{path:?}: a focus target");
        rig.tab(false);
        rig.key(Named::ArrowRight);
        rig.click_at(Point::new(200.0, 24.0));
        assert_eq!(rig.messages, [], "{path:?}: it sent a value");
        // An infinite value is not NaN: it is past an end, and is held there.
        for (value, end) in [(f32::INFINITY, 100.0), (f32::NEG_INFINITY, 0.0)] {
            assert_eq!(
                Rig::new(page(slider(path, 0.0..=100.0, value))).frame(),
                Rig::new(page(slider(path, 0.0..=100.0, end))).frame(),
                "{path:?}: {value} is not drawn at {end}"
            );
        }
    }
}

#[test]
fn a_reversed_range_is_swapped() {
    for path in [Path::Engine, Path::Design] {
        let mut rig = Rig::new(page(slider(path, 100.0..=0.0, 50.0)));
        rig.tab(false);
        rig.key(Named::ArrowRight);
        rig.key(Named::Home);
        rig.key(Named::End);
        assert_eq!(
            rig.messages,
            [Msg::Moved(51.0), Msg::Moved(0.0), Msg::Moved(100.0)],
            "{path:?}"
        );
    }
}

#[test]
fn a_step_that_is_not_a_positive_number_is_as_if_unset() {
    for path in [Path::Engine, Path::Design] {
        for step in [-5.0, 0.0, -0.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let mut rig = Rig::new(page(slider(path, 0.0..=100.0, 50.0).step(step)));
            rig.tab(false);
            for key in [
                Named::ArrowRight,
                Named::ArrowLeft,
                Named::ArrowUp,
                Named::ArrowDown,
                Named::PageUp,
                Named::PageDown,
            ] {
                rig.key(key);
            }
            // A hundredth of the range, and ten of them.
            let want = [51.0, 49.0, 51.0, 49.0, 60.0, 40.0].map(Msg::Moved);
            assert_eq!(rig.messages, want, "{path:?}, step {step}: the keys");
            // The pointer snaps to the same grid: a click sends a whole number.
            rig.messages.clear();
            rig.click_at(Point::new(233.3, 24.0));
            let [Msg::Moved(v)] = rig.messages[..] else {
                panic!("{path:?}, step {step}: a click sent {:?}", rig.messages);
            };
            assert_eq!(v, v.round(), "{path:?}, step {step}: a click off the grid");
        }
        // A good step is still taken.
        let mut rig = Rig::new(page(slider(path, 0.0..=100.0, 50.0).step(5.0)));
        rig.tab(false);
        rig.key(Named::ArrowRight);
        assert_eq!(rig.messages, [Msg::Moved(55.0)], "{path:?}: a step of 5");
    }
}

#[test]
fn a_progress_value_that_is_nan_reads_as_unknown() {
    for card in [false, true] {
        for (value, want) in [
            (Some(f32::NAN), "Sync  …"),
            (Some(f32::INFINITY), "Sync  100%"),
            (Some(f32::NEG_INFINITY), "Sync  0%"),
            (None, "Sync  …"),
        ] {
            let t = tokens();
            let dir = LayoutDirection::Ltr;
            let el: Element<'static, Msg> = if card {
                snora::design::progress::card(t, "Sync", value, Tone::Accent, dir)
            } else {
                snora::design::progress::row(t, "Sync", value, Tone::Accent, dir)
            };
            let mut ui = common::simulator(el);
            assert!(
                ui.find(want).is_ok(),
                "card {card}, {value:?}: the label is not {want:?}"
            );
        }
    }
}
