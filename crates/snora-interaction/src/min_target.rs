//! A pointer target that is **not** a focus target, grown to the control floor (0.68, orbok 2026-11-30).
//!
//! # Why it exists
//!
//! [`Control`](crate::Control) reaches the floor (`max(24 px, 1.5 x its text, the minimum-target token)`) by growing its own box, and
//! it is a focus stop. A **radio group** is one focus stop, with the arrow keys moving inside it, so each of its options is a
//! pointer target that is not a focus target: a `mouse_area` around the option's dot and label. Each option was that content plus
//! 6 px above and below, 30.2 px tall at the default text, and the group reached the token as a whole while no option did.
//!
//! This widget puts the same floor around such content. The floor is computed by the function [`Control`](crate::Control) calls,
//! not a copy of it, so the two cannot drift apart. Wrap the content in it and the wrapper in the `mouse_area`: the area is the
//! size of what it holds.
//!
//! # Where the content sits
//!
//! The box grows **around** the content, which is laid out at its natural size, and the growth is split as `Control` splits it
//! in height (half above, half below). **In width it is not split**: an option hugs the start edge of its group (the dots of a
//! column of options line up), so a short label that is made wider than itself gets the room at the end, and [`MinTarget::align_x`]
//! says which end that is in a right-to-left group.
//!
//! Its content is not interactive: put the interactive widget around it, as the radio option does.

use iced::alignment::Horizontal;
use iced::{Element, Length, Pixels, Rectangle, Size, Theme};
use iced_core::layout::{self, Layout, Limits};
use iced_core::renderer;
use iced_core::text::Renderer as _;
use iced_core::widget::{Operation, Tree};
use iced_core::{Point, Widget, mouse};

use crate::control::target_floor;

/// `content`, grown at layout to the control floor: 24 px, 1.5 times its text, and the token, whichever is largest.
///
/// **Not for applications:** public because `snora-widgets`' form controls build it.
pub struct MinTarget<'a, Message> {
    content: Element<'a, Message>,
    min_target: f32,
    text_size: Option<Pixels>,
    align_x: Horizontal,
}

impl<'a, Message> MinTarget<'a, Message> {
    /// `content`, grown to at least `min_target` (the `Tokens::targets.min`; `0.0` where there is no token: the 24 px and the
    /// 1.5 x text still apply).
    pub fn new(content: impl Into<Element<'a, Message>>, min_target: f32) -> Self {
        Self {
            content: content.into(),
            min_target,
            text_size: None,
            align_x: Horizontal::Left,
        }
    }

    /// The size of the text the content carries, when the caller set one (the design path), so the `1.5 x text` term is measured
    /// against the text actually on it. Unset, the host's `default_text_size`, which only layout can read.
    #[must_use]
    pub fn text_size(mut self, size: impl Into<Pixels>) -> Self {
        self.text_size = Some(size.into());
        self
    }

    /// Where the content sits in width when the box is wider than it: `Left` (the default) keeps it at the left edge,
    /// `Right` at the right edge (a right-to-left group), `Center` splits the room.
    #[must_use]
    pub fn align_x(mut self, align_x: Horizontal) -> Self {
        self.align_x = align_x;
        self
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for MinTarget<'_, Message> {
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
        limits: &Limits,
    ) -> layout::Node {
        let content = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        // Built from the bounds: `scripts/check-literal-sizes.sh` reads a zero-argument accessor of the other name as a text size.
        let bounds = content.bounds();
        let natural = Size::new(bounds.width, bounds.height);
        let text = self.text_size.unwrap_or_else(|| renderer.default_size());
        let floor = target_floor(text, self.min_target);
        // Resolved inside the limits, as `Control::layout` does: a floor is a floor where there is room, and in a room narrower than
        // it (a narrow pane, a very large token) the box is the room and not wider than its parent allows (RFC-105).
        let size = limits.min_width(floor).min_height(floor).resolve(
            Length::Shrink,
            Length::Shrink,
            natural,
        );
        let room = (
            (size.width - natural.width).max(0.0),
            (size.height - natural.height).max(0.0),
        );
        let x = match self.align_x {
            Horizontal::Left => 0.0,
            Horizontal::Center => room.0 / 2.0,
            Horizontal::Right => room.0,
        };
        layout::Node::with_children(size, vec![content.move_to(Point::new(x, room.1 / 2.0))])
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

impl<'a, Message: 'a> From<MinTarget<'a, Message>> for Element<'a, Message> {
    fn from(target: MinTarget<'a, Message>) -> Self {
        Element::new(target)
    }
}

#[cfg(test)]
mod tests;
