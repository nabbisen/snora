//! RFC-139 R-3 and RFC-145: **the marks snora draws itself, in the state an adopter starts in**, at every place the five
//! controls that have one draw it, on each path they are on.
//!
//! A Cargo feature never changes how a mark snora draws is drawn (RFC-139 R-1), so with `lucide-icons` on and **no
//! Lucide font loaded** (the state of an application that turned the feature on, or whose dependency did, and has not
//! found `LUCIDE_FONT_BYTES`) each mark must still be the mark snora means: an × on the toast, the notice and the chip,
//! a tick in a checked checkbox, a down triangle on the select and a tick on an open select's chosen option. Until RFC-139 every rendered test ran with the font
//! loaded (`common::simulator` loads it), so no test saw the other state.
//!
//! **Read from pixels.** Each mark's ink is isolated inside its control and read with `common::marks`, whose shapes are
//! its own description, not the font's: ink on the shape and none off it. A missing-glyph box is none of the three. The
//! ink must also be of the size asked for there: no more than 1 em, no less than half of one.
//!
//! **This binary never loads the font, and says so.** iced's font system is process-global, so a single call to
//! `common::simulator` (which loads it) would put every later test here in the other state. This file uses `Rig`
//! only, and the first thing each test does is assert that the font system has no family named `lucide`.
//!
//! The renderer follows `ICED_TEST_BACKEND`; a wgpu run must use `--test-threads=1`.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::mark_sites::{SCALE, mark_ink, marks};

fn assert_the_lucide_font_is_not_loaded() {
    let fs = iced_test::renderer::graphics::text::font_system();
    let mut fs = fs.write().expect("the font system");
    let loaded = fs.raw().db().faces().any(|f| {
        f.families
            .iter()
            .any(|(name, _)| name.eq_ignore_ascii_case("lucide"))
    });
    assert!(
        !loaded,
        "premise: the Lucide font is loaded in this process, so this is not the adopter's starting state. \
         Something in this binary called `common::simulator` or loaded `LUCIDE_FONT_BYTES`."
    );
}

#[test]
fn each_mark_snora_draws_has_the_shape_it_means_with_no_lucide_font_loaded() {
    assert_the_lucide_font_is_not_loaded();
    let mut off = Vec::new();
    for m in marks() {
        let Some(ink) = mark_ink(&m) else {
            off.push(format!("{}: no ink inside the control", m.name));
            continue;
        };
        if let Err(why) = ink.is(m.shape) {
            off.push(format!("{}: {why}", m.name));
        }
        let (width, height) = (
            ink.width as f32 / SCALE as f32,
            ink.height as f32 / SCALE as f32,
        );
        let larger = width.max(height);
        if !(0.5 * m.px..=m.px).contains(&larger) {
            off.push(format!(
                "{}: the mark's ink is {width} x {height} px, not between half of and all of the {} px asked for",
                m.name, m.px
            ));
        }
    }
    // The premise again, **after** the rigs ran: a font loaded while the test drew (by a rig, or by anything it called) would
    // put the marks above in the other state, and a check made only before the first rig cannot see that.
    assert_the_lucide_font_is_not_loaded();
    assert!(
        off.is_empty(),
        "{} faults at {} places, with no Lucide font loaded:\n  {}",
        off.len(),
        marks().len(),
        off.join("\n  ")
    );
}
