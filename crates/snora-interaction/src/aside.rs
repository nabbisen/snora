//! What the toast stack stands aside from (RFC-160 R-3): [`Watch`] sits around every layer beneath the toasts and tells a [`ControlSeen`] where
//! the control the keyboard is on is, **as a reader sees it** (the scroll areas and the window cut it). The stack reads it when it is
//! laid out. `Watch` changes nothing else: it hands every call to its content.
//!
//! **The place is kept in the widget's state** (Unit 0, 2.4): [`ControlSeen`] is a mailbox the view makes anew each time it is built, and a
//! mailbox that began empty would send the stack home for a frame after every rebuild. `Watch` keeps the place in its own state, and
//! fills each new mailbox from it before the layout runs.
//!
//! **Not for applications:** public because `snora`'s render builds it.

use std::cell::Cell;
use std::rc::Rc;

use iced::{Element, Length, Point, Rectangle, Size, Theme, Vector};
use iced_core::layout::{self, Layout};
use iced_core::widget::operation::{Focusable, Scrollable};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{Clipboard, Event, Shell, Widget, mouse, overlay, renderer, window};

/// The focused control, in the coordinates of the layer the stack is in, as a reader sees it (the scroll areas and the window cut it), or
/// `None`. A mailbox: [`Watch`] writes it, the toast stack reads it.
///
/// **Not for applications:** public because `snora`'s render builds it.
#[derive(Clone, Default)]
pub struct ControlSeen {
    rect: Rc<Cell<Option<Rectangle>>>,
    /// Whether the stack has a toast shown, as of its last layout: only then is there anything to stand aside, and only then does
    /// [`Watch`] look (at each redraw it walks the page, which a page with no toast on it must not pay for, and a page with no toast
    /// has no use for a frame that moves nothing).
    wanted: Rc<Cell<bool>>,
}

impl ControlSeen {
    pub(crate) fn get(&self) -> Option<Rectangle> {
        self.rect.get()
    }

    pub(crate) fn want(&self, wanted: bool) {
        self.wanted.set(wanted);
    }
}

/// What a reader sees of the focused control: its bounds, cut by every scroll area it is in and by the window.
struct Find {
    found: Option<Rectangle>,
    stack: Vec<(Rectangle, Vector)>,
    pending: Option<(Rectangle, Vector)>,
    window: Rectangle,
}

impl Operation for Find {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        if let Some(p) = self.pending.take() {
            self.stack.push(p);
            operate(self);
            self.stack.pop();
        } else {
            operate(self);
        }
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        _content: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        self.pending = Some((bounds, translation));
    }

    fn focusable(&mut self, _id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        if !state.is_focused() || self.found.is_some() {
            return;
        }
        let mut shift = Vector::new(0.0, 0.0);
        let mut clip = self.window;
        for (viewport, translation) in &self.stack {
            let vp = Rectangle {
                x: viewport.x - shift.x,
                y: viewport.y - shift.y,
                ..*viewport
            };
            clip = clip
                .intersection(&vp)
                .unwrap_or(Rectangle::new(Point::ORIGIN, Size::ZERO));
            shift += *translation;
        }
        let at = Rectangle {
            x: bounds.x - shift.x,
            y: bounds.y - shift.y,
            ..bounds
        };
        self.found = at.intersection(&clip);
    }
}

/// What `Watch` keeps between one build of the view and the next.
#[derive(Default)]
struct State {
    /// Where the focused control was seen at the last redraw.
    seen: Option<Rectangle>,
}

/// `content`, watched: at each redraw it reads where the control the keyboard is on is, and when that has changed tells the toast stack
/// (through `focus`) and asks for the layout again, so that the stack stands aside in the redraw that follows the key.
///
/// **Not for applications:** public because `snora`'s render builds it.
pub struct Watch<'a, Message> {
    content: Element<'a, Message>,
    focus: ControlSeen,
}

impl<'a, Message> Watch<'a, Message> {
    /// `content`, watched, with what it sees told to `focus`.
    pub fn new(content: impl Into<Element<'a, Message>>, focus: ControlSeen) -> Self {
        Self {
            content: content.into(),
            focus,
        }
    }
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for Watch<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        // The view was built again: its mailbox is empty, and the stack lays out from it before the next redraw can fill it.
        self.focus.rect.set(tree.state.downcast_ref::<State>().seen);
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        Widget::size(self.content.as_widget())
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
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
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        // Where focus is, at each redraw: a key, a click or a scroll moves it, and each is followed by one.
        if self.focus.wanted.get()
            && let Event::Window(window::Event::RedrawRequested(_)) = event
        {
            let origin = layout.bounds().position();
            let mut find = Find {
                found: None,
                stack: Vec::new(),
                pending: None,
                window: layout.bounds(),
            };
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout,
                renderer,
                &mut find,
            );
            let now = find.found.map(|r| Rectangle {
                x: r.x - origin.x,
                y: r.y - origin.y,
                ..r
            });
            let state = tree.state.downcast_mut::<State>();
            if now != state.seen {
                state.seen = now;
                self.focus.rect.set(now);
                shell.invalidate_layout();
                shell.request_redraw();
            }
        }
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
            layout,
            cursor,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message: Clone + 'a> From<Watch<'a, Message>> for Element<'a, Message> {
    fn from(watch: Watch<'a, Message>) -> Self {
        Element::new(watch)
    }
}
