//! RFC-145 R-1 and R-5: **the marks never come from the machine's fonts.** Every font but snora's own is taken out of
//! the font system, so this process is a machine with none for "✓", "▾" or "×", and then each mark is drawn and read,
//! alone and **at every place a control draws it**. A place that went back to typing the character would draw nothing
//! here, whatever that character looks like in some machine's font.
//! (One font stays because the text shaper stops on an empty font system, which no running application has.)
//!
//! A test binary of its own, with one test: the font system is process-global.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::mark_sites::{mark_ink, marks};
use common::marks::{Ink, SOLID, Shape};
use common::removal::Rig;
use iced::Element;
use iced::widget::{container, text};
use snora_interaction::MarkGlyph;

type Msg = ();

fn faces() -> usize {
    let fonts = iced_test::renderer::graphics::text::font_system();
    let mut fonts = fonts.write().expect("the font system");
    fonts.raw().db().faces().count()
}

/// Takes out every face but the family `snora-marks`.
fn take_every_other_font_out() {
    let fonts = iced_test::renderer::graphics::text::font_system();
    let mut fonts = fonts.write().expect("the font system");
    let db = fonts.raw().db_mut();
    let others: Vec<_> = db
        .faces()
        .filter(|face| !face.families.iter().any(|(name, _)| name == "snora-marks"))
        .map(|face| face.id)
        .collect();
    for id in others {
        db.remove_face(id);
    }
}

fn ink(element: Element<'static, Msg>) -> Option<Ink> {
    let mut rig = Rig::new(container(element).padding(20).into());
    rig.redraw();
    let frame = rig.frame_scaled(&iced::Theme::Light, 2.0);
    Ink::read(&frame, 1600, (0, 0, 200, 200), SOLID)
}

#[test]
fn each_mark_is_drawn_on_a_machine_with_no_font_for_it() {
    // A renderer and a mark first: whatever loads on the way up is loaded, snora's font included, and then all but that
    // one is taken out.
    drop(Rig::<Msg>::new(MarkGlyph::Tick.element(
        1.0,
        Some(16.0),
        None,
    )));
    take_every_other_font_out();
    assert_eq!(faces(), 1, "premise: only snora's marks font is left");
    for typed in ["\u{2713}", "\u{25be}", "\u{d7}"] {
        assert!(
            ink(text(typed).size(32).into()).is_none(),
            "premise: {typed:?} typed still draws something, so a font for it is left"
        );
    }

    for (mark, shape) in [
        (MarkGlyph::Tick, Shape::Tick),
        (MarkGlyph::Chevron, Shape::Chevron),
        (MarkGlyph::Cross, Shape::Cross),
    ] {
        let ink = ink(mark.element(1.0, Some(32.0), None))
            .unwrap_or_else(|| panic!("{mark:?}: nothing is drawn with no system font"));
        ink.is(shape)
            .unwrap_or_else(|why| panic!("{mark:?}: {why}"));
    }
    let mut off = Vec::new();
    for site in marks() {
        match mark_ink(&site) {
            None => off.push(format!("{}: nothing is drawn", site.name)),
            Some(ink) => {
                if let Err(why) = ink.is(site.shape) {
                    off.push(format!("{}: {why}", site.name));
                }
            }
        }
    }
    assert!(
        off.is_empty(),
        "with no system font:\n  {}",
        off.join("\n  ")
    );
    assert_eq!(faces(), 1, "nothing else was loaded while the marks drew");
}
