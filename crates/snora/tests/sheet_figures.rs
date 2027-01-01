//! **The sheet's figures in the book, per preset** (the 0.63 audit's V2-032 and V2-033; 0.68 tranche 1).
//!
//! `docs/src/design/engine-surfaces.md` ("The sheet") prints, for the engine path's sheet under
//! `snora::design::theme(&tokens)`, three figures per base preset:
//!
//! | Preset | `border | dim` min | `dim | fill` min | own border | own fill |
//! |---|---|---|---|
//! | `light` | 2.41:1 | 3.24:1 | 1.35:1 |
//! | `dark` | 2.95:1 | 3.80:1 | 1.29:1 |
//! | `high_contrast_light` | 2.41:1 | 3.24:1 | 1.35:1 |
//! | `high_contrast_dark` | 4.17:1 | 4.25:1 | 1.02:1 |
//!
//! They were reproduced by hand in the 0.63 audit and guarded by nothing: the derivation tests in `snora-style` call the production
//! `shift_away_from`, so even `background.weak` (the sheet's border) was not independently pinned. Here **the twelve cells are
//! recomputed** and read from a frame, to two decimals:
//!
//! - **`border | dim` and `dim | fill`, minima over the content:** the sheet's border is `background.weak`, its fill
//!   `background.base`, the dim 44 % black over a light page and white over a dark one (written out here, not read from
//!   `modal_dim`); the content behind the dim is swept over the whole greyscale, as the dialog card's table is.
//! - **own border | own fill:** the roles' ratio, and **drawn**: a sheet is opened under the emitted theme, the first pixel off the
//!   page's color going down its column is the border and the pixel eight below it the fill, and each is the role it should be
//!   (within one 8-bit step).
//!
//! And the two claims the book builds on them: the sheet's border is **better** against the dim than the dialog's (whose minimum is
//! 1.00:1, so the sheet's is above it by a margin), and **worse** against its own fill (under 3.0:1).
//!
//! The renderer follows `ICED_TEST_BACKEND` (default tiny-skia).
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::removal::Rig;
use iced::widget::{container, space, text};
use iced::{Color, Element, Length};
use snora::design::Tokens;
use snora::design::contrast::{composite_over, contrast_ratio};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Close,
}

fn dc(c: Color) -> snora::design::Color {
    snora::design::Color::rgb(c.r, c.g, c.b)
}

/// The book's cells: (preset, border | dim min, dim | fill min, own border | own fill).
const BOOK: [(&str, &str, &str, &str); 4] = [
    ("light", "2.41", "3.24", "1.35"),
    ("dark", "2.95", "3.80", "1.29"),
    ("high_contrast_light", "2.41", "3.24", "1.35"),
    ("high_contrast_dark", "4.17", "4.25", "1.02"),
];

/// What the dialog card's border reaches against the dim at worst (the book: 1.00:1 in every preset).
const DIALOG_BORDER_VS_DIM_MIN: f32 = 1.00;

#[test]
fn the_sheets_twelve_figures_are_what_the_book_prints_in_every_base_preset() {
    let mut failures = Vec::new();
    for (preset, border_dim, dim_fill, own) in BOOK {
        let tokens = common::par::presets()
            .into_iter()
            .find(|(n, _)| *n == preset)
            .unwrap_or_else(|| panic!("`{preset}` is no longer a preset"))
            .1;
        let theme = snora::design::theme(&tokens);
        let ep = theme.extended_palette();
        let (border, fill) = (dc(ep.background.weak.color), dc(ep.background.base.color));

        // The dim, written out: 44 % of black over a light page, of white over a dark one.
        let page = tokens.palette.background;
        let light = contrast_ratio(
            dc(Color::from_rgb(page.r, page.g, page.b)),
            snora::design::Color::rgb(0.0, 0.0, 0.0),
        ) > contrast_ratio(
            dc(Color::from_rgb(page.r, page.g, page.b)),
            snora::design::Color::rgb(1.0, 1.0, 1.0),
        );
        let pole = if light { 0.0 } else { 1.0 };
        let dim = snora::design::Color {
            r: pole,
            g: pole,
            b: pole,
            a: 0.44,
        };

        // The sweep: every 8-bit grey of content.
        let (mut border_dim_min, mut dim_fill_min) = (f32::MAX, f32::MAX);
        for level in 0..=255u32 {
            let g = level as f32 / 255.0;
            let dimmed = composite_over(dim, snora::design::Color::rgb(g, g, g));
            border_dim_min = border_dim_min.min(contrast_ratio(border, dimmed));
            dim_fill_min = dim_fill_min.min(contrast_ratio(dimmed, fill));
        }

        // The drawn sheet: own border against own fill.
        let t: &'static Tokens = Box::leak(Box::new(tokens));
        let page_bg = {
            let c = t.palette.background;
            Color::from_rgb(c.r, c.g, c.b)
        };
        let content: Element<'static, Msg> = container(space())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(page_bg.into()),
                ..Default::default()
            })
            .into();
        let layout = snora::AppLayout::new(content).sheet(
            snora::Sheet::new(text("sheet").into()).with_size(snora::SheetSize::OneThird),
            snora::Closes::OutsideOrEscape(Msg::Close),
        );
        let mut rig = Rig::new(snora::render(layout));
        let frame = rig.frame_scaled(&theme, 1.0);
        let px = |x: usize, y: usize| {
            let i = (y * 800 + x) * 4;
            Color::from_rgb8(frame[i], frame[i + 1], frame[i + 2])
        };
        let mut prev = px(400, 300);
        let mut found = None;
        for y in 301..600 {
            let p = px(400, y);
            if p != prev {
                found = Some(y);
                break;
            }
            prev = p;
        }
        let y = found.unwrap_or_else(|| panic!("{preset}: no sheet edge on the column"));
        let (own_border, own_fill) = (px(400, y), px(400, y + 8));
        // The book's third cell is the roles' own ratio; the frame holds 8-bit bytes, whose ratio can differ in the second decimal
        // (dark: 1.29 from the roles, 1.30 from the bytes), so the drawn pair is held to the roles instead, within one step.
        let own_ratio = contrast_ratio(border, fill);
        let step = |a: Color, b: snora::design::Color| {
            [(a.r, b.r), (a.g, b.g), (a.b, b.b)]
                .iter()
                .all(|(x, y)| (x - y).abs() <= 1.5 / 255.0)
        };
        if !step(own_border, border) || !step(own_fill, fill) {
            failures.push(format!(
                "{preset}: the drawn sheet edge is {own_border:?} on {own_fill:?}, the roles are `background.weak` {border:?} on `background.base` {fill:?}"
            ));
        }
        let dimmed_page = px(400, 100);
        let drawn_border_dim = contrast_ratio(dc(own_border), dc(dimmed_page));

        for (what, got, want) in [
            ("border | dim, swept", border_dim_min, border_dim),
            ("dim | fill, swept", dim_fill_min, dim_fill),
            (
                "own border | own fill, from the roles (and the drawn pair held to them)",
                own_ratio,
                own,
            ),
        ] {
            let got = format!("{got:.2}");
            if got != want {
                failures.push(format!(
                    "{preset} / {what}: {got}:1, the book prints {want}:1"
                ));
            }
        }
        if border_dim_min <= DIALOG_BORDER_VS_DIM_MIN + 1.0 {
            failures.push(format!("{preset}: the sheet's border against the dim reaches only {border_dim_min:.2}:1 at worst; the book says it is better than the dialog card's {DIALOG_BORDER_VS_DIM_MIN:.2}:1 in every preset"));
        }
        if own_ratio >= 3.0 {
            failures.push(format!("{preset}: the sheet's border against its own fill is {own_ratio:.2}:1; the book says it is under 3.0:1"));
        }
        if drawn_border_dim <= DIALOG_BORDER_VS_DIM_MIN {
            failures.push(format!("{preset}: the drawn sheet border against the dimmed page is {drawn_border_dim:.2}:1, not above the dialog's {DIALOG_BORDER_VS_DIM_MIN:.2}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
