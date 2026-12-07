//! RFC-144 step 1 (Unit 0 §1.5, ruled at its review): **what iced's own widgets draw under `design::theme`, read as contrast.**
//!
//! `docs/src/design/theme.md` says the AA guarantee carries over to iced's stock widgets. Unit 0 drew them and found it did not
//! hold for every style: `text::secondary` drew at 1.07 to 1.10:1 in every preset, and `soft_dark`'s radio dot, derived from
//! `accent`, was 13.17:1, brighter than the palette's own body text. This file holds what the theme can hold and **names, with a
//! figure, what it cannot** (`EXCEPTIONS`), each of which must still be an exception, so that the list cannot outlive its reason.
//!
//! 1. **Every stock text style reads at the preset's level**, drawn, on the page, except those in `EXCEPTIONS`.
//! 2. **Under Soft, nothing iced draws is stronger than the body text**: every colour that covers a real area in a scene of the stock
//!    widgets is at most as far from the page as `text_primary` is (the ceiling's own reading, applied to marks).
//!
//! A disabled `text_input`'s value is exempt (WCAG 1.4.3 exempts inactive components) and is not measured; a placeholder is
//! measured. The renderer follows `ICED_TEST_BACKEND`.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::removal::Rig;
use common::sweep::{SCALE, level};
use iced::widget::{
    checkbox, column, container, pick_list, progress_bar, radio, row, slider, text, text_input,
    toggler,
};
use iced::{Color, Element, Length};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Go,
}

fn on_page(c: Color, w: Element<'static, Msg>) -> Element<'static, Msg> {
    container(w)
        .padding(60)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(c.into()),
            ..Default::default()
        })
        .into()
}

fn lum(c: [u8; 3]) -> f32 {
    let l = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * l(c[0]) + 0.7152 * l(c[1]) + 0.0722 * l(c[2])
}

fn ratio(a: [u8; 3], b: [u8; 3]) -> f32 {
    let (hi, lo) = (lum(a).max(lum(b)), lum(a).min(lum(b)));
    (hi + 0.05) / (lo + 0.05)
}

fn bytes(c: snora::design::Color) -> [u8; 3] {
    [c.r, c.g, c.b].map(|v| (v * 255.0).round() as u8)
}

fn frame(theme: &iced::Theme, page: Color, body: Element<'static, Msg>) -> Vec<u8> {
    let mut rig = Rig::new(on_page(page, body));
    rig.redraw();
    rig.frame_scaled(theme, SCALE as f32)
}

/// The pixel furthest from `page` in a frame (the ink of whatever was drawn on it).
fn ink(frame: &[u8], page: [u8; 3]) -> ([u8; 3], f32) {
    frame
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| [p[0], p[1], p[2]])
        .map(|c| (c, ratio(c, page)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .expect("a frame has pixels")
}

type Style = fn(&iced::Theme) -> iced::widget::text::Style;

const STYLES: [(&str, Style); 6] = [
    ("base", iced::widget::text::base),
    ("primary", iced::widget::text::primary),
    ("secondary", iced::widget::text::secondary),
    ("success", iced::widget::text::success),
    ("warning", iced::widget::text::warning),
    ("danger", iced::widget::text::danger),
];

/// **The stock text styles the theme cannot hold, each with why and the figure.** `text::secondary` reads `secondary.base.color`,
/// which is *also* the fill of every `secondary` control (`button::secondary`, the progress track): a colour that reads as text
/// on the page cannot be the fill of a button whose label is `text_primary`, so `theme()` keeps it the neutral chrome fill
/// (`surface`, V1-040) and `text::secondary` draws in it: 1.00 to 1.10:1 on every preset (1.00:1, invisible, in the two high-contrast presets, where `surface` is the page). An application that wants secondary text
/// colours it from the token: `text(..).color(to_iced_color(tokens.palette.text_secondary))`. `docs/src/design/theme.md` names it.
const EXCEPTIONS: [(&str, &str); 1] = [(
    "secondary",
    "reads secondary.base.color, which is the fill of every `secondary` control (surface): 1.00 to 1.10:1 on the page, in every preset",
)];

#[test]
fn every_stock_text_style_reads_at_the_level_except_the_named_exceptions() {
    let mut failures = Vec::new();
    let mut cells = 0;
    for (preset, tokens) in common::par::presets() {
        let theme = snora::design::theme(&tokens);
        let page = bytes(tokens.palette.background);
        let page_c = Color::from_rgb8(page[0], page[1], page[2]);
        for (name, style) in STYLES {
            let f = frame(
                &theme,
                page_c,
                text("Sample text").size(24).style(style).into(),
            );
            let (c, r) = ink(&f, page);
            cells += 1;
            let excused = EXCEPTIONS.iter().any(|(n, _)| *n == name);
            if excused {
                assert!(
                    r < level(preset) && (1.0..1.3).contains(&r),
                    "{preset} / text::{name} now reads {r:.2}:1 ({c:?}), not the 1.00 to 1.10:1 theme.md says: if it is at its level it is no longer an exception, so take it off EXCEPTIONS and out of theme.md"
                );
            } else if r + 0.05 < level(preset) {
                failures.push(format!(
                    "{preset} / text::{name}: {r:.2}:1 ({c:?} on {page:?}), level {}",
                    level(preset)
                ));
            }
        }
    }
    assert_eq!(
        cells,
        common::par::presets().len() * 6,
        "premise: every cell was read"
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A scene of the stock widgets that draw a palette colour as a mark or as text.
fn stock_scene() -> Element<'static, Msg> {
    column![
        text("Primary text").size(16),
        row![
            text("success").style(iced::widget::text::success),
            text("danger").style(iced::widget::text::danger),
        ]
        .spacing(12),
        text_input("placeholder", "value").on_input(|_| Msg::Go),
        checkbox(true).label("checked").on_toggle(|_| Msg::Go),
        checkbox(false).label("unchecked").on_toggle(|_| Msg::Go),
        radio("a", 1, Some(1), |_| Msg::Go),
        toggler(true).label("on").on_toggle(|_| Msg::Go),
        slider(0.0..=10.0, 3.0, |_| Msg::Go),
        progress_bar(0.0..=10.0, 6.0),
        pick_list(vec!["Alpha", "Beta"], Some("Alpha"), |_: &str| Msg::Go),
    ]
    .spacing(8)
    .width(420)
    .into()
}

/// **Under Soft, no colour iced draws over a real area is stronger against the page than the body text is.** Read as the colours
/// that cover at least 30 physical pixels: the ceiling's own reading, applied to the marks the theme derives from `accent`
/// (the radio dot, the slider handle, the progress fill). Before the derivation was held to it, `soft_dark`'s radio dot was
/// 13.17:1 against 11.73:1 for its text.
#[test]
fn under_soft_nothing_iced_draws_is_stronger_than_the_body_text() {
    let mut checked = 0;
    for (preset, tokens) in common::par::presets() {
        if !preset.starts_with("soft") {
            continue;
        }
        checked += 1;
        let theme = snora::design::theme(&tokens);
        let page = bytes(tokens.palette.background);
        let page_c = Color::from_rgb8(page[0], page[1], page[2]);
        let f = frame(&theme, page_c, stock_scene());
        let text_ratio = ratio(bytes(tokens.palette.text_primary), page);
        let mut counts: std::collections::HashMap<[u8; 3], usize> =
            std::collections::HashMap::new();
        for p in f.as_chunks::<4>().0 {
            *counts.entry([p[0], p[1], p[2]]).or_default() += 1;
        }
        let mut worst = (page, 1.0_f32, 0usize);
        for (c, n) in counts {
            let r = ratio(c, page);
            if n >= 30 && r > worst.1 {
                worst = (c, r, n);
            }
        }
        assert!(
            worst.1 <= text_ratio + 0.05,
            "{preset}: iced draws {:?} over {} px at {:.2}:1 against the page, stronger than the body text ({text_ratio:.2}:1)",
            worst.0,
            worst.2,
            worst.1
        );
    }
    // The soft pair runs on tiny-skia in every target and on wgpu only in the five named in `par::SOFT_ON_WGPU` (RFC-144 step 1, Q-5),
    // of which this is not one: a flat fill of the theme is the same colour on both, and the colour is what is held here.
    let expected = common::par::runs(&common::removal::backend(), env!("CARGO_CRATE_NAME"))
        .into_iter()
        .filter(|n| n.starts_with("soft"))
        .count();
    assert_eq!(
        checked, expected,
        "premise: every soft preset this renderer runs was read"
    );
    if common::removal::backend() == "tiny-skia" {
        assert_eq!(checked, 2, "premise: on tiny-skia, both soft presets");
    }
}

/// The strongest colour **inside** a `text_input`'s border, against `page`. The input's own border is the strongest thing a frame
/// of one input holds (`background.strong`, 1.5:1 or more), so reading the whole frame measures the border and not the text in it:
/// the first version of this test did, and printed 1.54 to 1.65:1 for a placeholder that is drawn at 1.07. The border is found by its
/// exact colour (the straight edges are whole pixels of it), the box is its bounding box, and it is taken in by three pixels.
fn ink_inside_border(frame: &[u8], page: [u8; 3], border: [u8; 3]) -> ([u8; 3], f32) {
    let width = 800 * SCALE;
    let px = |i: usize| [frame[i * 4], frame[i * 4 + 1], frame[i * 4 + 2]];
    let (mut x0, mut x1, mut y0, mut y1) = (usize::MAX, 0, usize::MAX, 0);
    let mut n = 0;
    for i in 0..frame.len() / 4 {
        if px(i) == border {
            let (x, y) = (i % width, i / width);
            (x0, x1, y0, y1) = (x0.min(x), x1.max(x), y0.min(y), y1.max(y));
            n += 1;
        }
    }
    assert!(
        n > 200 && x1 > x0 + 40 * SCALE && y1 > y0 + 10 * SCALE,
        "premise: the input's border was found by its colour {border:?} ({n} px, box {x0}..{x1} x {y0}..{y1})"
    );
    let inset = 3 * SCALE;
    let mut best = (page, 1.0_f32);
    for y in y0 + inset..=y1 - inset {
        for x in x0 + inset..=x1 - inset {
            let c = px(y * width + x);
            let r = ratio(c, page);
            if r > best.1 {
                best = (c, r);
            }
        }
    }
    best
}

fn border_of(theme: &iced::Theme) -> [u8; 3] {
    let c = theme.extended_palette().background.strong.color;
    [c.r, c.g, c.b].map(|v| (v * 255.0).round() as u8)
}

fn near(a: [u8; 3], b: [u8; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 2)
}

/// **A `text_input`'s placeholder is the third thing the theme cannot hold, and it is named**: iced draws it in
/// `secondary.base.color` (`iced_widget-0.14.2/src/text_input.rs:1769`), the same colour as `text::secondary`, which `theme()` keeps
/// the neutral chrome fill (`surface`). Drawn here, **inside the input's border**, in every preset: it is that colour (found by
/// colour, not by position) and reads 1.00 to 1.10:1 on the page (1.00 in the two high-contrast presets, where `surface` is the page), far under the level. `theme.md` names it and gives the way out
/// (`placeholder_styled_from_text_muted_holds_the_level`); if the theme ever lifts it, this fails and the exception comes out
/// of the page. (A disabled input's *value* is exempt from contrast, WCAG 1.4.3, and is not measured.)
#[test]
fn a_placeholder_is_drawn_in_the_secondary_fill_and_the_page_says_so() {
    let mut seen = Vec::new();
    for (preset, tokens) in common::par::presets() {
        let theme = snora::design::theme(&tokens);
        let page = bytes(tokens.palette.background);
        let page_c = Color::from_rgb8(page[0], page[1], page[2]);
        let f = frame(
            &theme,
            page_c,
            text_input("Placeholder text", "")
                .on_input(|_| Msg::Go)
                .size(24)
                .into(),
        );
        let (c, r) = ink_inside_border(&f, page, border_of(&theme));
        let secondary = theme.extended_palette().secondary.base.color;
        let want = [secondary.r, secondary.g, secondary.b].map(|v| (v * 255.0).round() as u8);
        seen.push(format!("{preset} {r:.2}:1"));
        assert!(
            near(c, want) && (1.0..1.3).contains(&r) && r < level(preset),
            "{preset}: the placeholder is {c:?} at {r:.2}:1; the page says `secondary.base` {want:?}, 1.00 to 1.10:1, under the level"
        );
    }
    println!("placeholder: {}", seen.join(", "));
}

/// **The way out the page gives, held**: `text_input(..).style(..)` that starts from iced's own style and sets `placeholder` to
/// `tokens.palette.text_muted`. `text_muted` on `background` (the input's fill) is a declared pair, held at the preset's level, and
/// the placeholder is drawn in it: found by colour inside the border, at the level, in every preset.
#[test]
fn a_placeholder_styled_from_text_muted_holds_the_level() {
    for (preset, tokens) in common::par::presets() {
        let theme = snora::design::theme(&tokens);
        let page = bytes(tokens.palette.background);
        let page_c = Color::from_rgb8(page[0], page[1], page[2]);
        let muted = snora::design::style::color::to_iced_color(tokens.palette.text_muted);
        let f = frame(
            &theme,
            page_c,
            text_input("Placeholder text", "")
                .on_input(|_| Msg::Go)
                .size(24)
                .style(move |theme, status| iced::widget::text_input::Style {
                    placeholder: muted,
                    ..iced::widget::text_input::default(theme, status)
                })
                .into(),
        );
        let (c, r) = ink_inside_border(&f, page, border_of(&theme));
        let want = bytes(tokens.palette.text_muted);
        assert!(
            near(c, want) && r >= level(preset),
            "{preset}: the styled placeholder is {c:?} at {r:.2}:1; `text_muted` is {want:?}, and the level is {}:1",
            level(preset)
        );
    }
}
