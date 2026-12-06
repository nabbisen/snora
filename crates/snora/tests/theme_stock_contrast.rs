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
/// (`surface`, V1-040) and `text::secondary` draws in it: 1.07 to 1.10:1 on every preset. An application that wants secondary text
/// colours it from the token: `text(..).color(to_iced_color(tokens.palette.text_secondary))`. `docs/src/design/theme.md` names it.
const EXCEPTIONS: [(&str, &str); 1] = [(
    "secondary",
    "reads secondary.base.color, which is the fill of every `secondary` control (surface): 1.07 to 1.10:1 on the page, in every preset",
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
                    r < level(preset),
                    "{preset} / text::{name} now reads {r:.2}:1 ({c:?}), at its level: it is no longer an exception, so take it off EXCEPTIONS and out of theme.md"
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

/// **A `text_input`'s placeholder is the second thing the theme cannot hold, and it is named**: iced draws it in
/// `background.strong`, the tier `design::theme` derives to be a border against the page, **1.5:1 at the least by construction**
/// (`background_strong_color` grows until it clears 1.5:1 against its seed; drawn, 1.54 to 1.65:1 in these presets). It is text, so
/// far under the level (4.5 or 7). Drawn here, in every preset, so that `theme.md`'s sentence has a figure that is read and not assumed; if the
/// derivation ever lifts it to the level this fails and the exception comes out of the page. (A disabled input's *value* is exempt
/// from contrast, WCAG 1.4.3, and is not measured.)
#[test]
fn a_placeholder_is_drawn_in_the_border_tier_and_the_page_says_so() {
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
        let (c, r) = ink(&f, page);
        seen.push(format!("{preset} {r:.2}:1"));
        assert!(
            (1.4..3.2).contains(&r) && r < level(preset),
            "{preset}: the placeholder reads {r:.2}:1 ({c:?}); the page says about 1.5 to 1.7:1, under the level"
        );
    }
    println!("placeholder: {}", seen.join(", "));
}
