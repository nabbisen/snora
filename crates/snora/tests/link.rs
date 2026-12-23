//! `design::button::link`: underlined per line, at the ruled thickness and gap
//! (RFC-117 Unit 1).
//!
//! # The rule being asserted
//!
//! > An underline is 1/16 em thick, and its top edge is 1/16 em below its
//! > line's box. Each of the two is rounded to the nearest whole pixel, halves
//! > up, and is never under 1 px. Every wrapped line has its own underline.
//! > Snapping to the pixel grid never moves an underline up toward its text.
//!
//! # Why this renders by itself instead of through `iced_test`'s Simulator
//!
//! `Simulator::snapshot` fixes the scale factor at 2, and most desktops run at
//! 1, 1.25 or 1.5. Unit 0b measured at 2 only. This draws through the
//! renderer's own `Headless::screenshot`, which takes the scale, so the rule is
//! measured at **1 and 2** (asserted) and at **1.5** (reported).
//!
//! # How an underline is found
//!
//! By **difference from a ghost button** with the same label, size and width.
//! The two draw the same text at the same place — which is itself the C-2
//! assertion — so the rows where the frames differ are the underlines, one
//! group per line, with no density heuristic to mistake a glyph for a rule.
//! The glyphs' own ink comes from the ghost frame.
//!
//! # Renderers
//!
//! Follows `ICED_TEST_BACKEND` (default tiny-skia), asserting from the
//! renderer's own name that the backend asked for is the one that drew. **Any
//! wgpu run must use `--test-threads=1`** (parallel wgpu contexts segfault).

#![cfg(all(feature = "widgets", feature = "design"))]

use iced::widget::{column, container, row};
use iced::{Alignment, Color, Element, Font, Length, Pixels, Rectangle, Size, Theme};
use iced_runtime::core::clipboard;
use iced_runtime::core::renderer::Headless;
use iced_runtime::core::widget::Operation;
use iced_runtime::core::widget::operation::Focusable;
use iced_runtime::core::{Event, mouse, renderer, window};
use iced_runtime::user_interface::{self, UserInterface};

use snora::design::{Tokens, button};

mod common;
use common::{AA_TEXT, NON_TEXT_MIN, contrast_ratio};

const WINDOW: Size = Size::new(420.0, 360.0);
const PAD: f32 = 20.0;
const COLUMN: f32 = 260.0;

/// Descenders in every wrapped line of a natural wrap at these sizes.
const SENTENCE: &str = "Choose another folder for your projects, journals and query logs together";
/// Lines that start with the tallest ink there is (an accented capital, a
/// ring-bearing one, an ascender) and each carry descenders, so each
/// underline has real ink above its box and real ink below the previous one.
const TALL_STARTS: &str = "gjpqy\n\u{c9}gjpqy\n\u{c5}gjpqy\nlgjpqy";

#[derive(Debug, Clone, PartialEq)]
struct Msg(&'static str);

fn tokens_at(size: f32) -> Tokens {
    let mut tokens = Tokens::light();
    tokens.typography.label.size = size;
    tokens
}

fn bg_of(tokens: &Tokens) -> Color {
    let c = tokens.palette.background;
    Color::from_rgba(c.r, c.g, c.b, c.a)
}

/// The window around `inner`: the preset's background, padded.
fn window_of(tokens: &Tokens, inner: Element<'static, Msg>) -> Element<'static, Msg> {
    let bg = bg_of(tokens);
    container(column![inner].padding(PAD))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_: &Theme| container::Style {
            background: Some(bg.into()),
            ..container::Style::default()
        })
        .into()
}

fn link_of(tokens: &Tokens, label: &str) -> Element<'static, Msg> {
    container(button::link(tokens, label.to_owned(), Msg("link")))
        .width(Length::Fixed(COLUMN))
        .into()
}

/// The ghost a link is measured against: **a ghost with no room for the slash** (RFC-151). A ghost button keeps room beside
/// its label from 0.74, so that it can be disabled without moving; a link cannot be disabled, keeps none, and is built here
/// as the same `design::control` (`design_control_variants.rs` holds that a control is its button), with `.mark_alone()`.
fn ghost_of(tokens: &Tokens, label: &str) -> Element<'static, Msg> {
    let tokens: &'static Tokens = Box::leak(Box::new(tokens.clone()));
    let ghost = snora::design::control(
        tokens,
        iced::widget::text(label.to_owned()).size(snora::design::style::text::label_size(tokens)),
        snora::LayoutDirection::Ltr,
    )
    .on_press(Msg("ghost"))
    .style(move |_theme, status| snora::design::style::button::ghost(tokens, status))
    .mark_alone();
    container(ghost).width(Length::Fixed(COLUMN)).into()
}

// ---- rendering at a scale -----------------------------------------------------

/// A frame at a chosen scale factor, and what the tree reported about itself.
struct Shot {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
    scale: f32,
    /// Focus targets' boxes, logical, in tree order.
    controls: Vec<Rectangle>,
    /// Text boxes announced to operations, logical, in tree order.
    texts: Vec<Rectangle>,
}

#[derive(Default)]
struct Report {
    controls: Vec<Rectangle>,
    texts: Vec<Rectangle>,
}

impl Operation for Report {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(
        &mut self,
        _id: Option<&iced_runtime::core::widget::Id>,
        bounds: Rectangle,
        _state: &mut dyn Focusable,
    ) {
        self.controls.push(bounds);
    }

    fn text(&mut self, _id: Option<&iced_runtime::core::widget::Id>, bounds: Rectangle, _t: &str) {
        self.texts.push(bounds);
    }
}

/// What a control looks like: nothing happening, the pointer over it, the
/// pointer held down on it, or keyboard focus on the first control with the
/// pointer away (a click no longer focuses, RFC-121, so `Down` draws no ring).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Pointer {
    Away,
    Over,
    Down,
    Focused,
}

fn backend() -> String {
    std::env::var("ICED_TEST_BACKEND").unwrap_or_else(|_| "tiny-skia".to_owned())
}

fn shoot(
    element: Element<'static, Msg>,
    theme: &Theme,
    scale: f32,
    font: Font,
    pointer: Pointer,
) -> Shot {
    use iced::theme::Base;
    let wanted = backend();
    let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        font,
        Pixels(16.0),
        Some(&wanted),
    ))
    .expect("the requested renderer starts");
    assert_eq!(
        Headless::name(&renderer),
        wanted,
        "asked for the {wanted} renderer and another drew: these pixels are not the ones under test",
    );

    let mut ui = UserInterface::build(
        element,
        WINDOW,
        user_interface::Cache::default(),
        &mut renderer,
    );
    let mut messages = Vec::new();

    // Where the pointer goes: the middle of the first control.
    let mut report = Report::default();
    ui.operate(&renderer, &mut report);
    let mut cursor = mouse::Cursor::Unavailable;
    if pointer != Pointer::Away {
        let at = report.controls.first().expect("a control").center();
        cursor = mouse::Cursor::Available(at);
        let _ = ui.update(
            &[Event::Mouse(mouse::Event::CursorMoved { position: at })],
            cursor,
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
    }
    if pointer == Pointer::Down {
        let _ = ui.update(
            &[Event::Mouse(mouse::Event::ButtonPressed(
                mouse::Button::Left,
            ))],
            cursor,
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
    }
    if pointer == Pointer::Focused {
        // `focus_next`, run to completion as the window loop does.
        let mut current: Box<dyn Operation<()>> =
            Box::new(iced_runtime::core::widget::operation::focusable::focus_next::<()>());
        loop {
            ui.operate(
                &renderer,
                &mut iced_runtime::core::widget::operation::black_box(current.as_mut()),
            );
            match current.finish() {
                iced_runtime::core::widget::operation::Outcome::Chain(next) => current = next,
                _ => break,
            }
        }
    }
    // A control records what it is about to look like on the redraw request,
    // so a frame drawn without one is drawn "disabled".
    let _ = ui.update(
        &[Event::Window(window::Event::RedrawRequested(
            iced_runtime::core::time::Instant::now(),
        ))],
        cursor,
        &mut renderer,
        &mut clipboard::Null,
        &mut messages,
    );

    let base = theme.base();
    ui.draw(
        &mut renderer,
        theme,
        &renderer::Style {
            text_color: base.text_color,
        },
        cursor,
    );

    let physical = Size::new(
        (WINDOW.width * scale).round() as u32,
        (WINDOW.height * scale).round() as u32,
    );
    let rgba = Headless::screenshot(&mut renderer, physical, scale, base.background_color);
    Shot {
        width: physical.width,
        height: physical.height,
        rgba,
        scale,
        controls: report.controls,
        texts: report.texts,
    }
}

impl Shot {
    fn pixel(&self, x: u32, y: u32) -> Color {
        let i = ((y * self.width + x) * 4) as usize;
        Color::from_rgba8(self.rgba[i], self.rgba[i + 1], self.rgba[i + 2], 1.0)
    }

    fn differs(&self, other: &Shot, x: u32, y: u32) -> bool {
        let (a, b) = (self.pixel(x, y), other.pixel(x, y));
        (a.r - b.r).abs() > 1e-6 || (a.g - b.g).abs() > 1e-6 || (a.b - b.b).abs() > 1e-6
    }

    /// Physical rows, within the padded column, that carry any ink.
    fn ink_rows(&self, bg: Color) -> Vec<u32> {
        let x0 = (PAD * self.scale) as u32;
        let x1 = (((PAD + COLUMN + 20.0) * self.scale) as u32).min(self.width);
        (0..self.height)
            .filter(|&y| (x0..x1).any(|x| contrast_ratio(self.pixel(x, y), bg) > 1.02))
            .collect()
    }
}

/// One underline: physical rows, with the color of its strongest pixel.
#[derive(Debug, Clone, Copy)]
struct Underline {
    top: u32,
    bottom: u32,
    peak: Color,
}

impl Underline {
    fn rows(&self) -> u32 {
        self.bottom - self.top + 1
    }
}

/// Fewest differing pixels for a row to count as part of an underline. An
/// underline spans a word at least; a stray anti-aliasing difference does not.
const MIN_DIFF: u32 = 6;

fn underlines(link: &Shot, ghost: &Shot, bg: Color) -> Vec<Underline> {
    assert_eq!((link.width, link.height), (ghost.width, ghost.height));
    let x0 = (PAD * link.scale) as u32;
    let x1 = (((PAD + COLUMN + 20.0) * link.scale) as u32).min(link.width);
    let mut rows: Vec<(u32, Color)> = Vec::new();
    for y in 0..link.height {
        let mut n = 0;
        let mut peak = bg;
        for x in x0..x1 {
            if link.differs(ghost, x, y) {
                n += 1;
                let c = link.pixel(x, y);
                if contrast_ratio(c, bg) > contrast_ratio(peak, bg) {
                    peak = c;
                }
            }
        }
        if n >= MIN_DIFF {
            rows.push((y, peak));
        }
    }
    let mut out: Vec<Underline> = Vec::new();
    for (y, peak) in rows {
        match out.last_mut() {
            Some(u) if y == u.bottom + 1 => {
                u.bottom = y;
                if contrast_ratio(peak, bg) > contrast_ratio(u.peak, bg) {
                    u.peak = peak;
                }
            }
            _ => out.push(Underline {
                top: y,
                bottom: y,
                peak,
            }),
        }
    }
    out
}

/// What one underline clears, in physical rows, **on both sides**.
#[derive(Debug, Clone, Copy)]
struct Clearance {
    /// Rows between its own line's lowest ink and its top. `None`: that line
    /// has no ink above it to measure from.
    below_text: Option<i64>,
    /// Rows between its bottom and the next line's highest ink. `None` for
    /// the last line.
    above_next: Option<i64>,
}

fn clearances(ghost: &Shot, found: &[Underline], bg: Color) -> Vec<Clearance> {
    let ink = ghost.ink_rows(bg);
    found
        .iter()
        .enumerate()
        .map(|(k, u)| {
            let lo = if k == 0 { 0 } else { found[k - 1].bottom };
            let lowest = ink.iter().copied().filter(|&y| y > lo && y < u.top).max();
            let next_top = found.get(k + 1).map_or(u32::MAX, |n| n.top);
            let next = ink.iter().copied().find(|&y| y > u.bottom && y < next_top);
            Clearance {
                below_text: lowest.map(|l| i64::from(u.top) - i64::from(l) - 1),
                above_next: found
                    .get(k + 1)
                    .and(next)
                    .map(|n| i64::from(n) - i64::from(u.bottom) - 1),
            }
        })
        .collect()
}

// ---- fonts, sizes, scales ------------------------------------------------------

fn fonts() -> [(&'static str, Font); 3] {
    [
        ("default sans", Font::DEFAULT),
        ("monospace", Font::MONOSPACE),
        (
            "bold",
            Font {
                weight: iced::font::Weight::Bold,
                ..Font::DEFAULT
            },
        ),
    ]
}

const SIZES: [f32; 4] = [12.0, 16.0, 24.0, 32.0];
const SCALES: [f32; 2] = [1.0, 2.0];

/// The ruled thickness and offset, in logical pixels: 1/16 em, rounded half
/// up, never under 1. Written here from the sentence of the rule, not taken
/// from the widget.
fn ruled(size: f32) -> f32 {
    (size / 16.0 + 0.5).floor().max(1.0)
}

/// The extra height of each line of a link, written from the rule: four units
/// (thickness, offset, and two more of clearance).
fn leading(size: f32) -> f32 {
    4.0 * ruled(size)
}

struct Measured {
    link: Shot,
    found: Vec<Underline>,
    clear: Vec<Clearance>,
}

/// What the link's text must look like **without** its underline, built from
/// the rule and not from the widget: plain text with each line four units
/// (thickness, offset, two more) taller (the text centred in it), wrapping at the same width, drawn
/// where the link's own label was found.
fn reference_of(tokens: &Tokens, text: &str, size: f32, label: Rectangle) -> Element<'static, Msg> {
    let line = 1.3 * size + leading(size);
    let plain = iced::widget::text(text.to_owned())
        .size(size)
        .line_height(iced::widget::text::LineHeight::Absolute(Pixels(line)))
        .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
        // The widget shapes with `Advanced`; `Basic` would kern differently and
        // differ from it in every glyph, not only under the underline.
        .shaping(iced::widget::text::Shaping::Advanced)
        .color(
            snora::design::style::button::ghost(tokens, iced::widget::button::Status::Active)
                .text_color,
        )
        // The widest line of the link's own layout, which no other word fits
        // beside: so it wraps where the link wrapped.
        .width(Length::Fixed(label.width.ceil() + 1.0));
    window_of(
        tokens,
        container(plain)
            .padding(iced::Padding {
                top: label.y - PAD,
                left: label.x - PAD,
                ..iced::Padding::ZERO
            })
            .into(),
    )
}

fn measure(tokens: &Tokens, text: &str, scale: f32, font: Font, pointer: Pointer) -> Measured {
    let theme = snora::design::theme(tokens);
    let bg = bg_of(tokens);
    let size = tokens.typography.label.size;
    let link = shoot(
        window_of(tokens, link_of(tokens, text)),
        &theme,
        scale,
        font,
        pointer,
    );
    let reference = shoot(
        reference_of(tokens, text, size, link.texts[0]),
        &theme,
        scale,
        font,
        Pointer::Away,
    );
    let found = underlines(&link, &reference, bg);
    let clear = clearances(&reference, &found, bg);
    Measured { link, found, clear }
}

fn assert_clean(what: &str, failures: Vec<String>) {
    assert!(
        failures.is_empty(),
        "{} {what} failure(s) (backend {}):\n  {}",
        failures.len(),
        backend(),
        failures.join("\n  "),
    );
}

// ---- the assertions ------------------------------------------------------------

/// **Every wrapped line has its own underline**, and the label wraps.
#[test]
fn every_wrapped_line_of_a_link_is_underlined() {
    let mut failures = Vec::new();
    for size in SIZES {
        let tokens = tokens_at(size);
        let m = measure(&tokens, SENTENCE, 2.0, Font::DEFAULT, Pointer::Away);
        // Lines, counted from the **layout**: the label's box is that many
        // line boxes tall. Counting runs of ink rows failed on CI's fonts,
        // where a dotted `i` leaves a blank row inside one line and reads as
        // two; the layout does not depend on what the glyphs look like.
        let line_box = 1.3 * size + leading(size);
        let runs = (m.link.texts[0].height / line_box).round() as usize;
        if runs < 2 {
            failures.push(format!(
                "{size}px: the sample did not wrap ({runs} line), so this proves nothing"
            ));
        }
        if m.found.len() != runs {
            failures.push(format!(
                "{size}px: {runs} lines of text but {} underlines",
                m.found.len()
            ));
        }
    }
    assert_clean("wrapped-line", failures);
}

/// **Thickness**: 1/16 em, rounded, never under 1 — in physical rows,
/// `ruled(size) x scale`, on every line, at 1 and 2.
#[test]
fn an_underlines_thickness_is_the_ruled_one() {
    let mut failures = Vec::new();
    // 7 px is where 1/16 em rounds to 0: the "never under 1" floor.
    for size in [7.0, 12.0, 16.0, 24.0, 32.0, 40.0] {
        for scale in SCALES {
            let m = measure(
                &tokens_at(size),
                "Open the notes",
                scale,
                Font::DEFAULT,
                Pointer::Away,
            );
            let want = (ruled(size) * scale) as u32;
            if m.found.is_empty() {
                failures.push(format!("{size}px @ {scale}: no underline at all"));
            }
            for (k, u) in m.found.iter().enumerate() {
                if u.rows() != want {
                    failures.push(format!(
                        "{size}px @ {scale}: line {k} has {} rows, the rule says {want}",
                        u.rows()
                    ));
                }
            }
        }
    }
    assert_clean("thickness", failures);
}

/// **The gap below the descenders**, at 1 and 2, in three fonts: at least the
/// ruled offset, in physical rows (the descenders end at or above the line's
/// box, so the offset is the least the gap can be), and so **it grows with the
/// text**: a constant 1 px offset would leave 3 rows at 32 px, where the rule
/// asks for 4.
#[test]
fn an_underline_clears_its_own_lines_descenders() {
    let mut failures = Vec::new();
    for (name, font) in fonts() {
        for scale in SCALES {
            for size in SIZES {
                let m = measure(&tokens_at(size), SENTENCE, scale, font, Pointer::Away);
                let need = (ruled(size) * scale) as i64;
                match m.clear.iter().filter_map(|c| c.below_text).min() {
                    None => failures.push(format!("{name} {size}px @ {scale}: no line has ink")),
                    Some(g) if g < need => failures.push(format!(
                        "{name} {size}px @ {scale}: the underline is {g} row(s) from the \
                         descenders; the ruled offset is {need}"
                    )),
                    Some(_) => {}
                }
            }
        }
    }
    assert_clean("gap-below", failures);
}

/// **C-1: the underline sits inside the next line's box**, so it must clear
/// that line's highest ink too. Lines that start with `É`, `Å` and `l` are the
/// worst case for that: the tallest ink there is, directly after an underline.
#[test]
fn an_underline_clears_the_next_lines_ink() {
    let mut failures = Vec::new();
    let mut report = Vec::new();
    for (name, font) in fonts() {
        for scale in SCALES {
            for size in SIZES {
                let m = measure(&tokens_at(size), TALL_STARTS, scale, font, Pointer::Away);
                if m.found.len() != 4 {
                    failures.push(format!(
                        "{name} {size}px @ {scale}: {} underlines for 4 lines",
                        m.found.len()
                    ));
                    continue;
                }
                let tightest = m.clear.iter().filter_map(|c| c.above_next).min();
                report.push(format!("{name} {size}px @ {scale}: {tightest:?}"));
                match tightest {
                    Some(g) if g >= 1 => {}
                    other => failures.push(format!(
                        "{name} {size}px @ {scale}: an underline comes within {other:?} \
                         row(s) of the next line's ink (needs at least 1)"
                    )),
                }
            }
        }
    }
    println!(
        "gap above the next line's ink, tightest per case:\n  {}",
        report.join("\n  ")
    );
    assert_clean("gap-above", failures);
}

/// **P26 (V2-056): at scale 1.5 the rule holds, within the grid.** At 1.5 a logical pixel is not a whole number of physical
/// rows, and **the two renderers place the underline's edges differently** (measured, tranche 4): tiny-skia draws an edge that
/// falls mid-row as a half-covered row (coverage 0.50, and 1.00 between); wgpu snaps each edge to a whole row (an underline of
/// `u × 1.5` = 1.5 rows is 1 or 2 whole rows, and its top lands up to a third of a logical pixel lower). So the rule is read
/// from the ink, which both draw, in three fonts, at 12, 16, 24 and 32 px, on `TALL_STARTS` (four lines):
///
/// * **one underline per line**;
/// * **thickness:** the underline's ink, summed down one column (each row's coverage, from the page's color to the label's),
///   is within **`[floor(u × 1.5), ceil(u × 1.5)]` rows** (±0.1);
/// * **the top edge** (its first row, less that row's uncovered part), in logical pixels, is **at least `u` below the text's
///   own box, and less than `u + 1 + 1/1.5`**: `u` as ruled, the logical grid's snap down (up to 1), and the renderer's own
///   snap to a physical row (up to one row, 1/1.5); never up toward the text;
/// * **the gap below the descenders** is at least `floor(u × 1.5)` rows.
///
/// The register proposed "thickness within `[floor(u × 1.5), ceil(u × 1.5)]` **rows**", counting the rows touched. That is
/// false on tiny-skia today: at 24 and 32 px an underline whose edges fall mid-row touches **4** rows, two of them half
/// covered, with 3.0 rows of ink. The same bound on the **ink** holds on both renderers, and is what is asserted.
///
/// Until tranche 4 this printed figures and asserted nothing (`report_scale_one_and_a_half`). It still prints them.
///
/// **The sentence this holds** is `snora-interaction/src/underlined.rs`'s module doc (since `9f462f2` and `35b5982`):
/// "At 1.5 it is not, and the two renderers differ: wgpu snaps each edge to a whole physical row, so the underline is
/// whole rows thick and may sit up to one row lower; tiny-skia anti-aliases an edge that falls mid-row. **On both, the
/// ink is between `floor(u × 1.5)` and `ceil(u × 1.5)` rows, and the underline never moves up toward the text.**"
///
/// **What it would not catch:** the gap above the next line's ink at 1.5 (printed, not asserted); a top edge up to a third
/// of a pixel lower than the logical rule (the window allows the renderer's snap); a thickness error inside the
/// `[floor, ceil]` window (on tiny-skia, 1.5 rows of ink could be 1.9).
#[test]
fn at_scale_one_and_a_half_the_rule_holds() {
    const SCALE: f32 = 1.5;
    let mut failures = Vec::new();
    for (name, font) in fonts() {
        for size in SIZES {
            let tokens = tokens_at(size);
            let bg = bg_of(&tokens);
            let ink =
                snora::design::style::button::ghost(&tokens, iced::widget::button::Status::Active)
                    .text_color;
            let m = measure(&tokens, TALL_STARTS, SCALE, font, Pointer::Away);
            let u = ruled(size);
            println!(
                "scale 1.5, {name} {size}px: rows {:?}, gap below text {:?}, gap above next {:?}",
                m.found.iter().map(Underline::rows).collect::<Vec<_>>(),
                m.clear.iter().map(|c| c.below_text).collect::<Vec<_>>(),
                m.clear.iter().map(|c| c.above_next).collect::<Vec<_>>(),
            );
            if m.found.len() != 4 {
                failures.push(format!(
                    "{name} {size}px: {} underlines for 4 lines",
                    m.found.len()
                ));
                continue;
            }
            // How much of the label's color a pixel carries: 0 on the page, 1 on full ink, on the channel that moves most.
            let coverage = |c: Color| {
                [(c.r, ink.r, bg.r), (c.g, ink.g, bg.g), (c.b, ink.b, bg.b)]
                    .into_iter()
                    .max_by(|a, b| (a.1 - a.2).abs().total_cmp(&(b.1 - b.2).abs()))
                    .map(|(c, i, b)| (c - b) / (i - b))
                    .expect("three channels")
            };
            let label = m.link.texts[0];
            let x = ((label.x + 3.0) * SCALE) as u32;
            let line_box = 1.3 * size + 4.0 * u;
            for (k, line) in m.found.iter().enumerate() {
                let covered: Vec<f32> = (line.top..=line.bottom)
                    .map(|y| coverage(m.link.pixel(x, y)))
                    .collect();
                let thickness: f32 = covered.iter().sum();
                let (thin, thick) = ((u * SCALE).floor(), (u * SCALE).ceil());
                if thickness < thin - 0.1 || thickness > thick + 0.1 {
                    failures.push(format!(
                        "{name} {size}px: line {k}'s underline carries {thickness:.2} rows of ink ({covered:.2?}); \
                         u x 1.5 is {:.2}, so {thin} to {thick}",
                        u * SCALE
                    ));
                }
                let top = (line.top as f32 + (1.0 - covered[0])) / SCALE;
                let box_bottom = label.y + k as f32 * line_box + line_box - 2.0 * u;
                let below = top - box_bottom;
                let most = u + 1.0 + 1.0 / SCALE;
                if !(below >= u - 0.05 && below < most - 0.05) {
                    failures.push(format!(
                        "{name} {size}px: line {k}'s underline starts {below:.3} px below the text's box; the rule \
                         and the grid allow [{u}, {most:.3})"
                    ));
                }
            }
            let thin = i64::from((u * SCALE).floor() as u32);
            for (k, c) in m.clear.iter().enumerate() {
                match c.below_text {
                    Some(g) if g < thin => failures.push(format!(
                        "{name} {size}px: line {k}'s underline is {g} row(s) below its descenders, under {thin}"
                    )),
                    None => failures.push(format!(
                        "{name} {size}px: line {k} has no ink above its underline"
                    )),
                    Some(_) => {}
                }
            }
        }
    }
    assert_clean("scale-1.5", failures);
}

/// A link and a ghost with the same label, side by side in two frames (same window, same column), in one pointer state, and
/// the underline runs found between them: **the rows where the two differ**. A link draws its text where the ghost does (C-2),
/// so outside the underline the two frames are the same, and every differing row is reported, not only those in the label.
fn link_against_ghost(
    tokens: &Tokens,
    label: &str,
    scale: f32,
    pointer: Pointer,
) -> (Shot, Shot, Vec<Underline>) {
    let theme = snora::design::theme(tokens);
    let bg = bg_of(tokens);
    let link = shoot(
        window_of(tokens, link_of(tokens, label)),
        &theme,
        scale,
        Font::DEFAULT,
        pointer,
    );
    let ghost = shoot(
        window_of(tokens, ghost_of(tokens, label)),
        &theme,
        scale,
        Font::DEFAULT,
        pointer,
    );
    let found = underlines(&link, &ghost, bg);
    (link, ghost, found)
}

/// Rows where two frames differ at all (any pixel, any count), in order.
fn differing_rows(a: &Shot, b: &Shot) -> Vec<u32> {
    assert_eq!((a.width, a.height), (b.width, b.height));
    (0..a.height)
        .filter(|&y| (0..a.width).any(|x| a.differs(b, x, y)))
        .collect()
}

/// **P23 (V2-054): at the default label size, `u` is 1 px.** A link built from `Tokens::light()` **unchanged** (its label is
/// 14 px, asserted as the premise) has one underline, **1 row thick at scale 1 and 2 rows at scale 2**: the 1 is written here
/// from the book's sentence, not from `ruled`. The underline is found against a ghost button with the same label, so the
/// text's own spacing cannot be mistaken for it.
///
/// **What it would not catch:** a thickness wrong at another size only; `an_underlines_thickness_is_the_ruled_one` reads 7 to
/// 40 px.
#[test]
fn at_the_default_label_size_the_underline_is_one_pixel() {
    let tokens = Tokens::light();
    assert_eq!(
        tokens.typography.label.size, 14.0,
        "premise: the default label size the book names is 14 px"
    );
    let mut failures = Vec::new();
    for (scale, want) in [(1.0_f32, 1_u32), (2.0, 2)] {
        let (_, _, found) = link_against_ghost(&tokens, "Open the notes", scale, Pointer::Away);
        match found.as_slice() {
            [one] if one.rows() == want => {}
            [one] => failures.push(format!(
                "scale {scale}: the underline is {} rows, the book's 1 px is {want}",
                one.rows()
            )),
            more => failures.push(format!(
                "scale {scale}: {} runs differ from the ghost, one underline expected",
                more.len()
            )),
        }
    }
    assert_clean("default-size", failures);
}

/// The runs of rows, within `x0..x1`, that carry ink against `bg`.
fn ink_runs(shot: &Shot, bg: Color, y0: u32, y1: u32) -> Vec<(u32, u32)> {
    let x0 = (PAD * shot.scale) as u32;
    let x1 = (((PAD + COLUMN + 20.0) * shot.scale) as u32).min(shot.width);
    let mut runs: Vec<(u32, u32)> = Vec::new();
    for y in y0..y1.min(shot.height) {
        if (x0..x1).any(|x| contrast_ratio(shot.pixel(x, y), bg) > 1.02) {
            match runs.last_mut() {
                Some(r) if r.1 + 1 == y => r.1 = y,
                _ => runs.push((y, y)),
            }
        }
    }
    runs
}

/// **P24 (V2-053): a link's lines are 4 u further apart than plain text's, with the text centred in each, measured
/// directly.** A two-line link (`HEEL`, which has no descenders, so each line's glyphs and its underline are separate runs of
/// ink) against **plain text drawn by iced's own `text` at its default line height, placed `2u` below the link's label box**:
///
/// * **layout:** the label's box, from the tree, is `2 × (1.3 em + 4u)` tall;
/// * **centred:** the first line's glyphs start on the same physical row as the plain text's first line, so they sit `2u`
///   into the line box, as plain text sits `0` into its own;
/// * **the pitch:** from the first line's glyphs to the second's is the plain text's pitch plus `4u × scale` rows, exactly.
///
/// The reference is not built from the link's rule, as `reference_of` is (which only *implies* the spacing, through extra
/// "underline" rows): it is plain text placed by hand. On every preset this target runs (`par::presets()`), at 14 and 24 px,
/// at scale 1 and 2.
///
/// **What it would not catch:** a line more than two lines down (two lines are drawn), and a wrong color (P25).
#[test]
fn a_links_lines_are_four_units_apart_with_the_text_centred() {
    let mut failures = Vec::new();
    for (preset, base) in common::par::presets() {
        for size in [14.0_f32, 24.0] {
            let mut tokens = base.clone();
            tokens.typography.label.size = size;
            let theme = snora::design::theme(&tokens);
            let bg = bg_of(&tokens);
            let u = ruled(size);
            for scale in SCALES {
                let what = format!("{preset} {size}px @ {scale}");
                let link = shoot(
                    window_of(&tokens, link_of(&tokens, "HEEL\nHEEL")),
                    &theme,
                    scale,
                    Font::DEFAULT,
                    Pointer::Away,
                );
                let label = link.texts[0];
                let want_height = 2.0 * (1.3 * size + 4.0 * u);
                if (label.height - want_height).abs() > 0.01 {
                    failures.push(format!(
                        "{what}: the label's box is {:.2} tall, two lines of 1.3 em + 4u are {want_height:.2}",
                        label.height
                    ));
                }
                let color = snora::design::style::button::ghost(
                    &tokens,
                    iced::widget::button::Status::Active,
                )
                .text_color;
                let plain = iced::widget::text("HEEL\nHEEL")
                    .size(size)
                    .shaping(iced::widget::text::Shaping::Advanced)
                    .color(color);
                let reference = shoot(
                    window_of(
                        &tokens,
                        container(plain)
                            .padding(iced::Padding {
                                top: label.y + 2.0 * u - PAD,
                                left: label.x - PAD,
                                ..iced::Padding::ZERO
                            })
                            .into(),
                    ),
                    &theme,
                    scale,
                    Font::DEFAULT,
                    Pointer::Away,
                );
                let (y0, y1) = (
                    (label.y * scale) as u32,
                    ((label.y + label.height) * scale).ceil() as u32 + 2,
                );
                let l = ink_runs(&link, bg, y0, y1);
                let p = ink_runs(&reference, bg, y0, y1);
                // Glyphs, underline, glyphs, underline; and the plain text's two lines of glyphs.
                if l.len() != 4 || p.len() != 2 {
                    failures.push(format!(
                        "{what}: {} runs of ink in the link (4 expected), {} in the plain text (2 expected): {l:?} {p:?}",
                        l.len(),
                        p.len()
                    ));
                    continue;
                }
                if l[0].0 != p[0].0 {
                    failures.push(format!(
                        "{what}: the link's first line starts at row {}, plain text placed 2u into the line box at {}: \
                         the text is not centred",
                        l[0].0, p[0].0
                    ));
                }
                let (pitch_link, pitch_plain) = (
                    i64::from(l[2].0) - i64::from(l[0].0),
                    i64::from(p[1].0) - i64::from(p[0].0),
                );
                let extra = (4.0 * u * scale) as i64;
                if pitch_link - pitch_plain != extra {
                    failures.push(format!(
                        "{what}: the link's lines are {pitch_link} rows apart, plain text's {pitch_plain}: \
                         {} more, the rule says 4u = {extra}",
                        pitch_link - pitch_plain
                    ));
                }
            }
        }
    }
    assert_clean("line-pitch", failures);
}

/// **P25 (V2-048, V2-049): a link is its ghost, but for the underline, in every state; and the underline is the label's drawn
/// color.** On every preset this target runs, at rest, hovered and pressed, at 14 and 24 px (scale 2, where a glyph's stem
/// covers whole pixels and so reaches its own color):
///
/// * the link's frame and the ghost's **differ on the underline's rows and nowhere else**: one run, `u × 2` rows;
/// * the label's strongest ink (furthest from the control's own fill in that state) **is the ghost style's `text_color`**;
/// * the underline's own first row, mid-label, **is that same drawn ink**.
///
/// **What it would not catch:** a color within 1.5/255 of the right one, and a label so thin that no pixel of it is fully
/// covered (the label is at least 28 physical px here).
#[test]
fn a_link_is_its_ghost_but_for_the_underline_in_every_state() {
    let mut failures = Vec::new();
    for (preset, base) in common::par::presets() {
        for size in [14.0_f32, 24.0] {
            let mut tokens = base.clone();
            tokens.typography.label.size = size;
            for (state, pointer, status) in [
                ("rest", Pointer::Away, iced::widget::button::Status::Active),
                (
                    "hover",
                    Pointer::Over,
                    iced::widget::button::Status::Hovered,
                ),
                (
                    "pressed",
                    Pointer::Down,
                    iced::widget::button::Status::Pressed,
                ),
            ] {
                let what = format!("{preset} {size}px {state}");
                let (link, ghost, _) = link_against_ghost(&tokens, "Open", 2.0, pointer);
                let want_rows = (ruled(size) * 2.0) as usize;
                // **A pressed link and a pressed ghost control differ in the ring's place, on purpose** (RFC-151 Unit 2: a link's
                // padding is under 4.5 px, so its ring is 1 px inside; the ghost control's is 3 px), and the link's ring is drawn
                // across rows the underline is in. So the underline's rows are those the two differ on **hovered** (the same
                // underline), and the pressed frames are not compared pixel by pixel here: `design_control_variants.rs` holds that
                // the two are equal 6 px inside the control, and `pressed_ring.rs` the ring's place. The ink checks below still run.
                let rows = if state == "pressed" {
                    let (l, g, _) = link_against_ghost(&tokens, "Open", 2.0, Pointer::Over);
                    differing_rows(&l, &g)
                } else {
                    differing_rows(&link, &ghost)
                };
                let one_run = rows.windows(2).all(|w| w[1] == w[0] + 1);
                if rows.len() != want_rows || !one_run {
                    failures.push(format!(
                        "{what}: the link differs from the ghost on rows {rows:?}; only the underline's {want_rows} were expected"
                    ));
                    continue;
                }
                let want = snora::design::style::button::ghost(&tokens, status).text_color;
                let label = link.texts[0];
                let own = link.controls[0];
                // The control's own fill in this state: a pixel inside it, left of the label, **half a pixel in** (a pressed link's
                // ring is 1 px in and 2 wide, in the label's color: a pixel 2 px in is the ring, RFC-151 Unit 2).
                let fill = link.pixel(
                    ((own.x + 0.5) * 2.0) as u32,
                    ((own.y + own.height / 2.0) * 2.0) as u32,
                );
                let (x0, x1) = (
                    (label.x * 2.0) as u32,
                    ((label.x + label.width) * 2.0).ceil() as u32,
                );
                let peak = ((label.y * 2.0) as u32..rows[0])
                    .flat_map(|y| (x0..x1).map(move |x| (x, y)))
                    .map(|(x, y)| link.pixel(x, y))
                    .max_by(|a, b| contrast_ratio(*a, fill).total_cmp(&contrast_ratio(*b, fill)))
                    .expect("the label has pixels");
                let close = |a: Color, b: Color| {
                    (a.r - b.r).abs() <= 1.5 / 255.0
                        && (a.g - b.g).abs() <= 1.5 / 255.0
                        && (a.b - b.b).abs() <= 1.5 / 255.0
                };
                if !close(peak, want) {
                    failures.push(format!(
                        "{what}: the label's strongest ink is {peak:?}, the ghost's text color is {want:?}"
                    ));
                }
                let under = link.pixel(((label.x + label.width / 2.0) * 2.0) as u32, rows[0]);
                if !close(under, peak) {
                    failures.push(format!(
                        "{what}: the underline is {under:?}, the label's own ink is {peak:?}"
                    ));
                }
            }
        }
    }
    assert_clean("ghost-but-underline", failures);
}

/// **P27 (V2-052): the underline's top edge is `u` below the text's box, and snapping only ever moves it down, by less than
/// a pixel.** The text's own box is read from the tree: the label's box (one line, `1.3 em + 4u` tall, from `operate`) less
/// the `2u` the text is centred above its bottom. The underline's top row is read from the frame. In logical pixels, the top
/// edge less the box's bottom is in **`[u, u + 1)`**: `u` as ruled, and up to one logical pixel more for snapping down to the
/// grid, never less. At scale 1 and 2, three fonts, 12, 14, 16, 20, 24, 28 and 32 px, one line (`Open`, which no size here wraps).
///
/// The register proposed `top_row − ceil(box_bottom × scale)` in `[u × scale, u × scale + 1)` physical rows. At scale 2 that
/// is half a logical pixel tighter than the rule: the underline snaps to the *logical* grid (`Underlined`'s `ceil`), which is
/// two rows there, so a box ending at `.2` of a pixel puts it `u × 2 + 1` rows below `ceil(box × 2)`, as ruled. The window
/// here is the rule's, in logical pixels.
///
/// **What it would not catch:** a fractional scale (P26 reads 1.5, with looser bounds), and a font whose descenders pass its
/// own box (the box is all iced reports; the module doc says so).
#[test]
fn an_underlines_top_edge_is_u_below_the_text_box() {
    let mut failures = Vec::new();
    for (name, font) in fonts() {
        for scale in SCALES {
            for size in [12.0_f32, 14.0, 16.0, 20.0, 24.0, 28.0, 32.0] {
                let tokens = tokens_at(size);
                let u = ruled(size);
                let m = measure(&tokens, "Open", scale, font, Pointer::Away);
                let label = m.link.texts[0];
                let box_bottom = label.y + label.height - 2.0 * u;
                let Some(line) = m.found.first() else {
                    failures.push(format!("{name} {size}px @ {scale}: no underline"));
                    continue;
                };
                let below = line.top as f32 / scale - box_bottom;
                if !(below >= u - 1e-3 && below < u + 1.0 - 1e-3) {
                    failures.push(format!(
                        "{name} {size}px @ {scale}: the underline's top is {below:.3} px below the text's box \
                         (box bottom {box_bottom:.3}, top row {}); the rule says [{u}, {})",
                        line.top,
                        u + 1.0
                    ));
                }
            }
        }
    }
    assert_clean("top-edge", failures);
}

/// **The underline is the label's color, in every state** — and the label's
/// color is the ghost style's, in that state.
#[test]
fn the_underline_is_the_labels_color_at_rest_hover_and_pressed() {
    let mut failures = Vec::new();
    for (preset, mut tokens) in common::par::presets() {
        tokens.typography.label.size = 24.0;
        for (state, pointer, status) in [
            ("rest", Pointer::Away, iced::widget::button::Status::Active),
            (
                "hover",
                Pointer::Over,
                iced::widget::button::Status::Hovered,
            ),
            (
                "pressed",
                Pointer::Down,
                iced::widget::button::Status::Pressed,
            ),
        ] {
            // The reference is a **ghost button in the same state**: one line
            // of the same label draws identically (C-2), and a pressed or
            // hovered control has a fill the plain-text reference of the other
            // tests does not, which would be mistaken for an underline.
            let theme = snora::design::theme(&tokens);
            let bg = bg_of(&tokens);
            let link = shoot(
                window_of(&tokens, link_of(&tokens, "Open")),
                &theme,
                2.0,
                Font::DEFAULT,
                pointer,
            );
            let ghost = shoot(
                window_of(&tokens, ghost_of(&tokens, "Open")),
                &theme,
                2.0,
                Font::DEFAULT,
                pointer,
            );
            // Only the rows inside the label's own box: a link can be a pixel
            // taller than the ghost (room for a ring wider than its offset,
            // which no preset has since 0.68, but an application's tokens may),
            // and its fill's extra row would differ from the ghost's too.
            let label = link.texts[0];
            let (lo, hi) = (
                (label.y * 2.0) as u32,
                ((label.y + label.height) * 2.0).ceil() as u32,
            );
            let found: Vec<Underline> = underlines(&link, &ghost, bg)
                .into_iter()
                .filter(|u| u.top >= lo && u.top <= hi)
                .map(|u| Underline {
                    bottom: u.bottom.min(hi),
                    ..u
                })
                .collect();
            let want = snora::design::style::button::ghost(&tokens, status).text_color;
            // **The last run, not the first.** A hovered or pressed control has
            // a fill, and where the link is a pixel taller than the ghost (a
            // ring wider than its offset; no preset since 0.68), the fill's
            // extra row is a one-row difference *above* the underline. A pressed control used to be
            // focused too, and the ring covered that row in both frames; since
            // RFC-121 a press draws no ring, and the row shows (wgpu, where
            // CI's lavapipe and the local GPU both draw it). The underline is
            // the lowest thing that differs inside the label's box.
            let Some(u) = found.last() else {
                failures.push(format!("{preset} {state}: no underline"));
                continue;
            };
            // The underline's own first row, mid-label: a fully covered pixel
            // of the underline and of nothing else (the strongest pixel of the
            // differing rows could be the focus ring's, which a taller link
            // draws lower than the ghost's).
            let got = link.pixel(((label.x + label.width / 2.0) * 2.0) as u32, u.top);
            let close = |a: f32, b: f32| (a - b).abs() <= 1.5 / 255.0;
            if !(close(got.r, want.r) && close(got.g, want.g) && close(got.b, want.b)) {
                failures.push(format!(
                    "{preset} {state}: the underline is {got:?}, the label's color is {want:?}"
                ));
            }
        }
    }
    assert_clean("state-color", failures);
}

/// **Contrast on every preset**: the underline at 3:1 (non-text) and the label
/// at 4.5:1 (text), from drawn pixels.
#[test]
fn the_underline_and_the_label_clear_their_floors_on_every_preset() {
    let mut failures = Vec::new();
    for (preset, mut tokens) in common::par::presets() {
        tokens.typography.label.size = 24.0;
        let bg = bg_of(&tokens);
        let m = measure(
            &tokens,
            "Choose another folder",
            2.0,
            Font::DEFAULT,
            Pointer::Away,
        );
        let Some(u) = m.found.first() else {
            failures.push(format!("{preset}: no underline"));
            continue;
        };
        let ratio = contrast_ratio(u.peak, bg);
        if ratio < NON_TEXT_MIN {
            failures.push(format!(
                "{preset}: the underline is {ratio:.2}:1, under {NON_TEXT_MIN}"
            ));
        }
        // The label: the strongest ink in rows above the underline.
        let x1 = (((PAD + COLUMN) * 2.0) as u32).min(m.link.width);
        let label_peak = (0..u.top)
            .flat_map(|y| ((PAD * 2.0) as u32..x1).map(move |x| (x, y)))
            .map(|(x, y)| m.link.pixel(x, y))
            .max_by(|a, b| contrast_ratio(*a, bg).total_cmp(&contrast_ratio(*b, bg)))
            .expect("pixels");
        let label = contrast_ratio(label_peak, bg);
        if label < AA_TEXT {
            failures.push(format!(
                "{preset}: the label is {label:.2}:1, under {AA_TEXT}"
            ));
        }
    }
    assert_clean("contrast", failures);
}

/// **C-2: a link's label lines up with a ghost label beside it.** In a row
/// aligned to the centre, the lowest ink of `HEEL` (no descenders, so its
/// baseline) is at the same row, within one, at 1 and 2.
#[test]
fn a_link_and_a_ghost_beside_it_sit_at_the_same_height() {
    let mut failures = Vec::new();
    for size in [14.0_f32, 16.0, 24.0, 32.0] {
        for scale in SCALES {
            let tokens = tokens_at(size);
            let theme = snora::design::theme(&tokens);
            let bg = bg_of(&tokens);
            let pair: Element<'static, Msg> = row![
                button::ghost(&tokens, "HEEL", Msg("ghost")),
                button::link(&tokens, "HEEL", Msg("link")),
            ]
            .spacing(16)
            .align_y(Alignment::Center)
            .into();
            let shot = shoot(
                window_of(&tokens, pair),
                &theme,
                scale,
                Font::DEFAULT,
                Pointer::Away,
            );
            assert_eq!(shot.texts.len(), 2, "two labels expected");

            // The lowest ink inside each label's own box that is not the
            // underline. The underline is inside the box now, and is told from
            // the text by being a row inked across nearly the label's width:
            // `HEEL` has no row like that.
            let lowest = |b: Rectangle| -> u32 {
                let (x0, x1) = (
                    (b.x * scale) as u32,
                    ((b.x + b.width) * scale).ceil() as u32,
                );
                let (y0, y1) = (
                    (b.y * scale) as u32,
                    ((b.y + b.height) * scale).ceil() as u32,
                );
                let width = (x1 - x0) as f32;
                (y0..y1.min(shot.height))
                    .filter(|&y| {
                        let inked = (x0..x1.min(shot.width))
                            .filter(|&x| contrast_ratio(shot.pixel(x, y), bg) > 1.02)
                            .count() as f32;
                        inked > 0.0 && inked < 0.9 * width
                    })
                    .max()
                    .expect("the label has ink")
            };
            let (ghost, link) = (lowest(shot.texts[0]), lowest(shot.texts[1]));
            if ghost.abs_diff(link) > 1 {
                failures.push(format!(
                    "{size}px @ {scale}: the ghost's baseline is row {ghost}, the link's {link}"
                ));
            }
            // And the boxes themselves: same height, so neither is taller.
            let (a, b) = (shot.controls[0], shot.controls[1]);
            if (a.height - b.height).abs() > 0.01 {
                failures.push(format!(
                    "{size}px @ {scale}: the ghost is {:.2} tall, the link {:.2}",
                    a.height, b.height
                ));
            }
        }
    }
    assert_clean("alignment", failures);
}

/// **`ghost` is unchanged (R-4)**: it draws nothing below its label.
#[test]
fn a_ghost_button_has_no_underline() {
    for size in SIZES {
        let tokens = tokens_at(size);
        let theme = snora::design::theme(&tokens);
        let bg = bg_of(&tokens);
        let shot = shoot(
            window_of(&tokens, ghost_of(&tokens, "Cancel")),
            &theme,
            2.0,
            Font::DEFAULT,
            Pointer::Away,
        );
        let label = shot.texts[0];
        let below = ((label.y + label.height) * 2.0).ceil() as u32;
        let inked_below = shot
            .ink_rows(bg)
            .into_iter()
            .filter(|&y| y >= below)
            .count();
        assert_eq!(
            inked_below, 0,
            "{size}px: the ghost button has ink {inked_below} row(s) below its label: that is an underline"
        );
    }
}

/// A link and a ghost are the same size and shape in the default text: the
/// underline lives in the padding, not in extra height.
#[test]
fn a_link_is_the_size_of_the_ghost_it_replaces() {
    for size in [14.0_f32, 24.0, 32.0] {
        let tokens = tokens_at(size);
        let theme = snora::design::theme(&tokens);
        let g = shoot(
            window_of(&tokens, ghost_of(&tokens, "Cancel")),
            &theme,
            2.0,
            Font::DEFAULT,
            Pointer::Away,
        );
        let l = shoot(
            window_of(&tokens, link_of(&tokens, "Cancel")),
            &theme,
            2.0,
            Font::DEFAULT,
            Pointer::Away,
        );
        let (g, l) = (g.controls[0], l.controls[0]);
        assert!(
            (g.height - l.height).abs() <= 0.01 && (g.width - l.width).abs() <= 1.0,
            "{size}px: the ghost is {:.2} x {:.2}, the link {:.2} x {:.2}",
            g.width,
            g.height,
            l.width,
            l.height,
        );
    }
}

/// **The focus ring never cuts the underline.** A focused link's underline is
/// whole: every row it has unfocused is still its color with the ring drawn.
///
/// The high-contrast presets' ring is 3 px wide at a 2 px offset, so its inner
/// edge lies 1 px **inside** the control, where the underline's bottom row is
/// at 24 px and above (there is no padding left below it).
#[test]
fn a_focused_links_ring_does_not_cover_its_underline() {
    let mut failures = Vec::new();
    for (preset, mut tokens) in common::par::presets() {
        for size in [14.0_f32, 16.0, 24.0, 32.0] {
            tokens.typography.label.size = size;
            let theme = snora::design::theme(&tokens);
            let bg = bg_of(&tokens);
            let rest_link = shoot(
                window_of(&tokens, link_of(&tokens, "Open")),
                &theme,
                2.0,
                Font::DEFAULT,
                Pointer::Away,
            );
            let rest_ghost = shoot(
                window_of(&tokens, ghost_of(&tokens, "Open")),
                &theme,
                2.0,
                Font::DEFAULT,
                Pointer::Away,
            );
            let found = underlines(&rest_link, &rest_ghost, bg);
            let Some(u) = found.first().copied() else {
                failures.push(format!("{preset} {size}px: no underline"));
                continue;
            };
            // Focused, so the ring is drawn; the pointer is over the control (`shoot` puts it
            // there for everything but `Away`), so the label, and the underline with it, are the
            // ghost's **hovered** color. That equalled the resting color until RFC-129, which
            // shifts a hovered ghost label where its resting color would fall under the
            // preset's level (`light_aaa`, 6.21:1 against 7). (Pressing used to focus the
            // control, and this was drawn from a press; it no longer does.)
            let down = shoot(
                window_of(&tokens, link_of(&tokens, "Open")),
                &theme,
                2.0,
                Font::DEFAULT,
                Pointer::Focused,
            );
            // The premise, asserted: a ring is drawn, i.e. the frame differs from
            // the resting one somewhere. Without it this test passes just as well
            // when nothing is focused.
            // The ring lies outside the control (its inner edge may reach 1px
            // in), so a differing pixel *outside* the control's box is the ring.
            let own = down.controls[0];
            let ring_drawn = (0..down.height).any(|y| {
                (0..down.width).any(|x| {
                    let at = iced::Point::new(x as f32 / down.scale, y as f32 / down.scale);
                    !own.contains(at) && down.differs(&rest_link, x, y)
                })
            });
            if !ring_drawn {
                failures.push(format!(
                    "{preset} {size}px: focusing the link drew no ring, so the underline check below proves nothing"
                ));
            }
            let want =
                snora::design::style::button::ghost(&tokens, iced::widget::button::Status::Hovered)
                    .text_color;
            let x = ((PAD + 20.0) * 2.0) as u32;
            for y in u.top..=u.bottom {
                let got = down.pixel(x, y);
                let close = |a: f32, b: f32| (a - b).abs() <= 1.5 / 255.0;
                if !(close(got.r, want.r) && close(got.g, want.g) && close(got.b, want.b)) {
                    failures.push(format!(
                        "{preset} {size}px: row {y} of the underline is {got:?} once focused, not \
                         {want:?}: the ring has covered it"
                    ));
                }
            }
        }
    }
    assert_clean("ring-over-underline", failures);
}
