//! [`TabKeys`]: Tab and Shift+Tab, answered at the root of a window (RFC-161).
//!
//! The move is the one `snora::keyboard::traverse` made, unchanged: the operation [`sequential_focus`](crate::sequential_focus), run from a
//! widget's `update` over the content and then over the overlay the content returns, which is the order iced's
//! `UserInterface::operate` walks (the header's menu and a select's list are in that overlay, so a widget that walked only its content
//! would never meet them). It is run to completion, as the window loop does, and the press asks for the next frame, so that the ring and
//! the scroll into view are made with the press and not after some other event (RFC-147).
//!
//! # What it takes, and what it leaves
//!
//! - **Plain Tab and Shift+Tab only.** Ctrl, Alt and the logo key make it not Tab (RFC-116 R-2): `Ctrl+Tab` is the shortcut router's, and
//!   reaches the application when no route has it.
//! - **Only when nothing else took the key.** The content is offered the event first, so an iced `text_editor` with its own binding for
//!   Tab, or an application's own widget, keeps it.
//! - **Only the outermost one acts.** A `render` inside a `render`, or inside [`TabKeys::whole_view`], is walked from the outside, so that
//!   it covers what the outer layers hold (their overlays, toasts and dialog). The depth is kept per thread and given back on `Drop`.
//! - **A `render` acts only when it is the whole window** ([`TabKeys::new`]). It cannot see what the application put beside it or over
//!   it, and walking only its own tree would reach some of the controls and hide that it did not reach the rest. Where it does not fill
//!   the window (controls beside it, padding around it) the key goes on to the application, as it did before, and **a debug build says
//!   so once** (RFC-161, "Amended after Unit 0"). **A layer stacked over it is the one case that nothing can say:** `render` fills the
//!   window there, so it takes the key and does not reach the layer. That window wraps its view in [`TabKeys::whole_view`], which acts
//!   wherever it is.

use iced::{Element, Length, Rectangle, Size, Theme, Vector};
use iced_core::keyboard::{self, key::Named};
use iced_core::layout::{self, Layout};
use iced_core::widget::operation::Outcome;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{Clipboard, Event, Shell, Widget, mouse, overlay, renderer};

/// Whether `event` is a plain Tab or Shift+Tab, and which way it goes: `Some(forward)`.
///
/// Ctrl, Alt and the logo key make it not Tab (RFC-116 R-2), as in `traverse`.
pub(crate) fn plain_tab(event: &Event) -> Option<bool> {
    let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
        return None;
    };
    (*key == keyboard::Key::Named(Named::Tab)
        && !modifiers.control()
        && !modifiers.alt()
        && !modifiers.logo())
    .then(|| !modifiers.shift())
}

thread_local! {
    /// How many `TabKeys` are above the one now updating its content: only the outermost acts.
    static DEPTH: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Held while a `TabKeys` updates its content; gives the depth back when dropped, so that a panic in the content cannot leave the
/// next window believing it is nested.
struct Inside;

impl Inside {
    /// Enters, and says whether a `TabKeys` was already above.
    fn enter() -> (Self, bool) {
        let nested = DEPTH.with(|d| d.replace(d.get() + 1)) > 0;
        (Self, nested)
    }
}

impl Drop for Inside {
    fn drop(&mut self) {
        DEPTH.with(|d| d.set(d.get() - 1));
    }
}

/// Whether the widget fills the window it is in: `viewport` is the window's at the root of the interface, and the widget's bounds
/// are then the same rectangle. A `render` placed among the application's own widgets, or with padding around it, does not.
fn fills(layout: &Layout<'_>, viewport: &Rectangle) -> bool {
    let b = layout.bounds();
    (b.x - viewport.x).abs() < 0.5
        && (b.y - viewport.y).abs() < 0.5
        && (b.width - viewport.width).abs() < 0.5
        && (b.height - viewport.height).abs() < 0.5
}

/// Where a `TabKeys` acts.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Acts {
    /// Only when it is the whole window (`render`).
    WhenWholeWindow,
    /// Wherever it is: the application has said that this is the window's whole view (`answer_tab`).
    Anywhere,
}

/// What a `TabKeys` keeps between frames.
#[derive(Default)]
struct State {
    /// A debug build has said that `render` is not the whole window: it says so once.
    #[cfg(debug_assertions)]
    said: bool,
}

/// A window's page, with Tab and Shift+Tab answered when nothing else took the key.
///
/// **Not for applications.** Public because `snora` builds it, inside `render` and `design::render` and in
/// `snora::keyboard::answer_tab`; applications get this behaviour from those.
pub struct TabKeys<'a, Message> {
    content: Element<'a, Message>,
    acts: Acts,
}

impl<'a, Message> TabKeys<'a, Message> {
    /// `content`, the page `render` draws: it answers Tab only when it is the whole window.
    pub fn new(content: impl Into<Element<'a, Message>>) -> Self {
        Self {
            content: content.into(),
            acts: Acts::WhenWholeWindow,
        }
    }

    /// `content`, which the application has said is the window's whole view: it answers Tab wherever it is.
    pub fn whole_view(content: impl Into<Element<'a, Message>>) -> Self {
        Self {
            content: content.into(),
            acts: Acts::Anywhere,
        }
    }
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for TabKeys<'_, Message> {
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
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        Widget::size(self.content.as_widget())
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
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
        // The content first: a widget that takes Tab (an editor that indents) keeps it.
        let nested = {
            let (_inside, nested) = Inside::enter();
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
            nested
        };

        let Some(forward) = plain_tab(event) else {
            return;
        };
        if nested || shell.is_event_captured() {
            return;
        }
        if self.acts == Acts::WhenWholeWindow && !fills(&layout, viewport) {
            // The key goes on to the application, as before. A debug build says, once, that it will not be answered here.
            #[cfg(debug_assertions)]
            if !std::mem::replace(&mut tree.state.downcast_mut::<State>().said, true) {
                crate::follow::warn::say(&crate::follow::warn::not_the_whole_window());
            }
            return;
        }

        // Run to completion, as the window loop does: the first pass moves nothing.
        let mut current: Box<dyn Operation<()>> = Box::new(crate::sequential_focus::<()>(forward));
        loop {
            // What `UserInterface::operate` walks: the root, then the overlay.
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout,
                renderer,
                &mut iced_core::widget::operation::black_box(current.as_mut()),
            );
            if let Some(mut overlay) = self
                .content
                .as_widget_mut()
                .overlay(
                    &mut tree.children[0],
                    layout,
                    renderer,
                    viewport,
                    Vector::ZERO,
                )
                .map(overlay::Nested::new)
            {
                let node = overlay.layout(renderer, viewport.size());
                overlay.operate(
                    Layout::new(&node),
                    renderer,
                    &mut iced_core::widget::operation::black_box(current.as_mut()),
                );
            }
            match current.finish() {
                Outcome::None | Outcome::Some(()) => break,
                Outcome::Chain(next) => current = next,
            }
        }

        // Drawn at once: the ring and the scroll into view are made at a redraw (RFC-147).
        shell.capture_event();
        shell.request_redraw();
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

impl<'a, Message: Clone + 'a> From<TabKeys<'a, Message>> for Element<'a, Message> {
    fn from(w: TabKeys<'a, Message>) -> Self {
        Element::new(w)
    }
}

#[cfg(test)]
mod tests;
