//! RFC-153 Unit 1: **the focus color is `palette.focus`: the field that is checked is the field that is drawn.**
//!
//! Two sentences are held, read from the pixels of a focused control (focused by Tab, the way a keyboard reader does):
//!
//! * **T-1, the ring is the color set.** A design control's ring (a design button of each kind, a notice's action, a filter chip,
//!   and `snora::design::control`) is drawn in the color of `palette.focus`, on every preset, where that color reads against what
//!   is behind it (4.5:1: the draw rule, `readable_text`). Until 0.75 the ring was drawn from a color field of `FocusTokens` and `palette.focus`
//!   was read only by the presets, to fill it.
//! * **T-2, the check and the drawing agree.** A focus color at about 4.0:1 is **reported** by `Palette::check` (`focus`) and **not
//!   drawn** (black or white is drawn in its place); one at about 4.6:1 is **not reported** and **is drawn**. Until 0.75 the check
//!   passed 4.0:1 (its floor was 3:1) and the drawing replaced it.
//!
//! The text input's focused edge is read the same way in `text_input_legible.rs` (T-3).
//!
//! **The premise is inside the test:** the two colors of T-2 are found by bisection per preset and their measured ratios are asserted
//! to sit on the two sides of 4.5 they are meant to, so a preset whose surfaces moved cannot turn the test into one that passes by
//! accident. **Each is shown able to fail** by running it on the code before this unit and by the plants in the review request.
//!
//! **What it would not catch:** a ring drawn in the right color at the wrong width or place (`public_control.rs` and `every_control.rs`
//! hold those), a hovered or pressed ring (there is none), and a palette whose focus color is translucent (the check reports it, and
//! the drawing clamps it; `bad_numbers_tokens.rs` holds that it draws).
//!
//! The renderer follows `ICED_TEST_BACKEND` (default tiny-skia); a wgpu run uses `--test-threads=1`.
#![cfg(all(feature = "design", feature = "widgets"))]
mod common;

use common::par;
use common::removal::{Rig, answered};
use common::subjects::{self, Msg, Subject};
use iced::{Element, Length};
use snora::design::contrast::contrast_ratio;
use snora::design::{Color, Tokens};

/// The pixel scale a frame is read at: a ring is 2 px wide at 100 % text, and a stroke that thin reaches its own color only at
/// 2x (`common::sweep` explains).
const S: usize = 2;
/// The window's width in logical px, as `Rig::new` lays it out (`common::removal::WINDOW`).
const W: usize = 800;

fn leak(tokens: Tokens) -> &'static Tokens {
    Box::leak(Box::new(tokens))
}

fn iced_color(c: Color) -> iced::Color {
    iced::Color::from_rgb(c.r, c.g, c.b)
}

fn bytes(c: Color) -> [u8; 3] {
    [
        (c.r * 255.0).round() as u8,
        (c.g * 255.0).round() as u8,
        (c.b * 255.0).round() as u8,
    ]
}

fn near(a: [u8; 3], b: [u8; 3], by: u8) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= by)
}

/// The page the ring is chosen against, painted with the preset's own `background`.
fn on_page(tokens: &Tokens, element: Element<'static, Msg>) -> Element<'static, Msg> {
    let fill = iced_color(tokens.palette.background);
    iced::widget::container(iced::widget::container(element).padding(24))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| iced::widget::container::Style {
            background: Some(fill.into()),
            ..Default::default()
        })
        .into()
}

/// **The ring's color, read by behavior:** the same view unfocused and then focused by **Tab**, drawn at 2x in the design theme of
/// `tokens`; the ring is the run of changed pixels left of the first focus target on its middle row (outside the control, where
/// nothing of the control itself changes), and its color is the middle of that run. Panics if no ring is drawn there, or if Tab
/// did not focus the first target.
fn ring_by_tab(tokens: &'static Tokens, build: &dyn Fn() -> Element<'static, Msg>) -> [u8; 3] {
    let theme = snora::design::theme(tokens);
    let mut plain = Rig::new(answered(on_page(tokens, build())));
    let bounds = plain.targets()[0].bounds;
    let plain = plain.frame_scaled(&theme, S as f32);
    let mut focused = Rig::new(answered(on_page(tokens, build())));
    focused.tab(false);
    focused.redraw();
    assert_eq!(
        focused.focused(),
        vec![0],
        "Tab did not focus the first target"
    );
    let focused = focused.frame_scaled(&theme, S as f32);
    let at = |x: usize, y: usize| (y * W * S + x) * 4;
    let cy = (bounds.center().y * S as f32) as usize;
    let x0 = (bounds.x * S as f32) as usize;
    let run: Vec<usize> = (x0.saturating_sub(12 * S)..x0)
        .filter(|x| {
            let i = at(*x, cy);
            plain[i..i + 3] != focused[i..i + 3]
        })
        .collect();
    assert!(!run.is_empty(), "no ring is drawn left of the control");
    let i = at(run[run.len() / 2], cy);
    [focused[i], focused[i + 1], focused[i + 2]]
}

/// The color `t` of the way from `from` to `to`, channel by channel.
fn gray_toward(from: Color, to: Color, t: f32) -> Color {
    let mix = |a: f32, b: f32| a + (b - a) * t;
    Color::rgb(mix(from.r, to.r), mix(from.g, to.g), mix(from.b, to.b))
}

/// The three surfaces `Palette::check` measures the focus color on.
fn surfaces(tokens: &Tokens) -> [Color; 3] {
    let p = &tokens.palette;
    [p.background, p.surface, p.surface_raised]
}

/// The lowest ratio of `color` over the three surfaces: what the check holds to its floor.
fn least(color: Color, tokens: &Tokens) -> f32 {
    surfaces(tokens)
        .into_iter()
        .map(|s| contrast_ratio(color, s))
        .fold(f32::MAX, f32::min)
}

/// A gray between the page's pole (black on a light page, white on a dark one) and the page itself, found by bisection so that
/// `measure(color)` is `target`. `measure` falls from its largest at the pole to 1 at the page.
fn gray_at(tokens: &Tokens, target: f32, measure: &dyn Fn(Color) -> f32) -> Color {
    let page = tokens.palette.background;
    let light_page = contrast_ratio(page, Color::rgb(0.0, 0.0, 0.0))
        > contrast_ratio(page, Color::rgb(1.0, 1.0, 1.0));
    let pole = if light_page {
        Color::rgb(0.0, 0.0, 0.0)
    } else {
        Color::rgb(1.0, 1.0, 1.0)
    };
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    for _ in 0..40 {
        let mid = (lo + hi) / 2.0;
        if measure(gray_toward(pole, page, mid)) > target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    gray_toward(pole, page, (lo + hi) / 2.0)
}

/// The design subjects whose ring is held: a button of each kind, a notice's two controls, a chip. Their rings sit on `background`,
/// and on `surface` for the notice's (RFC-153 V-2); the colors below read on both.
const SUBJECTS: [&str; 6] = [
    "button::primary",
    "button::secondary",
    "button::ghost",
    "button::danger",
    "notice action and dismiss",
    "chip::filter",
];

fn subject_named(tokens: &'static Tokens, name: &str) -> Subject {
    subjects::designed(tokens)
        .into_iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("a design subject named {name:?}"))
}

/// **T-1, the ring is the color set.** `palette.focus` is set to a color unlike the preset's that reads against the page (a dark
/// red on a light page, a light red on a dark one), and each subject is focused by Tab: **its ring's pixels are that color.** A second
/// distinct color is followed too (a ring that ignored the field and kept one color would pass the first alone). `snora::design::control`
/// is read the same way.
///
/// Shown failing on the code before this unit: the ring is the preset's own, whatever `palette.focus` says.
#[test]
fn the_ring_is_the_color_palette_focus_sets() {
    let mut failures = Vec::new();
    for (preset, base) in par::presets() {
        let page = iced_color(base.palette.background);
        let light_page = common::contrast_ratio(page, iced::Color::BLACK)
            > common::contrast_ratio(page, iced::Color::WHITE);
        let colors = if light_page {
            [Color::rgb(0.45, 0.0, 0.0), Color::rgb(0.0, 0.35, 0.0)]
        } else {
            [Color::rgb(1.0, 0.62, 0.62), Color::rgb(0.62, 1.0, 0.62)]
        };
        for color in colors {
            // The premise: the color is not the preset's own, and the draw rule keeps it on every surface a ring is on.
            assert!(
                !near(bytes(color), bytes(base.palette.focus), 12),
                "{preset}: the color set ({color:?}) is the preset's own"
            );
            assert!(
                least(color, &base) >= 4.5,
                "{preset}: the color set reads {:.2}:1 on a surface, under the 4.5:1 the draw rule keeps",
                least(color, &base)
            );
            let mut t = base.clone();
            t.palette.focus = color;
            let tokens = leak(t);
            for name in SUBJECTS {
                let subject = subject_named(tokens, name);
                let got = ring_by_tab(tokens, &|| (subject.build)());
                if !near(got, bytes(color), 1) {
                    failures.push(format!(
                        "{preset} / {name}: the ring is {got:?}, palette.focus is {:?}",
                        bytes(color)
                    ));
                }
            }
            let got = ring_by_tab(tokens, &|| {
                snora::design::control(
                    tokens,
                    iced::widget::text("Ring"),
                    snora::LayoutDirection::Ltr,
                )
                .on_press(Msg("r".into()))
                .into()
            });
            if !near(got, bytes(color), 1) {
                failures.push(format!(
                    "{preset} / design::control: the ring is {got:?}, palette.focus is {:?}",
                    bytes(color)
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} rings that are not palette.focus:\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}

/// **T-2, the check and the drawing agree.** On every preset: a focus color at **about 4.0:1** on the page (found by bisection) is
/// reported by `Palette::check` as `focus`, and **the drawn ring is not that color**; one whose **lowest ratio over the three
/// surfaces is about 4.6:1** is not reported, and **the ring is that color**. The ratios are measured and asserted to sit on the sides
/// of 4.5 they are meant to (the premise), and printed.
///
/// Shown failing on the code before this unit, on the first half: the check passed 4.0:1 (its floor was 3:1).
#[test]
fn the_check_and_the_drawing_agree_at_four_and_a_half() {
    let mut failures = Vec::new();
    for (preset, base) in par::presets() {
        let page = base.palette.background;
        let low = gray_at(&base, 4.0, &|c| contrast_ratio(c, page));
        let high = gray_at(&base, 4.6, &|c| least(c, &base));
        let (low_page, high_least, high_page) = (
            contrast_ratio(low, page),
            least(high, &base),
            contrast_ratio(high, page),
        );
        println!(
            "{preset}: low {:?} reads {low_page:.2}:1 on the page; high {:?} reads {high_least:.2}:1 at its lowest ({high_page:.2}:1 on the page)",
            bytes(low),
            bytes(high)
        );
        // The premise, on its two sides of 4.5.
        assert!(
            (3.9..=4.1).contains(&low_page),
            "{preset}: the low color reads {low_page:.2}:1, not about 4.0"
        );
        assert!(
            (4.55..=4.7).contains(&high_least) && high_page >= 4.5,
            "{preset}: the high color reads {high_least:.2}:1 at its lowest and {high_page:.2}:1 on the page, not about 4.6"
        );
        for (what, color, reported, drawn) in [
            ("about 4.0:1", low, true, false),
            ("about 4.6:1", high, false, true),
        ] {
            let mut t = base.clone();
            t.palette.focus = color;
            let says = t
                .palette
                .check()
                .failures()
                .iter()
                .any(|f| f.role == "focus");
            if says != reported {
                failures.push(format!(
                    "{preset} / {what}: check {} `focus`, and it should {}",
                    if says { "reports" } else { "does not report" },
                    if reported {
                        "report it"
                    } else {
                        "not report it"
                    }
                ));
            }
            let tokens = leak(t);
            let got = ring_by_tab(tokens, &|| {
                snora::design::control(
                    tokens,
                    iced::widget::text("Ring"),
                    snora::LayoutDirection::Ltr,
                )
                .on_press(Msg("r".into()))
                .into()
            });
            let is_it = near(got, bytes(color), 1);
            if is_it != drawn {
                failures.push(format!(
                    "{preset} / {what}: the ring is {got:?} ({}), and it should {} {:?}",
                    if is_it {
                        "that color"
                    } else {
                        "not that color"
                    },
                    if drawn { "be" } else { "not be" },
                    bytes(color)
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} disagreements between the check and the drawing:\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}
