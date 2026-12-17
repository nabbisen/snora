//! RFC-151 Unit 1b: **the text input draws its slash with the marks font loaded by `snora_interaction::marks_font()` alone.**
//!
//! The five form controls load the marks font when they build a `MarkGlyph` element. The text input builds none: it asks the font
//! for its `Font` and the glyph for its character, and iced draws them. If `marks_font()` did not load the font, the slash would be
//! drawn as a missing-glyph box, or not at all, and **only in a process that had not built a mark yet**: every other test file
//! builds marks before it draws a field, and would not see it.
//!
//! So this file holds **one test**, and so one process, and builds nothing but a disabled field.
//!
//! **What it would not catch:** a process that builds a mark first (it cannot fail there; that is the point of this file).
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::field::{Region, Spec, cell, fill_of, ink, parts_by_rule};
use iced::Theme;

#[test]
fn the_slash_is_drawn_when_nothing_but_marks_font_loaded_the_font() {
    let spec = Spec::engine(32.0, Theme::Light)
        .value("Holiday plans")
        .disabled();
    let mut c = cell(&spec);
    let b = c.bounds();
    let img = c.image(2.0);
    let fill = fill_of(&img, &spec, b);
    let room = parts_by_rule(&spec, b).room;
    let slash =
        ink(&img, room, fill, 40).expect("no slash was drawn in the room of a disabled field");
    let (w, h) = (slash.x1 - slash.x0, slash.y1 - slash.y0);
    let em = spec.size();
    assert!(
        w > 0.5 * em && h > 0.5 * em,
        "the mark drawn in the room is {w:.1} x {h:.1} px, under half of a {em} px em: not a slash"
    );
    // The slash is drawn from the upper left to the lower right, as the "unavailable" mark of the five is: the corners it passes
    // (top-left, bottom-right) hold ink and the two it does not (top-right, bottom-left) are empty. A missing-glyph box has ink in all four.
    let corner = |x: f32, y: f32| {
        let (cw, ch) = (0.2 * w, 0.2 * h);
        let r = Region {
            x0: x,
            x1: x + cw,
            y0: y,
            y1: y + ch,
        };
        ink(&img, r, fill, 40).is_some()
    };
    let (tl, tr) = (
        corner(slash.x0, slash.y0),
        corner(slash.x1 - 0.2 * w, slash.y0),
    );
    let (bl, br) = (
        corner(slash.x0, slash.y1 - 0.2 * h),
        corner(slash.x1 - 0.2 * w, slash.y1 - 0.2 * h),
    );
    assert!(
        tl && br && !tr && !bl,
        "the mark drawn in the room is not a slash: ink in the corners top-left {tl}, top-right {tr}, bottom-left {bl}, bottom-right {br} (the slash has top-left and bottom-right and not the others; a missing-glyph box has all four)"
    );
}
