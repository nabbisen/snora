//! The slash a button or chip draws when it cannot be used (RFC-151 L-1, L-2, L-5).
//!
//! > **The slash goes beside words, or across a mark, and never across a word.**
//!
//! A [`SlashFace`] is what a [`Control`](crate::Control) wraps its content in, so that a disabled button or chip says *"this is
//! unavailable"* by its shape and not by its color alone, in the same slash RFC-150's form controls draw:
//!
//! * **Words** (the default). The content has **room for the slash on both sides**, in every state: a square of 1.25 × the label's
//!   size at each end, and 2 px between each square and the label. The slash is drawn in the start side's square while the control
//!   is disabled; the other square, and the start one while the control is enabled, are empty. So **nothing moves** between
//!   enabled, disabled, hovered and pressed, and the label is centered in every state.
//! * **A mark alone** ([`mark_alone`](SlashFace::mark_alone)). The control keeps its own size and takes no room. While it is
//!   disabled the slash lies across the mark, with the gap the slider's thumb has: the same bar, wider and shorter, drawn first in
//!   the color behind the mark so the slash does not run into it.
//!
//! The slash is the one RFC-150's controls draw ([`MarkGlyph::Slash`]): at 1/1.3 of a 1.25 em square, whole, and **cut out of any
//! fill in the page's color** ([`slash_colors`]).
//!
//! **Not for applications:** public because `snora` (`snora::Control`) and `snora-widgets` (the design buttons and chips) build it.

use std::rc::Rc;

use iced::widget::{Stack, container, row, space};
use iced::{Alignment, Color, Element, Length, Theme, widget::button};

use crate::em::{EmBox, MarkGlyph};
use crate::mirror::MirroredRow;

/// The square the slash sits in, in ems of the label's size (RFC-150: one size on every control). Read only through [`slash_room`].
const SQUARE: f32 = 1.25;
/// Between a room and the label, on each side (what Unit 0 measured). Read only through [`slash_room`].
const GAP: f32 = 2.0;

/// **The room a control keeps for the slash, on one side of its content** (RFC-151 R-3): the slash's square and the gap between
/// the square and the content. See [`slash_room`].
///
/// **Not for applications:** public because `snora-widgets` (the design buttons and chips, and the text input) read it, and
/// `SlashFace` reads it in this crate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlashRoom {
    /// The side of the square the slash sits in, in pixels: 1.25 times the text size.
    pub square: f32,
    /// The gap between the square and the content, in pixels. It does **not** grow with the text size: 2 px at every size.
    pub gap: f32,
}

impl SlashRoom {
    /// What one side takes in all: [`square`](Self::square) plus [`gap`](Self::gap). A control with words has this on each side of
    /// its content, in every state.
    #[must_use]
    pub fn total(self) -> f32 {
        self.square + self.gap
    }
}

/// **The slash's room, once** (RFC-151 R-3): for text of `text_size` pixels, a square of 1.25 times that and a 2 px gap. Every
/// control that keeps room for the slash, the button and the chip through [`SlashFace`] and the text input beside them, takes the
/// numbers from here, so that a field and a button are the same width of room at the same text size.
///
/// `text_size` of `1.0` gives the square in **ems** (`1.25`), for a layout that does not know the text size and scales with it
/// (an [`EmBox`]); the gap is 2 px either way.
///
/// **Not for applications:** public because `snora-widgets`' text input lays out the room for the slash from it, and
/// `SlashFace` (this crate) lays out the button's and the chip's from it.
#[must_use]
pub fn slash_room(text_size: f32) -> SlashRoom {
    SlashRoom {
        square: text_size * SQUARE,
        gap: GAP,
    }
}

type Ink<'a> = Rc<dyn Fn(&Theme) -> Color + 'a>;

/// How a control says it cannot be used: the room for the slash, or the slash across a mark. See the [module](self).
///
/// **Not for applications.**
#[derive(Clone)]
pub struct SlashFace<'a> {
    /// The label's size in pixels, where the path has one (the design path); `None` is the host's text size.
    size: Option<f32>,
    /// The start edge is on the right (right-to-left).
    mirrored: bool,
    /// The content is a mark alone: no room, and the slash across it.
    alone: bool,
    /// The slash's color, for a theme.
    ink: Ink<'a>,
    /// The color behind the mark, for a theme: the gap's, under the slash, across a mark alone.
    ground: Ink<'a>,
}

/// The slash's color and the color behind it, from the style a **disabled** control is drawn in.
///
/// * **A fill** (a selected chip keeps a muted one): the slash is **cut out of it**, in `page`; the ground is the fill.
/// * **No fill, an edge:** the slash is the edge's color; the ground is `page`.
/// * **Neither** (a ghost): the slash is the label's color; the ground is `page`.
///
/// `page` is what the control sits on.
///
/// **Not for applications:** public because `snora` (its `Control`) and `snora-widgets` (the design buttons and chips) both
/// call it, from two crates, to draw the same slash.
#[must_use]
pub fn slash_colors(style: &button::Style, page: Color) -> (Color, Color) {
    let fill = match style.background {
        Some(iced::Background::Color(c)) if c.a > 0.0 => Some(c),
        _ => None,
    };
    match fill {
        Some(fill) => (page, fill),
        None if style.border.width > 0.0 && style.border.color.a > 0.0 => {
            (style.border.color, page)
        }
        None => (style.text_color, page),
    }
}

impl<'a> SlashFace<'a> {
    /// A face whose slash is `ink` and whose gap, across a mark alone, is `ground`, for a theme.
    pub fn new(ink: impl Fn(&Theme) -> Color + 'a, ground: impl Fn(&Theme) -> Color + 'a) -> Self {
        Self {
            size: None,
            mirrored: false,
            alone: false,
            ink: Rc::new(ink),
            ground: Rc::new(ground),
        }
    }

    /// The label's size in pixels, on a path that has one. Unset, the room and the slash follow the host's text size.
    #[must_use]
    pub fn label_size(mut self, size: f32) -> Self {
        self.size = crate::sound::size(size);
        self
    }

    /// The start edge is on the right: the slash's room mirrors, and the label stays centered.
    #[must_use]
    pub fn mirrored(mut self, mirrored: bool) -> Self {
        self.mirrored = mirrored;
        self
    }

    /// The content is **a mark alone**: it keeps its own size, takes no room, and, while disabled, has the slash across it.
    #[must_use]
    pub fn mark_alone(mut self) -> Self {
        self.alone = true;
        self
    }

    /// One square at the slash's size, around `inner` filling it.
    fn square<Message: 'a>(&self, inner: Element<'a, Message>) -> Element<'a, Message> {
        let inner = container(inner)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill);
        match self.size {
            Some(px) => container(inner)
                .width(Length::Fixed(slash_room(px).square))
                .height(Length::Fixed(slash_room(px).square))
                .into(),
            None => EmBox::new(inner, slash_room(1.0).square).into(),
        }
    }

    /// One of the slash's glyphs filling its box, in the color `color` gives.
    fn layer<Message: 'a>(&self, glyph: MarkGlyph, color: Ink<'a>) -> Element<'a, Message> {
        container(glyph.element(
            slash_room(1.0).square / 1.3,
            self.size.map(|px| slash_room(px).square / 1.3),
            None,
        ))
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(move |theme: &Theme| container::Style {
            text_color: Some(color(theme)),
            ..container::Style::default()
        })
        .into()
    }

    /// `content` in this face: with its room (and, `disabled`, the slash in it), or with the slash across it.
    ///
    /// **The tree has the same shape whether or not the control is disabled** where it holds words, so a state change moves
    /// nothing and loses no widget state.
    pub(crate) fn apply<Message: 'a>(
        self,
        content: Element<'a, Message>,
        disabled: bool,
    ) -> Element<'a, Message> {
        if self.alone {
            if !disabled {
                return content;
            }
            return Stack::new()
                .push(content)
                .push(self.layer(MarkGlyph::SlashGap, self.ground.clone()))
                .push(self.layer(MarkGlyph::Slash, self.ink.clone()))
                .into();
        }
        let start: Element<'a, Message> = if disabled {
            self.square(self.layer(MarkGlyph::Slash, self.ink.clone()))
        } else {
            self.square(space().into())
        };
        let end: Element<'a, Message> = self.square(space().into());
        let gap =
            || -> Element<'a, Message> { space().width(Length::Fixed(slash_room(1.0).gap)).into() };
        let words = row![start, gap(), content, gap(), end]
            .spacing(0.0)
            .align_y(Alignment::Center);
        MirroredRow::new(words, self.mirrored).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The room is 1.25 text sizes plus 2 px (the numbers Unit 0 measured), written as literals here and not read from the
    /// constants, so that changing either fails; and the gap does not grow with the text.
    #[test]
    fn the_room_is_a_1_25_em_square_and_a_2_px_gap() {
        assert_eq!(
            slash_room(16.0),
            SlashRoom {
                square: 20.0,
                gap: 2.0
            }
        );
        assert_eq!(
            slash_room(32.0),
            SlashRoom {
                square: 40.0,
                gap: 2.0
            }
        );
        assert_eq!(slash_room(16.0).total(), 22.0);
        assert_eq!(slash_room(1.0).square, 1.25, "one em");
        assert_eq!(
            slash_room(1.0).gap,
            slash_room(40.0).gap,
            "the gap is in pixels"
        );
    }
}
