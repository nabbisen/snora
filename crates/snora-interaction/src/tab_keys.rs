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
//! - **The latest press is where the reader is** (R-9): a click or a touch in an area that scrolls, on no control, chooses the innermost one
//!   for the four keys, and Tab goes on from it (to the first control in it, or to the next stop). The press draws no ring; the first key
//!   does, where the area is a stop. A press outside every area, on a control, or on a cover ends it, and so does a later starting point
//!   (a click on a control). The starting point is the latest of the presses and the marks of the controls (`sequence`): never two.
//!
//! snora's own scrollables (a dialog's, a sheet's, a menu's, a select's list) carry the id `OWN` and are none of this: they scroll as
//! they did.
use iced::{Border, Color, Element, Length, Point, Rectangle, Size, Theme, Vector};
use iced_core::keyboard::{self, key::Named};
use iced_core::layout::{self, Layout};
use iced_core::renderer::Quad;
use iced_core::text::Renderer as _;
use iced_core::widget::operation::Outcome;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{Clipboard, Event, Renderer as _, Shell, Widget, mouse, overlay, renderer};
mod areas;
use areas::{At, FocusOrdinal, Line, Move, Place, Reveal, Seen, Stop, Survey};
pub(crate) use areas::{Covered, HidesCovered, OWN, PressCover, SURFACE, address, own};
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
    /// Where `answer_tab`'s `TabKeys` has the held area on the screen. The `render` inside it that the area is in takes this and draws the
    /// ring, with its own color and width; what no `render` took, `answer_tab` draws itself (RFC-169 R-8).
    static HANDED: std::cell::Cell<Option<Rectangle>> = const { std::cell::Cell::new(None) };
    /// The outermost `TabKeys` answers the page keys for everything in it: a dialog's or a sheet's own scroller leaves them to it.
    static ANSWERS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// Whether a `TabKeys` above the widget now being updated answers the page keys.
pub(crate) fn answers() -> bool {
    ANSWERS.with(std::cell::Cell::get)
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
        if DEPTH.with(std::cell::Cell::get) == 0 {
            ANSWERS.with(|a| a.set(false));
        }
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
    /// Whether the ring is drawn: a Tab gives it, and so does the first of the four keys after a press (R-9); a press alone does not.
    ring: bool,
    /// When the press that chose this area was made (R-9), if one did: the latest starting point wins, and a press is one.
    press: Option<u64>,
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
    /// What the text inside is measured in, where the `render` that made this knows.
    measure: Option<crate::SheetMeasure>,
}

impl<'a, Message> TabKeys<'a, Message> {
    /// `content`, the page `render` draws: it answers Tab only when it is the whole window.
    pub fn new(content: impl Into<Element<'a, Message>>) -> Self {
        Self {
            content: content.into(),
            acts: Acts::WhenWholeWindow,
            ring: None,
            measure: None,
        }
    }

    /// The ring an area with the focus is drawn with (RFC-169 R-3).
    pub fn ring(mut self, ring: crate::control::Ring<'a>) -> Self {
        self.ring = Some(ring);
        self
    }

    /// What the text inside is measured in: how much of a page Page Down shows again grows with it (RFC-169 R-5).
    pub fn measure(mut self, measure: crate::SheetMeasure) -> Self {
        self.measure = Some(measure);
        self
    }

    /// `content`, which the application has said is the window's whole view: it answers Tab wherever it is.
    pub fn whole_view(content: impl Into<Element<'a, Message>>) -> Self {
        Self {
            content: content.into(),
            acts: Acts::Anywhere,
            ring: None,
            measure: None,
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
    ///
    /// One chosen by Tab ends when it stops being a stop (it gets a control, or stops scrolling) or when a control has focus. One chosen by a
    /// press (R-9) ends when it stops scrolling, when a control has focus, or when a later starting point is made (a click on a control).
    fn settle(tree: &mut Tree, seen: &Seen) -> Option<usize> {
        let state = tree.state.downcast_mut::<State>();
        let press = state.held.as_ref().and_then(|h| h.press);
        let kept = state.held.as_ref().and_then(|h| {
            let i = seen.find(h.ptr)?;
            if seen.areas[i].reachable && h.signature != seen.signature() {
                return None;
            }
            (seen.areas[i].place.as_ref() == Some(&h.place)).then_some(i)
        });
        match kept {
            Some(i) => {
                let a = &seen.areas[i];
                let over = match press {
                    None => !a.stop() || seen.focused.is_some(),
                    Some(at) => {
                        !a.over() || seen.focused.is_some() || seen.marks.iter().any(|m| m.0 > at)
                    }
                };
                if a.reachable && over {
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
        let place = |s: Stop| seen.order.iter().position(|x| *x == s);
        // Where Tab starts: the held area (chosen by Tab or by a press); else the control with focus; else the latest starting point a
        // control reports; else the top (or, backwards, the bottom).
        let from = match (held, seen.focused) {
            (Some(i), _) => place(Stop::Area(i)).map(At::On),
            (None, Some(c)) => place(Stop::Control(c)).map(At::On),
            (None, None) => seen.marks.iter().max_by_key(|m| m.0).map(|m| m.1),
        };
        let stops: Vec<(usize, Stop)> = stops
            .into_iter()
            .filter_map(|s| place(s).map(|p| (p, s)))
            .collect();
        let next = match (from, forward) {
            (Some(At::On(p)), true) => stops.iter().find(|(x, _)| *x > p),
            (Some(At::Gap(g)), true) => stops.iter().find(|(x, _)| *x >= g),
            (Some(At::On(p) | At::Gap(p)), false) => stops.iter().rev().find(|(x, _)| *x < p),
            (None, true) => stops.first(),
            (None, false) => stops.last(),
        }
        // Tab goes round (RFC-163): past the last stop comes the first, and before the first comes the last.
        .or(if forward { stops.first() } else { stops.last() })
        .map(|(_, s)| *s);
        let Some(next) = next else { return false };
        if held.is_none() && matches!(next, Stop::Control(_)) {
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
                    ring: true,
                    press: None,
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

    /// R-9: a press is where the reader is. In an area that scrolls, and on no control, it chooses that area (the innermost) for the four
    /// keys and for where Tab goes on from; anywhere else it chooses nothing. **No ring is drawn by the press**: the first of the four keys
    /// gives the focus (and the ring), so that the reader sees what it moves.
    fn pressed(
        &mut self,
        at: Point,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
    ) {
        let seen = self.look(tree, layout, renderer, viewport);
        let Some(i) = seen.pressed(at, *viewport) else {
            return;
        };
        let Some(place) = place_of(&tree.children[0], seen.areas[i].ptr) else {
            return;
        };
        // A press in a text takes focus from a control or a field, as a press anywhere else does.
        self.walk(tree, layout, renderer, viewport, &mut FocusOrdinal(None, 0));
        let held = Held {
            ptr: seen.areas[i].ptr,
            signature: seen.signature(),
            place,
            ring: false,
            press: Some(crate::sequence::next_tick()),
        };
        tree.state.downcast_mut::<State>().held = Some(held);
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
        if let Some(h) = tree
            .state
            .downcast_mut::<State>()
            .held
            .as_mut()
            .filter(|h| h.ptr == a.ptr)
            && a.stop()
        {
            h.ring = true; // the first key after a press gives the focus, and shows what it moves
        }
        // One rule for every area: the height less a line's target, and never less than half. The line is the largest that is known here
        // (the host's text, this `render`'s, one inside `answer_tab`): with less shown again, a line cut by the edge is never seen whole.
        let line = crate::control::target_floor(renderer.default_size(), 0.0)
            .max(self.measure.map_or(0.0, |m| m.target(renderer)))
            .max(seen.line);
        let page = crate::sheet::page_of(a.bounds.height, line);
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
        if !tree
            .state
            .downcast_ref::<State>()
            .held
            .as_ref()
            .is_some_and(|h| h.ring)
        {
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
        if let Some(measure) = self.measure {
            let mut line = Line(measure.target(renderer));
            operation.custom(None, layout.bounds(), &mut line);
        }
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
            if !nested {
                ANSWERS.with(|a| a.set(self.acts == Acts::Anywhere || fills(&layout, viewport)));
            }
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
        // A press is a choice of its own: it lets go of an area that had the focus, and in an area that scrolls it chooses that one (R-9).
        let pressed = match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => cursor.position(),
            Event::Touch(iced_core::touch::Event::FingerPressed { position, .. }) => {
                Some(*position)
            }
            _ => None,
        };
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(iced_core::touch::Event::FingerPressed { .. })
        ) {
            let state = tree.state.downcast_mut::<State>();
            state.held = None;
            state.ring_at.set(None);
            // Whether something took the press is not asked: an area that scrolls takes a touch to drag it. A press on a control is told by
            // where the control is (`Seen::pressed`).
            let whole = self.acts == Acts::Anywhere || fills(&layout, viewport);
            if let Some(at) = pressed.filter(|_| !nested && whole) {
                self.pressed(at, tree, layout, renderer, viewport);
            }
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
        let mine = tree.state.downcast_ref::<State>().ring_at.get();
        // `answer_tab` hands the place to the `render` inside it, whose ring it is.
        let hands = self.acts == Acts::Anywhere && mine.is_some();
        if hands {
            HANDED.with(|h| h.set(mine));
        }
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
        // Taken once, by the one the area is in: two `render`s side by side do not both draw it, and an area in none is still shown.
        let handed = HANDED.with(|h| {
            let here = h
                .get()
                .filter(|at| layout.bounds().contains(at.center()) || hands);
            if here.is_some() {
                h.set(None);
            }
            here
        });
        let at = if hands { handed } else { mine.or(handed) };
        if let (Some(ring), Some(at)) = (&self.ring, at) {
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
