//! [`MenuAnchor`]: a trigger with a dropdown that floats over the page, anchored to
//! it (RFC-124).
//!
//! # Why an overlay
//!
//! A dropdown drawn inside the header (a `column` below the trigger) makes the header
//! taller while the menu is open, which pushes the whole page down, and leaves the
//! header in the page's layer, where the menu's own cover has to make an exception for
//! it. iced 0.14 does expose positioning above the page: `iced_core::overlay` is
//! public, and `tooltip` and `pick_list` float their content that way. So the dropdown
//! is an overlay of its trigger, and the **trigger's layout is the whole widget's**:
//! opening a menu moves nothing.
//!
//! # Where it opens
//!
//! **Below the trigger**, at its start edge (its end edge under RTL), **one ring's reach
//! lower than the trigger's bottom edge**, so the card never covers the trigger's focus
//! ring (WCAG 2.4.11, Focus Not Obscured). It is kept inside the window sideways.
//!
//! **If the list does not fit below and there is more room above, it opens above instead**,
//! its bottom edge one ring's reach over the trigger's top edge (the same clearance). Below
//! wins a tie, and wins whenever the whole list fits below, so a list that opens normally
//! does not move. Without the flip, a trigger on the window's bottom edge opened a list of
//! 0 px that the keyboard could still walk (found by the 0.68 coverage work).
//!
//! # A dropdown taller than the room scrolls
//!
//! Its height is capped to the room on its side of the trigger (below, or above when it
//! opened above), and the rest scrolls, so no item
//! is out of reach of the pointer or the keyboard. **When an item takes keyboard focus
//! the dropdown scrolls it into view:** the scroll offset is the dropdown's own
//! `scrollable` state, kept in this widget's tree for as long as the menu is open, and
//! the overlay is offered every operation (a Tab is one), so it can do that itself.
//!
//! # What the engine learns from it
//!
//! While open, the anchor reports one mark ([`OpenMenu`]) to any operation, so a
//! container that covers the page ([`Inert`](crate::Inert)) learns **from the tree**
//! that a menu is open, with no signal from the application.
//!
//! # What the arrows' walk learns from it (RFC-123)
//!
//! The dropdown is an overlay, so the anchor's `operate` does not reach it: Tab and a focus
//! task meet its items through the overlay, once. The arrows are decided at the root, with the
//! page's controls in view too, so the anchor offers every operation passing it a [`Reach`]
//! and **only the arrows' walk answers**. It then operates its dropdown itself, with a layout
//! it **computes at the walk**, by the same function the overlay is laid out with
//! (`place`): from the trigger's bounds as the walk is given them (fresh, even if an earlier
//! event of the same batch moved the trigger), and from the one thing the walk is not given,
//! **the window's size** (and the translation of any scrolling ancestor), which the overlay
//! was last laid out with. That is kept in the anchor's tree state (`AnchorState`) and dropped
//! when the view is rebuilt. The window cannot change size inside an `update`: a resize
//! reaches the interface as a rebuild, between updates.
//!
//! Public because the widgets crate builds it; not for applications.

use std::any::Any;
use std::rc::Rc;

use iced::keyboard::{self, key};
use iced::{Element, Length, Point, Rectangle, Size, Theme, Vector};
use iced_core::layout::{self, Layout};
use iced_core::widget::operation::Focusable;
use iced_core::widget::operation::scrollable::AbsoluteOffset;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{Clipboard, Event, Shell, Widget, mouse, overlay, renderer, touch};

use crate::menu_keys::{Part, Reach, Wants, marked};

/// What an anchor reports while its dropdown is open: "a menu is open here" (RFC-124), and, since RFC-164, whether the list asks its
/// application to be closed itself, and what the layer it is in has been told by the application.
///
/// The anchor fills `own`; the layer that covers the page (the survey of [`Inert`](crate::Inert)) fills the rest, and the anchor keeps it.
#[derive(Debug, Default)]
pub(crate) struct OpenMenu {
    /// The list has a message of its own to ask with (`MenuAnchor::asks_with`).
    pub(crate) own: bool,
    /// The list asked, and was still open in the next view: the page is not covered for it (RFC-164 F-2).
    pub(crate) released: bool,
    /// The application set `on_close_menus`: the list stays quiet, for a press and for Escape, and the layer publishes it (RFC-164 F-5).
    pub(crate) app_press: bool,
    /// The layer is about to hand the list a press it did not take: this one is for the list to answer.
    pub(crate) press_now: bool,
}

/// The dropdown's own controls, entered and left (reported by the overlay's `operate`): the
/// dropdown is outside the header's container, and F6 needs to know whose it is (RFC-126).
#[derive(Debug)]
pub(crate) struct DropdownMark {
    pub(crate) enter: bool,
}

/// What the overlay was last laid out in: the one input to the dropdown's placement that an
/// `operate` call is not given.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Placed {
    /// The window.
    window: Size,
    /// What the trigger's ancestors have scrolled it by (`overlay()`'s `translation`).
    translation: Vector,
}

/// What the anchor keeps between frames.
///
/// **What is stored:** the window's size and the translation of the trigger's scrolling
/// ancestors, as the overlay was last laid out in them (`Placed`), and nothing else. The arrows'
/// walk places the dropdown with them, by the same `place` the overlay uses, from the trigger's
/// bounds as the walk is given them.
///
/// **Why `operate` cannot get them fresh:** an `operate` call is given the trigger's untranslated
/// bounds and no window, while the overlay is given the window and a translation. The window
/// cannot change inside an `update` (a resize is a rebuild, which drops this state).
///
/// **When the translation can be stale:** only for a trigger inside a scrollable of the
/// application's own, and only if an earlier event of the same batch scrolls that ancestor. In
/// `snora::render` the header has no scrolling ancestor, so the translation is zero there. A stale
/// one affects where the dropdown is placed (the room below it, so the margin of its scroll),
/// never which item is focused; the next operation on the overlay brings the focused item into
/// view with the layout it is then given.
#[derive(Default)]
struct AnchorState {
    /// Where the overlay was last laid out (RFC-123). `None` until it has been laid out since the
    /// view was rebuilt.
    placed: Option<Placed>,
    /// What the layer last told the list about the application's messages (RFC-164).
    told: Told,
    /// The next press that reaches this anchor is the layer's hand-over: ask for the list to be closed.
    press_now: bool,
    /// The list asked, and the view has not been rebuilt since (RFC-164 F-2).
    asked: bool,
    /// The list asked and was still open in the next view: **the page is no longer covered for it**, until it has closed. Escape goes on
    /// asking (RFC-164 F-2).
    released: bool,
    /// A context menu (RFC-167): where the reader's last right-click was, from this widget's corner, and whose it is. `None` after a key,
    /// or when the press has been forgotten.
    press: Option<Vector>,
    /// The menu that the press asked for has been open in some view since.
    shown: bool,
    /// The identity the press belongs to, as of the last view.
    owner: Option<Rc<dyn Any>>,
}

/// What the survey of the layer found out about the application's messages for the lists in it.
#[derive(Clone, Copy, Default)]
struct Told {
    app_press: bool,
}

/// Reports which of the dropdown's items hold focus, in order.
#[derive(Default)]
struct Collect(Vec<bool>);

impl Operation for Collect {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        self.0.push(state.is_focused());
    }
}

/// Focuses the `at`-th item and no other.
struct FocusItem {
    at: usize,
    seen: usize,
}

impl Operation for FocusItem {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if self.seen == self.at {
            state.focus();
        } else {
            state.unfocus();
        }
        self.seen += 1;
    }
}

/// `trigger`, with `dropdown` floating below it while there is one, or above it when it
/// does not fit below and there is more room above.
///
/// **Not for applications:** public because `snora-widgets`' menu and form controls build it.
pub struct MenuAnchor<'a, Message> {
    /// The trigger, then the dropdown if the menu is open.
    elements: Vec<Element<'a, Message>>,
    /// Aligned to the trigger's end edge instead of its start edge (RTL).
    end_aligned: bool,
    /// Between the trigger's bottom edge and the card: the ring's reach.
    gap: f32,
    /// What the list says when it is left, by a press outside it or by Escape, where the application set no message for that
    /// (RFC-164 F-1). `None`: the list never asks.
    ask: Option<Rc<dyn Fn() -> Message + 'a>>,
    /// The content is given a context menu (RFC-167).
    context: Option<ContextAsk<'a, Message>>,
}

/// What a context menu needs of its area: what it says when it is asked for, and whose it is.
struct ContextAsk<'a, Message> {
    /// Published by a right-click, Shift+F10 and the Menu key on the content.
    ask: Rc<dyn Fn() -> Message + 'a>,
    /// The content's identity, kept with the press.
    owner: Rc<dyn Any>,
    /// Whether two identities are the same one.
    same: fn(&dyn Any, &dyn Any) -> bool,
}

/// Whether two identities of type `Id` are equal.
fn same_owner<Id: PartialEq + 'static>(a: &dyn Any, b: &dyn Any) -> bool {
    matches!((a.downcast_ref::<Id>(), b.downcast_ref::<Id>()), (Some(a), Some(b)) if a == b)
}

impl<'a, Message> MenuAnchor<'a, Message> {
    /// `trigger`, and the open menu's `dropdown` (a **scrollable**, which is what lets
    /// a tall one scroll and keep the focused item in view), if open.
    ///
    /// `gap` is how far outside a control its focus ring reaches (`Ring::offset`): the
    /// card starts that far from the trigger (below it, or above it when it opens upwards).
    pub fn new(
        trigger: impl Into<Element<'a, Message>>,
        dropdown: Option<Element<'a, Message>>,
        end_aligned: bool,
        gap: f32,
    ) -> Self {
        let mut elements = vec![trigger.into()];
        elements.extend(dropdown);
        Self {
            elements,
            end_aligned,
            gap,
            ask: None,
            context: None,
        }
    }

    /// While the dropdown is open, a press outside it and Escape publish `ask()`, and go no further, **unless the application set a
    /// message for it** (`on_close_menus`): that is published instead, as before (RFC-164 F-1, F-5).
    ///
    /// A press is the layer's to hand over, so that what stands above the page (a toast, a dialog's own layer) takes its own first: the
    /// anchor asks from where the cover answers, not from its overlay.
    #[must_use]
    pub fn asks_with(mut self, ask: impl Fn() -> Message + 'a) -> Self {
        self.ask = Some(Rc::new(ask));
        self
    }

    /// The trigger is **content that has a context menu** (RFC-167), and `id` is its identity. A right-click on it, Shift+F10 and the
    /// Menu key with focus in it publish `ask()` and nothing more; the application answers by giving the dropdown.
    ///
    /// - **Where:** the dropdown is placed at the press (beside the content for a key), by the one rule of every dropdown. The widget
    ///   keeps the press, so that an answer that comes late is still placed where the reader asked.
    /// - **A press belongs to one content and to one menu** (R-4). It is forgotten by any act of the reader on the content (a press, a
    ///   touch, a key that the content takes), when the menu it asked for has closed, and when this place in the tree is given another
    ///   `id`. A wheel, a pointer move, an act elsewhere and a late answer keep it.
    /// - **While the dropdown is open the content is beneath it**, unlike the trigger of a header menu: it is the application's own, and
    ///   Enter on it would press it. It has its focus back when the dropdown closes.
    /// - **The pointer asks only where the keyboard can** (R-5): with nothing in the content that can take focus, a right-click asks for
    ///   nothing.
    #[must_use]
    pub fn context_menu<Id: PartialEq + 'static>(
        mut self,
        id: Id,
        ask: impl Fn() -> Message + 'a,
    ) -> Self {
        self.context = Some(ContextAsk {
            ask: Rc::new(ask),
            owner: Rc::new(id),
            same: same_owner::<Id>,
        });
        self
    }
}

/// The rectangle a dropdown is anchored to: the whole trigger, or the press that asked for it.
fn anchor_at(bounds: Rectangle, press: Option<Vector>) -> Rectangle {
    press.map_or(bounds, |press| {
        Rectangle::new(bounds.position() + press, Size::ZERO)
    })
}

/// Reads where the focused item is in the dropdown's content, and how the dropdown is
/// scrolled. Item positions are the content's own (they do not move with the scroll),
/// so the first scrollable's content top is the origin.
#[derive(Default)]
struct Probe {
    viewport: Option<Rectangle>,
    content_top: f32,
    offset: f32,
    /// The focused item: its top and height in the content.
    focused: Option<(f32, f32)>,
}

impl Operation for Probe {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        content_bounds: Rectangle,
        translation: Vector,
        _state: &mut dyn iced_core::widget::operation::Scrollable,
    ) {
        if self.viewport.is_none() {
            self.viewport = Some(bounds);
            self.content_top = content_bounds.y;
            self.offset = translation.y;
        }
    }

    fn focusable(&mut self, _id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        if state.is_focused() && self.focused.is_none() {
            self.focused = Some((bounds.y - self.content_top, bounds.height));
        }
    }
}

/// Scrolls the dropdown to an absolute offset.
struct ScrollTo(f32);

impl Operation for ScrollTo {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        _bounds: Rectangle,
        _content_bounds: Rectangle,
        _translation: Vector,
        state: &mut dyn iced_core::widget::operation::Scrollable,
    ) {
        state.scroll_to(AbsoluteOffset {
            x: None,
            y: Some(self.0),
        });
    }
}

/// The offset that brings an item (`top`, `height`, in the content) into a viewport of
/// `viewport` height scrolled to `offset`, with `margin` to spare on both sides (the
/// ring's reach, so the ring is in view with the item), moving as little as possible.
fn offset_to_show(offset: f32, viewport: f32, top: f32, height: f32, margin: f32) -> f32 {
    let (top, bottom) = ((top - margin).max(0.0), top + height + margin);
    if top < offset {
        top
    } else if bottom > offset + viewport {
        bottom - viewport
    } else {
        offset
    }
}

/// `operation` on the dropdown, and then, whatever the operation was (a Tab is one), an item
/// that holds focus is brought into view. The scroll is run directly on the content, not
/// through this function.
fn operate_dropdown<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    gap: f32,
    layout: Layout<'_>,
    renderer: &iced::Renderer,
    operation: &mut dyn Operation,
) {
    content
        .as_widget_mut()
        .operate(tree, layout, renderer, operation);

    let mut probe = Probe::default();
    content
        .as_widget_mut()
        .operate(tree, layout, renderer, &mut probe);
    if let (Some(viewport), Some((top, height))) = (probe.viewport, probe.focused) {
        let to = offset_to_show(probe.offset, viewport.height, top, height, gap);
        if (to - probe.offset).abs() > f32::EPSILON {
            content
                .as_widget_mut()
                .operate(tree, layout, renderer, &mut ScrollTo(to));
        }
    }
}

struct Dropdown<'a, 'b, Message> {
    content: &'b mut Element<'a, Message>,
    tree: &'b mut Tree,
    anchor: Rectangle,
    end_aligned: bool,
    gap: f32,
    /// The trigger's viewport, as the overlay path handed it down: inside a scroll area it is that
    /// area. Read through [`Dropdown::window`], which the list is drawn and updated against.
    viewport: Rectangle,
    translation: Vector,
    /// Where the overlay's placement inputs are kept for the arrows' walk.
    placed: &'b mut Option<Placed>,
    /// Escape asks for the list to be closed (RFC-164): the list has a message of its own and the application set none for Escape.
    asks_on_escape: Option<Rc<dyn Fn() -> Message + 'a>>,
    /// Set when Escape asked: the anchor's state, so that the next view knows whether the list was left open after it.
    asked: &'b mut bool,
}

/// The dropdown's node: **below the trigger** (`anchor`, in window coordinates) and one ring's reach beyond it, **or above it**
/// when the list does not fit below and there is more room above, at the trigger's start edge (the end edge under RTL), inside
/// the window (`bounds`), and no taller than the room on its side. **The one function** the overlay is laid out with and the
/// arrows' walk computes its node with, so the two cannot differ.
///
/// **Below wins a tie and wins whenever the whole list fits below**, so nothing that opens normally moves. Above, the list's
/// bottom edge is one ring's reach (`gap`) over the trigger's top edge, the same clearance as below, so a focused trigger's ring is
/// clear on either side.
fn place<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    renderer: &iced::Renderer,
    anchor: Rectangle,
    bounds: Size,
    end_aligned: bool,
    gap: f32,
) -> layout::Node {
    // Below the trigger and one ring's reach beyond it, or above it and one ring's reach before it.
    let below = anchor.y + anchor.height + gap;
    let room_below = (bounds.height - below).max(0.0);
    let room_above = (anchor.y - gap).max(0.0);
    let natural =
        content
            .as_widget_mut()
            .layout(tree, renderer, &layout::Limits::new(Size::ZERO, bounds));
    let above = natural.bounds().height > room_below && room_above > room_below;
    let room = if above { room_above } else { room_below };
    // Taller than the room on its side: laid out again at the room's height, which is what
    // makes its scrollable scroll.
    let node = if natural.bounds().height > room {
        content.as_widget_mut().layout(
            tree,
            renderer,
            &layout::Limits::new(Size::ZERO, Size::new(bounds.width, room)),
        )
    } else {
        natural
    };
    let drawn = node.bounds();
    // At the start edge (the end edge under RTL), and inside the window.
    let x = if end_aligned {
        anchor.x + anchor.width - drawn.width
    } else {
        anchor.x
    };
    let x = x.min(bounds.width - drawn.width).max(0.0);
    let top = if above {
        anchor.y - gap - drawn.height
    } else {
        below
    };
    node.move_to(Point::new(x, top))
}

impl<Message> Dropdown<'_, '_, Message> {
    /// **The window**, which the list floats in: a scroll area around the trigger does not cut it.
    /// iced makes a new overlay for each pass and lays out only some, so the size is the one kept
    /// when the list was last laid out.
    fn window(&self) -> Rectangle {
        self.placed
            .as_ref()
            .map_or(self.viewport, |placed| Rectangle::with_size(placed.window))
    }
}

impl<Message> overlay::Overlay<Message, Theme, iced::Renderer> for Dropdown<'_, '_, Message> {
    fn layout(&mut self, renderer: &iced::Renderer, bounds: Size) -> layout::Node {
        *self.placed = Some(Placed {
            window: bounds,
            translation: self.translation,
        });
        place(
            self.content,
            self.tree,
            renderer,
            self.anchor,
            bounds,
            self.end_aligned,
            self.gap,
        )
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        self.content.as_widget().draw(
            self.tree,
            renderer,
            theme,
            style,
            layout,
            cursor,
            &self.window(),
        );
    }

    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.custom(None, layout.bounds(), &mut DropdownMark { enter: true });
        operate_dropdown(
            self.content,
            self.tree,
            self.gap,
            layout,
            renderer,
            operation,
        );
        operation.custom(None, layout.bounds(), &mut DropdownMark { enter: false });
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
        // **Escape asks, from the overlay**: a key has no place for a toast or a dialog to take it first, and the page is covered, so the
        // key never reaches a widget of the list's own. Where the application set a message for Escape, this stays quiet and the layer
        // publishes that one.
        if let Some(ask) = &self.asks_on_escape
            && !shell.is_event_captured()
            && matches!(
                event,
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(key::Named::Escape),
                    repeat: false,
                    ..
                })
            )
        {
            shell.publish(ask());
            *self.asked = true;
            shell.capture_event();
            return;
        }
        let window = self.window();
        self.content.as_widget_mut().update(
            self.tree, event, layout, cursor, renderer, clipboard, shell, &window,
        );
        // **The card keeps every press on it** (RFC-162 R-2). iced hands an event to the page beneath unless the overlay took it, and
        // the list took only what an item did: a press on the card's edge, or beside the scrollbar, fell through to the page (or, with
        // `on_close_menus`, closed the list and chose nothing). A press, a touch and a wheel turn on the card are the card's.
        if !shell.is_event_captured() && presses_the_card(event, cursor, layout.bounds()) {
            shell.capture_event();
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let own = self.content.as_widget().mouse_interaction(
            self.tree,
            layout,
            cursor,
            &self.window(),
            renderer,
        );
        // **No pointer shape and no hover beneath the card** (RFC-162 R-2): iced shows the page what is under the pointer whenever the
        // overlay answers `None`, and the card answered `None` wherever no item is. Over the card it answers the plain arrow.
        if own == mouse::Interaction::None && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Idle
        } else {
            own
        }
    }
}

/// A press of a button, or a finger down.
fn is_a_press(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. })
    )
}

/// Whether `event` is a press, a touch or a wheel turn that is on the card (`bounds`).
fn presses_the_card(event: &Event, cursor: mouse::Cursor, bounds: Rectangle) -> bool {
    match event {
        Event::Mouse(mouse::Event::ButtonPressed(_) | mouse::Event::WheelScrolled { .. }) => {
            cursor.is_over(bounds)
        }
        Event::Touch(iced_core::touch::Event::FingerPressed { position, .. }) => {
            bounds.contains(*position)
        }
        _ => false,
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for MenuAnchor<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<AnchorState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(AnchorState::default())
    }

    fn children(&self) -> Vec<Tree> {
        self.elements.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        // What the overlay was laid out in belongs to the build it was made for.
        let state = tree.state.downcast_mut::<AnchorState>();
        state.placed = None;
        // **A list that asked and is still open in this view has not been answered** (RFC-164 F-2): the page is no longer covered for it,
        // until it has closed. A closed one starts again.
        if self.elements.len() > 1 {
            state.released |= state.asked;
        } else {
            state.released = false;
        }
        state.asked = false;
        state.press_now = false;
        if let Some(context) = &self.context {
            // **A press belongs to one content and to one menu** (RFC-167 R-4): it is forgotten when this place is given another `id`,
            // and when the menu that it asked for has closed.
            // (A place never seen before has no owner yet, and a press made before its first `diff` is its own.)
            let same = state
                .owner
                .as_ref()
                .is_none_or(|owner| (context.same)(&**owner, &*context.owner));
            if !same {
                state.press = None;
                state.shown = false;
            }
            state.owner = Some(context.owner.clone());
            if self.elements.len() > 1 {
                state.shown = true;
            } else if state.shown {
                state.press = None;
                state.shown = false;
            }
        }
        tree.diff_children(&self.elements);
    }

    fn size(&self) -> Size<Length> {
        Widget::size(self.elements[0].as_widget())
    }

    fn size_hint(&self) -> Size<Length> {
        self.elements[0].as_widget().size_hint()
    }

    /// The trigger's own node: the dropdown takes no room.
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.elements[0]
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
        if self.elements.len() > 1 {
            let state = tree.state.downcast_mut::<AnchorState>();
            let mut mark = OpenMenu {
                own: self.ask.is_some(),
                released: state.released,
                app_press: state.told.app_press,
                press_now: false,
            };
            operation.custom(None, layout.bounds(), &mut mark);
            state.told = Told {
                app_press: mark.app_press,
            };
            state.press_now |= mark.press_now;
        }
        // While the list is open its trigger is marked as such: a layer that the list covers lets that one focus target through
        // (RFC-164 F-6). **Not the content of a context menu** (RFC-167): it is the application's own, and Enter on it presses it, which the
        // pointer cannot do beneath an open menu. It is covered as the rest of the page is, and has its focus back when the menu closes.
        let open = self.elements.len() > 1 && self.context.is_none();
        let trigger = &mut self.elements[0];
        marked(
            Part::Trigger,
            open,
            layout.bounds(),
            operation,
            |operation| {
                trigger
                    .as_widget_mut()
                    .operate(&mut tree.children[0], layout, renderer, operation);
            },
        );
        if self.elements.len() > 1 {
            self.reach(tree, layout.bounds(), renderer, operation);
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
        // A key that something before this widget took is an act elsewhere (RFC-167 R-4).
        let taken_before = shell.is_event_captured();
        self.elements[0].as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        if self.context.is_some() && !taken_before {
            self.update_context(tree, event, layout, cursor, renderer, shell);
        }
        // The layer handed over a press it did not take: the list is left, and asks (RFC-164 F-1).
        let state = tree.state.downcast_mut::<AnchorState>();
        if state.press_now && is_a_press(event) {
            state.press_now = false;
            if let Some(ask) = &self.ask {
                shell.publish(ask());
                state.asked = true;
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
        self.elements[0].as_widget().draw(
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
        self.elements[0].as_widget().mouse_interaction(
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
        let (trigger, rest) = self.elements.split_at_mut(1);
        let Tree {
            state, children, ..
        } = tree;
        let (trigger_tree, rest_trees) = children.split_at_mut(1);
        let mut found = Vec::new();
        found.extend(trigger[0].as_widget_mut().overlay(
            &mut trigger_tree[0],
            layout,
            renderer,
            viewport,
            translation,
        ));
        let anchor_state = state.downcast_mut::<AnchorState>();
        let asks_on_escape = self.ask.clone().filter(|_| !anchor_state.told.app_press);
        let press = anchor_state.press;
        let AnchorState { placed, asked, .. } = anchor_state;
        if let Some(content) = rest.first_mut() {
            let b = anchor_at(layout.bounds(), press);
            found.push(overlay::Element::new(Box::new(Dropdown {
                content,
                tree: &mut rest_trees[0],
                anchor: Rectangle {
                    x: b.x + translation.x,
                    y: b.y + translation.y,
                    ..b
                },
                end_aligned: self.end_aligned,
                gap: self.gap,
                viewport: *viewport,
                translation,
                placed,
                asks_on_escape,
                asked,
            })));
        }
        match found.len() {
            0 => None,
            1 => found.pop(),
            _ => Some(overlay::Group::with_children(found).overlay()),
        }
    }
}

impl<Message> MenuAnchor<'_, Message> {
    /// What the reader does on the content of a context menu (RFC-167): an act on it forgets the press, and the asks are heard. Called
    /// only with an event that nothing before this widget took, so a key that is captured by now was taken by the content.
    fn update_context(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(ask) = self.context.as_ref().map(|context| context.ask.clone()) else {
            return;
        };
        let bounds = layout.bounds();
        // **An act of the reader on the content forgets the press** (R-4): a press or a touch on it, and a key that it took. A wheel, a
        // pointer move and an act elsewhere do not.
        let act = match event {
            // (A finger moves the cursor too. Its own `position` is the window's, which is not where a scrolled row is laid out.)
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => cursor.is_over(bounds),
            Event::Keyboard(keyboard::Event::KeyPressed { .. }) => shell.is_event_captured(),
            _ => false,
        };
        if act {
            tree.state.downcast_mut::<AnchorState>().press = None;
        }
        if shell.is_event_captured() {
            return;
        }
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) => {
                // **The pointer asks only where the keyboard can** (R-5).
                if let Some(at) = cursor.position_over(bounds)
                    && !self.targets(tree, layout, renderer).is_empty()
                {
                    tree.state.downcast_mut::<AnchorState>().press = Some(at - bounds.position());
                    shell.publish(ask());
                    shell.capture_event();
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(named),
                modifiers,
                repeat: false,
                ..
            }) if (*named == key::Named::ContextMenu && modifiers.is_empty())
                || (*named == key::Named::F10 && *modifiers == keyboard::Modifiers::SHIFT) =>
            {
                // By a key: beside the content, where the focus is in it.
                if self.targets(tree, layout, renderer).contains(&true) {
                    tree.state.downcast_mut::<AnchorState>().press = None;
                    shell.publish(ask());
                    shell.capture_event();
                }
            }
            _ => {}
        }
    }

    /// The content's focus targets, each as "has focus".
    fn targets(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
    ) -> Vec<bool> {
        let mut collect = Collect::default();
        self.elements[0].as_widget_mut().operate(
            &mut tree.children[0],
            layout,
            renderer,
            &mut collect,
        );
        collect.0
    }

    /// Offers the dropdown to the operation passing, which only the arrows' walk takes up.
    fn reach(
        &mut self,
        tree: &mut Tree,
        bounds: Rectangle,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let mut reach = Reach::default();
        operation.custom(None, bounds, &mut reach);
        if reach.wants == Wants::Nothing {
            return;
        }
        let Tree {
            state, children, ..
        } = tree;
        // Not laid out since the rebuild: the dropdown is not there to be asked.
        let Some(placed) = state.downcast_ref::<AnchorState>().placed else {
            return;
        };
        let anchor = anchor_at(bounds, state.downcast_ref::<AnchorState>().press);
        let content = &mut self.elements[1];
        // Placed as the overlay is, from the trigger as it is now.
        let node = place(
            content,
            &mut children[1],
            renderer,
            Rectangle {
                x: anchor.x + placed.translation.x,
                y: anchor.y + placed.translation.y,
                ..anchor
            },
            placed.window,
            self.end_aligned,
            self.gap,
        );
        let layout = Layout::new(&node);
        match reach.wants {
            Wants::Nothing => {}
            Wants::Survey => {
                let mut collect = Collect::default();
                content
                    .as_widget_mut()
                    .operate(&mut children[1], layout, renderer, &mut collect);
                reach.items = collect.0;
                reach.answered = true;
                operation.custom(None, bounds, &mut reach);
            }
            Wants::Focus(at) => operate_dropdown(
                content,
                &mut children[1],
                self.gap,
                layout,
                renderer,
                &mut FocusItem { at, seen: 0 },
            ),
        }
    }
}

impl<'a, Message: 'a> From<MenuAnchor<'a, Message>> for Element<'a, Message> {
    fn from(anchor: MenuAnchor<'a, Message>) -> Self {
        Element::new(anchor)
    }
}

#[cfg(test)]
mod tests {
    use super::{AnchorState, MenuAnchor, Placed, offset_to_show, presses_the_card};
    use iced::widget::space;
    use iced::{Element, Size, Vector};
    use iced_core::widget::Tree;

    /// **What the card keeps** (RFC-162 R-2): a press and a wheel turn by the cursor, a finger by its own position. The finger is the one
    /// no scene can show here: iced's scroller inside the card takes any finger that is on it while the *cursor* is on it too, and every
    /// widget beneath reads the cursor, so a finger whose position is on the card with the cursor elsewhere is the case this rule exists
    /// for, and it is read as the rule's own answer.
    #[test]
    fn the_card_keeps_a_press_a_wheel_turn_and_a_finger_on_it() {
        use iced::{Point, Rectangle, mouse};
        use iced_core::{Event, touch};
        let card = Rectangle::new(Point::new(10.0, 10.0), Size::new(100.0, 50.0));
        let (on, off) = (Point::new(60.0, 30.0), Point::new(200.0, 200.0));
        let (over, away) = (mouse::Cursor::Available(on), mouse::Cursor::Available(off));
        let finger = |position| {
            Event::Touch(touch::Event::FingerPressed {
                id: touch::Finger(1),
                position,
            })
        };
        let wheel = Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 },
        });
        let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        assert!(presses_the_card(&press, over, card));
        assert!(presses_the_card(&wheel, over, card));
        assert!(
            !presses_the_card(&press, away, card),
            "a press with the cursor off the card is not the card's"
        );
        assert!(!presses_the_card(&wheel, away, card));
        assert!(
            presses_the_card(&finger(on), away, card),
            "a finger on the card is the card's, whatever the cursor says"
        );
        assert!(
            !presses_the_card(&finger(off), over, card),
            "a finger off the card is not the card's"
        );
        let lifted = Event::Touch(touch::Event::FingerLifted {
            id: touch::Finger(1),
            position: on,
        });
        let released = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
        assert!(
            !presses_the_card(&lifted, over, card),
            "a lift is not a press"
        );
        assert!(
            !presses_the_card(&released, over, card),
            "a release is not a press"
        );
    }

    /// RFC-123 ruling 2: what the overlay was laid out in belongs to the build it was made for.
    /// (Nothing else makes a dialog over an open menu silent *alone*: the `Hide` boolean has its
    /// own row in `inert`'s tests, and this is the other guard's.)
    #[test]
    fn a_rebuild_drops_what_the_overlay_was_laid_out_in() {
        let element: Element<'_, ()> =
            MenuAnchor::new(space(), Some(space().into()), false, 2.0).into();
        let mut tree = Tree::new(&element);
        tree.state.downcast_mut::<AnchorState>().placed = Some(Placed {
            window: Size::new(100.0, 100.0),
            translation: Vector::ZERO,
        });
        assert!(tree.state.downcast_ref::<AnchorState>().placed.is_some());

        element.as_widget().diff(&mut tree);

        assert!(
            tree.state.downcast_ref::<AnchorState>().placed.is_none(),
            "a rebuild kept the old placement"
        );
    }

    #[test]
    fn an_item_in_view_does_not_move_the_scroll() {
        assert_eq!(offset_to_show(50.0, 100.0, 60.0, 20.0, 2.0), 50.0);
    }

    #[test]
    fn an_item_below_the_view_scrolls_just_enough_to_show_its_ring() {
        // Bottom 140 + 2 of ring, in a view 100 tall.
        assert_eq!(offset_to_show(0.0, 100.0, 120.0, 20.0, 2.0), 42.0);
    }

    #[test]
    fn an_item_above_the_view_scrolls_to_show_its_ring() {
        assert_eq!(offset_to_show(80.0, 100.0, 30.0, 20.0, 2.0), 28.0);
    }

    #[test]
    fn the_first_item_never_scrolls_above_the_start() {
        assert_eq!(offset_to_show(10.0, 100.0, 1.0, 20.0, 2.0), 0.0);
    }
}
