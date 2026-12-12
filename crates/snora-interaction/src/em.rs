//! Marks sized in **ems of the text they sit with**, read at layout time
//! (RFC-115's amendment, RFC-116 R-1 Unit 3).
//!
//! # Why a widget and not a number
//!
//! RFC-115 ruled that a pictogram is 1 em of the text it sits with, and
//! that the × close mark is 1.125 em. On the design path that is a
//! number view code can compute, because it holds the tokens. On the
//! unstyled path it is not: the text size is the host's
//! `default_text_size`, which view code never sees. **Only a widget's
//! layout can read it** (`text::Renderer::default_size`), so the
//! relative size has to be resolved there. These two widgets do that,
//! and `Control` does the same for its target.
//!
//! Neither draws anything `text` or `svg` does not. They differ in
//! where the size comes from.
//!
//! # snora's own marks (RFC-145)
//!
//! The checkbox tick, the select chevron and the × of a toast, a notice and a
//! removable chip were characters in the machine's fonts, so they differed from
//! machine to machine, and where no font had the character nothing was drawn.
//! [`MarkGlyph`] draws them from a font that travels with the program. It is a
//! [`Glyph`] in that font: the same sizes and colour rules, and it announces the
//! character that used to be drawn.
//!
//! The font is `fonts/snora-marks.ttf`, five outlines made by
//! `scripts/make-marks-font.py` (the three marks, and the slash a radio option
//! that cannot be chosen is drawn with, and its gap: RFC-146), at code points in plane 16's private use area.
//! It is put in iced's font system where a mark is first built, once per
//! process, so an application calls nothing. If it could not be loaded, a
//! missing-glyph box or nothing is drawn, never another font's mark.

use std::borrow::Cow;
use std::sync::Once;

use iced::{Color, Element, Font, Length, Pixels, Rectangle, Size, Theme};
use iced_core::layout::{self, Layout, Limits};
use iced_core::renderer;
use iced_core::text::{self, Renderer as _, paragraph};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{Widget, mouse};

use crate::sound;

type Paragraph = paragraph::Plain<<iced::Renderer as text::Renderer>::Paragraph>;

/// A string drawn at `em` times the host's text size, resolved when the
/// layout runs.
///
/// For a pictogram (`em` = 1.0) or a close mark (1.125) that has to
/// follow the text it sits beside on a path that has no tokens. It draws
/// exactly as `text` does: the same shaping, the same inherited colour,
/// and it announces its content to operations the way `text` does, so a
/// selector that finds text finds it.
///
/// **Not for applications:** public because `snora-widgets`' icon builds it.
pub struct Glyph {
    content: String,
    em: f32,
    font: Option<Font>,
    color: Option<Color>,
    /// A size in pixels, for [`MarkGlyph`] on a path that has one; `None` is `em`.
    pixels: Option<f32>,
    /// What operations are told, where that is not `content` ([`MarkGlyph`]).
    announced: Option<&'static str>,
}

impl Glyph {
    /// `content`, drawn at `em` times the host's text size.
    ///
    /// An `em` that is not finite, 0 or below is 1; a size past 1000 px is held there.
    pub fn new(content: impl Into<String>, em: f32) -> Self {
        Self {
            content: content.into(),
            em: sound::size(em).unwrap_or(1.0),
            font: None,
            color: None,
            pixels: None,
            announced: None,
        }
    }

    /// The font to draw in (an icon font, say). Unset, the host's.
    #[must_use]
    pub fn font(mut self, font: Font) -> Self {
        self.font = Some(font);
        self
    }

    /// A colour of its own. Unset, the glyph takes the colour it
    /// inherits, which is what a mark inside a control wants: the
    /// control's own `text_color`.
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Glyph {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Paragraph>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Paragraph::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &Limits,
    ) -> layout::Node {
        iced_core::widget::text::layout(
            tree.state.downcast_mut::<Paragraph>(),
            renderer,
            limits,
            &self.content,
            iced_core::widget::text::Format {
                size: Some(Pixels(
                    self.pixels
                        .unwrap_or_else(|| self.em * renderer.default_size().0)
                        .min(sound::MAX_SIZE),
                )),
                font: self.font,
                ..Default::default()
            },
        )
    }

    fn operate(
        &mut self,
        _tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let said = self.announced.unwrap_or(&self.content);
        operation.text(None, layout.bounds(), said);
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        iced_core::widget::text::draw(
            renderer,
            style,
            layout.bounds(),
            tree.state.downcast_ref::<Paragraph>().raw(),
            iced_core::widget::text::Style { color: self.color },
            viewport,
        );
    }
}

impl<'a, Message: 'a> From<Glyph> for Element<'a, Message> {
    fn from(glyph: Glyph) -> Self {
        Element::new(glyph)
    }
}

/// Generated by `scripts/make-marks-font.py`; `scripts/check-marks-font.sh`
/// fails if the two differ.
const MARKS: &[u8] = include_bytes!("../fonts/snora-marks.ttf");
const MARKS_FONT: Font = Font::with_name("snora-marks");

/// A mark snora draws for itself, from its own font (RFC-145). **Not for
/// applications:** public because `snora` (the toast) and `snora-widgets` (the
/// form controls, the chip and the notice) draw them.
///
/// **`#[non_exhaustive]`: match it with a `_` arm.** Marks are added as controls need them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum MarkGlyph {
    /// A checked checkbox, and the option a select has chosen.
    Tick,
    /// A select's trigger.
    Chevron,
    /// Close and remove.
    Cross,
    /// A radio option that cannot be chosen (RFC-146): a heavy bar across the
    /// ring, top left to bottom right, as on a "no entry" sign. **Drawn at 1/1.3 of the square it
    /// marks**, since a glyph's line is 1.3 times its size.
    Slash,
    /// The gap under [`Slash`](Self::Slash) where it crosses a selected dot:
    /// the same bar, wider and shorter, drawn in the page's colour first, so a
    /// dot that is both selected and unavailable shows both. **On a hovered or pressed group the gap stays the
    /// page's colour, not the tint's**, so two thin page-coloured lines show beside the slash; the gap still
    /// separates the slash from the dot, and nothing becomes harder to read.
    SlashGap,
}

impl MarkGlyph {
    /// What is drawn (plane 16 private use), and what operations are told: the
    /// character that was drawn before, so a selector that found it still does.
    fn characters(self) -> (&'static str, &'static str) {
        match self {
            MarkGlyph::Tick => ("\u{10fd00}", "\u{2713}"),
            MarkGlyph::Chevron => ("\u{10fd01}", "\u{25be}"),
            MarkGlyph::Cross => ("\u{10fd02}", "\u{d7}"),
            // Nothing was drawn before these two: the slash announces the character it looks like, and its gap,
            // which is no mark of its own, announces nothing.
            MarkGlyph::Slash => ("\u{10fd03}", "/"),
            MarkGlyph::SlashGap => ("\u{10fd04}", ""),
        }
    }

    /// The mark at `pixels` where the path has a size, and otherwise at `em`
    /// times the host's text size. `color` of `None` inherits.
    ///
    /// `pixels` that is not finite, 0 or below is as `None`; `em` is taken as [`Glyph::new`] takes it.
    pub fn element<'a, Message: 'a>(
        self,
        em: f32,
        pixels: Option<f32>,
        color: Option<Color>,
    ) -> Element<'a, Message> {
        static LOADED: Once = Once::new();
        LOADED.call_once(|| {
            iced_graphics::text::font_system()
                .write()
                .expect("Write font system")
                .load_font(Cow::Borrowed(MARKS));
        });
        let (drawn, announced) = self.characters();
        let glyph = Glyph {
            pixels: pixels.and_then(sound::size),
            announced: Some(announced),
            color,
            ..Glyph::new(drawn, em).font(MARKS_FONT)
        };
        glyph.into()
    }
}

/// A square of `em` times the host's text size, with `content` filling
/// it.
///
/// For a mark that cannot be sized by a text size: an SVG icon needs a
/// number of pixels, and the number is `em` times a size only layout
/// can read. Give the content `Length::Fill` on both sides and it takes
/// the whole square.
///
/// Not interactive: events and the mouse pass through to nothing. It
/// is for icons, not for controls.
///
/// **Not for applications:** public because `snora-widgets`' icons and form controls build it.
pub struct EmBox<'a, Message> {
    content: Element<'a, Message>,
    em: f32,
}

impl<'a, Message> EmBox<'a, Message> {
    /// A square of `em` times the host's text size around `content`.
    pub fn new(content: impl Into<Element<'a, Message>>, em: f32) -> Self {
        Self {
            content: content.into(),
            em,
        }
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for EmBox<'_, Message> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        _limits: &Limits,
    ) -> layout::Node {
        let side = self.em * renderer.default_size().0;
        let exact = Limits::new(Size::new(side, side), Size::new(side, side));
        let content = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &exact);
        layout::Node::with_children(Size::new(side, side), vec![content])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.traverse(&mut |operation| {
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout.children().next().expect("the box has content"),
                renderer,
                operation,
            );
        });
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout.children().next().expect("the box has content"),
            cursor,
            viewport,
        );
    }
}

impl<'a, Message: 'a> From<EmBox<'a, Message>> for Element<'a, Message> {
    fn from(em_box: EmBox<'a, Message>) -> Self {
        Element::new(em_box)
    }
}

#[cfg(test)]
mod tests;
