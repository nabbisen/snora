//! RFC-145: snora's own tick, chevron and ×, each drawn alone, at three text sizes and four scales: **its shape and how
//! large its ink is**, both read from the frame.
//!
//! **The size floors are written here**, in ems of the size the mark is asked for, and come from two rulings, not from the
//! font:
//! - no mark's ink is smaller, in any direction, than the character it replaced was in CI's fonts (DejaVu: the tick 8 x 9,
//!   13 x 13, 17 x 17 px at 16, 24 and 32; "▾" 8 x 7, 12 x 11, 16 x 16; "×" at 1.125 em, 10 x 10, 16 x 15, 20 x 20);
//! - the chevron is at least 0.6 em wide and 0.53 em tall.
//!
//! The renderer follows `ICED_TEST_BACKEND`; a wgpu run must use `--test-threads=1`.
#![cfg(feature = "widgets")]
mod common;

use common::marks::{ANY, Ink, SHAPES, SOLID, Shape};
use common::removal::Rig;
use iced::Element;
use snora_interaction::MarkGlyph;

type Msg = ();

const SIZES: [f32; 3] = [16.0, 24.0, 32.0];
const SCALES: [f32; 4] = [1.0, 1.25, 1.5, 2.0];
const WINDOW: f32 = 800.0;

/// The size a mark is asked for beside text of `text` px: the × is drawn at 1.125 em (RFC-115).
fn asked(shape: Shape, text: f32) -> f32 {
    match shape {
        Shape::Cross => 1.125 * text,
        Shape::Tick | Shape::Chevron | Shape::Slash => text,
    }
}

/// The least ink, width and height, in ems of the size asked for.
fn floor(shape: Shape) -> (f32, f32) {
    match shape {
        // 13 / 24 wide, 9 / 16 tall: the widest and the tallest DejaVu's "✓" was.
        Shape::Tick => (0.55, 0.57),
        Shape::Chevron => (0.6, 0.53),
        // 16 / 27 wide and 10 / 18 tall, DejaVu's "×" at 18, 27 and 36.
        Shape::Cross => (0.59, 0.56),
        // Not read here (not in `SHAPES`); `mark_sites.rs` reads the slash where it is drawn.
        Shape::Slash => (0.0, 0.0),
    }
}

fn mark(shape: Shape) -> MarkGlyph {
    match shape {
        Shape::Tick => MarkGlyph::Tick,
        Shape::Chevron => MarkGlyph::Chevron,
        Shape::Cross => MarkGlyph::Cross,
        Shape::Slash => MarkGlyph::Slash,
    }
}

/// The ink of `element` drawn alone, 20 px in from the corner, at `scale`.
fn ink(element: Element<'static, Msg>, scale: f32, over: i32) -> Option<Ink> {
    let mut rig = Rig::new(iced::widget::container(element).padding(20).into());
    rig.redraw();
    let frame = rig.frame_scaled(&iced::Theme::Light, scale);
    let side = (100.0 * scale) as usize;
    Ink::read(&frame, (WINDOW * scale) as usize, (0, 0, side, side), over)
}

fn drawn(shape: Shape, text: f32, scale: f32, over: i32) -> Option<Ink> {
    ink(
        mark(shape).element(1.0, Some(asked(shape, text)), None),
        scale,
        over,
    )
}

#[test]
fn each_mark_has_its_shape_and_is_no_smaller_than_ruled() {
    let mut off = Vec::new();
    for shape in SHAPES {
        for text in SIZES {
            for scale in SCALES {
                let at = format!("{shape:?} beside {text} px text at scale {scale}");
                let (Some(solid), Some(any)) = (
                    drawn(shape, text, scale, SOLID),
                    drawn(shape, text, scale, ANY),
                ) else {
                    off.push(format!("{at}: nothing is drawn"));
                    continue;
                };
                if let Err(why) = solid.is(shape) {
                    off.push(format!("{at}: {why}"));
                }
                let (w, h) = floor(shape);
                let em = asked(shape, text) * scale;
                let (width, height) = (any.width as f32, any.height as f32);
                if width < w * em || height < h * em {
                    off.push(format!(
                        "{at}: ink {width} x {height} px, under {:.2} x {:.2} ({w} x {h} em)",
                        w * em,
                        h * em
                    ));
                }
            }
        }
    }
    assert!(off.is_empty(), "{}", off.join("\n"));
}

/// **The reader itself:** it tells the four apart (the three marks and the slash of RFC-150), and takes neither a
/// missing-glyph box nor a plus, nor a "/" (which leans the other way), for any of them. Without this a reader that accepted
/// everything would pass the test above, and `mark_sites.rs`'s reading of the slash on the five controls.
#[test]
fn the_shape_reader_tells_the_marks_apart_and_rejects_a_box() {
    let all = [Shape::Tick, Shape::Chevron, Shape::Cross, Shape::Slash];
    for shape in all {
        let ink = drawn(shape, 32.0, 2.0, SOLID).expect("drawn");
        for other in all {
            assert_eq!(
                ink.is(other).is_ok(),
                shape == other,
                "{shape:?} read as {other:?}: {:?}",
                ink.is(other)
            );
        }
    }
    // A code point no font covers (plane 16's last), and a character with the × turned straight.
    for wrong in ["\u{10FFFD}", "+", "□", "/"] {
        let element: Element<'static, Msg> = iced::widget::text(wrong).size(32).into();
        let Some(ink) = ink(element, 2.0, SOLID) else {
            continue;
        };
        for shape in all {
            assert!(ink.is(shape).is_err(), "{wrong:?} read as {shape:?}");
        }
    }
}
