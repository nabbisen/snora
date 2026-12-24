//! [`NoticeRow`]: a notice's message with its buttons beside it, **or below it** (RFC-158 A-1, A-2).
//!
//! > **A name never takes the room of what comes after it, and what comes after it never takes the room of the name.**
//!
//! A notice's action and dismiss buttons were laid out first, at their own size, and the message took what was left. At 200 % text in
//! a 480 px window, with the action "Open the settings page", that was 1 px: the message was a column of single letters.
//!
//! **Beside, or below: the buttons go below the message when either**
//!
//! 1. **a word of the message would be broken beside them:** the message is laid out the way the shaper lays it out between words
//!    (`Wrapping::Word`) in the room the buttons leave, and if a word is wider than that room it would be broken inside itself. A word
//!    wider than the whole line is broken below too, but then it has the whole line, and is broken less often; or
//! 2. **the notice is then shorter:** beside, a message that wraps in a narrow column and buttons that wrap in a narrow column can
//!    be taller than the message under the buttons. A wider window must never make a notice taller, so when the notice is
//!    shorter below, the buttons go below; when it is equally tall they stay beside, as they always were.
//!
//! **Where they stay beside it lays out as the row it replaces did, with the same sizes and positions.** Where they go below, the
//! message has the whole line, and the buttons follow it at the end edge.
//!
//! **The words are the shaper's own** (1): a rule that split the text at white space would take a Japanese sentence, which has no
//! spaces but breaks anywhere, for one word and send its buttons below at every width. **Thai has no spaces and no break
//! opportunity the shaper reports between its words, so a Thai message takes the whole of it for one word, and its buttons may
//! go below sooner than they need to.** That is the limit, and it errs toward showing everything.
//!
//! Not for applications: the notice builds it.

use iced::{Element, Length, Pixels, Point, Rectangle, Size, Theme, Vector, alignment};
use iced_core::layout::{self, Layout};
use iced_core::text::{self, LineHeight, Paragraph as _, Renderer as _, Shaping, Wrapping};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{Clipboard, Event, Shell, Widget, mouse, overlay, renderer};

/// `[message, buttons]`: the order in the tree, whichever way they are placed.
pub(super) struct NoticeRow<'a, Message> {
    children: Vec<Element<'a, Message>>,
    /// What the message draws, each text with the size it is drawn at.
    texts: Vec<(String, f32)>,
    /// The width the message needs besides its text: its padding either side and the mark with its gap.
    reserve: f32,
    mirrored: bool,
}

impl<'a, Message> NoticeRow<'a, Message> {
    /// A message and its buttons. `texts` are the texts the message draws, each with the size it draws it at, and `reserve` is the
    /// width it needs besides them (its padding, and the tone's mark with its gap).
    pub(super) fn new(
        message: impl Into<Element<'a, Message>>,
        buttons: impl Into<Element<'a, Message>>,
        texts: Vec<(String, f32)>,
        reserve: f32,
    ) -> Self {
        Self {
            children: vec![message.into(), buttons.into()],
            texts,
            reserve,
            mirrored: false,
        }
    }

    /// Places the message from the right edge (right-to-left): the order in the tree is unchanged.
    #[must_use]
    pub(super) fn mirrored(mut self, mirrored: bool) -> Self {
        self.mirrored = mirrored;
        self
    }

    /// Whether a word of the message is wider than `width`, so that it would be broken inside itself: the texts laid out between
    /// words, at the size, in the font and at the line height they are drawn with.
    fn breaks_a_word(&self, renderer: &iced::Renderer, width: f32) -> bool {
        if width <= 0.0 {
            return true;
        }
        self.texts.iter().any(|(content, size)| {
            let paragraph = <iced::Renderer as text::Renderer>::Paragraph::with_text(text::Text {
                content: content.as_str(),
                bounds: Size::new(width, f32::INFINITY),
                size: Pixels(*size),
                line_height: LineHeight::default(),
                font: renderer.default_font(),
                align_x: text::Alignment::Default,
                align_y: alignment::Vertical::Top,
                shaping: Shaping::default(),
                wrapping: Wrapping::Word,
            });
            paragraph.min_bounds().width > width
        })
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for NoticeRow<'_, Message> {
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
        let room = max.width;
        let whole_line = layout::Limits::new(Size::ZERO, Size::new(room, max.height));

        let buttons =
            self.children[1]
                .as_widget_mut()
                .layout(&mut tree.children[1], renderer, &whole_line);
        let buttons_width = buttons.bounds().width;
        let beside_room = (room - buttons_width).max(0.0);
        let beside_limits = layout::Limits::new(Size::ZERO, Size::new(beside_room, max.height));

        let beside = if !room.is_finite() {
            true
        } else if self.breaks_a_word(renderer, beside_room - self.reserve) {
            // (1) a word would be broken beside the buttons.
            false
        } else {
            // (2) the notice is no taller beside than below.
            let mut height_of = |at: &layout::Limits| {
                self.children[0]
                    .as_widget_mut()
                    .layout(&mut tree.children[0], renderer, at)
                    .bounds()
                    .height
            };
            let height_beside = height_of(&beside_limits).max(buttons.bounds().height);
            let height_below = height_of(&whole_line) + buttons.bounds().height;
            height_beside <= height_below + 0.01
        };

        // The message is laid out last in the way it is placed, because the text it holds keeps the shape of the last layout it was
        // given, and that is what is drawn.
        let message = self.children[0].as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            if beside { &beside_limits } else { &whole_line },
        );
        let (message_at, buttons_at, width, height);
        if beside {
            // As the row it replaces: the message takes what the buttons leave, from the start edge, and they follow it.
            let w = message.bounds().width;
            message_at = Point::new(0.0, 0.0);
            buttons_at = Point::new(w, 0.0);
            width = w + buttons_width;
            height = message.bounds().height.max(buttons.bounds().height);
        } else {
            // Below: the message has the whole line, and the buttons follow it, at the end edge.
            let w = message.bounds().width.max(buttons_width);
            message_at = Point::new(0.0, 0.0);
            buttons_at = Point::new((room - buttons_width).max(0.0), message.bounds().height);
            width = if room.is_finite() { room } else { w };
            height = message.bounds().height + buttons.bounds().height;
        }

        let reflect = |at: Point, w: f32| {
            if self.mirrored {
                Point::new(width - at.x - w, at.y)
            } else {
                at
            }
        };
        let (message_width, buttons_width) = (message.bounds().width, buttons_width);
        let nodes = vec![
            message.move_to(reflect(message_at, message_width)),
            buttons.move_to(reflect(buttons_at, buttons_width)),
        ];
        let size = limits.resolve(Length::Fill, Length::Shrink, Size::new(width, height));
        layout::Node::with_children(size, nodes)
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

impl<'a, Message: 'a> From<NoticeRow<'a, Message>> for Element<'a, Message> {
    fn from(row: NoticeRow<'a, Message>) -> Self {
        Element::new(row)
    }
}
