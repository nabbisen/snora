//! The overlay laws, as drawn and as pressed (the 0.62 audit). Laws 1–8 are in
//! `docs/src/overlay-interaction-semantics.md`; each test says which row of the audit's tables it
//! answers (`rfcs/handoffs/audit-0-62-keyboard-and-overlay-claims/claims-a.md`).
//!
//! Renderer follows `ICED_TEST_BACKEND` (default tiny-skia); wgpu needs `--test-threads=1`.
#![cfg(feature = "widgets")]
mod common;

use common::removal::Rig;
use iced::widget::{column, text};
use iced::{Element, Point};
use snora::{AppLayout, Dialog};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    CloseModals,
}

fn page() -> Element<'static, Msg> {
    column![text("page")].into()
}

/// An empty page pixel, far from the centred dialog and from the page's own text.
const EMPTY: Point = Point::new(700.0, 500.0);

fn px(frame: &[u8]) -> [u8; 3] {
    let i = (EMPTY.y as usize * 800 + EMPTY.x as usize) * 4;
    [frame[i], frame[i + 1], frame[i + 2]]
}

/// The page is white (255) under the stock Light theme the rig draws with; black at 44 % over it
/// is 255 × 0.56 = 142.8, which is 143. 40 % would be 153.
const DIMMED: u8 = 143;

fn dialog() -> Dialog<Element<'static, Msg>, Msg> {
    dialog_of("dialog")
}

fn dialog_of(word: &'static str) -> Dialog<Element<'static, Msg>, Msg> {
    Dialog::new(text(word).into())
}

/// A-1 / L-002 / L-009: the dim is 44 % black over a light page, **with** a close message and
/// **without** one (a dim with no sink still paints), on `snora::render`.
#[test]
fn the_dim_is_44_percent_with_and_without_a_close_message_on_the_engine_path() {
    let mut bare = Rig::new(snora::render(AppLayout::new(page())));
    assert_eq!(
        px(&bare.frame()),
        [255, 255, 255],
        "premise: the empty page pixel is white"
    );

    let mut sinkless = Rig::new(snora::render(AppLayout::new(page()).dialog(dialog())));
    let mut sink = Rig::new(snora::render(
        AppLayout::new(page())
            .dialog(dialog())
            .on_close_modals(Msg::CloseModals),
    ));
    for (what, rig) in [
        ("no close message", &mut sinkless),
        ("a close message", &mut sink),
    ] {
        let p = px(&rig.frame());
        assert!(
            p.iter().all(|c| c.abs_diff(DIMMED) <= 1),
            "{what}: the dim over white is {p:?}, 44 % is {DIMMED}"
        );
    }
}

/// The same, on `snora::design::render`, which derives the dim from the tokens.
#[cfg(feature = "design")]
#[test]
fn the_dim_is_44_percent_with_and_without_a_close_message_on_the_design_path() {
    let t: &'static snora::design::Tokens = Box::leak(Box::new(snora::design::Tokens::light()));
    let mut bare = Rig::new(snora::design::render(AppLayout::new(page()), t));
    assert_eq!(
        px(&bare.frame()),
        [255, 255, 255],
        "premise: the empty page pixel is white"
    );

    let mut sinkless = Rig::new(snora::design::render(
        AppLayout::new(page()).dialog(dialog()),
        t,
    ));
    let mut sink = Rig::new(snora::design::render(
        AppLayout::new(page())
            .dialog(dialog())
            .on_close_modals(Msg::CloseModals),
        t,
    ));
    for (what, rig) in [
        ("no close message", &mut sinkless),
        ("a close message", &mut sink),
    ] {
        let p = px(&rig.frame());
        assert!(
            p.iter().all(|c| c.abs_diff(DIMMED) <= 1),
            "{what}: the dim over white is {p:?}, 44 % is {DIMMED}"
        );
    }
}

/// **The design dialog's card and dim are what the tokens say, as drawn, in every preset** (the 0.63 audit's V2-001 and V2-017;
/// 0.68 tranche 1). The tests above read the dim over white in one preset. Here, in all six: the empty page under the dim is the
/// modal dim (`modal_dim(tokens)`: 44 % white over a dark page, black over a light one) composited over the preset's `background`;
/// the card's fill is `surface_raised` and its 1 px border is `border` (the dialog has no shadow); and a plain `text` inside the
/// card is the preset's `text_primary`. A card taking its fill from `surface`, or a dim from a fixed black, still clears every
/// contrast floor; only the colour says it is wrong.
#[cfg(feature = "design")]
#[test]
fn the_design_dialog_card_and_dim_are_what_the_tokens_say_in_every_preset() {
    // The word's own width decides the card's: "dialog" is wider than the old fixed read box (60 x 28 logical px around the
    // window's centre), "d" is **narrower than it**, so the box reached the dim and `max_by` could return the dim's pixel as
    // "the word". The word is read from its own laid-out bounds now, and this runs both.
    let mut failures = dialog_card_failures("dialog");
    failures.extend(dialog_card_failures("d"));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(feature = "design")]
fn dialog_card_failures(word: &'static str) -> Vec<String> {
    const S: usize = 2;
    const W: usize = 800 * S;
    let near = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 1);
    let bytes = |c: snora::design::Color| {
        [
            (c.r * 255.0).round() as u8,
            (c.g * 255.0).round() as u8,
            (c.b * 255.0).round() as u8,
        ]
    };
    let mut failures = Vec::new();
    for (preset, tokens) in snora::design::Tokens::presets() {
        let t: &'static snora::design::Tokens = Box::leak(Box::new(tokens));
        let theme = snora::design::theme(t);
        let mut rig = Rig::new(snora::design::render(
            AppLayout::new(page()).dialog(dialog_of(word)),
            t,
        ));
        let frame = rig.frame_scaled(&theme, S as f32);
        // Where the word is, from the layout (not from the window's centre): `Operation::text`.
        let word_box = common::sweep::runs(&mut rig)
            .into_iter()
            .find(|(t, _)| t == word)
            .map(|(_, b)| b)
            .expect("the dialog's word is laid out");
        let at = |x: usize, y: usize| {
            let i = (y * W + x) * 4;
            [frame[i], frame[i + 1], frame[i + 2]]
        };

        // The dim: the modal dim over the page, composited in sRGB as the renderer does (a straight alpha blend).
        let bg = t.palette.background;
        let light_page =
            snora::design::contrast::contrast_ratio(bg, snora::design::Color::rgb(0.0, 0.0, 0.0))
                > snora::design::contrast::contrast_ratio(
                    bg,
                    snora::design::Color::rgb(1.0, 1.0, 1.0),
                );
        // Written out here, not read from `modal_dim`: 44 % black over a light page, 44 % white over a dark one.
        let (pole, alpha) = if light_page {
            (0.0_f32, 0.44_f32)
        } else {
            (1.0, 0.44)
        };
        let over = |b: f32| pole * alpha + b * (1.0 - alpha);
        let want_dim = bytes(snora::design::Color::rgb(
            over(bg.r),
            over(bg.g),
            over(bg.b),
        ));
        let dimmed = at(EMPTY.x as usize * S, EMPTY.y as usize * S);
        if !near(dimmed, want_dim) {
            failures.push(format!("{preset}: the empty page under the dialog is {dimmed:?}, the dim over the background is {want_dim:?}"));
        }

        // The card: along the row through the window's middle, from the window's left edge across the dim to the card. The
        // pixel after it is the card's border, and the card's fill is a few pixels further in, clear of the border.
        let cy = (common::removal::WINDOW.height / 2.0) as usize * S;
        let mid = W / 2;
        let want_fill = bytes(t.palette.surface_raised);
        let want_border = bytes(t.palette.border);
        // Walked **from the window's left edge**, across the empty dim, to the last dim pixel before the card: from the middle the
        // walk started inside the card's word and could stop on a glyph's blended pixel that happened to be the dim's colour.
        let mut edge = 0;
        while edge < mid && near(at(edge + 1, cy), dimmed) {
            edge += 1;
        }
        // The border is 1 logical px, 2 physical, at a position that depends on the card's width (the text's, so on the host's
        // fonts): its first physical pixel may be a blend with the dim. A 2 px stroke covers at least one whole physical pixel, so
        // **some pixel of the first three after the dim is exactly the border colour**, which is what is asked (CI's runner
        // drew `[159, 161, 164]` at the first pixel, a blend, and the border one pixel on).
        let border = (1..=3)
            .map(|i| at(edge + i, cy))
            .find(|p| near(*p, want_border))
            .unwrap_or_else(|| at(edge + 1, cy));
        let fill = at(edge + 1 + 3 * S, cy);
        if !near(fill, want_fill) {
            failures.push(format!(
                "{preset}: the card's fill is {fill:?}, `surface_raised` is {want_fill:?}"
            ));
        }
        if !near(border, want_border) {
            failures.push(format!(
                "{preset}: the card's border is {border:?}, `border` is {want_border:?}"
            ));
        }

        // The word inside the card: its fully covered core is the preset's `text_primary`.
        let lum = |p: [u8; 3]| {
            0.2126 * f32::from(p[0]) + 0.7152 * f32::from(p[1]) + 0.0722 * f32::from(p[2])
        };
        let (wx0, wx1) = (
            (word_box.x * S as f32) as usize,
            ((word_box.x + word_box.width) * S as f32).ceil() as usize,
        );
        let (wy0, wy1) = (
            (word_box.y * S as f32) as usize,
            ((word_box.y + word_box.height) * S as f32).ceil() as usize,
        );
        let core = (wx0..wx1)
            .flat_map(|x| (wy0..wy1).map(move |y| (x, y)))
            .map(|(x, y)| at(x, y))
            .max_by(|a, b| {
                (lum(*a) - lum(fill))
                    .abs()
                    .total_cmp(&(lum(*b) - lum(fill)).abs())
            })
            .expect("the card holds its word");
        let want_text = bytes(t.palette.text_primary);
        if !near(core, want_text) {
            failures.push(format!(
                "{preset} / {word:?}: the word in the card is drawn {core:?}, `text_primary` is {want_text:?}"
            ));
        }
    }
    failures
}
