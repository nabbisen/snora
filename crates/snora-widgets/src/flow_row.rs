//! [`FlowRow`]: **the one row of snora that continues on a further line when its children do not fit** (RFC-158 R-2, A-1).
//!
//! > **A name never takes the room of what comes after it, and a name is broken only when it is wider than a whole line.**
//!
//! An iced `Row` gives each child what the ones before it left, so a long title takes all of it and the menus and end controls
//! after it are laid out in no room at all. iced's `Row::wrap` gives every child the whole line to ask for and starts a further
//! line when the next does not fit; but it takes a `Length::Fill` child whole (a line each), so a filler that pushes a last control
//! to the far edge cannot be in it, and it mirrors only as a block.
//!
//! So this lays out like `Row::wrap`, one line at a time: each child is asked for its size in a whole line, placed from the start
//! edge, and the one that does not fit starts the next line. The header, the breadcrumb and the tab bar are built on it (a
//! horizontal radio group, which has no filler, uses `Row::wrap`), and `LogicalRow` has no `wrapping` of its own.
//!
//! - **Where everything fits on one line** the children are where a row with a filler put them: from the start edge, at the gaps
//!   they were given, and the last one (when [`pin_last`](FlowRow::pin_last)) at the end edge. A bar that fits has the pixels it had.
//! - **Each line starts at the start edge** (the right edge under right to left), and the children stay in the order of the tree, so
//!   Tab goes line by line, start to end, and a change of direction keeps every child's state.
//! - **The last child, when `pin_last`, is at the end edge of the row**, on the line it lands on.
//! - **As wide as the room it is given**, so a last child can sit at the end edge.

use iced::{Alignment, Element, Length, Point, Rectangle, Size, Theme, Vector};
use iced_core::layout::{self, Layout};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{Clipboard, Event, Shell, Widget, mouse, overlay, renderer};

#[derive(Clone, Copy)]
struct Slot {
    gap: Option<f32>,
    indent: f32,
}

/// `children`, in a row that continues on further lines.
pub(crate) struct FlowRow<'a, Message> {
    children: Vec<Element<'a, Message>>,
    /// Per child: the gap before it when it follows another on the same line (`None`: the row's `spacing`), and how far in from the
    /// start edge it begins when it starts a later line.
    slots: Vec<Slot>,
    spacing: f32,
    line_gap: f32,
    align: Alignment,
    mirrored: bool,
    pin_last: bool,
}

impl<'a, Message> FlowRow<'a, Message> {
    /// An empty row: `spacing` between children on a line, `line_gap` between lines.
    pub(crate) fn new(spacing: f32, line_gap: f32) -> Self {
        Self {
            children: Vec::new(),
            slots: Vec::new(),
            spacing,
            line_gap,
            align: Alignment::Start,
            mirrored: false,
            pin_last: false,
        }
    }

    /// Adds a child after the ones already there.
    #[must_use]
    pub(crate) fn push(mut self, child: impl Into<Element<'a, Message>>) -> Self {
        self.children.push(child.into());
        self.slots.push(Slot {
            gap: None,
            indent: 0.0,
        });
        self
    }

    /// Adds a child that, when it starts a **further** line, begins `indent` in from the start edge (the first line is not indented:
    /// a row that fits keeps its pixels). It is how a plain text lines up with the words of the buttons above it, which have
    /// padding the text has not.
    #[must_use]
    pub(crate) fn push_indented(
        mut self,
        indent: f32,
        child: impl Into<Element<'a, Message>>,
    ) -> Self {
        self.children.push(child.into());
        self.slots.push(Slot { gap: None, indent });
        self
    }

    /// Adds a child with `gap` before it when it follows another on the same line.
    #[must_use]
    pub(crate) fn push_after(mut self, gap: f32, child: impl Into<Element<'a, Message>>) -> Self {
        self.children.push(child.into());
        self.slots.push(Slot {
            gap: Some(gap),
            indent: 0.0,
        });
        self
    }

    /// The children of a line are aligned vertically by `align`.
    #[must_use]
    pub(crate) fn align_y(mut self, align: Alignment) -> Self {
        self.align = align;
        self
    }

    /// Places each line from the right edge (right-to-left): the order in the tree is unchanged.
    #[must_use]
    pub(crate) fn mirrored(mut self, mirrored: bool) -> Self {
        self.mirrored = mirrored;
        self
    }

    /// The last child is at the end edge of the row, on the line it lands on.
    #[must_use]
    pub(crate) fn pin_last(mut self) -> Self {
        self.pin_last = true;
        self
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for FlowRow<'_, Message> {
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
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let limits = limits.width(Length::Fill).height(Length::Shrink);
        let max = limits.max();
        let line_width = max.width;
        let loose = layout::Limits::new(Size::ZERO, Size::new(line_width, max.height));

        let mut nodes: Vec<layout::Node> = self
            .children
            .iter_mut()
            .zip(&mut tree.children)
            .map(|(child, state)| child.as_widget_mut().layout(state, renderer, &loose))
            .collect();

        // Lines: the child that does not fit starts the next line, as `Row::wrap` does. A child that begins a further line with an
        // indent is laid out again in the room the indent leaves.
        let mut lines: Vec<Vec<usize>> = vec![Vec::new()];
        let mut x = 0.0_f32;
        let mut xs = vec![0.0_f32; nodes.len()];
        for i in 0..nodes.len() {
            let w = nodes[i].bounds().width;
            let slot = self.slots[i];
            let gap = slot.gap.unwrap_or(self.spacing);
            let line = lines.last_mut().expect("there is a line");
            let at = if line.is_empty() { 0.0 } else { x + gap };
            if !line.is_empty() && at + w > line_width + 0.01 {
                let mut start = 0.0;
                if slot.indent > 0.0 {
                    let room = Size::new((line_width - slot.indent).max(0.0), max.height);
                    nodes[i] = self.children[i].as_widget_mut().layout(
                        &mut tree.children[i],
                        renderer,
                        &layout::Limits::new(Size::ZERO, room),
                    );
                    start = slot.indent;
                }
                lines.push(vec![i]);
                xs[i] = start;
                x = start + nodes[i].bounds().width;
            } else {
                line.push(i);
                xs[i] = at;
                x = at + w;
            }
        }

        // The width the row ends up with: the room, or (no bound) the widest line.
        let widest_line = nodes
            .iter()
            .zip(&xs)
            .map(|(node, x)| x + node.bounds().width)
            .fold(0.0_f32, f32::max);
        let width = if line_width.is_finite() {
            line_width
        } else {
            widest_line
        };

        // The last child at the end edge of the row, on the line it lands on.
        if self.pin_last && !nodes.is_empty() {
            let last = nodes.len() - 1;
            let w = nodes[last].bounds().width;
            xs[last] = xs[last].max(width - w);
        }

        // Heights.
        let mut placed: Vec<layout::Node> = Vec::with_capacity(nodes.len());
        let mut nodes: Vec<Option<layout::Node>> = nodes.into_iter().map(Some).collect();
        let mut y = 0.0_f32;
        for line in &lines {
            if line.is_empty() {
                continue;
            }
            let height = line
                .iter()
                .map(|i| nodes[*i].as_ref().map_or(0.0, |n| n.bounds().height))
                .fold(0.0_f32, f32::max);
            for i in line {
                let node = nodes[*i].take().expect("a child is placed once");
                let h = node.bounds().height;
                let dy = match self.align {
                    Alignment::Start => 0.0,
                    Alignment::Center => (height - h) / 2.0,
                    Alignment::End => height - h,
                };
                placed.push(node.move_to(Point::new(xs[*i], y + dy)));
            }
            y += height + self.line_gap;
        }
        let total_height = (y - self.line_gap).max(0.0);

        if self.mirrored {
            placed = placed
                .into_iter()
                .map(|n| {
                    let b = n.bounds();
                    n.move_to(Point::new(width - b.x - b.width, b.y))
                })
                .collect();
        }

        let size = limits.resolve(Length::Fill, Length::Shrink, Size::new(width, total_height));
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

impl<'a, Message: 'a> From<FlowRow<'a, Message>> for Element<'a, Message> {
    fn from(row: FlowRow<'a, Message>) -> Self {
        Element::new(row)
    }
}
