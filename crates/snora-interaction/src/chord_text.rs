//! A command chord never types.
//!
//! Its rules are on the public page of [`ChordText`], which docs.rs renders; this module is private.

use iced::keyboard;
use iced::{Element, Length, Rectangle, Size, Theme, Vector};
use iced_core::layout::{self, Layout};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{Clipboard, Event, Shell, Widget, mouse, overlay, renderer};

/// The event the content is given in place of this one: `None` to give it the event as it is.
fn untyped(event: &Event) -> Option<Event> {
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            modified_key,
            physical_key,
            location,
            modifiers,
            repeat,
            text: Some(_),
        }) if modifiers.command() && !modifiers.alt() => {
            Some(Event::Keyboard(keyboard::Event::KeyPressed {
                key: key.clone(),
                modified_key: modified_key.clone(),
                physical_key: *physical_key,
                location: *location,
                modifiers: *modifiers,
                repeat: *repeat,
                text: None,
            }))
        }
        _ => None,
    }
}

/// The engine's layer stack, in which a command chord never types. Built by `snora::render` around the whole stack; not for applications.
///
/// **The rule:** a key press with Ctrl (Cmd on macOS, iced's `Modifiers::command`) and **without Alt** reaches the content with
/// `text: None`. Everything else about the event is unchanged.
///
/// iced 0.14's `text_input` and `text_editor` type the character a key press carries without looking at the modifiers, and keep the
/// key. A window sends that character for some chords (on X11: `Ctrl+0`, `1`, `9`, `-`, `=`, `+`), so a focused field typed it, and
/// neither snora's shortcut nor the application's own listener heard the chord.
///
/// - **Copy, cut, paste and select-all are unaffected:** iced matches them on the key.
/// - **AltGr is unaffected:** it arrives as Ctrl and Alt where it arrives as modifiers at all, and the rule excludes Alt.
/// - **Input methods are unaffected:** composed text arrives as `InputMethod` events, not as key presses.
///
/// The wrapper is transparent: it has no node, state or tag of its own. iced updates an **overlay** (a dropdown, a popover) apart
/// from the tree that owns it, so the overlay the content returns is wrapped too, and so is any overlay of that one.
pub struct ChordText<'a, Message> {
    content: Element<'a, Message>,
}

impl<'a, Message> ChordText<'a, Message> {
    /// Wraps `content`.
    pub fn new(content: impl Into<Element<'a, Message>>) -> Self {
        Self {
            content: content.into(),
        }
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for ChordText<'_, Message> {
    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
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
        self.content.as_widget_mut().layout(tree, renderer, limits)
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
            .operate(tree, layout, renderer, operation);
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
        let replaced = untyped(event);
        self.content.as_widget_mut().update(
            tree,
            replaced.as_ref().unwrap_or(event),
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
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
        self.content
            .as_widget()
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content
            .as_widget()
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        self.content
            .as_widget_mut()
            .overlay(tree, layout, renderer, viewport, translation)
            .map(wrap)
    }
}

fn wrap<'a, Message: 'a>(
    inner: overlay::Element<'a, Message, Theme, iced::Renderer>,
) -> overlay::Element<'a, Message, Theme, iced::Renderer> {
    overlay::Element::new(Box::new(Overlaid(inner)))
}

/// An overlay of the content, under the same rule.
struct Overlaid<'a, Message>(overlay::Element<'a, Message, Theme, iced::Renderer>);

impl<Message> overlay::Overlay<Message, Theme, iced::Renderer> for Overlaid<'_, Message> {
    fn layout(&mut self, renderer: &iced::Renderer, bounds: Size) -> layout::Node {
        self.0.as_overlay_mut().layout(renderer, bounds)
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        self.0
            .as_overlay()
            .draw(renderer, theme, style, layout, cursor);
    }

    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.0.as_overlay_mut().operate(layout, renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let replaced = untyped(event);
        self.0.as_overlay_mut().update(
            replaced.as_ref().unwrap_or(event),
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
        );
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.0
            .as_overlay()
            .mouse_interaction(layout, cursor, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        self.0.as_overlay_mut().overlay(layout, renderer).map(wrap)
    }

    fn index(&self) -> f32 {
        self.0.as_overlay().index()
    }
}

impl<'a, Message: 'a> From<ChordText<'a, Message>> for Element<'a, Message> {
    fn from(wrapper: ChordText<'a, Message>) -> Self {
        Element::new(wrapper)
    }
}
