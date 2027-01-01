//! **Bad numbers into controls** (0.71, the audit of 0.69, request B, finding 3). A range, a step or a progress value computed from
//! data can be NaN, infinite, zero or negative. None of them may panic, run a key backwards or silently do nothing:
//!
//! * a slider given a number it cannot show (a bound that is NaN or infinite, or a NaN value) is drawn disabled, and is disabled;
//! * a step that is not finite and greater than zero is as if no step had been given;
//! * a progress value that is NaN is an unknown value, and reads "…";
//! * and **no public function that takes a number crashes or stalls a window**, whatever the number (§C.2, at the end).
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use common::removal::{Rig, answered};
use iced::keyboard::key::Named;
use iced::widget::{column, container, text};
use iced::{Element, Length, Padding, Point};
use snora::design::{Tokens, Tone};
use snora::direction::LogicalRow;
use snora::widget::{icon_element, icon_element_sized};
use snora::{AppLayout, Icon, LayoutDirection, Sheet, SheetEdge, SheetSize};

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
                let mut rig = Rig::new(answered(page(
                    slider(path, start..=end, value).disabled(false),
                )));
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
        let mut rig = Rig::new(answered(page(slider(path, 0.0..=100.0, f32::NAN))));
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
        let mut rig = Rig::new(answered(page(slider(path, 100.0..=0.0, 50.0))));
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
            let mut rig = Rig::new(answered(page(slider(path, 0.0..=100.0, 50.0).step(step))));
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
        let mut rig = Rig::new(answered(page(slider(path, 0.0..=100.0, 50.0).step(5.0))));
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

// ---- every public number (§C.2, the review's test) --------------------------------------------------------------------------

/// The numbers no application should be able to crash a window with.
const ANY: [(&str, f32); 7] = [
    ("NaN", f32::NAN),
    ("+inf", f32::INFINITY),
    ("-inf", f32::NEG_INFINITY),
    ("f32::MAX", f32::MAX),
    ("-f32::MAX", -f32::MAX),
    ("-1", -1.0),
    ("0", 0.0),
];
/// Each element is drawn as the window's only widget, and in a column between two texts.
const LAYOUTS: [&str; 2] = ["alone", "in a column"];
/// Set in the process that draws: the number of the first draw it makes.
const FROM: &str = "SNORA_EVERY_NUMBER_FROM";
/// A draw that says nothing for this long, in **running** time, is a hang (`common/deadline.rs`: the drawing process is in this
/// test's process group, so the heat guard stops it with this one, and the pause is not counted).
const DEADLINE: Duration = Duration::from_secs(60);

type El = Element<'static, ()>;

/// One public function (or public value) that takes a number.
struct Case {
    name: String,
    /// The element with the number.
    with: Box<dyn Fn(f32) -> El>,
    /// Where one of snora's two rules says what a number draws: the element it must equal, frame for frame.
    must_equal: Option<Box<dyn Fn(f32) -> El>>,
}

fn any(name: impl Into<String>, with: impl Fn(f32) -> El + 'static) -> Case {
    Case {
        name: name.into(),
        with: Box::new(with),
        must_equal: None,
    }
}

/// A padding is a **length**: NaN is 0, and it is held to a million pixels either way.
fn padded(v: f32) -> f32 {
    if v.is_nan() {
        0.0
    } else {
        v.clamp(-1_000_000.0, 1_000_000.0)
    }
}

fn length_rule(name: &str, with: fn(f32) -> El) -> Case {
    Case {
        name: name.into(),
        with: Box::new(with),
        must_equal: Some(Box::new(move |v| with(padded(v)))),
    }
}

/// An icon's size is a **size**: not finite, 0 or below draws as `icon_element` does, and 1000 px is the most.
fn size_rule(name: &str, icon: Icon) -> Case {
    let (a, b) = (icon.clone(), icon);
    Case {
        name: name.into(),
        with: Box::new(move |v| icon_element_sized(&a, v)),
        must_equal: Some(Box::new(move |v| {
            if v.is_finite() && v > 0.0 {
                icon_element_sized(&b, v.min(1000.0))
            } else {
                icon_element(&b)
            }
        })),
    }
}

fn open() -> snora::Control<'static, ()> {
    snora::control(text("Open"), snora::LayoutDirection::Ltr).on_press(())
}

fn design_open() -> snora::Control<'static, ()> {
    snora::design::control(tokens(), text("Open"), snora::LayoutDirection::Ltr).on_press(())
}

fn row() -> LogicalRow<'static, ()> {
    LogicalRow::new(LayoutDirection::Ltr)
        .push(text("one"))
        .push(text("two"))
}

fn sheet_of(edge: SheetEdge, size: SheetSize) -> AppLayout<El, ()> {
    AppLayout::new(El::from(text("the page"))).sheet(
        Sheet::new(El::from(text("the sheet")))
            .at(edge)
            .with_size(size),
        snora::Closes::FromInside,
    )
}

#[cfg(feature = "svg-icons")]
fn a_picture() -> std::path::PathBuf {
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("every-number.svg");
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><rect width="16" height="16" fill="#000"/></svg>"##;
    std::fs::write(&path, svg).unwrap();
    path
}

/// Every public `snora` function that takes a size, a padding, a spacing, a width or height, a step, a value or a range's end.
fn cases() -> Vec<Case> {
    let dir = LayoutDirection::Ltr;
    let mut all = vec![
        // ---- `snora::control` and `snora::design::control`
        length_rule("control().padding(v)", |v| open().padding(v).into()),
        length_rule("control().padding(top v)", |v| {
            open().padding(Padding::new(4.0).top(v)).into()
        }),
        length_rule("control().padding(right v)", |v| {
            open().padding(Padding::new(4.0).right(v)).into()
        }),
        length_rule("control().padding(bottom v)", |v| {
            open().padding(Padding::new(4.0).bottom(v)).into()
        }),
        length_rule("control().padding(left v)", |v| {
            open().padding(Padding::new(4.0).left(v)).into()
        }),
        length_rule("design::control().padding(v)", |v| {
            design_open().padding(v).into()
        }),
        any("control().width(v)", |v| open().width(v).into()),
        any("control().height(v)", |v| open().height(v).into()),
        any("design::control().width(v)", |v| {
            design_open().width(v).into()
        }),
        any("design::control().height(v)", |v| {
            design_open().height(v).into()
        }),
        // ---- `snora::direction::LogicalRow`
        any("LogicalRow::spacing(v)", |v| row().spacing(v).into()),
        any("LogicalRow::padding(v)", |v| row().padding(v).into()),
        any("LogicalRow::width(v)", |v| row().width(v).into()),
        any("LogicalRow::height(v)", |v| row().height(v).into()),
        // ---- `icon_element_sized`, every kind of icon
        size_rule("icon_element_sized(Text, v)", Icon::Text("x".into())),
        #[cfg(feature = "lucide-icons")]
        size_rule(
            "icon_element_sized(Lucide, v)",
            Icon::Lucide(snora::lucide::Settings),
        ),
        #[cfg(feature = "svg-icons")]
        size_rule("icon_element_sized(Svg, v)", Icon::Svg(a_picture())),
    ];
    // ---- `slider`, both paths
    type MakeSlider = fn(std::ops::RangeInclusive<f32>, f32) -> snora::Slider<'static, ()>;
    let paths: [(&str, MakeSlider); 2] = [
        ("slider", |range, value| {
            snora::slider(range, value, |_| (), LayoutDirection::Ltr)
        }),
        ("design::slider", |range, value| {
            snora::design::slider(tokens(), range, value, |_| (), LayoutDirection::Ltr)
        }),
    ];
    for (path, make) in paths {
        all.push(any(format!("{path}(range, v)"), move |v| {
            make(0.0..=100.0, v).into()
        }));
        all.push(any(format!("{path}(v..=100, value)"), move |v| {
            make(v..=100.0, 50.0).into()
        }));
        all.push(any(format!("{path}(0..=v, value)"), move |v| {
            make(0.0..=v, 50.0).into()
        }));
        all.push(any(format!("{path}().step(v)"), move |v| {
            make(0.0..=100.0, 50.0).step(v).into()
        }));
        all.push(any(format!("{path}().width(v)"), move |v| {
            make(0.0..=100.0, 50.0).width(v).into()
        }));
    }
    // ---- progress
    all.push(any("design::progress::row(value v)", move |v| {
        snora::design::progress::row(tokens(), "Sync", Some(v), Tone::Accent, dir)
    }));
    all.push(any("design::progress::card(value v)", move |v| {
        snora::design::progress::card(tokens(), "Sync", Some(v), Tone::Accent, dir)
    }));
    // ---- a sheet's size, a public number that is not a function's argument
    for edge in [SheetEdge::Bottom, SheetEdge::Start] {
        all.push(any(format!("render, {edge:?} sheet Pixels(v)"), move |v| {
            snora::render(sheet_of(edge, SheetSize::Pixels(v)))
        }));
        all.push(any(format!("render, {edge:?} sheet Ratio(v)"), move |v| {
            snora::render(sheet_of(edge, SheetSize::Ratio(v)))
        }));
        all.push(any(
            format!("design::render, {edge:?} sheet Pixels(v)"),
            move |v| snora::design::render(sheet_of(edge, SheetSize::Pixels(v)), tokens()),
        ));
    }
    all
}

fn drawn(e: El, layout: &str) -> Vec<u8> {
    let root = if layout == "alone" {
        e
    } else {
        column![text("above"), e, text("below")].into()
    };
    Rig::new(root).frame()
}

/// The drawing process: draw number `from` and the ones after it, saying each before it draws. A panic inside the text system
/// poisons its lock and would fail every draw after it, so the process ends at the first one and another goes on from the next.
fn draw_from(from: usize) {
    let cases = cases();
    let total = cases.len() * ANY.len() * LAYOUTS.len();
    for i in from..total {
        let case = &cases[i / (ANY.len() * LAYOUTS.len())];
        let (value_name, value) = ANY[(i / LAYOUTS.len()) % ANY.len()];
        let layout = LAYOUTS[i % LAYOUTS.len()];
        let what = format!("{} = {value_name}, {layout}", case.name);
        println!("\n@start {i} {what}");
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let frame = drawn((case.with)(value), layout);
            case.must_equal
                .as_ref()
                .is_none_or(|e| frame == drawn(e(value), layout))
        }));
        match result {
            Ok(true) => println!("\n@ok {i}"),
            Ok(false) => println!("\n@bad {i} not the frame the rule says"),
            Err(payload) => {
                let message = payload
                    .downcast_ref::<&str>()
                    .map(|s| (*s).to_owned())
                    .or_else(|| payload.downcast_ref::<String>().cloned())
                    .unwrap_or_default();
                println!(
                    "\n@bad {i} panicked: {}",
                    message.lines().next().unwrap_or("")
                );
                return;
            }
        }
    }
    println!("\n@end {total}");
}

/// **No number handed to a public `snora` function crashes or stalls a window** (the §C.2 review, 2026-12-12): every public
/// function that takes a size, a padding, a spacing, a width or height, a step, a value or a range's end, and a sheet's size,
/// draws with NaN, ±inf, ±`f32::MAX`, -1 and 0, as the window's only widget and in a column. Where one of snora's two rules says
/// what is drawn, the frame is that one:
///
/// * **a size** (`icon_element_sized`): not finite, 0 or below is the default (`icon_element`), and 1000 px is the most;
/// * **a length** (`Control::padding`): NaN is 0, and it is held to ±1,000,000.
///
/// The draws are made in a second process: a hang cannot be stopped from inside, and a panic in the text system fails every draw
/// after it.
///
/// **What it would not catch:** a function added later and not listed here; a number that is finite and unreasonable but not in
/// the list (a padding of 1e30 is held, a width of 1e-40 is not tried); and a number that is not a size (an id, a duration, a
/// color channel or a token's value: `bad_numbers_tokens.rs` holds the last two).
#[test]
fn every_public_function_that_takes_a_number_draws_any_number() {
    if let Ok(from) = std::env::var(FROM) {
        draw_from(from.parse().unwrap());
        return;
    }
    // The premise of each rule: the number shows in the frame.
    for layout in LAYOUTS {
        assert_ne!(
            drawn(open().padding(20.0).into(), layout),
            drawn(open().padding(0.0).into(), layout),
            "premise: a padding shows ({layout})"
        );
        let x = Icon::Text("x".into());
        assert_ne!(
            drawn(icon_element_sized(&x, 40.0), layout),
            drawn(icon_element(&x), layout),
            "premise: an icon's size shows ({layout})"
        );
    }
    let mut failed = Vec::new();
    let mut from = 0;
    loop {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "every_public_function_that_takes_a_number_draws_any_number",
                "--exact",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(FROM, from.to_string())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let out = BufReader::new(child.stdout.take().unwrap());
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            for line in out.lines().map_while(Result::ok) {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        // The draw under way, and what it is.
        let mut current: Option<(usize, String)> = None;
        let mut done = false;
        let stopped = loop {
            let line = match common::deadline::recv_running(&rx, DEADLINE) {
                Ok(line) => line,
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    child.kill().unwrap();
                    break common::deadline::timed_out(DEADLINE);
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break "ended the process".to_owned(),
            };
            let mut words = line.splitn(3, ' ');
            match (words.next(), words.next(), words.next()) {
                (Some("@start"), Some(i), Some(what)) => {
                    current = Some((i.parse().unwrap(), what.to_owned()));
                }
                (Some("@ok"), _, _) => from = current.take().unwrap().0 + 1,
                (Some("@bad"), _, Some(why)) => {
                    let (i, what) = current.take().unwrap();
                    failed.push(format!("{what}: {why}"));
                    from = i + 1;
                }
                (Some("@end"), _, _) => done = true,
                _ => {}
            }
        };
        child.wait().unwrap();
        if done {
            break;
        }
        match current {
            Some((i, what)) => {
                failed.push(format!("{what}: {stopped}"));
                from = i + 1;
            }
            // The process ended after a panic it reported: go on from the next draw.
            None => assert!(from > 0, "the drawing process drew nothing: {stopped}"),
        }
        assert!(
            failed.len() < 200,
            "stopping at {} failures:\n{}",
            failed.len(),
            failed.join("\n")
        );
    }
    assert!(
        failed.is_empty(),
        "{} of the draws are wrong:\n{}",
        failed.len(),
        failed.join("\n")
    );
}
