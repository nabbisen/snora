//! [`ToastStack`]: the column of toasts, including the case where they do not
//! all fit.
//!
//! **What is shown.** The newest toasts that fit whole, counted from the anchor
//! edge; the older ones wait, and come back as room is made. Three things come
//! before that:
//!
//! - **a toast the reader is on is never pushed out** (a control of it has
//!   keyboard focus, or the pointer is on it): it is shown first, and the
//!   oldest toast nobody is on waits instead;
//! - **at least one toast is always shown:** the one the reader is on, else the
//!   newest;
//! - a toast taller than the room is laid out in the room there is, and what it
//!   says scrolls inside it (RFC-160): its mark and its close control stay.
//!
//! **A toast grows with the text** (RFC-160 R-1): [`ToastStack::width_with_text`] gives each
//! the width it has at 16 px body text, in proportion to the body text above that, up to the
//! room the stack has. Page Up, Page Down, Home and End, with focus anywhere on a toast, scroll
//! that toast's text: the stack answers them, because the close control is not inside the scroll
//! area and a scroll area that answers only for focus inside it would never hear them.
//!
//! A waiting toast is not drawn, takes no event and reports nothing to an
//! operation, so it is no focus target.
//!
//! **The stack keeps each toast's time** (0.70, RFC-148). A toast's time runs only
//! while it is shown and neither the keyboard nor the pointer is on it; when a hold
//! ends, the whole of it starts again. When it runs out, the stack publishes the
//! toast's [`Expiry::publish`] message, once, and the application removes the toast.
//! So:
//!
//! - the time is read **only from the redraw event**, never from a clock, so a test
//!   decides what time it is;
//! - a deadline means **at or after**: a late redraw makes a toast late, never lost;
//! - the stack **asks for its wake-up on every update it gets**. iced keeps one
//!   pending time for a window and a later request replaces it, so a stack that asked
//!   only on a redraw would lose its wake-up to any widget that asked for a later one;
//! - a stack **just built** gives every toast its whole time: it cannot know how much
//!   was left;
//! - a toast **replaced under the same id** by another text or lifetime
//!   ([`Expiry::of`]) gets its whole time.
//!
//! **State follows a toast by its id, not by its place** (RFC-120 D-2). iced
//! keeps a widget's state by position, so when one toast of a stack goes, the
//! next would move into its place and inherit its focus. Here the child state is
//! reordered by key before it is compared. If the toast that held focus goes,
//! focus moves to its neighbour among the toasts still there: the one after it in
//! the old order, else the one before; and if none is left, nowhere (RFC-120
//! R-1, with the stack as the group). **A toast that starts waiting never moves
//! focus,** because a toast with focus does not start waiting.
//!
//! **A known limit:** if the reader presses Tab in the very frame in which the
//! focused toast is closed from elsewhere, focus goes to the neighbour of the
//! toast last seen focused, not where Tab put it. It has not been observed, and
//! it is not tested.
//!
//! Like [`Inert`](crate::Inert), it is public because the engine builds it, and
//! it is not for applications.

use std::time::Duration;

use iced::{Element, Length, Pixels, Rectangle, Size, Theme, Vector};
use iced_core::layout::{self, Layout};
use iced_core::time::Instant;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{Clipboard, Event, Point, Shell, Widget};
use iced_core::{mouse, overlay, renderer, window};

use crate::inert::Refocus;
use crate::keyed::{Flags, belongs_on};

/// How much of a page of a toast's text is shown again after Page Down or Page Up, so that a reader keeps their place.
const PAGE_OVERLAP: f32 = 24.0;

#[derive(Default)]
struct State {
    /// The keys the child trees are in the order of.
    keys: Vec<u64>,
    /// The keys before they last changed.
    previous: Vec<u64>,
    /// The key of the toast that held focus when last looked.
    focused: Option<u64>,
    /// The key of the shown toast the pointer is on.
    hovered: Option<u64>,
    /// Which children are shown, as the last layout chose.
    shown: Vec<bool>,
    /// Each toast's countdown, in the order of the child trees.
    timers: Vec<Timer>,
    /// What the pointer and the keyboard were on when the timers were last counted.
    counted: (Option<u64>, Option<u64>),
}

/// One toast's countdown.
#[derive(Clone, Copy, Default)]
struct Timer {
    /// The [`Expiry::of`] it was started for.
    of: u64,
    /// When it runs out; `None` while its time does not run.
    deadline: Option<Instant>,
    /// Its message has been published, which happens once.
    done: bool,
}

/// What ends a toast that does not stay: how long it is shown for, and what to publish then.
///
/// **Not for applications:** public because `snora`'s toast layer builds it.
#[derive(Debug, Clone)]
pub struct Expiry<Message> {
    /// The whole time a reader has with it.
    pub after: Duration,
    /// Which toast this is, apart from its key: a hash of what it says. When it changes, the time
    /// starts again.
    pub of: u64,
    /// Published once, when the time has run out.
    pub publish: Message,
}

/// A column of toasts that shows those that fit, and follows each by its key.
///
/// **Not for applications:** public because `snora`'s toast layer builds it.
pub struct ToastStack<'a, Message> {
    children: Vec<Element<'a, Message>>,
    keys: Vec<u64>,
    newest_first: bool,
    spacing: f32,
    /// In the order of `keys`; `None` for a toast that stays.
    expiries: Vec<Option<Expiry<Message>>>,
    /// The width at 16 px body text, and the body text it grows with (`None`: the host's). `None` gives each toast the room.
    grows: Option<(f32, Option<Pixels>)>,
}

impl<'a, Message> ToastStack<'a, Message> {
    /// `toasts` in the order they are drawn, top to bottom, each with its key.
    /// `newest_first` says that the first of them is the newest (a stack at the
    /// top of the window); otherwise the last is.
    pub fn new(toasts: Vec<(u64, Element<'a, Message>)>, newest_first: bool, spacing: f32) -> Self {
        let (keys, children): (Vec<u64>, Vec<_>) = toasts.into_iter().unzip();
        let expiries = keys.iter().map(|_| None).collect();
        Self {
            expiries,
            children,
            keys,
            newest_first,
            spacing,
            grows: None,
        }
    }

    /// Each toast is `base` wide at 16 px body text, and wider in proportion to `body` (`None`: the host's text size) above
    /// that, never wider than the room the stack has (RFC-160 R-1). A stack not told this gives each toast the room.
    #[must_use]
    pub fn width_with_text(mut self, base: f32, body: Option<Pixels>) -> Self {
        self.grows = Some((base, body));
        self
    }

    /// When each toast ends, in the order given to [`new`](Self::new); `None` for one that stays.
    /// A stack not told this keeps no time.
    pub fn expiries(mut self, expiries: Vec<Option<Expiry<Message>>>) -> Self {
        debug_assert_eq!(expiries.len(), self.keys.len());
        self.expiries = expiries;
        self
    }

    /// The keys of the shown toasts the pointer and the keyboard are on **now**.
    fn on_now(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
    ) -> (Option<u64>, Option<u64>) {
        let state = tree.state.downcast_ref::<State>();
        let (hovered, shown) = (state.hovered, state.shown.clone());
        let mut focused = None;
        for (i, ((child, tree), layout)) in self
            .children
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
            .enumerate()
        {
            if shown.get(i) != Some(&true) {
                continue;
            }
            let mut flags = Flags::default();
            child
                .as_widget_mut()
                .operate(tree, layout, renderer, &mut flags);
            if flags.0.contains(&true) {
                focused = Some(self.keys[i]);
                break;
            }
        }
        (hovered, focused)
    }

    /// At a redraw: start, stop and end the countdowns, by the time the redraw gives.
    fn count_down(&self, state: &mut State, now: Instant, shell: &mut Shell<'_, Message>)
    where
        Message: Clone,
    {
        state.counted = (state.hovered, state.focused);
        state.timers.resize(self.keys.len(), Timer::default());
        for (i, (timer, expiry)) in state.timers.iter_mut().zip(&self.expiries).enumerate() {
            let Some(expiry) = expiry else {
                *timer = Timer::default();
                continue;
            };
            if timer.of != expiry.of {
                *timer = Timer {
                    of: expiry.of,
                    ..Timer::default()
                };
            }
            if timer.done {
                continue;
            }
            let key = Some(self.keys[i]);
            let runs =
                state.shown.get(i) == Some(&true) && state.focused != key && state.hovered != key;
            match timer.deadline {
                _ if !runs => timer.deadline = None,
                // At or after. A time too long to add up to never comes.
                None => timer.deadline = now.checked_add(expiry.after),
                Some(deadline) if now >= deadline => {
                    shell.publish(expiry.publish.clone());
                    timer.done = true;
                    timer.deadline = None;
                }
                Some(_) => {}
            }
        }
    }

    /// The index of the first child holding focus.
    fn focused_child(
        &mut self,
        tree: &mut Tree,
        nodes: &[layout::Node],
        renderer: &iced::Renderer,
    ) -> Option<usize> {
        self.children
            .iter_mut()
            .zip(&mut tree.children)
            .zip(nodes)
            .position(|((child, tree), node)| {
                let mut flags = Flags::default();
                child
                    .as_widget_mut()
                    .operate(tree, Layout::new(node), renderer, &mut flags);
                flags.0.contains(&true)
            })
    }

    /// Notes which toast holds focus **now**: a key can press the control that
    /// closes it, and by the next layout it is gone.
    fn remember(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &iced::Renderer) {
        let (_, focused) = self.on_now(tree, layout, renderer);
        tree.state.downcast_mut::<State>().focused = focused;
    }

    /// **Page Up, Page Down, Home and End scroll the text of the toast that has focus** (RFC-160 R-2), including when the focus is on
    /// its close control, which is outside the scroll area and so never "inside" it. A key the toast's own content took is not
    /// answered again, and a toast whose text fits does not take the key: it goes on to the page.
    fn page_keys(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        shell: &mut Shell<'_, Message>,
    ) {
        if shell.is_event_captured() {
            return;
        }
        let Some(motion) = crate::sheet::motion(event) else {
            return;
        };
        let (_, focused) = self.on_now(tree, layout, renderer);
        let Some(at) = focused.and_then(|key| self.keys.iter().position(|k| *k == key)) else {
            return;
        };
        let Some(child_layout) = layout.children().nth(at) else {
            return;
        };
        let mut act = crate::sheet::Move {
            motion,
            overlap: PAGE_OVERLAP,
            met: false,
            moved: false,
        };
        self.children[at].as_widget_mut().operate(
            &mut tree.children[at],
            child_layout,
            renderer,
            &mut act,
        );
        if act.moved {
            shell.capture_event();
            shell.request_redraw();
        }
    }

    /// Which children to show in `room`, given their heights and the ones the
    /// reader is on (focus first).
    fn choose(&self, heights: &[f32], held: &[usize], room: f32) -> Vec<bool> {
        let n = heights.len();
        let newest_to_oldest: Vec<usize> = if self.newest_first {
            (0..n).collect()
        } else {
            (0..n).rev().collect()
        };
        let mut shown = vec![false; n];
        let mut used: Option<f32> = None;
        let with = |used: Option<f32>, height: f32| match used {
            Some(used) => used + self.spacing + height,
            None => height,
        };
        // Half a pixel of slack: heights are sums of fractions.
        let fits = |used: Option<f32>, height: f32| with(used, height) <= room + 0.5;

        for &i in held {
            if !shown[i] && (used.is_none() || fits(used, heights[i])) {
                shown[i] = true;
                used = Some(with(used, heights[i]));
            }
        }
        for &i in &newest_to_oldest {
            if shown[i] {
                continue;
            }
            // The first is shown whatever its height; after it, stop at the
            // first that does not fit, so that no older toast passes a newer one.
            if used.is_some() && !fits(used, heights[i]) {
                break;
            }
            shown[i] = true;
            used = Some(with(used, heights[i]));
        }
        shown
    }
}

fn is_shown(tree: &Tree, i: usize) -> bool {
    tree.state.downcast_ref::<State>().shown.get(i) == Some(&true)
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for ToastStack<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            keys: self.keys.clone(),
            ..State::default()
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        if state.keys != self.keys {
            state.timers.resize(state.keys.len(), Timer::default());
            let mut old: Vec<(u64, Tree, Timer)> = state
                .keys
                .iter()
                .copied()
                .zip(tree.children.drain(..))
                .zip(state.timers.drain(..))
                .map(|((key, tree), timer)| (key, tree, timer))
                .collect();
            let (children, timers) = self
                .keys
                .iter()
                .zip(&self.children)
                .map(|(key, child)| {
                    old.iter().position(|(old, ..)| old == key).map_or_else(
                        || (Tree::new(child), Timer::default()),
                        |at| {
                            let (_, tree, timer) = old.swap_remove(at);
                            (tree, timer)
                        },
                    )
                })
                .unzip();
            tree.children = children;
            state.timers = timers;
            state.previous = std::mem::replace(&mut state.keys, self.keys.clone());
        }
        for (child, tree) in self.children.iter().zip(&mut tree.children) {
            tree.diff(child);
        }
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
        let max = limits.max();
        // **In proportion to the body text** (RFC-160 R-1), as a sheet's width is: never narrower than at 16 px, never wider than the room.
        let width = self.grows.map_or(max.width, |(base, body)| {
            let body = body.unwrap_or_else(|| iced_core::text::Renderer::default_size(renderer));
            (base * (body.0 / 16.0).max(1.0)).min(max.width)
        });
        // As a column does for a child that does not fill.
        let child_limits = |height: f32| {
            layout::Limits::with_compression(
                Size::ZERO,
                Size::new(width, height),
                Size::new(false, true),
            )
        };

        // Every toast at its own height, shown or not.
        let natural: Vec<layout::Node> = self
            .children
            .iter_mut()
            .zip(&mut tree.children)
            .map(|(child, tree)| {
                child
                    .as_widget_mut()
                    .layout(tree, renderer, &child_limits(f32::INFINITY))
            })
            .collect();
        let heights: Vec<f32> = natural.iter().map(|node| node.bounds().height).collect();

        // Where focus is. If the toast that held it has gone, it goes to the neighbour.
        let mut focused = self.focused_child(tree, &natural, renderer);
        let state = tree.state.downcast_ref::<State>();
        if focused.is_none()
            && let Some(was) = state.focused
            && !self.keys.contains(&was)
            && let Some(at) = belongs_on(&state.previous, &self.keys, was)
        {
            self.children[at].as_widget_mut().operate(
                &mut tree.children[at],
                Layout::new(&natural[at]),
                renderer,
                &mut Refocus { at: 0, seen: 0 },
            );
            focused = Some(at);
        }

        let state = tree.state.downcast_ref::<State>();
        let hovered = state
            .hovered
            .and_then(|key| self.keys.iter().position(|k| *k == key));
        let held: Vec<usize> = focused.into_iter().chain(hovered).collect();
        let shown = self.choose(&heights, &held, max.height);

        let mut nodes = Vec::with_capacity(self.children.len());
        let mut width = 0.0f32;
        let mut y = 0.0f32;
        for (i, (child, tree)) in self.children.iter_mut().zip(&mut tree.children).enumerate() {
            if !shown[i] {
                nodes.push(layout::Node::new(Size::ZERO));
                continue;
            }
            if y > 0.0 {
                y += self.spacing;
            }
            let room = (max.height - y).max(0.0);
            let node = child
                .as_widget_mut()
                .layout(tree, renderer, &child_limits(room));
            width = width.max(node.bounds().width);
            let height = node.bounds().height;
            nodes.push(node.move_to(Point::new(0.0, y)));
            y += height;
        }

        let state = tree.state.downcast_mut::<State>();
        state.shown = shown;
        state.focused = focused.map(|at| self.keys[at]);

        layout::Node::with_children(Size::new(width, y.min(max.height)), nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let shown = tree.state.downcast_ref::<State>().shown.clone();
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            for (i, ((child, tree), layout)) in self
                .children
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
                .enumerate()
            {
                if shown.get(i) == Some(&true) {
                    child
                        .as_widget_mut()
                        .operate(tree, layout, renderer, operation);
                }
            }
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
        // The toast the pointer is on, for the next layout.
        let hovered = layout
            .children()
            .enumerate()
            .find(|(i, layout)| is_shown(tree, *i) && cursor.is_over(layout.bounds()))
            .map(|(i, _)| self.keys[i]);
        tree.state.downcast_mut::<State>().hovered = hovered;

        match event {
            Event::Window(window::Event::RedrawRequested(now)) => {
                self.remember(tree, layout, renderer);
                self.count_down(tree.state.downcast_mut::<State>(), *now, shell);
            }
            // Where focus is when a key is pressed, before the key acts.
            Event::Keyboard(iced_core::keyboard::Event::KeyPressed { .. }) => {
                self.remember(tree, layout, renderer);
            }
            _ => {}
        }

        for (i, ((child, tree_of), layout)) in self
            .children
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
            .enumerate()
        {
            if tree.state.downcast_ref::<State>().shown.get(i) == Some(&true) {
                child.as_widget_mut().update(
                    tree_of, event, layout, cursor, renderer, clipboard, shell, viewport,
                );
            }
        }

        self.page_keys(tree, event, layout, renderer, shell);

        if self.expiries.iter().all(Option::is_none) {
            return;
        }
        // The pointer or the keyboard came to a toast or left one: a redraw gives the time by
        // which the countdowns stop or start. A window may not otherwise draw again.
        if !matches!(event, Event::Window(window::Event::RedrawRequested(_)))
            && self.on_now(tree, layout, renderer) != tree.state.downcast_ref::<State>().counted
        {
            shell.request_redraw();
        }
        // On every update, not only on a redraw: a later request from another widget replaces
        // the window's one pending time.
        let state = tree.state.downcast_ref::<State>();
        if let Some(next) = state.timers.iter().filter_map(|timer| timer.deadline).min() {
            shell.request_redraw_at(next);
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
        // **The viewport is cut to the stack's own box,** as a column cuts it. A
        // toast taller than the room is the whole of that box, so this is what
        // stops its text being drawn below it.
        let Some(viewport) = layout.bounds().intersection(viewport) else {
            return;
        };
        for (i, ((child, tree_of), layout)) in self
            .children
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .enumerate()
        {
            if is_shown(tree, i) {
                child
                    .as_widget()
                    .draw(tree_of, renderer, theme, style, layout, cursor, &viewport);
            }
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
            .enumerate()
            .filter(|(i, _)| is_shown(tree, *i))
            .map(|(_, ((child, tree), layout))| {
                child
                    .as_widget()
                    .mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        let shown = tree.state.downcast_ref::<State>().shown.clone();
        let overlays: Vec<_> = self
            .children
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
            .enumerate()
            .filter(|(i, _)| shown.get(*i) == Some(&true))
            .filter_map(|(_, ((child, tree), layout))| {
                child
                    .as_widget_mut()
                    .overlay(tree, layout, renderer, viewport, translation)
            })
            .collect();
        (!overlays.is_empty()).then(|| overlay::Group::with_children(overlays).overlay())
    }
}

impl<'a, Message: Clone + 'a> From<ToastStack<'a, Message>> for Element<'a, Message> {
    fn from(stack: ToastStack<'a, Message>) -> Self {
        Element::new(stack)
    }
}
