//! **iced's own stock widgets, drawn under `design::theme`, take the colours the theme's palette says** (the 0.63 audit's V1-002
//! and V1-040; 0.68 tranche 1).
//!
//! `design::theme(&tokens)` emits an `iced::Theme` whose extended palette is built from the tokens (never `Pair::new`, so iced's
//! own colour "correction" does not run). An application that mixes snora's design widgets with a stock `text_input`,
//! `pick_list`, `scrollable` or `button::secondary` relies on that: the stock widgets read `extended_palette()` roles. The
//! register tests read the palette; nothing drew a stock widget under the emitted theme and read its pixels, so a `theme()` that
//! returned a stock theme (or shifted a tier) could not fail anything.
//!
//! **What is read.** For each of the six presets, each widget is drawn alone and the pixel it draws is compared with the role
//! iced's own default style reads for it (`iced_widget-0.14.2`: `text_input::default`, `pick_list::default`,
//! `scrollable::default`, `button::secondary`), to within one 8-bit step:
//!
//! | widget | fill | edge | text |
//! |---|---|---|---|
//! | the window | `background.base` | | |
//! | `text_input` | `background.base` | `background.strong` | `background.base.text` |
//! | `pick_list` | `background.weak` | `background.strong` | `background.weak.text` |
//! | `scrollable` | rail `background.weak` | scroller `background.strongest` | |
//! | `button::secondary` | `secondary.base` | | `secondary.base.text` |
//!
//! **The roles are also read against the tokens.** `theme.rs` makes the *base* tiers equal their source token exactly, so the
//! window is the `background` token and a stock `button::primary` is the `accent` token with the `accent_text` token on it. Without
//! that anchor the test would compare a theme with itself: a `theme()` returning another theme draws that theme's roles
//! consistently.
//!
//! **And `secondary` is neutral chrome** (V1-040): `design::theme` derives it from `surface` and `text_primary`, not from `info`
//! (a first revision mapped it to `info`, and every stock secondary control drew in the info hue). A derived set's base tier is
//! its source token exactly, so a stock `button::secondary` draws the `surface` token itself.
//!
//! The renderer follows `ICED_TEST_BACKEND` (default tiny-skia).
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::{Frame, colour_of, frame_pixels, peak_colour, simulator};
use iced::widget::{button, column, container, pick_list, scrollable, text, text_input};
use iced::{Color, Element, Length, Rectangle, Theme};
use snora::design::Tokens;

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Go,
    Typed(String),
    Picked(&'static str),
}

/// A value whose ink starts far in from the left edge: twenty spaces, then `x`.
const LATE: &str = "                    x";

fn bytes(c: Color) -> [u8; 3] {
    [
        (c.r * 255.0).round() as u8,
        (c.g * 255.0).round() as u8,
        (c.b * 255.0).round() as u8,
    ]
}

fn near(a: [u8; 3], b: [u8; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 1)
}

fn px(frame: &Frame, x: f32, y: f32) -> [u8; 3] {
    let p = frame
        .pixel((x * Frame::SCALE) as u32, (y * Frame::SCALE) as u32)
        .expect("the pixel is in the frame");
    [p[0], p[1], p[2]]
}

/// Walks left along `y` from `x` while the pixel is `fill`, and returns the first pixel that is not: the edge.
fn edge_left(frame: &Frame, mut x: f32, y: f32, fill: [u8; 3]) -> [u8; 3] {
    while x > 1.0 && near(px(frame, x, y), fill) {
        x -= 1.0 / Frame::SCALE;
    }
    px(frame, x, y)
}

fn word_bounds(ui: &mut iced_test::Simulator<'_, Msg>, word: &str) -> Rectangle {
    ui.find(word)
        .unwrap_or_else(|_| panic!("{word:?} is drawn"))
        .visible_bounds()
        .expect("the word is visible")
}

fn drawn<'a>(
    el: Element<'a, Msg>,
    theme: &Theme,
    name: &str,
) -> (iced_test::Simulator<'a, Msg>, Frame) {
    let mut ui = simulator(container(el).padding(20).width(Length::Fixed(260.0)));
    let frame = frame_pixels(&mut ui, theme, name);
    (ui, frame)
}

fn check(failures: &mut Vec<String>, preset: &str, what: &str, got: [u8; 3], want: Color) {
    if !near(got, bytes(want)) {
        failures.push(format!(
            "{preset} / {what}: drawn {got:?}, the theme's role is {:?}",
            bytes(want)
        ));
    }
}

#[test]
fn stock_widgets_draw_the_emitted_themes_palette_roles_in_every_preset() {
    let mut failures = Vec::new();
    for (preset, tokens) in Tokens::presets() {
        let theme = snora::design::theme(&tokens);
        let ep = theme.extended_palette();

        // **The base tiers are the tokens themselves** (`theme.rs`: "base tiers equal their source token role exactly"), so the roles
        // above are also read against the tokens: a `theme()` that returned another theme would draw its own roles consistently and
        // pass every comparison with the theme it returned.
        let token = |c: snora::design::Color| Color::from_rgb(c.r, c.g, c.b);
        {
            let (_, frame) = drawn(text("x").into(), &theme, "stock-window-token");
            check(
                &mut failures,
                preset,
                "the window against the `background` token",
                px(&frame, 700.0, 500.0),
                token(tokens.palette.background),
            );
            let el: Element<'_, Msg> = button(text("Go"))
                .on_press(Msg::Go)
                .style(button::primary)
                .into();
            let (mut ui, frame) = drawn(el, &theme, "stock-primary-token");
            let word = word_bounds(&mut ui, "Go");
            let fill = px(&frame, word.x - 3.0, word.center().y);
            check(
                &mut failures,
                preset,
                "button::primary fill against the `accent` token",
                fill,
                token(tokens.palette.accent),
            );
            let core = peak_colour(&frame, word, colour_of([fill[0], fill[1], fill[2], 255]));
            check(
                &mut failures,
                preset,
                "button::primary text against the `accent_text` token",
                bytes(core),
                token(tokens.palette.accent_text),
            );
        }

        // The window: an empty region far from the widget.
        {
            let (_, frame) = drawn(text("x").into(), &theme, "stock-window");
            check(
                &mut failures,
                preset,
                "the window",
                px(&frame, 700.0, 500.0),
                ep.background.base.color,
            );
        }

        // text_input, **with a value that starts at the left and with one that starts well in** (twenty spaces first): where the ink
        // falls is the text's, and the read must not depend on it.
        for value in ["hello", LATE] {
            let el: Element<'_, Msg> = text_input("", value).on_input(Msg::Typed).into();
            let (mut ui, frame) = drawn(el, &theme, "stock-text-input");
            // `find` returns the whole input (its value is the box's own), so the layout is read from its corner: a 1 px border,
            // 5 px of padding, then the text.
            let word = word_bounds(&mut ui, value);
            let fill = px(&frame, word.x + 3.0, word.center().y);
            check(
                &mut failures,
                preset,
                "text_input fill",
                fill,
                ep.background.base.color,
            );
            check(
                &mut failures,
                preset,
                "text_input border",
                px(&frame, word.x + 0.25, word.center().y),
                ep.background.strong.color,
            );
            // The ink is read in the **whole inside of the field** (inside its 1 px border), from the bounds `find` reports, not
            // in a box of the width of one word: the peak is the pixel furthest from the fill, so the border's own pixels are the
            // only thing the inset has to keep out.
            let inside = Rectangle {
                x: word.x + 2.0,
                y: word.y + 2.0,
                width: word.width - 4.0,
                height: word.height - 4.0,
            };
            let core = peak_colour(&frame, inside, colour_of([fill[0], fill[1], fill[2], 255]));
            check(
                &mut failures,
                preset,
                &format!("text_input value {value:?}"),
                bytes(core),
                ep.background.base.text,
            );
        }

        // pick_list: its text is not a `text` widget the simulator can find, so it is read where it is drawn. The field's top and
        // bottom are **walked from the fill** (not assumed from a font's height), and the text is read in everything between them
        // and inside its left and right edges, for a name that starts at the left and one that starts well in.
        for choice in ["Choice", LATE] {
            let el: Element<'_, Msg> = pick_list(vec![choice], Some(choice), Msg::Picked)
                .width(Length::Fixed(160.0))
                .into();
            let (_, frame) = drawn(el, &theme, "stock-pick-list");
            let y = 32.0;
            let fill = px(&frame, 24.0, y);
            check(
                &mut failures,
                preset,
                "pick_list fill",
                fill,
                ep.background.weak.color,
            );
            check(
                &mut failures,
                preset,
                "pick_list border",
                edge_left(&frame, 24.0, y, fill),
                ep.background.strong.color,
            );
            let step = 1.0 / Frame::SCALE;
            let (mut top, mut bottom) = (y, y);
            while top > 1.0 && near(px(&frame, 24.0, top), fill) {
                top -= step;
            }
            while bottom < 100.0 && near(px(&frame, 24.0, bottom), fill) {
                bottom += step;
            }
            // `top` and `bottom` are the border's pixels: the inside is between them, a pixel in from each.
            let core = peak_colour(
                &frame,
                Rectangle {
                    x: 24.0,
                    y: top + 2.0 * step,
                    // Not as far as the chevron: it is drawn in the text's own role, and would pass for the text.
                    width: 120.0,
                    height: (bottom - top - 4.0 * step).max(step),
                },
                colour_of([fill[0], fill[1], fill[2], 255]),
            );
            check(
                &mut failures,
                preset,
                &format!("pick_list text {choice:?}"),
                bytes(core),
                ep.background.weak.text,
            );
        }

        // scrollable: a tall column in a short viewport, so the rail and the scroller are both drawn.
        {
            let rows = column((0..60).map(|i| text(format!("row {i}")).into()));
            let el: Element<'_, Msg> = scrollable(rows)
                .height(Length::Fixed(100.0))
                .width(Length::Fixed(200.0))
                .into();
            let (_, frame) = drawn(el, &theme, "stock-scrollable");
            // Laid out at the padding's corner, 200 x 100.
            let view = Rectangle {
                x: 20.0,
                y: 20.0,
                width: 200.0,
                height: 100.0,
            };
            let x = view.x + view.width - 5.0;
            check(
                &mut failures,
                preset,
                "scrollable rail",
                px(&frame, x, view.y + view.height - 6.0),
                ep.background.weak.color,
            );
            check(
                &mut failures,
                preset,
                "scrollable scroller",
                px(&frame, x, view.y + 4.0),
                ep.background.strongest.color,
            );
        }

        // button::secondary
        {
            let el: Element<'_, Msg> = button(text("Go"))
                .on_press(Msg::Go)
                .style(button::secondary)
                .into();
            let (mut ui, frame) = drawn(el, &theme, "stock-secondary");
            let word = word_bounds(&mut ui, "Go");
            let fill = px(&frame, word.x - 3.0, word.center().y);
            check(
                &mut failures,
                preset,
                "button::secondary fill",
                fill,
                ep.secondary.base.color,
            );
            let core = peak_colour(&frame, word, colour_of([fill[0], fill[1], fill[2], 255]));
            check(
                &mut failures,
                preset,
                "button::secondary text",
                bytes(core),
                ep.secondary.base.text,
            );

            // **Neutral chrome, held by its source** (V1-040): `design::theme` derives `secondary` from `surface` and `text_primary`
            // (`theme.rs`, `derive_tiers(surface, text)`), and a derived set's base tier equals its source token exactly. So the
            // drawn fill is the `surface` token; a `secondary` seeded from `info` again (the round-1 mistake) draws the info hue.
            check(
                &mut failures,
                preset,
                "button::secondary fill against the `surface` token",
                fill,
                token(tokens.palette.surface),
            );
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
