//! [`YieldingRow`]: a row whose **first child yields** to the others (0.68, finding 5; aaai, 2026-12-02).
//!
//! > **A control's fixed parts (a chevron, a ×) keep their width. Its text takes what is left and wraps. The control grows
//! > to hold the wrapped text.**
//!
//! An iced `Row` measures its children in order, each against what the ones before it left. A label that comes first and is wider
//! than the room takes all of it, and the chevron or × after it is laid out in no room at all: 0 px, on both paths. A row cannot
//! be told the other way round by giving the label `Length::Fill`, since a row takes the `Fill` of a child pushed into it, and a
//! select or a chip that was `Shrink` would start filling its parent.
//!
//! So this lays the children **after the first** out first, at their own size, and then the first in what is left:
//! - **Its own size is `Shrink`, as before:** the width is the children's, up to the room the parent gave, and the height is
//!   the tallest. A control at its natural width is laid out exactly as the iced row laid it out (the same sizes, the same
//!   positions), so a frame at natural width is unchanged.
//! - **The gaps give way before a fixed part leaves the row:** when the first child has no room left, the spacing shrinks so that
//!   the others still lie inside the room. The fixed parts themselves never shrink.
//! - **The first child is not given less than its own width unless the room is less:** it is laid out with the room as
//!   its maximum width, so a `Shrink` text wraps there and grows taller, and the row grows with it.
//! - **The order is the order of the tree.** Only the layout differs: Tab, the operations and the events visit the children
//!   in the order they were pushed, as the iced row visits them.
//!
//! Like the rest of this crate it is not for applications: `snora-widgets`' `LogicalRow` is its public face
//! (`first_yields`), and wraps it in a [`MirroredRow`](crate::MirroredRow) for a right-to-left window.

use iced::{Alignment, Element, Length, Point, Rectangle, Size, Theme, Vector};
use iced_core::layout::{self, Layout};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{Clipboard, Event, Shell, Widget, mouse, overlay, renderer};

/// A row of `children`, left to right, whose first child takes what the others leave.
///
/// **Not for applications:** public because `snora-widgets`' directional rows build it.
pub struct YieldingRow<'a, Message> {
    children: Vec<Element<'a, Message>>,
    spacing: f32,
    align: Alignment,
}

impl<'a, Message> YieldingRow<'a, Message> {
    /// `children`, `spacing` apart and aligned vertically by `align`; the first yields.
    pub fn new(children: Vec<Element<'a, Message>>, spacing: f32, align: Alignment) -> Self {
        Self {
            children,
            spacing,
            align,
        }
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for YieldingRow<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::stateless()
    }

    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let limits = limits.width(Length::Shrink).height(Length::Shrink);
        let max = limits.max();
        let loose = limits.loose();
        let count = self.children.len();
        let mut nodes: Vec<Option<layout::Node>> = (0..count).map(|_| None).collect();

        // The children after the first, at their own size, first.
        let mut rest = 0.0;
        for i in 1..count {
            let node =
                self.children[i]
                    .as_widget_mut()
                    .layout(&mut tree.children[i], renderer, &loose);
            rest += node.bounds().width;
            nodes[i] = Some(node);
        }

        // The gaps give way last-but-one: the first child takes what the others and the gaps leave; when it has nothing left,
        // the gaps shrink so that the fixed parts still lie inside the row (a mark never leaves its control because of a gap).
        // The fixed parts themselves never shrink: if they alone are wider than the room they overflow it, and that is all.
        let gaps = count.saturating_sub(1) as f32;
        let room = (max.width - rest).max(0.0);
        let spacing = if gaps > 0.0 && room < self.spacing * gaps {
            room / gaps
        } else {
            self.spacing
        };

        // Then the first, in what is left.
        if count > 0 {
            let first_room = (room - spacing * gaps).max(0.0);
            let first = layout::Limits::new(Size::ZERO, Size::new(first_room, max.height));
            nodes[0] = Some(self.children[0].as_widget_mut().layout(
                &mut tree.children[0],
                renderer,
                &first,
            ));
        }

        let height = nodes
            .iter()
            .flatten()
            .map(|n| n.bounds().height)
            .fold(0.0_f32, f32::max);
        let mut x = 0.0;
        let placed = nodes
            .into_iter()
            .flatten()
            .map(|node| {
                let (w, h) = (node.bounds().width, node.bounds().height);
                let y = match self.align {
                    Alignment::Start => 0.0,
                    Alignment::Center => (height - h) / 2.0,
                    Alignment::End => height - h,
                };
                let placed = node.move_to(Point::new(x, y));
                x += w + spacing;
                placed
            })
            .collect::<Vec<_>>();
        let width = if count == 0 { 0.0 } else { x - spacing };

        let size = limits.resolve(Length::Shrink, Length::Shrink, Size::new(width, height));
        layout::Node::with_children(size, placed)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            self.children
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
                .for_each(|((child, state), layout)| {
                    child
                        .as_widget_mut()
                        .operate(state, layout, renderer, operation);
                });
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        for ((child, tree), layout) in self
            .children
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
        {
            child.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.children
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .map(|((child, tree), layout)| {
                child
                    .as_widget()
                    .mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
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
        // As the iced row draws: the row's own bounds gate it, each child is drawn against the same viewport.
        if layout.bounds().intersection(viewport).is_some() {
            for ((child, tree), layout) in self
                .children
                .iter()
                .zip(&tree.children)
                .zip(layout.children())
                .filter(|(_, layout)| layout.bounds().intersects(viewport))
            {
                child
                    .as_widget()
                    .draw(tree, renderer, theme, style, layout, cursor, viewport);
            }
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        overlay::from_children(
            &mut self.children,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message: 'a> From<YieldingRow<'a, Message>> for Element<'a, Message> {
    fn from(row: YieldingRow<'a, Message>) -> Self {
        Element::new(row)
    }
}
