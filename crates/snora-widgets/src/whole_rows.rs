//! `WholeRows` and `StartPinned`: **an open list's item is the whole row** (RFC-162 R-1). Private to this crate: an application
//! reaches the rows through `select` and the menus, and names neither.
//!
//! # The problem
//!
//! In an open list each item was as wide as its own label, and the card as wide as the longest, so beside a short label there
//! was no item: a click there reached the page, or closed the list. Making the rows `Length::Fill` would make the card as wide
//! as the window, because in iced a child that fills makes its column fill, and a `Column` that is told to shrink again gives
//! its fill children the room of the **widest shrink child** only, and with no shrink child that is none.
//!
//! # What this does
//!
//! `WholeRows` lays every row out as it is (its natural width), takes the widest, and lays out again the ones that are
//! narrower with that width as their minimum. **The card's size is the widest row's, as before, and no label moves in the
//! first pass**; the rows are stacked with no space between them, as the column was. `StartPinned` is what keeps a label where it
//! was in a row that has grown: it places its content against the side it is told (the left, or the right under RTL, where the start
//! edge is) of the room it is given, and is as big as the content when it is given none.
//!
//! The radio group's options do something like it with [`snora_interaction::MinTarget`], and that could not be used: it floors the
//! content's **height** too (24 px, 1.5 times the text), which would make the rows taller than they are.

use iced::alignment::Horizontal;
use iced::{Element, Length, Point, Rectangle, Size, Theme, Vector};
use iced_core::layout::{self, Layout};
use iced_core::widget::{Operation, Tree};
use iced_core::{Clipboard, Event, Shell, Widget, mouse, overlay, renderer};

/// Rows stacked top to bottom, each as wide as the widest.
pub(crate) struct WholeRows<'a, Message> {
    rows: Vec<Element<'a, Message>>,
}

impl<'a, Message> WholeRows<'a, Message> {
    /// The rows, in order.
    pub(crate) fn new(rows: Vec<Element<'a, Message>>) -> Self {
        Self { rows }
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for WholeRows<'_, Message> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn children(&self) -> Vec<Tree> {
        self.rows.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.rows);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let max = limits.max();
        // Pass 1: as each row is, and the widest.
        let mut nodes: Vec<layout::Node> = Vec::with_capacity(self.rows.len());
        let mut width = 0.0_f32;
        for (row, tree) in self.rows.iter_mut().zip(&mut tree.children) {
            let node =
                row.as_widget_mut()
                    .layout(tree, renderer, &layout::Limits::new(Size::ZERO, max));
            width = width.max(node.size().width);
            nodes.push(node);
        }
        // Pass 2: the narrower rows again, as wide as the widest.
        let mut y = 0.0_f32;
        let mut placed = Vec::with_capacity(nodes.len());
        for ((row, tree), node) in self.rows.iter_mut().zip(&mut tree.children).zip(nodes) {
            let node = if node.bounds().width + 0.01 < width {
                row.as_widget_mut().layout(
                    tree,
                    renderer,
                    &layout::Limits::new(Size::new(width, 0.0), Size::new(width, max.height)),
                )
            } else {
                node
            };
            let height = node.bounds().height;
            placed.push(node.move_to(Point::new(0.0, y)));
            y += height;
        }
        // **Clamped to the room, as a column's is:** a list taller than its room is laid out shorter than it asks, which is how a
        // scroll area around it (`scrolling_layer`) knows that it has to scroll.
        let size = limits.resolve(Length::Shrink, Length::Shrink, Size::new(width, y));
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
            self.rows
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
                .for_each(|((row, tree), layout)| {
                    row.as_widget_mut()
                        .operate(tree, layout, renderer, operation);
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
        for ((row, tree), layout) in self
            .rows
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
        {
            row.as_widget_mut().update(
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
        self.rows
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .map(|((row, tree), layout)| {
                row.as_widget()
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
        for ((row, tree), layout) in self.rows.iter().zip(&tree.children).zip(layout.children()) {
            if layout.bounds().intersects(viewport) {
                row.as_widget()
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
            &mut self.rows,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message: 'a> From<WholeRows<'a, Message>> for Element<'a, Message> {
    fn from(rows: WholeRows<'a, Message>) -> Self {
        Element::new(rows)
    }
}

/// `content` against the left or the right of the room it is given, as big as itself when it is given none.
pub(crate) struct StartPinned<'a, Message> {
    content: Element<'a, Message>,
    side: Horizontal,
}

impl<'a, Message> StartPinned<'a, Message> {
    /// `side`: the side the content stands on, **the one the start edge is on** (the left, or the right under RTL).
    pub(crate) fn new(content: impl Into<Element<'a, Message>>, side: Horizontal) -> Self {
        Self {
            content: content.into(),
            side,
        }
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for StartPinned<'_, Message> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let node =
            self.content
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &limits.loose());
        let size = limits.resolve(Length::Shrink, Length::Shrink, node.size());
        let x = match self.side {
            Horizontal::Right => (size.width - node.bounds().width).max(0.0),
            Horizontal::Left | Horizontal::Center => 0.0,
        };
        layout::Node::with_children(size, vec![node.move_to(Point::new(x, 0.0))])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(child) = layout.children().next() {
            self.content
                .as_widget_mut()
                .operate(&mut tree.children[0], child, renderer, operation);
        }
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
        if let Some(child) = layout.children().next() {
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                child,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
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
        layout
            .children()
            .next()
            .map_or_else(Default::default, |child| {
                self.content.as_widget().mouse_interaction(
                    &tree.children[0],
                    child,
                    cursor,
                    viewport,
                    renderer,
                )
            })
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
        if let Some(child) = layout.children().next() {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                child,
                cursor,
                viewport,
            );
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
        let child = layout.children().next()?;
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            child,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message: 'a> From<StartPinned<'a, Message>> for Element<'a, Message> {
    fn from(pinned: StartPinned<'a, Message>) -> Self {
        Element::new(pinned)
    }
}
