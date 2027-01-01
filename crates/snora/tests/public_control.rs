//! RFC-122: what `snora::control` and `snora::design::control` do to the layout, on
//! aaai's three cases (`common/aaai_cases.rs`).
//!
//! The cases are also subjects of `every_control.rs` (the keyboard probe, the ring in
//! the 22 stock themes and the 6 presets, the target floor, a control under an open
//! dialog) and of `pointer_and_keys.rs` (a click presses once, draws no ring and
//! focuses nothing; a held key presses once). The default style and the ring's color
//! are unit tests in `src/control.rs`. **This file adds what those cannot say**: where
//! a `width(Fill)` row keeps its content, that data text wraps inside its target, and
//! the target sizes as a table.
//!
//! The renderer follows `ICED_TEST_BACKEND` (default tiny-skia). A wgpu run must use
//! `--test-threads=1`.

// `widgets` as well as `design`: the cases use `snora::design::chip` and `common::par`, which need both. Without the
// gate the `design`-only build's test targets did not compile (coverage tranche 4, commit 10, F-1).
#![cfg(all(feature = "design", feature = "widgets"))]

mod common;
use common::aaai_cases::{self, SUGGESTION};

use iced::widget::text;
use iced::{Element, Rectangle, Theme};
use iced_test::selector::Candidate;

use snora::design::Tokens;

#[derive(Debug, Clone, PartialEq)]
struct Msg(&'static str);

fn leak(tokens: Tokens) -> &'static Tokens {
    Box::leak(Box::new(tokens))
}

fn boxes(element: Element<'static, Msg>, host: f32) -> Vec<Rectangle> {
    let settings = iced::Settings {
        default_text_size: host.into(),
        ..iced::Settings::default()
    };
    let mut found = Vec::new();
    let mut ui = iced_test::Simulator::with_settings(settings, element);
    let _ = ui.find(|c: Candidate<'_>| {
        if let Candidate::Focusable { bounds, .. } = c {
            found.push(bounds);
        }
        None::<()>
    });
    found
}

/// **A `width(Fill)` row keeps its content at the start**, as `control`'s layout does
/// for a menu item: the control is as wide as its container, and its content does not
/// drift to the middle.
#[test]
fn a_fill_row_keeps_its_content_at_the_start() {
    for (name, build) in [
        (
            "engine",
            Box::new(|| aaai_cases::tree_row_engine(Msg("tree")))
                as Box<dyn Fn() -> Element<'static, Msg>>,
        ),
        (
            "design",
            Box::new(|| aaai_cases::tree_row_design(leak(Tokens::light()), Msg("tree"))),
        ),
    ] {
        let element = || iced::widget::container(build()).padding(24).into();
        let target = boxes(element(), 16.0)[0];
        // The control fills its 320 px container.
        assert!(
            (target.width - 320.0).abs() < 1.0,
            "{name}: the row is {:.1} wide, not the container's 320",
            target.width
        );
        // The icon `▸` is the second thing in the row (after a 24 px indent), and the
        // padding is 12: it sits near the start, not the middle.
        let mut ui = iced_test::Simulator::new(element());
        let glyph = ui
            .find("▸")
            .expect("the row draws its icon")
            .visible_bounds()
            .expect("it is visible");
        let from_start = glyph.x - target.x;
        // 60 before RFC-151 (24 indent + 12 padding + the icon's own place); a control with words now keeps the slash's room
        // (1.25 x the label size and a 2 px gap, 22 px at 16 px text) before its content. The middle of the 320 px row is 160.
        assert!(
            from_start < 60.0 + 24.0,
            "{name}: the icon is {from_start:.1} px from the row's start, so the content is not at the start"
        );
    }
}

/// **Data text wraps inside its target** (RFC-105): a long string with a run that has no
/// space in it stays within the 260 px it was given, on more than one line, and the
/// target grows with it.
#[test]
fn a_suggestion_of_data_text_wraps_inside_its_target() {
    let tokens = leak(Tokens::light());
    let element = || -> Element<'static, Msg> {
        iced::widget::container(aaai_cases::suggestion_design(tokens, Msg("suggestion")))
            .padding(24)
            .into()
    };
    let target = boxes(element(), 16.0)[0];
    assert!(
        target.width <= 260.5,
        "the target is {:.1} wide: the text ran past its container ({} chars)",
        target.width,
        SUGGESTION.len()
    );
    // One line of the label is about 20 px; this is several.
    assert!(
        target.height > 60.0,
        "the target is only {:.1} tall: the text did not wrap",
        target.height
    );
}

/// **The sizes of each case's target**, printed (`--nocapture`) at the default minimum
/// (24) and at `targets.min = 44`, with the host text at 16, and asserted against the
/// floor: `max(24, 1.5 x text, token)` in both dimensions.
#[test]
fn the_floor_is_24_by_default_and_44_with_the_token() {
    println!("\n## target sizes (width x height)\n");
    println!("| case | min token | box |");
    println!("|---|---|---|");
    let mut off = Vec::new();
    for min in [24.0_f32, 44.0] {
        let mut tokens = Tokens::light();
        tokens.targets.min = min;
        let tokens = leak(tokens);
        let cases: [(&str, Element<'static, Msg>); 4] = [
            (
                "glyph beside a label",
                aaai_cases::glyph_label_design(tokens, Msg("o")),
            ),
            (
                "tree row (Fill)",
                aaai_cases::tree_row_design(tokens, Msg("t")),
            ),
            (
                "suggestion",
                aaai_cases::suggestion_design(tokens, Msg("s")),
            ),
            (
                "a lone glyph",
                snora::design::control(tokens, text("★"), snora::LayoutDirection::Ltr)
                    .on_press(Msg("g"))
                    .into(),
            ),
        ];
        for (name, element) in cases {
            let b = boxes(element, 16.0)[0];
            println!("| {name} | {min} | {:.1} x {:.1} |", b.width, b.height);
            let floor = min.max(24.0);
            if b.width < floor - 0.01 || b.height < floor - 0.01 {
                off.push(format!(
                    "{name} at min {min}: {:.1} x {:.1}",
                    b.width, b.height
                ));
            }
        }
    }
    assert!(off.is_empty(), "under the floor: {off:?}");
}

/// **The floor follows the label's size on the design path, not the host's**
/// (`1.5 x the text the control carries`, RFC-115): with a label token of 40 the
/// target is 60, whatever the host's default text is, and with the default label size
/// it stays at 24 even when the host's text is large.
#[test]
fn the_design_floor_follows_the_label_size_not_the_hosts_text() {
    let mut big = Tokens::light();
    big.typography.label.size = 40.0;
    let big = leak(big);
    let b = boxes(
        snora::design::control(big, text("x"), snora::LayoutDirection::Ltr)
            .on_press(Msg("a"))
            .into(),
        16.0,
    )[0];
    assert!(
        b.height >= 59.9 && b.width >= 59.9,
        "a 40 px label gave a {:.1} x {:.1} target, under 1.5 x 40",
        b.width,
        b.height
    );

    let normal = leak(Tokens::light());
    let b = boxes(
        snora::design::control(normal, text("x").size(14), snora::LayoutDirection::Ltr)
            .on_press(Msg("a"))
            .into(),
        40.0,
    )[0];
    assert!(
        b.height < 40.0,
        "the host's 40 px text raised a design-path target to {:.1}; it follows the \
         label token",
        b.height
    );
}

/// **P57 (audit 0.69 C, T-2). The control's own floor is 24 px, where neither other input reaches it:** 12 px text
/// (1.5 x 12 = 18) and no minimum-target token (`0`), so 24 is the only term of `max(24, 1.5 x text, token)` that can
/// make the box 24 x 24. The sentence it holds (`target_floor`'s rustdoc, `snora-interaction/src/control.rs`): "the
/// largest of 24 px, 1.5 times the text it carries, and the minimum-target token (`0` where there is none)".
///
/// Two controls, each with a 1 x 1 content and no padding, so the content adds nothing:
/// - `snora::control` (the engine path passes no token), in a host whose default text is 12 px;
/// - the internal `Control`, told its text is 12 px and given `min_target(0.0)` by hand.
///
/// Each box is 24 x 24, written out. (The test this replaces in kind, `sizing_tests.rs::the_floor_is_24_at_the_default_text_size`,
/// reads 16 px text, where `1.5 x 16` is 24 too, so a 20 px floor passed it: audit C's N-3.)
///
/// **What it would not catch:** a floor above 24 (it would read 24 only if the content were larger; the box here
/// would grow, and this fails, but it does not say which term grew); the design path, whose token is 24 or more in
/// every preset (`the_floor_is_24_by_default_and_44_with_the_token`).
#[test]
fn the_floor_is_24_where_neither_the_text_nor_a_token_reaches_it() {
    use iced::Length;
    use iced::widget::{button, space};
    let dot = || space().width(Length::Fixed(1.0)).height(Length::Fixed(1.0));
    // `.mark_alone()`: a dot is a mark, and a control with words keeps room for the slash on both sides (RFC-151), which would
    // make the box wider than the floor; this test holds the floor, and the room's width is held in `disabled_button_look.rs`.
    let engine: Element<'static, Msg> = snora::control(dot(), snora::LayoutDirection::Ltr)
        .mark_alone()
        .padding(0)
        .on_press(Msg("engine"))
        .into();
    let internal: Element<'static, Msg> = snora_interaction::Control::new(
        dot(),
        Box::new(|_theme, _status| button::Style::default()),
        snora_interaction::Ring {
            color: Box::new(|_| iced::Color::BLACK),
            width: 0.0,
            offset: 0.0,
        },
    )
    .text_size(12.0)
    .min_target(0.0)
    .padding(0)
    .on_press(Msg("internal"))
    .into();
    for (name, element) in [
        ("snora::control", engine),
        ("the internal Control", internal),
    ] {
        let found = boxes(element, 12.0);
        assert_eq!(found.len(), 1, "{name}: one focus target, found {found:?}");
        let b = found[0];
        assert!(
            (b.width - 24.0).abs() < 0.01 && (b.height - 24.0).abs() < 0.01,
            "{name}: at 12 px text with no token the box is {:.2} x {:.2}; the floor is max(24, 1.5 x 12 = 18, 0) = 24 \
             in both dimensions",
            b.width,
            b.height
        );
    }
}

// ---- the builder: every method reaches the control ------------------------------------

/// **Each builder method does what `button`'s does, through the wrapper.** The wrapper
/// stores its settings and hands them to the internal control only when it becomes an
/// `Element`, so a method that stored its argument and never passed it on would compile
/// and do nothing; each of these fails if it is not passed on.
mod builder {
    use super::*;
    use iced::Length;
    use iced::widget::{row, text};
    use std::cell::Cell;
    use std::rc::Rc;

    /// Click the label and return what the control published.
    fn clicked(control: snora::Control<'static, Msg>) -> Vec<Msg> {
        let element: Element<'static, Msg> = iced::widget::container(control).padding(24).into();
        let mut ui = iced_test::Simulator::new(element);
        let _ = ui.click("go");
        ui.into_messages().collect()
    }

    fn engine() -> snora::Control<'static, Msg> {
        snora::control(text("go"), snora::LayoutDirection::Ltr)
    }

    #[test]
    fn on_press_publishes_its_message_on_a_click() {
        assert_eq!(clicked(engine().on_press(Msg("a"))), vec![Msg("a")]);
    }

    #[test]
    fn on_press_with_makes_its_message_when_the_press_happens() {
        let made = Rc::new(Cell::new(0));
        let counter = Rc::clone(&made);
        let control =
            snora::control(text("go"), snora::LayoutDirection::Ltr).on_press_with(move || {
                counter.set(counter.get() + 1);
                Msg("made")
            });
        assert_eq!(made.get(), 0, "the message was made before any press");
        assert_eq!(clicked(control), vec![Msg("made")]);
        assert_eq!(made.get(), 1, "the message is made once per press");
    }

    #[test]
    fn on_press_maybe_some_presses_and_none_is_disabled_and_not_a_focus_target() {
        assert_eq!(
            clicked(engine().on_press_maybe(Some(Msg("a")))),
            vec![Msg("a")]
        );
        assert!(
            clicked(engine().on_press_maybe(None)).is_empty(),
            "a disabled control published"
        );
        let none: Element<'static, Msg> = engine().on_press_maybe(None).into();
        assert!(
            boxes(none, 16.0).is_empty(),
            "a disabled control is a focus target"
        );
        let some: Element<'static, Msg> = engine().on_press_maybe(Some(Msg("a"))).into();
        assert_eq!(boxes(some, 16.0).len(), 1);
    }

    /// The statuses a control's style function is asked about when the control is drawn.
    fn statuses(control: snora::Control<'static, Msg>) -> Vec<iced::widget::button::Status> {
        let seen = Rc::new(std::cell::RefCell::new(Vec::new()));
        let record = Rc::clone(&seen);
        let control = control.style(move |theme, status| {
            record.borrow_mut().push(status);
            iced::widget::button::primary(theme, status)
        });
        let element: Element<'static, Msg> = iced::widget::container(control).padding(24).into();
        let mut ui = iced_test::Simulator::new(element);
        let _ = ui.snapshot(&Theme::Light).expect("a frame");
        seen.borrow().clone()
    }

    /// **Without `on_press` a control is drawn as `Status::Disabled`** (the 0.62 audit's H-2, R-099), on
    /// both builders; with one it is not. The recording `.style` is what a reader's own style function
    /// sees. The second half is the premise: a style that was never asked about any status would
    /// satisfy "never Active" for the wrong reason.
    #[test]
    fn a_control_without_on_press_is_styled_as_disabled_on_both_builders() {
        use iced::widget::button::Status;
        let tokens = leak(Tokens::light());
        type Make = fn(&'static Tokens) -> snora::Control<'static, Msg>;
        let builders: [(&str, Make); 2] = [
            ("snora::control", |_| {
                snora::control(text("go"), snora::LayoutDirection::Ltr)
            }),
            ("snora::design::control", |t| {
                snora::design::control(t, text("go"), snora::LayoutDirection::Ltr)
            }),
        ];
        for (name, make) in builders {
            for none in [make(tokens), make(tokens).on_press_maybe(None)] {
                let got = statuses(none);
                assert!(!got.is_empty(), "{name}: the style was never asked");
                assert!(
                    got.iter().all(|s| *s == Status::Disabled),
                    "{name} without on_press: {got:?}"
                );
            }
            let got = statuses(make(tokens).on_press(Msg("a")));
            assert!(!got.is_empty(), "{name}: the style was never asked");
            assert!(
                got.iter().all(|s| *s != Status::Disabled),
                "{name} with on_press: {got:?}"
            );
        }
    }

    fn size_of(control: snora::Control<'static, Msg>) -> (f32, f32) {
        let b = boxes(control.on_press(Msg("a")).into(), 16.0)[0];
        (b.width, b.height)
    }

    /// The default is `button`'s `[5, 10]`; `padding` changes the target by exactly the
    /// difference, both ways.
    #[test]
    fn padding_changes_the_target_by_the_difference() {
        let (w0, h0) = size_of(engine());
        let (w1, h1) = size_of(engine().padding([20, 40]));
        assert!(
            (w1 - w0 - 60.0).abs() < 0.5,
            "width went {w0:.1} -> {w1:.1}, not +60"
        );
        assert!(
            (h1 - h0 - 30.0).abs() < 0.5,
            "height went {h0:.1} -> {h1:.1}, not +30"
        );
    }

    #[test]
    fn width_and_height_fix_the_target() {
        let (w, h) = size_of(
            engine()
                .width(Length::Fixed(130.0))
                .height(Length::Fixed(77.0)),
        );
        assert!((w - 130.0).abs() < 0.5, "width {w:.1}, not 130");
        assert!((h - 77.0).abs() < 0.5, "height {h:.1}, not 77");
    }

    /// `clip` changes what is drawn when the content overflows, and only then: the same
    /// frame with it set is the same as without it when nothing overflows.
    #[test]
    fn clip_cuts_overflowing_content_at_the_edge() {
        let dir = std::env::temp_dir().join(format!("snora-public-control-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let frame = |clip: bool| {
            let long = text("WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW")
                .wrapping(iced::widget::text::Wrapping::None)
                .size(14);
            let page: Element<'static, Msg> = iced::widget::container(row![
                snora::control(long, snora::LayoutDirection::Ltr)
                    .on_press(Msg("a"))
                    .width(Length::Fixed(60.0))
                    .height(Length::Fixed(30.0))
                    .clip(clip)
            ])
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
            iced_test::Simulator::with_size(
                iced::Settings::default(),
                iced::Size::new(300.0, 60.0),
                page,
            )
            .snapshot(&Theme::Light)
            .expect("a frame")
        };
        // The first call records the unclipped frame; the rest compare against it.
        let free = dir.join("free");
        assert!(frame(false).matches_hash(&free).expect("hash"));
        assert!(
            frame(false).matches_hash(&free).expect("hash"),
            "the unclipped frame is not repeatable, so the comparison below measures nothing"
        );
        assert!(
            !frame(true).matches_hash(&free).expect("hash"),
            "clip(true) drew the same frame as clip(false) around overflowing text"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}

// ---- the 0.62 audit, Unit 3 ------------------------------------------------------------------

mod audit {
    use super::*;
    use iced::Length;
    use iced::widget::{row, text};
    use std::cell::Cell;
    use std::rc::Rc;

    use common::removal::{Rig, answered};

    /// **R-120: the builder methods reach the control on the design path too.** `builder` above runs
    /// them on `snora::control`; "everything else is `snora::control`'s" is a claim about
    /// `snora::design::control`, so the same six run there: `on_press`, `on_press_with` (made once
    /// per press), `on_press_maybe(None)` (disabled, not a target), `padding`, `width` and `height`,
    /// and `clip`.
    #[test]
    fn the_builder_methods_reach_the_design_path_control_too() {
        let tokens = leak(Tokens::light());
        let design = || snora::design::control(tokens, text("go"), snora::LayoutDirection::Ltr);
        let clicked = |control: snora::Control<'static, Msg>| -> Vec<Msg> {
            let element: Element<'static, Msg> =
                iced::widget::container(control).padding(24).into();
            let mut ui = iced_test::Simulator::new(element);
            let _ = ui.click("go");
            ui.into_messages().collect()
        };
        assert_eq!(clicked(design().on_press(Msg("a"))), vec![Msg("a")]);

        let made = Rc::new(Cell::new(0));
        let counter = Rc::clone(&made);
        let control = design().on_press_with(move || {
            counter.set(counter.get() + 1);
            Msg("made")
        });
        assert_eq!(made.get(), 0, "the message was made before any press");
        assert_eq!(clicked(control), vec![Msg("made")]);
        assert_eq!(made.get(), 1, "the message is made once per press");

        assert!(clicked(design().on_press_maybe(None)).is_empty());
        let none: Element<'static, Msg> = design().on_press_maybe(None).into();
        assert!(
            boxes(none, 16.0).is_empty(),
            "a disabled control is a target"
        );

        let size = |control: snora::Control<'static, Msg>| {
            let b = boxes(control.on_press(Msg("a")).into(), 16.0)[0];
            (b.width, b.height)
        };
        let (w0, h0) = size(design());
        let (w1, h1) = size(design().padding([20, 40]));
        assert!(
            (w1 - w0 - 60.0).abs() < 0.5 && (h1 - h0 - 30.0).abs() < 0.5,
            "padding"
        );
        let (w, h) = size(
            design()
                .width(Length::Fixed(130.0))
                .height(Length::Fixed(77.0)),
        );
        assert!(
            (w - 130.0).abs() < 0.5 && (h - 77.0).abs() < 0.5,
            "{w} x {h}"
        );

        let dir = std::env::temp_dir().join(format!("snora-audit-clip-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let frame = |clip: bool| {
            let long = text("WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW")
                .wrapping(iced::widget::text::Wrapping::None)
                .size(14);
            let page: Element<'static, Msg> = iced::widget::container(row![
                snora::design::control(tokens, long, snora::LayoutDirection::Ltr)
                    .on_press(Msg("a"))
                    .width(Length::Fixed(60.0))
                    .height(Length::Fixed(30.0))
                    .clip(clip)
            ])
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
            iced_test::Simulator::with_size(
                iced::Settings::default(),
                iced::Size::new(300.0, 60.0),
                page,
            )
            .snapshot(&Theme::Light)
            .expect("a frame")
        };
        let free = dir.join("free");
        assert!(frame(false).matches_hash(&free).expect("hash"));
        assert!(
            frame(false).matches_hash(&free).expect("hash"),
            "not repeatable"
        );
        assert!(
            !frame(true).matches_hash(&free).expect("hash"),
            "clip(true) drew the same frame as clip(false) on the design path"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The ring, read from two frames of the same scene (focused, and not): the pixels that differ on
    /// the row through the control's middle, to its left, up to a little inside it. Returns
    /// `(outer, thickness)` in pixels: **how far out the ring's outer edge is from the control**
    /// (that is what the offset is: the ring is a stroke drawn inward from a quad grown by the
    /// offset, so a ring wider than its offset reaches into the control, as the high-contrast
    /// presets' does), and how wide the stroke is.
    fn ring_left(build: impl Fn() -> Element<'static, Msg>) -> (usize, usize) {
        let mut plain = Rig::new(build());
        let bounds = plain.targets()[0].bounds;
        let plain = plain.frame();
        let mut focused = Rig::new(build());
        focused.focus_at(0);
        focused.redraw();
        let focused = focused.frame();
        let y = bounds.center().y as usize;
        let edge = bounds.x as usize;
        let differs = |x: usize| {
            let i = (y * 800 + x) * 4;
            plain[i..i + 3] != focused[i..i + 3]
        };
        let xs: Vec<usize> = (0..edge + 6).filter(|x| differs(*x)).collect();
        assert!(!xs.is_empty(), "no ring is drawn left of the control");
        let (lo, hi) = (xs[0], *xs.last().unwrap());
        assert_eq!(
            xs.len(),
            hi - lo + 1,
            "the ring is one run of pixels: {xs:?}"
        );
        (edge - lo, hi - lo + 1)
    }

    fn page(control: snora::Control<'static, Msg>) -> Element<'static, Msg> {
        iced::widget::container(control).padding(60).into()
    }

    /// The same, on a page painted with the preset's own `background`, which is what the design
    /// path's ring color is chosen against (a dark preset's ring would vanish on the rig's white).
    fn page_on(tokens: &Tokens, control: snora::Control<'static, Msg>) -> Element<'static, Msg> {
        let bg = tokens.palette.background;
        let fill = iced::Color::from_rgb(bg.r, bg.g, bg.b);
        iced::widget::container(control)
            .padding(60)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| iced::widget::container::Style {
                background: Some(fill.into()),
                ..Default::default()
            })
            .into()
    }

    /// **R-095, R-096: the ring's width and offset, in a frame, on both paths.** The engine path draws a
    /// 2 px ring whose outer edge is 4 px out (its width plus the 2 px band every ring leaves, so it never touches its control);
    /// the design path reads both from `Tokens::focus`: every preset's (2 px wide and 4 out, or 3 px wide and 5 out in the
    /// high-contrast presets), and a token changed to 5 px wide at 8 px out.
    #[test]
    fn the_ring_is_as_wide_and_as_far_out_as_the_path_says() {
        assert_eq!(
            ring_left(|| page(
                snora::control(text("Ring"), snora::LayoutDirection::Ltr).on_press(Msg("r"))
            )),
            (4, 2),
            "the engine path: (outer edge, thickness)"
        );
        // The widths and offsets the book prints (`high-contrast.md`: 3 wide in the high-contrast presets, 2 in the
        // others; the width plus 2 out, since 0.68: a ring never touches its control), stated here as a literal table so
        // the drawn ring is held to the page and not only to the token it was built from (0.63 audit).
        const BOOK: [(&str, usize, usize); 8] = [
            ("light", 2, 4),
            ("dark", 2, 4),
            ("light_aaa", 2, 4),
            ("dark_aaa", 2, 4),
            ("high_contrast_light", 3, 5),
            ("high_contrast_dark", 3, 5),
            ("soft_light", 2, 4),
            ("soft_dark", 2, 4),
        ];
        for (name, tokens) in common::par::presets() {
            let (width, offset) = (tokens.focus.ring_width, tokens.focus.ring_offset);
            let &(_, book_width, book_offset) = BOOK
                .iter()
                .find(|(n, _, _)| *n == name)
                .unwrap_or_else(|| panic!("`{name}` is a new preset: state its ring in BOOK"));
            assert_eq!(
                (width as usize, offset as usize),
                (book_width, book_offset),
                "{name}: the token disagrees with the book's table"
            );
            let tokens = leak(tokens);
            assert_eq!(
                ring_left(|| page_on(
                    tokens,
                    snora::design::control(tokens, text("Ring"), snora::LayoutDirection::Ltr)
                        .on_press(Msg("r"))
                )),
                (offset as usize, width as usize),
                "{name}: (outer edge, thickness) from the tokens"
            );
        }
        let mut wide = Tokens::light();
        wide.focus.ring_width = 5.0;
        wide.focus.ring_offset = 8.0;
        let wide = leak(wide);
        assert_eq!(
            ring_left(|| page_on(
                wide,
                snora::design::control(wide, text("Ring"), snora::LayoutDirection::Ltr)
                    .on_press(Msg("r"))
            )),
            (8, 5),
            "a token changed to 5 px wide at 8 px out"
        );
    }

    /// The ring on **all four sides**, read from two frames of the same scene, as `ring_left` reads the left: for each side, how far out
    /// the ring's outer edge is from the control and how thick the stroke is, in the order left, right, top, bottom. The control's box
    /// is whole pixels (the page pads by 60 and the control is given a fixed size), so an edge is not a fraction of a pixel and the
    /// read is exact.
    fn ring_sides(build: impl Fn() -> Element<'static, Msg>) -> [(usize, usize); 4] {
        let mut plain = Rig::new(build());
        let bounds = plain.targets()[0].bounds;
        let plain = plain.frame();
        let mut focused = Rig::new(build());
        focused.focus_at(0);
        focused.redraw();
        let focused = focused.frame();
        let (left, top) = (bounds.x as usize, bounds.y as usize);
        let (right, bottom) = (
            (bounds.x + bounds.width) as usize,
            (bounds.y + bounds.height) as usize,
        );
        assert_eq!(
            (left as f32, top as f32, right as f32, bottom as f32),
            (
                bounds.x,
                bounds.y,
                bounds.x + bounds.width,
                bounds.y + bounds.height
            ),
            "premise: the control's box is whole pixels"
        );
        let (mid_x, mid_y) = (bounds.center().x as usize, bounds.center().y as usize);
        let differs = |x: usize, y: usize| {
            let i = (y * 800 + x) * 4;
            plain[i..i + 3] != focused[i..i + 3]
        };
        let run = |what: &str, at: Vec<usize>| -> (usize, usize) {
            assert!(
                !at.is_empty(),
                "no ring is drawn on the {what} of the control"
            );
            let (lo, hi) = (at[0], *at.last().unwrap());
            assert_eq!(
                at.len(),
                hi - lo + 1,
                "the {what} ring is one run of pixels: {at:?}"
            );
            (lo, hi)
        };
        let l = run(
            "left",
            (0..left + 6).filter(|&x| differs(x, mid_y)).collect(),
        );
        let r = run(
            "right",
            (right - 6..800).filter(|&x| differs(x, mid_y)).collect(),
        );
        let t = run("top", (0..top + 6).filter(|&y| differs(mid_x, y)).collect());
        let b = run(
            "bottom",
            (bottom - 6..600).filter(|&y| differs(mid_x, y)).collect(),
        );
        [
            (left - l.0, l.1 - l.0 + 1),
            (r.1 + 1 - right, r.1 - r.0 + 1),
            (top - t.0, t.1 - t.0 + 1),
            (b.1 + 1 - bottom, b.1 - b.0 + 1),
        ]
    }

    /// **V1-087: the ring's distance and thickness are the token's on all four sides**, on both paths: `the_ring_is_as_wide_and_as_far_out_as_the_path_says`
    /// reads the left, and a ring whose offset were applied to the left only (or whose top were thinner) would pass it. Left, right,
    /// top and bottom, each `(outer edge, thickness)`: the engine's `(4, 2)`, every preset's, and a token changed to 5 px wide at
    /// 8 px out.
    #[test]
    fn the_ring_is_the_same_on_all_four_sides() {
        let sized = |c: snora::Control<'static, Msg>| {
            c.width(Length::Fixed(100.0)).height(Length::Fixed(40.0))
        };
        assert_eq!(
            ring_sides(|| page(sized(
                snora::control(text("Ring"), snora::LayoutDirection::Ltr).on_press(Msg("r"))
            ))),
            [(4, 2); 4],
            "the engine path: (outer edge, thickness) on left, right, top, bottom"
        );
        for (name, tokens) in common::par::presets() {
            let (width, offset) = (
                tokens.focus.ring_width as usize,
                tokens.focus.ring_offset as usize,
            );
            let tokens = leak(tokens);
            assert_eq!(
                ring_sides(|| page_on(
                    tokens,
                    sized(
                        snora::design::control(tokens, text("Ring"), snora::LayoutDirection::Ltr)
                            .on_press(Msg("r"))
                    )
                )),
                [(offset, width); 4],
                "{name}: (outer edge, thickness) on left, right, top, bottom, from the token"
            );
        }
        let mut wide = Tokens::light();
        wide.focus.ring_width = 5.0;
        wide.focus.ring_offset = 8.0;
        let wide = leak(wide);
        assert_eq!(
            ring_sides(|| page_on(
                wide,
                sized(
                    snora::design::control(wide, text("Ring"), snora::LayoutDirection::Ltr)
                        .on_press(Msg("r"))
                )
            )),
            [(8, 5); 4],
            "a token changed to 5 px wide at 8 px out"
        );
    }

    /// A focused control's ring, in frames drawn at 2x in `theme` (800 wide logical, 1600 physical): the unfocused frame and the
    /// focused one, the control's bounds, and what changed. Returns the ring's color on the left (the middle of the run of changed
    /// pixels on the row through the control's middle) and whether **all four sides** have ring pixels (the middle row left and
    /// right, the middle column above and below, up to 12 logical px out).
    fn ring_color_and_sides(
        build: impl Fn() -> Element<'static, Msg>,
        theme: &Theme,
    ) -> ([u8; 3], bool) {
        const S: usize = 2;
        const W: usize = 800 * S;
        let mut plain = Rig::new(build());
        let bounds = plain.targets()[0].bounds;
        let plain = plain.frame_scaled(theme, S as f32);
        let mut focused = Rig::new(build());
        focused.focus_at(0);
        focused.redraw();
        let focused = focused.frame_scaled(theme, S as f32);
        let at = |x: usize, y: usize| (y * W + x) * 4;
        let differs = |x: usize, y: usize| {
            let i = at(x, y);
            plain[i..i + 3] != focused[i..i + 3]
        };
        let (cx, cy) = (
            (bounds.center().x * S as f32) as usize,
            (bounds.center().y * S as f32) as usize,
        );
        let (x0, x1) = (
            (bounds.x * S as f32) as usize,
            ((bounds.x + bounds.width) * S as f32) as usize,
        );
        let (y0, y1) = (
            (bounds.y * S as f32) as usize,
            ((bounds.y + bounds.height) * S as f32) as usize,
        );
        let reach = 12 * S;
        let left: Vec<usize> = (x0.saturating_sub(reach)..x0 + 6)
            .filter(|x| differs(*x, cy))
            .collect();
        let right = (x1.saturating_sub(6)..x1 + reach).any(|x| differs(x, cy));
        let top = (y0.saturating_sub(reach)..y0 + 6).any(|y| differs(cx, y));
        let bottom = (y1.saturating_sub(6)..y1 + reach).any(|y| differs(cx, y));
        assert!(!left.is_empty(), "no ring is drawn left of the control");
        let mid = left[left.len() / 2];
        let i = at(mid, cy);
        (
            [focused[i], focused[i + 1], focused[i + 2]],
            !left.is_empty() && right && top && bottom,
        )
    }

    fn bytes(c: iced::Color) -> [u8; 3] {
        [
            (c.r * 255.0).round() as u8,
            (c.g * 255.0).round() as u8,
            (c.b * 255.0).round() as u8,
        ]
    }

    fn ratio(a: iced::Color, b: iced::Color) -> f32 {
        let lin = |c: f32| {
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        let l = |c: iced::Color| 0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b);
        let (a, b) = (l(a), l(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// **The ring's color is the token where it reads, a pole where it does not, and the theme's own text on the engine path**
    /// (the 0.62 audit's B-008, B-010, B-012 and the 0.63's B3-034; 0.68 tranche 1). The sweeps read that a ring is there and clears
    /// 3:1; none read **which color**, so a ring that ignored `palette.focus` (always black) or took the wrong pole passes them on a
    /// page where black happens to read. Read from the drawn ring, in every preset:
    ///
    /// - a distinct `palette.focus` that reads against the page (4.5:1) is **the ring**, and a second distinct color is followed;
    /// - a `palette.focus` equal to the page is not readable, so the ring is **black on a light page and white on a dark one**;
    /// - **the engine path** over the 22 stock themes: the theme's own text color where it reads against the page, else a pole.
    ///
    /// And, for every ring drawn here, **all four sides are present** (the rule that a ring never leaves a side bare).
    #[test]
    fn the_rings_color_is_the_token_where_it_reads_a_pole_where_it_does_not() {
        let tokens_ring = |tokens: &Tokens, color: snora::design::Color| {
            let mut t = tokens.clone();
            t.palette.focus = color;
            leak(t)
        };
        let mut failures = Vec::new();
        for (preset, base) in common::par::presets() {
            let bg = base.palette.background;
            let page = iced::Color::from_rgb(bg.r, bg.g, bg.b);
            let light_page = ratio(page, iced::Color::BLACK) > ratio(page, iced::Color::WHITE);
            // Two distinct colors that read on this page: a dark red and green on a light page, a light red and green on a dark one.
            let (c1, c2) = if light_page {
                ((0.45, 0.0, 0.0), (0.0, 0.35, 0.0))
            } else {
                ((1.0, 0.62, 0.62), (0.62, 1.0, 0.62))
            };
            let pole = if light_page {
                [0, 0, 0]
            } else {
                [255, 255, 255]
            };
            for (what, color, want) in [
                (
                    "a distinct color that reads",
                    c1,
                    bytes(iced::Color::from_rgb(c1.0, c1.1, c1.2)),
                ),
                (
                    "a second distinct color",
                    c2,
                    bytes(iced::Color::from_rgb(c2.0, c2.1, c2.2)),
                ),
                (
                    "the page's own color (not readable)",
                    (bg.r, bg.g, bg.b),
                    pole,
                ),
            ] {
                let tokens =
                    tokens_ring(&base, snora::design::Color::rgb(color.0, color.1, color.2));
                let theme = snora::design::theme(tokens);
                let (got, sides) = ring_color_and_sides(
                    || {
                        page_on(
                            tokens,
                            snora::design::control(
                                tokens,
                                text("Ring"),
                                snora::LayoutDirection::Ltr,
                            )
                            .on_press(Msg("r")),
                        )
                    },
                    &theme,
                );
                if got.iter().zip(want).any(|(a, b)| a.abs_diff(b) > 1) {
                    failures.push(format!(
                        "{preset} / {what}: the ring is {got:?}, expected {want:?}"
                    ));
                }
                if !sides {
                    failures.push(format!("{preset} / {what}: a side of the ring is missing"));
                }
            }
        }
        // The engine path: no token, the theme's own text color where it reads, else the stronger pole.
        let (mut kept, mut fell_back) = (0, 0);
        for theme in Theme::ALL {
            let ep = theme.extended_palette();
            let (bg, text_color) = (ep.background.base.color, ep.background.base.text);
            let want = if ratio(text_color, bg) >= 4.5 {
                kept += 1;
                bytes(text_color)
            } else {
                fell_back += 1;
                if ratio(iced::Color::BLACK, bg) >= ratio(iced::Color::WHITE, bg) {
                    [0, 0, 0]
                } else {
                    [255, 255, 255]
                }
            };
            let (got, sides) = ring_color_and_sides(
                || {
                    page(
                        snora::control(text("Ring"), snora::LayoutDirection::Ltr)
                            .on_press(Msg("r")),
                    )
                },
                theme,
            );
            if got.iter().zip(want).any(|(a, b)| a.abs_diff(b) > 1) {
                failures.push(format!(
                    "stock {theme}: the engine ring is {got:?}, expected {want:?}"
                ));
            }
            if !sides {
                failures.push(format!(
                    "stock {theme}: a side of the engine ring is missing"
                ));
            }
        }
        println!(
            "engine ring: the theme's own text kept in {kept}, a pole taken in {fell_back} of 22"
        );
        assert!(
            kept > 0,
            "premise: no theme keeps its own text color, so the engine path's preference is untested"
        );
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    fn loud_style(c: snora::Control<'static, Msg>) -> snora::Control<'static, Msg> {
        use iced::widget::button;
        c.style(|_, _| button::Style {
            background: Some(iced::Color::from_rgb(1.0, 0.0, 0.0).into()),
            border: iced::Border {
                color: iced::Color::from_rgb(0.0, 1.0, 0.0),
                width: 3.0,
                radius: 8.0.into(),
            },
            ..button::Style::default()
        })
    }

    /// **R-118: the ring is not part of the style.** A style with a red fill and a 3 px green border:
    /// the ring is still drawn, on all four sides, at 3:1 against the page it sits on (the ring's own
    /// color is the strongest changed pixel on a side; blended edge pixels are weaker), on both
    /// paths, and at the same distance as under the default style.
    #[test]
    fn a_loud_style_does_not_remove_or_change_the_ring() {
        let tokens = leak(Tokens::light());
        type Make = fn(&'static Tokens, bool) -> snora::Control<'static, Msg>;
        let makes: [(&str, Make); 2] = [
            ("engine", |_, l| {
                let c =
                    snora::control(text("Loud"), snora::LayoutDirection::Ltr).on_press(Msg("l"));
                if l { loud_style(c) } else { c }
            }),
            ("design", |t, l| {
                let c = snora::design::control(t, text("Loud"), snora::LayoutDirection::Ltr)
                    .on_press(Msg("l"));
                if l { loud_style(c) } else { c }
            }),
        ];
        for (name, make) in makes {
            let default = ring_left(|| page(make(tokens, false)));
            let with_style = ring_left(|| page(make(tokens, true)));
            assert_eq!(
                default, with_style,
                "{name}: a loud style moved or resized the ring"
            );

            let mut plain = Rig::new(page(make(tokens, true)));
            let b = plain.targets()[0].bounds;
            let plain = plain.frame();
            let mut focused = Rig::new(page(make(tokens, true)));
            focused.focus_at(0);
            focused.redraw();
            let focused = focused.frame();
            let px = |f: &[u8], x: usize, y: usize| {
                let i = (y * 800 + x) * 4;
                iced::Color::from_rgb8(f[i], f[i + 1], f[i + 2])
            };
            let (cx, cy) = (b.center().x as usize, b.center().y as usize);
            let sides: [(&str, Vec<(usize, usize)>); 4] = [
                ("left", (1..8).map(|d| (b.x as usize - d, cy)).collect()),
                (
                    "right",
                    (0..8).map(|d| ((b.x + b.width) as usize + d, cy)).collect(),
                ),
                ("top", (1..8).map(|d| (cx, b.y as usize - d)).collect()),
                (
                    "bottom",
                    (0..8)
                        .map(|d| (cx, (b.y + b.height) as usize + d))
                        .collect(),
                ),
            ];
            for (side, points) in sides {
                let best = points
                    .into_iter()
                    .filter(|(x, y)| px(&plain, *x, *y) != px(&focused, *x, *y))
                    .map(|(x, y)| common::contrast_ratio(px(&focused, x, y), px(&plain, x, y)))
                    .fold(None, |best: Option<f32>, r| {
                        Some(best.map_or(r, |b| b.max(r)))
                    });
                let Some(best) = best else {
                    panic!("{name}: no ring on the {side} side under a loud style");
                };
                assert!(
                    best >= common::NON_TEXT_MIN,
                    "{name}: the ring on the {side} reads {best:.2}:1 against the page"
                );
            }
        }
    }

    /// **R-094: on the engine path the target follows the host's text size, not the size of whatever
    /// is inside.** Host text 40 with a `size(14)` content: the target is 1.5 x 40 = 60 tall (the
    /// floor follows the host's size, the label's). Host text 16 with a `size(80)` content: the
    /// target is its content's height and does not grow to 1.5 x 80 = 120.
    #[test]
    fn on_the_engine_path_the_floor_follows_the_hosts_text_not_the_content() {
        let b = boxes(
            snora::control(text("x").size(14), snora::LayoutDirection::Ltr)
                .on_press(Msg("a"))
                .into(),
            40.0,
        )[0];
        assert!(
            b.height >= 59.9 && b.width >= 59.9,
            "host 40 with 14 px content: {:.1} x {:.1}, under 1.5 x 40",
            b.width,
            b.height
        );
        let b = boxes(
            snora::control(text("x").size(80), snora::LayoutDirection::Ltr)
                .on_press(Msg("a"))
                .into(),
            16.0,
        )[0];
        assert!(
            b.height > 80.0 && b.height < 118.0,
            "host 16 with 80 px content: {:.1} tall, expected its content's, not 1.5 x 80 = 120",
            b.height
        );
    }

    fn row_of(labels: &[&'static str]) -> Element<'static, Msg> {
        let mut c = iced::widget::column![].spacing(8);
        for l in labels {
            c = c.push(snora::control(text(*l), snora::LayoutDirection::Ltr).on_press(Msg(l)));
        }
        iced::widget::container(c).padding(30).into()
    }

    /// **R-089: when a `snora::control` goes away after being pressed, focus follows snora's rule for
    /// a removal** (RFC-120): to the nearest neighbour in its group, the next or else the previous,
    /// and with none left, nowhere. (The public control declares nothing more than "only this one"
    /// goes, which is the rule's plain case.) The premise is the same removal without the engine,
    /// where iced keeps a widget's state by its position: pressing the **last** control leaves
    /// nothing focused there, while the engine hands focus to the previous one.
    #[test]
    fn a_removed_snora_control_hands_focus_to_its_neighbour() {
        let all = ["one", "two", "three"];
        let focus_then_press = |rig: &mut Rig<Msg>, at: usize, want: &'static str| {
            for _ in 0..=at {
                rig.tab(false);
            }
            assert_eq!(
                rig.focused(),
                vec![at],
                "the premise: control {at} has focus"
            );
            rig.enter();
            assert_eq!(
                rig.messages,
                vec![Msg(want)],
                "the premise: Enter pressed it"
            );
            rig.messages.clear();
        };
        let layout = |labels: &[&'static str]| snora::render(snora::AppLayout::new(row_of(labels)));

        // The last is pressed and removed: raw, nowhere; through the engine, the previous one.
        let mut raw = Rig::new(answered(row_of(&all)));
        focus_then_press(&mut raw, 2, "three");
        let mut raw = raw.rebuilt(answered(row_of(&["one", "two"])));
        raw.redraw();
        assert!(
            raw.focused().is_empty(),
            "the premise: without the engine focus goes nowhere, got {:?}",
            raw.focused()
        );
        let mut rig = Rig::new(layout(&all));
        focus_then_press(&mut rig, 2, "three");
        let mut rig = rig.rebuilt(layout(&["one", "two"]));
        rig.redraw();
        assert_eq!(
            rig.focused(),
            vec![1],
            "the last control was removed: focus should be on the previous one, 'two'"
        );

        // A middle one: the next.
        let mut rig = Rig::new(layout(&all));
        focus_then_press(&mut rig, 1, "two");
        let mut rig = rig.rebuilt(layout(&["one", "three"]));
        rig.redraw();
        assert_eq!(
            rig.focused(),
            vec![1],
            "a middle control was removed: focus should be on the next one, 'three'"
        );

        // The only one: nowhere.
        let mut rig = Rig::new(layout(&["only"]));
        focus_then_press(&mut rig, 0, "only");
        let mut rig = rig.rebuilt(layout(&[]));
        rig.redraw();
        assert!(rig.focused().is_empty(), "{:?}", rig.focused());
    }

    /// **R-088: a `snora::control` on the page is out of reach under a sheet from the keyboard**, as
    /// under a dialog: the tree reports only the sheet's control, and Tab and Enter all the way round
    /// publish nothing from the page. (`every_control.rs` runs the dialog; `control_id.rs` the sheet
    /// for `focus(id)`.)
    #[test]
    fn a_page_control_is_out_of_reach_under_a_sheet() {
        let layout = || {
            snora::render(
                snora::AppLayout::new(row_of(&["page"])).sheet(
                    snora::Sheet::new(
                        snora::control(text("sheet"), snora::LayoutDirection::Ltr)
                            .on_press(Msg("sheet"))
                            .into(),
                    ),
                    snora::Closes::OutsideOrEscape(Msg("close")),
                ),
            )
        };
        let mut rig = Rig::new(layout());
        assert_eq!(
            rig.targets().len(),
            1,
            "only the sheet's control is reachable"
        );
        for _ in 0..4 {
            rig.tab(false);
            rig.enter();
        }
        assert!(
            !rig.messages.contains(&Msg("page")),
            "Tab and Enter reached the page under a sheet: {:?}",
            rig.messages
        );
        assert!(
            rig.messages.contains(&Msg("sheet")),
            "the premise: they reached the sheet's own control"
        );
    }

    /// The bounding box of the pixels that differ between two 800-wide frames (1x), as `(x0, y0, x1, y1)`.
    fn diff_box(a: &[u8], b: &[u8]) -> Option<(usize, usize, usize, usize)> {
        let mut out: Option<(usize, usize, usize, usize)> = None;
        for (i, (p, q)) in a.chunks(4).zip(b.chunks(4)).enumerate() {
            if p[..3] != q[..3] {
                let (x, y) = (i % 800, i / 800);
                out = Some(match out {
                    None => (x, y, x, y),
                    Some((x0, y0, x1, y1)) => (x0.min(x), y0.min(y), x1.max(x), y1.max(y)),
                });
            }
        }
        out
    }

    /// **V2-038, V2-040: a chip handed `None` is disabled and no focus target.** `Option<Message>` is the public contract
    /// (`impl Into<Option<Message>>`), and a `None` that left a focusable, handler-less control would be a Tab stop that does
    /// nothing. `filter(.., None)`: no target, a click publishes nothing, the frame is not the enabled one (selected or not).
    /// `removable(.., None, Some(r))` has exactly the remove mark as a target and publishes `r` from it, with the label drawn
    /// disabled and nothing else changed; `removable(.., Some(t), None)` is exactly the label.
    #[test]
    fn a_chip_with_none_is_disabled_and_no_focus_target() {
        use snora::LayoutDirection;
        use snora::design::chip;
        let tokens = leak(Tokens::light());
        let page = |chip: Element<'static, Msg>| -> Element<'static, Msg> {
            iced::widget::container(chip).padding(20).into()
        };
        // filter
        for selected in [false, true] {
            let live = || {
                page(
                    chip::filter(
                        tokens,
                        "Rust",
                        selected,
                        Msg("t"),
                        snora::LayoutDirection::Ltr,
                    )
                    .into(),
                )
            };
            let dead = || {
                page(
                    chip::filter(
                        tokens,
                        "Rust",
                        selected,
                        None::<Msg>,
                        snora::LayoutDirection::Ltr,
                    )
                    .into(),
                )
            };
            let mut r = Rig::new(dead());
            assert!(
                r.targets().is_empty(),
                "filter(None, selected={selected}) is a focus target"
            );
            r.click_at(iced::Point::new(30.0, 30.0));
            assert!(
                r.messages.is_empty(),
                "filter(None) published {:?}",
                r.messages
            );
            let (mut a, mut b) = (Rig::new(live()), Rig::new(dead()));
            assert_eq!(
                a.targets().len(),
                1,
                "premise: the enabled chip is one target"
            );
            assert!(
                diff_box(&a.frame(), &b.frame()).is_some(),
                "filter(None, selected={selected}) is drawn as the enabled chip is"
            );
        }
        // removable
        let removable = |t: Option<Msg>, x: Option<Msg>| {
            page(chip::removable(tokens, "Rust", false, t, x, LayoutDirection::Ltr).into())
        };
        let mut both = Rig::new(removable(Some(Msg("t")), Some(Msg("x"))));
        let both_targets: Vec<_> = both.targets().iter().map(|t| t.bounds).collect();
        assert_eq!(
            both_targets.len(),
            2,
            "premise: the enabled chip is two targets (the label and the mark)"
        );
        let both_frame = both.frame();
        // The label and the mark, as the order of targets says: the label is the one further left.
        let (label, mark) = if both_targets[0].x < both_targets[1].x {
            (both_targets[0], both_targets[1])
        } else {
            (both_targets[1], both_targets[0])
        };
        // Only the mark.
        let mut only_mark = Rig::new(removable(None, Some(Msg("x"))));
        let marks: Vec<_> = only_mark.targets().iter().map(|t| t.bounds).collect();
        assert_eq!(
            marks,
            vec![mark],
            "removable(None, Some): the targets are not exactly the mark"
        );
        only_mark.click_at(label.center());
        assert!(
            only_mark.messages.is_empty(),
            "a click on a dead label published {:?}",
            only_mark.messages
        );
        only_mark.click_at(mark.center());
        assert_eq!(only_mark.messages, vec![Msg("x")]);
        only_mark.point_at(None);
        let d = diff_box(&both_frame, &only_mark.frame())
            .expect("the dead label is drawn as the live one is");
        assert!(
            (d.0 as f32) >= label.x - 1.0
                && (d.2 as f32) <= label.x + label.width + 1.0
                && (d.3 as f32) <= label.y + label.height + 1.0,
            "the dead label changed pixels outside the label: {d:?} against {label:?}"
        );
        // Only the label.
        let mut only_label = Rig::new(removable(Some(Msg("t")), None));
        let labels: Vec<_> = only_label.targets().iter().map(|t| t.bounds).collect();
        assert_eq!(
            labels,
            vec![label],
            "removable(Some, None): the targets are not exactly the label"
        );
        only_label.click_at(mark.center());
        assert!(
            only_label.messages.is_empty(),
            "a click on a dead mark published {:?}",
            only_label.messages
        );
        only_label.click_at(label.center());
        assert_eq!(only_label.messages, vec![Msg("t")]);
        only_label.point_at(None);
        let d = diff_box(&both_frame, &only_label.frame())
            .expect("the dead mark is drawn as the live one is");
        assert!(
            (d.0 as f32) >= mark.x - 1.0 && (d.2 as f32) <= mark.x + mark.width + 1.0,
            "the dead mark changed pixels outside the mark: {d:?} against {mark:?}"
        );
    }
}

// ---- P32 (R-105): a control with no `.id()` has an id nothing outside can name ------------------------------------

mod default_id {
    use super::*;
    use common::removal::Rig;
    use iced::widget::column;
    use iced_runtime::core::widget::{Id, operation};

    /// Two `snora::control`s with no `.id()`, as an application writes them.
    fn view() -> Element<'static, Msg> {
        column![
            snora::control(text("Save"), snora::LayoutDirection::Ltr).on_press(Msg("save")),
            snora::control(text("Cancel"), snora::LayoutDirection::Ltr).on_press(Msg("cancel")),
        ]
        .into()
    }

    /// The id every focus target reports, in Tab order.
    fn ids(element: Element<'static, Msg>) -> Vec<Option<Id>> {
        let mut found = Vec::new();
        let mut ui = iced_test::Simulator::new(element);
        let _ = ui.find(|c: Candidate<'_>| {
            if let Candidate::Focusable { id, .. } = c {
                found.push(id.cloned());
            }
            None::<()>
        });
        found
    }

    /// Names an application might try: each label, as written and lower-cased, the widget's name, and the first
    /// numbers.
    const GUESSES: [&str; 10] = [
        "Save",
        "Cancel",
        "save",
        "cancel",
        "control",
        "snora-control",
        "0",
        "1",
        "2",
        "",
    ];

    /// **P32 (R-105). Without an id, the control makes its own, which nothing outside can name** (`Control::id`'s
    /// rustdoc). Two views of the same two `snora::control(..)`s with no `.id()`: every focus target reports an id; the
    /// ids differ between the two controls of one view and between the two views (every `view` builds again); and
    /// `operation::focus(Id::new(guess))` focuses nothing for each of ten guesses (each label, lower-cased, the widget's
    /// name, `0` to `2`, empty). Premise: the same operation focuses a control that **was** given `.id("save")`.
    ///
    /// **What it would not catch:** an id built from something the test does not guess (a hash of the label, say); it
    /// holds that the id is not a name an application could write, by the ten names above and by its changing on
    /// every view, and the second is what rules out any fixed name.
    #[test]
    fn a_control_without_an_id_has_one_nothing_outside_can_name() {
        let first = ids(view());
        let second = ids(view());
        assert_eq!(
            first.len(),
            2,
            "the premise: two focus targets, got {first:?}"
        );
        assert!(
            first.iter().chain(&second).all(Option::is_some),
            "a control with no `.id()` reports no id at all ({first:?}), so `focus` and `is_focused` could not reach \
             it even from inside"
        );
        assert_ne!(
            first[0], first[1],
            "two controls in one view have the same id: an application could name both by one"
        );
        for (a, b) in first.iter().zip(&second) {
            assert_ne!(
                a, b,
                "a control's id is the same in two views of it: it is stable, so something outside could learn it and \
                 name it"
            );
        }

        // Premise: the operation does reach a control that has a name.
        let mut named = Rig::new(
            column![
                snora::control(text("Save"), snora::LayoutDirection::Ltr)
                    .id("save")
                    .on_press(Msg("save")),
                snora::control(text("Cancel"), snora::LayoutDirection::Ltr).on_press(Msg("cancel")),
            ]
            .into(),
        );
        named.run(Box::new(operation::focusable::focus::<()>(Id::new("save"))));
        assert_eq!(
            named.focused(),
            vec![0],
            "the premise: `focus(Id::new(\"save\"))` focuses the control given that id"
        );

        for guess in GUESSES {
            let mut rig = Rig::new(view());
            rig.run(Box::new(operation::focusable::focus::<()>(Id::new(guess))));
            assert!(
                rig.focused().is_empty(),
                "`focus(Id::new({guess:?}))` focused target {:?} of two controls given no id: an application can name \
                 a control it never named",
                rig.focused()
            );
        }
    }
}
