//! [`TabKeys`]: Tab and Shift+Tab, answered at the root of a window (RFC-161).
//!
//! The move is the operation [`sequential_focus`](crate::sequential_focus), run from a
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

//!
//! # Text that scrolls (RFC-169)
//!
//! iced's `scrollable` answers the wheel and no key, so the text of an application's own scroll area was out of the keyboard's reach.
//! Where `TabKeys` answers Tab it answers four more keys, Page Up, Page Down, Home and End, and no other (no arrows, no Space):
//!
//! - **What they scroll** (R-2): the innermost area around the control that has focus; else the only area that scrolls; else nothing, and
//!   the keys are the application's. Where one is named the keys are its own **at its end too**, so that one key never means two things (R-5).
//! - **A Tab stop** (R-3): an area that has more to show and no control in it is a Tab stop, drawn with the ring of a control. It is
//!   in the same order as the controls, in reading order, and Tab goes round. An area with a control in it is not one: Tab is in it already.
//! - **Only what the pointer can reach** (R-4): a layer that is covered hands its areas to no operation that asks for them
//!   (`HidesCovered`), so nothing beneath a dialog, a sheet or a menu scrolls. Focus kept on an area that a cover hides comes back to it.
//! - **Never another area** (R-7): an area is the same one only where its address, its place in the tree and the sequence of areas all are.
//!
//! snora's own scrollables (a dialog's, a sheet's, a menu's, a select's list) carry the id `OWN` and are none of this: they scroll as
//! they did.
use iced::{Border, Color, Element, Length, Rectangle, Size, Theme, Vector};
use iced_core::keyboard::{self, key::Named};
use iced_core::layout::{self, Layout};
use iced_core::renderer::Quad;
use iced_core::text::Renderer as _;
use iced_core::widget::operation::Outcome;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{Clipboard, Event, Renderer as _, Shell, Widget, mouse, overlay, renderer};
mod areas;
pub(crate) use areas::{Covered, HidesCovered, OWN, address, own};
use areas::{FocusOrdinal, Move, Place, Reveal, Seen, Stop, Survey};
/// Whether `event` is a plain Tab or Shift+Tab, and which way it goes: `Some(forward)`.
///
/// Ctrl, Alt and the logo key make it not Tab (RFC-116 R-2).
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
/// The four keys of RFC-169 R-1. With any modifier they are not these keys.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Up,
    Down,
    Home,
    End,
}

fn page_key(event: &Event) -> Option<Page> {
    let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
        return None;
    };
    if !modifiers.is_empty() {
        return None;
    }
    match key {
        keyboard::Key::Named(Named::PageUp) => Some(Page::Up),
        keyboard::Key::Named(Named::PageDown) => Some(Page::Down),
        keyboard::Key::Named(Named::Home) => Some(Page::Home),
        keyboard::Key::Named(Named::End) => Some(Page::End),
        _ => None,
    }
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

/// The area that has the focus (RFC-169 R-3): its identity is the address of iced's state for it, and the sequence of every area's
/// address when it was given. A different sequence (an area came or went) lets go of it.
struct Held {
    ptr: usize,
    signature: Vec<usize>,
    /// Where the area was in the tree (R-7): an address is given again to another area, and is the same one only where it is at the same
    /// place, under the same kinds of widget.
    place: Place,
}

/// Where the state at `ptr` is in `tree`: the index of each node among its siblings and its kind, from the node up to the root. `None` where
/// the tree does not hold it (an area in an overlay that keeps its own tree, for one).
fn place_of(tree: &Tree, ptr: usize) -> Option<Place> {
    if let tree::State::Some(state) = &tree.state
        && std::ptr::from_ref(&**state).cast::<()>() as usize == ptr
    {
        return Some(vec![(0, tree.tag)]);
    }
    tree.children.iter().enumerate().find_map(|(i, child)| {
        let mut found = place_of(child, ptr)?;
        found.push((i, tree.tag));
        Some(found)
    })
}
/// What a `TabKeys` keeps between frames.
#[derive(Default)]
struct State {
    held: Option<Held>,
    /// Where the ring is drawn this frame: the part of the held area that is on the screen.
    ring_at: std::cell::Cell<Option<Rectangle>>,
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
    ring: Option<crate::control::Ring<'a>>,
}

impl<'a, Message> TabKeys<'a, Message> {
    /// `content`, the page `render` draws: it answers Tab only when it is the whole window.
    pub fn new(content: impl Into<Element<'a, Message>>) -> Self {
        Self {
            content: content.into(),
            acts: Acts::WhenWholeWindow,
            ring: None,
        }
    }

    /// The ring an area with the focus is drawn with (RFC-169 R-3).
    pub fn ring(mut self, ring: crate::control::Ring<'a>) -> Self {
        self.ring = Some(ring);
        self
    }

    /// `content`, which the application has said is the window's whole view: it answers Tab wherever it is.
    pub fn whole_view(content: impl Into<Element<'a, Message>>) -> Self {
        Self {
            content: content.into(),
            acts: Acts::Anywhere,
            ring: None,
        }
    }
}

impl<Message: Clone> TabKeys<'_, Message> {
    /// Runs `op` over the content and then over the overlay: what `UserInterface::operate` walks.
    fn walk(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        op: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, op);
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
            overlay.operate(Layout::new(&node), renderer, op);
        }
    }

    fn look(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
    ) -> Seen {
        let mut seen = Seen::default();
        self.walk(tree, layout, renderer, viewport, &mut Survey(&mut seen));
        // Where the tree holds the areas that can be held: a stop, or the one that is.
        let held = tree
            .state
            .downcast_ref::<State>()
            .held
            .as_ref()
            .map(|h| h.ptr);
        for a in seen
            .areas
            .iter_mut()
            .filter(|a| a.stop() || held == Some(a.ptr))
        {
            a.place = place_of(&tree.children[0], a.ptr);
        }
        seen
    }
    /// The held area's index in `seen`, if it is still the same one. **A different sequence of areas lets go of it.** While a cover has
    /// it out of reach it is kept, and not acted on.
    fn settle(tree: &mut Tree, seen: &Seen) -> Option<usize> {
        let state = tree.state.downcast_mut::<State>();
        let kept = state.held.as_ref().and_then(|h| {
            let i = (h.signature == seen.signature())
                .then(|| seen.find(h.ptr))
                .flatten()?;
            (seen.areas[i].place.as_ref() == Some(&h.place)).then_some(i)
        });
        match kept {
            Some(i) => {
                let a = &seen.areas[i];
                if a.reachable && (!a.stop() || seen.focused.is_some()) {
                    state.held = None;
                    None
                } else {
                    Some(i)
                }
            }
            None => {
                state.held = None;
                None
            }
        }
    }
    fn tab_over_areas(
        &mut self,
        forward: bool,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
    ) -> bool {
        let seen = self.look(tree, layout, renderer, viewport);
        let held = Self::settle(tree, &seen).filter(|i| seen.areas[*i].reachable);
        let stops = seen.stops();
        if stops.is_empty() || (held.is_none() && seen.area_stops() == 0) {
            // No such area in this window: Tab is what it was.
            return false;
        }
        let cur = match held {
            Some(i) => Some(Stop::Area(i)),
            None => seen.focused.map(Stop::Control),
        };
        let n = stops.len();
        let at = match cur.and_then(|c| stops.iter().position(|x| *x == c)) {
            Some(p) if forward => (p + 1) % n,
            Some(p) => (p + n - 1) % n,
            None if forward => 0,
            None => n - 1,
        };
        let next = stops[at];
        if matches!((cur, next), (Some(Stop::Control(_)), Stop::Control(_))) {
            return false; // control to control: the move of today, unchanged
        }
        match next {
            Stop::Control(c) => {
                tree.state.downcast_mut::<State>().held = None;
                self.walk(
                    tree,
                    layout,
                    renderer,
                    viewport,
                    &mut FocusOrdinal(Some(c), 0),
                );
            }
            Stop::Area(i) => {
                self.walk(tree, layout, renderer, viewport, &mut FocusOrdinal(None, 0));
                let ptr = seen.areas[i].ptr;
                let Some(place) = seen.areas[i].place.clone() else {
                    return false;
                };
                tree.state.downcast_mut::<State>().held = Some(Held {
                    ptr,
                    signature: seen.signature(),
                    place,
                });
                for _ in 0..=seen.areas[i].parents.len() {
                    let now = self.look(tree, layout, renderer, viewport);
                    let Some(j) = now.find(ptr) else { break };
                    let ancestors = now.areas[j]
                        .parents
                        .iter()
                        .map(|p| (now.areas[*p].ptr, now.areas[*p].bounds))
                        .collect();
                    let mut reveal = Reveal {
                        ancestors,
                        to: now.areas[j].bounds,
                        done: false,
                    };
                    self.walk(tree, layout, renderer, viewport, &mut reveal);
                    if !reveal.done {
                        break;
                    }
                }
            }
        }
        true
    }

    fn page(
        &mut self,
        key: Page,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
    ) -> bool {
        let seen = self.look(tree, layout, renderer, viewport);
        let held = Self::settle(tree, &seen).filter(|i| seen.areas[*i].reachable);
        let Some(i) = held.or_else(|| seen.named()) else {
            return false; // R-2's third case: nothing moves, and the key is the application's
        };
        let a = &seen.areas[i];
        // One rule with snora's own sheet: the height less a line's target, and never less than half.
        let page = crate::sheet::page_of(
            a.bounds.height,
            crate::control::target_floor(renderer.default_size(), 0.0),
        );
        let mut op = Move {
            ptr: a.ptr,
            by: None,
            snap: None,
        };
        match key {
            Page::Down => op.by = Some(page),
            Page::Up => op.by = Some(-page),
            Page::Home => op.snap = Some(0.0),
            Page::End => op.snap = Some(1.0),
        }
        self.walk(tree, layout, renderer, viewport, &mut op);
        true
    }

    fn refresh_ring(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
    ) {
        if self.ring.is_none() || tree.state.downcast_ref::<State>().held.is_none() {
            tree.state.downcast_ref::<State>().ring_at.set(None);
            return;
        }
        let seen = self.look(tree, layout, renderer, viewport);
        let held = Self::settle(tree, &seen).filter(|i| seen.areas[*i].reachable);
        let at = held.and_then(|i| seen.visible(i, *viewport));
        tree.state.downcast_ref::<State>().ring_at.set(at);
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
        // A press anywhere lets go of an area that had the focus: a click is a choice of its own.
        if matches!(event, Event::Mouse(mouse::Event::ButtonPressed(_))) {
            let state = tree.state.downcast_mut::<State>();
            state.held = None;
            state.ring_at.set(None);
        }
        if matches!(
            event,
            Event::Window(iced_core::window::Event::RedrawRequested(_))
        ) {
            self.refresh_ring(tree, layout, renderer, viewport);
            return;
        }
        let (tab, page) = (plain_tab(event), page_key(event));
        if tab.is_none() && page.is_none() {
            return;
        }
        if nested || shell.is_event_captured() {
            return;
        }
        if self.acts == Acts::WhenWholeWindow && !fills(&layout, viewport) {
            // The key goes on to the application, as before. A debug build says, once, that it will not be answered here.
            #[cfg(debug_assertions)]
            if tab.is_some()
                && !std::mem::replace(&mut tree.state.downcast_mut::<State>().said, true)
            {
                crate::follow::warn::say(&crate::follow::warn::not_the_whole_window());
            }
            return;
        }
        if let Some(key) = page {
            if self.page(key, tree, layout, renderer, viewport) {
                shell.capture_event();
                shell.request_redraw();
            }
            return;
        }
        let forward = tab.unwrap_or(true);
        if self.tab_over_areas(forward, tree, layout, renderer, viewport) {
            shell.capture_event();
            shell.request_redraw();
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
        if let (Some(ring), Some(at)) =
            (&self.ring, tree.state.downcast_ref::<State>().ring_at.get())
        {
            // In a layer of its own, drawn after the content: a dialog's card is a layer above the page, and a quad left in the page's own layer is under it.
            renderer.with_layer(*viewport, |renderer| {
                renderer.fill_quad(
                    Quad {
                        bounds: at,
                        border: Border {
                            color: (ring.color)(theme),
                            width: ring.width,
                            radius: 2.0.into(),
                        },
                        snap: true,
                        ..Quad::default()
                    },
                    Color::TRANSPARENT,
                );
            });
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
