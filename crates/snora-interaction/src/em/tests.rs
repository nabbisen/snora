use super::*;
use iced::widget::space;
use iced_core::widget::Tree;

#[derive(Debug, Clone)]
enum Msg {}

fn renderer(text: f32) -> iced::Renderer {
    use iced_core::renderer::Headless;
    iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        Font::DEFAULT,
        Pixels(text),
        Some("tiny-skia"),
    ))
    .expect("a tiny-skia renderer needs no GPU")
}

fn laid_out(element: Element<'static, Msg>, text: f32) -> layout::Node {
    let renderer = renderer(text);
    let mut tree = Tree::new(&element);
    let mut element = element;
    element.as_widget_mut().layout(
        &mut tree,
        &renderer,
        &Limits::new(Size::ZERO, Size::new(400.0, 400.0)),
    )
}

/// A glyph's height is its text size times the line height, so it is
/// proportional to the size it was given, whatever the font.
fn glyph_height(em: f32, text: f32) -> f32 {
    laid_out(Glyph::new("M", em).into(), text).size().height
}

#[test]
fn a_glyph_is_one_em_of_the_hosts_text() {
    // At 16 px host text the height is the 16 px size times iced's
    // default 1.3 line height; at 24 it is 1.5 x that. A glyph that
    // ignored the host would not move.
    let at_16 = glyph_height(1.0, 16.0);
    let at_24 = glyph_height(1.0, 24.0);
    assert!((at_16 - 20.8).abs() < 0.5, "1 em at 16 px measured {at_16}");
    assert!(
        (at_24 / at_16 - 1.5).abs() < 0.02,
        "1 em went from {at_16} to {at_24} as the host went 16 -> 24; it should scale 1.5x"
    );
}

#[test]
fn a_close_mark_is_one_and_an_eighth_em() {
    let ratio = glyph_height(1.125, 16.0) / glyph_height(1.0, 16.0);
    assert!(
        (ratio - 1.125).abs() < 0.02,
        "1.125 em is {ratio}x 1 em, not 1.125x"
    );
}

#[test]
fn a_glyph_announces_its_text_to_operations() {
    // `text` does, and a selector that finds text must find this.
    struct Seen(Vec<String>);
    impl Operation for Seen {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn text(&mut self, _id: Option<&iced_core::widget::Id>, _b: Rectangle, text: &str) {
            self.0.push(text.to_owned());
        }
    }
    let renderer = renderer(16.0);
    let mut element: Element<'static, Msg> = Glyph::new("X", 1.0).into();
    let mut tree = Tree::new(&element);
    let node = element.as_widget_mut().layout(
        &mut tree,
        &renderer,
        &Limits::new(Size::ZERO, Size::new(400.0, 400.0)),
    );
    let mut seen = Seen(Vec::new());
    element
        .as_widget_mut()
        .operate(&mut tree, Layout::new(&node), &renderer, &mut seen);
    assert_eq!(seen.0, vec!["X".to_owned()]);
}

#[test]
fn an_em_box_is_a_square_of_the_hosts_text_size() {
    for text in [16.0_f32, 24.0] {
        let boxed: Element<'static, Msg> =
            EmBox::new(space().width(Length::Fill).height(Length::Fill), 1.0).into();
        let node = laid_out(boxed, text);
        assert_eq!(node.size(), Size::new(text, text), "at {text} px host text");
        // And the filling content took the whole square.
        assert_eq!(node.children()[0].size(), Size::new(text, text));
    }
}

#[test]
fn the_marks_font_is_loaded_by_asking_for_it() {
    // The name is the font's own family name, and asking twice is the same font: nothing is built, nothing is drawn.
    assert_eq!(marks_font(), MARKS_FONT);
    assert_eq!(marks_font(), marks_font());
}

#[test]
fn a_mark_names_the_character_it_is_drawn_as() {
    // The character the glyph draws, and the one a `text_input`'s icon is given, are one.
    assert_eq!(MarkGlyph::Slash.code_point(), '\u{10fd03}');
    assert_eq!(MarkGlyph::Tick.code_point(), '\u{10fd00}');
    assert_eq!(MarkGlyph::Chevron.code_point(), '\u{10fd01}');
    assert_eq!(MarkGlyph::Cross.code_point(), '\u{10fd02}');
    assert_eq!(MarkGlyph::SlashGap.code_point(), '\u{10fd04}');
}

/// **The slash's advance is what [`SLASH_ADVANCE_EM`] says it is, read from the marks font itself:** a slash drawn at any size
/// takes exactly that many ems of room beside it. A text input's room is laid out from this number, so a font that changed
/// it (a new `snora-marks.ttf`) must fail here, and not draw a field whose words start in the wrong place.
///
/// **What it would not catch:** the slash's ink being narrower or wider than its advance (the field's room is the advance; where
/// the ink sits in it is the drawn tests').
#[test]
fn the_slash_takes_the_advance_the_constant_says() {
    for px in [10.0_f32, 12.0, 15.4, 16.0, 19.2, 24.0, 31.0, 40.0, 100.0] {
        let width = laid_out(MarkGlyph::Slash.element::<Msg>(1.0, Some(px), None), 16.0)
            .size()
            .width;
        assert!(
            (width - px * SLASH_ADVANCE_EM).abs() < 0.01,
            "the slash at {px} px took {width} px of room, and the constant says {} ems = {}",
            SLASH_ADVANCE_EM,
            px * SLASH_ADVANCE_EM
        );
    }
}
