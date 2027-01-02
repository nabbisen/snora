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
//! **The stack stands aside from the control the keyboard is on** (RFC-160 R-3), when it is told what to stand aside
//! from ([`ToastStack::stands_aside_from`]):
//!
//! 1. it moves down, or up, along the side it stands on, **by the least distance that clears the control and its focus
//!    ring**;
//! 2. only if no move clears it, **the stack is laid out again no taller than the larger of the two spaces above and
//!    below the control**, and then it moves: its text scrolls, and a toast that no longer fits waits (its time does not
//!    run) and comes back when focus leaves. **A space is room only if a toast can be read in it** (the title and two
//!    lines of the message with the padding, or the whole toast if that is less, **and never more than half the room less
//!    the ring's reach**, which a window too low for a toast that can be read would otherwise ask for); if neither is, the
//!    stack stands at its own place, **no taller than half the window**, and covers part of the control, never all of it
//!    (a text editor that fills the page is one control as tall as the page; a control with less than that on both sides
//!    reaches past a stack half as tall as the room, so one side of its ring is in sight);
//! 3. it moves **at once** with the press that moved focus; **while a key is held** (repeat) it stays, and moves at
//!    the release; a window that loses focus ends the hold. **No timer**;
//! 4. **the pointer holds it in place and in height**, from when the pointer moves on it until the pointer leaves or a
//!    key is pressed; while a pointer button is down on it nothing moves it, so that a press that lands is a press on
//!    what the pointer was on.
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

use iced::alignment::Horizontal;
use iced::{Element, Length, Pixels, Rectangle, Size, Theme, Vector};
use iced_core::layout::{self, Layout};
use iced_core::time::Instant;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{Clipboard, Event, Point, Shell, Widget};
use iced_core::{mouse, overlay, renderer, window};

use crate::aside::ControlSeen;
use crate::inert::Refocus;
use crate::keyed::{Flags, belongs_on};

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
    /// Where the stack stood, and how tall it was, when it was last laid out freely.
    place: Place,
    /// A key is being held: the last key press said it repeats.
    repeating: bool,
    /// The pointer moved on the stack, and no key has been pressed since.
    pointer: bool,
    /// A pointer button or a finger is down on the stack.
    pressed: bool,
}

impl State {
    /// Whether the stack is held where it is, and as tall as it is.
    fn holds(&self) -> bool {
        self.repeating || self.pressed || (self.pointer && self.hovered.is_some())
    }
}

/// How the stack stands: how far it has moved from its own place, along its height, toward the middle of the window, and how tall it was
/// laid out. **Both are kept while the stack is held** (a stack that kept its place and not its height grew back under the pointer).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Place {
    by: f32,
    /// The room it was laid out in when no move cleared the control; `None`: all the room it has.
    shorter: Option<f32>,
}

/// What the stack stands aside from, and where it stands.
struct Aside<'a> {
    focus: ControlSeen,
    /// How tall a toast must be to be read in, given the host's text size: the title, two lines of the message and the padding.
    readable: Box<dyn Fn(f32) -> f32 + 'a>,
    /// How far outside a control its focus ring reaches.
    reach: f32,
    /// The margin the layer leaves round the stack.
    margin: f32,
    /// Which side of the window the stack stands against, across.
    horizontal: Horizontal,
    /// Whether it stands at the top (and moves down) or at the bottom (and moves up).
    top: bool,
}

/// The least `s >= 0` and no more than `room`, by which `boxes` moved `sign * s` along an axis stop meeting `f`; `boxes` and `f` are
/// `(start, end)` on that axis. `None` if there is none.
fn clear(boxes: &[(f32, f32)], f: (f32, f32), sign: f32, room: f32) -> Option<f32> {
    let meets = |s: f32| {
        boxes
            .iter()
            .any(|(lo, hi)| lo + sign * s < f.1 - 0.01 && hi + sign * s > f.0 + 0.01)
    };
    let mut candidates = vec![0.0f32];
    for (lo, hi) in boxes {
        candidates.push(if sign > 0.0 { f.1 - lo } else { hi - f.0 });
    }
    candidates.retain(|c| *c >= 0.0 && *c <= room + 0.01);
    candidates.sort_by(f32::total_cmp);
    candidates.into_iter().find(|c| !meets(*c))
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
    aside: Option<Aside<'a>>,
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
            aside: None,
        }
    }

    /// The stack stands aside from the control `focus` says the keyboard is on, and from the ring `reach` px round it (RFC-160 R-3).
    /// `margin` is what the layer leaves round the stack, `horizontal` the side it stands against across the window, and `top`
    /// whether it stands at the top. `readable` says how tall a toast must be to be read in, from the host's text size: a space beside
    /// the control is room only if it is that tall (or the toast is less). A stack not told this does not move.
    #[must_use]
    pub fn stands_aside_from(
        mut self,
        focus: ControlSeen,
        reach: f32,
        margin: f32,
        horizontal: Horizontal,
        top: bool,
        readable: impl Fn(f32) -> f32 + 'a,
    ) -> Self {
        self.aside = Some(Aside {
            focus,
            readable: Box::new(readable),
            reach,
            margin,
            horizontal,
            top,
        });
        self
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
            // A line's target, as every area keeps: it grows with the toast's text.
            overlap: crate::control::target_floor(
                self.grows
                    .and_then(|(_, body)| body)
                    .unwrap_or_else(|| iced_core::text::Renderer::default_size(renderer)),
                0.0,
            ),
            met: false,
            moved: false,
            scrolls: false,
        };
        self.children[at].as_widget_mut().operate(
            &mut tree.children[at],
            child_layout,
            renderer,
            &mut act,
        );
        // Taken when it moved, and at its end too when the toast has more to show (R-5); a toast whose text fits leaves the key to the page.
        if act.moved || act.scrolls {
            shell.capture_event();
        }
        if act.moved {
            shell.request_redraw();
        }
    }

    /// The distance, along the side the stack stands on, by which it clears the control and its ring: `Some(0.0)` if it is clear where
    /// it is (or has nothing to stand aside from), `None` if no distance within the room does it. `nodes` are the toasts' boxes in the
    /// stack's own coordinates, `size` the stack's, `avail` the room it has.
    fn clearing_move(
        &self,
        nodes: &[layout::Node],
        shown: &[bool],
        size: Size,
        avail: Size,
    ) -> Option<f32> {
        let Some(aside) = &self.aside else {
            return Some(0.0);
        };
        let Some(control) = aside.focus.get() else {
            return Some(0.0);
        };
        let ring = Rectangle {
            x: control.x - aside.reach,
            y: control.y - aside.reach,
            width: control.width + 2.0 * aside.reach,
            height: control.height + 2.0 * aside.reach,
        };
        let sign = if aside.top { 1.0 } else { -1.0 };
        let left = aside.margin
            + match aside.horizontal {
                Horizontal::Left => 0.0,
                Horizontal::Center => (avail.width - size.width) / 2.0,
                Horizontal::Right => avail.width - size.width,
            };
        let top = aside.margin
            + if aside.top {
                0.0
            } else {
                avail.height - size.height
            };
        // The toasts that are over the control's columns: the others cannot cover it.
        let across: Vec<(f32, f32)> = nodes
            .iter()
            .zip(shown)
            .filter(|(_, shown)| **shown)
            .map(|(node, _)| node.bounds())
            .filter(|b| {
                left + b.x < ring.x + ring.width - 0.01 && left + b.x + b.width > ring.x + 0.01
            })
            .map(|b| (top + b.y, top + b.y + b.height))
            .collect();
        clear(
            &across,
            (ring.y, ring.y + ring.height),
            sign,
            (avail.height - size.height).max(0.0),
        )
    }

    /// How tall the first shown toast must be to be read in: what [`Aside::readable`] says, or the whole toast if that is less.
    fn readable_height(&self, renderer: &iced::Renderer, shown: &[bool], heights: &[f32]) -> f32 {
        let Some(aside) = &self.aside else {
            return 0.0;
        };
        let Some(first) = shown.iter().position(|shown| *shown) else {
            return 0.0;
        };
        let host = iced_core::text::Renderer::default_size(renderer).0;
        (aside.readable)(host).min(heights[first])
    }

    /// The larger of the two spaces above and below the control and its ring, in the window less the layer's margins: how tall the stack
    /// may be when no move clears the control (RFC-160 R-3, 2).
    fn space_beside(&self, avail: Size) -> f32 {
        let Some(aside) = &self.aside else {
            return avail.height;
        };
        let Some(control) = aside.focus.get() else {
            return avail.height;
        };
        let above = control.y - aside.reach - aside.margin;
        let below = aside.margin + avail.height - (control.y + control.height + aside.reach);
        above.max(below).clamp(0.0, avail.height)
    }

    /// Lays the shown toasts out one above the next, each in what is left of `room`: their boxes, the widest, and the height.
    fn stack_up(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        shown: &[bool],
        room: f32,
        width: f32,
    ) -> (Vec<layout::Node>, f32, f32) {
        // As a column does for a child that does not fill.
        let child_limits = |height: f32| {
            layout::Limits::with_compression(
                Size::ZERO,
                Size::new(width, height),
                Size::new(false, true),
            )
        };
        let mut nodes = Vec::with_capacity(self.children.len());
        let mut widest = 0.0f32;
        let mut y = 0.0f32;
        for (i, (child, tree)) in self.children.iter_mut().zip(&mut tree.children).enumerate() {
            if !shown[i] {
                nodes.push(layout::Node::new(Size::ZERO));
                continue;
            }
            if y > 0.0 {
                y += self.spacing;
            }
            let left = (room - y).max(0.0);
            let node = child
                .as_widget_mut()
                .layout(tree, renderer, &child_limits(left));
            widest = widest.max(node.bounds().width);
            let height = node.bounds().height;
            nodes.push(node.move_to(Point::new(0.0, y)));
            y += height;
        }
        (nodes, widest, y)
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

/// Whether `position` is on a toast that is shown.
fn on_stack(tree: &Tree, layout: Layout<'_>, position: Point) -> bool {
    layout
        .children()
        .enumerate()
        .any(|(i, layout)| is_shown(tree, i) && layout.bounds().contains(position))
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

        // **Where the stack stands** (RFC-160 R-3). Held, it keeps its place and its height. Free, it moves by the least distance that
        // clears the control and its ring; if none does, it is laid out again no taller than the larger of the spaces beside the control,
        // and moves then.
        let (holding, kept) = (state.holds(), state.place);
        let mut shorter = if holding { kept.shorter } else { None };
        let (shown, mut nodes, widest, height, by) = loop {
            let room = shorter.unwrap_or(max.height);
            let shown = self.choose(&heights, &held, room);
            let (nodes, widest, y) = self.stack_up(tree, renderer, &shown, room, width);
            let size = Size::new(widest, y.min(room));
            let by = if holding {
                Some(kept.by.min((max.height - size.height).max(0.0)))
            } else {
                self.clearing_move(&nodes, &shown, size, max)
            };
            match by {
                Some(by) => break (shown, nodes, widest, size.height, by),
                None if shorter.is_none() => {
                    let space = self.space_beside(max);
                    // **Never more than half the room less the ring's reach** (a window so low that a toast that can be read is more than
                    // half of it): a control that has less than that on both sides reaches past a stack half as tall as the room, so one
                    // side of its ring, and some of the control with it, is always in sight.
                    let reach = self.aside.as_ref().map_or(0.0, |aside| aside.reach);
                    let need = self
                        .readable_height(renderer, &shown, &heights)
                        .min(max.height / 2.0 - reach);
                    if space < need {
                        // **Neither space is room: a toast cannot be read in it** (a text editor that fills the page is one control as
                        // tall as the page). The stack stands at its own place, no taller than half the window, and covers some of
                        // the control, never all of it; what does not fit scrolls or waits.
                        let half = max.height / 2.0;
                        shorter = Some(half);
                        let shown = self.choose(&heights, &held, half);
                        let (nodes, widest, y) = self.stack_up(tree, renderer, &shown, half, width);
                        break (shown, nodes, widest, y.min(half), 0.0);
                    }
                    shorter = Some(space);
                }
                None => break (shown, nodes, widest, size.height, 0.0),
            }
        };

        // A stack at the top moves down inside its own box; one at the bottom grows its box upward, and its toasts stay at the top of it.
        let at_top = self.aside.as_ref().is_some_and(|aside| aside.top);
        if at_top && by > 0.0 {
            nodes = nodes
                .into_iter()
                .map(|node| {
                    let at = node.bounds();
                    node.move_to(Point::new(at.x, at.y + by))
                })
                .collect();
        }

        // The watch looks at the page only while there is a toast to stand aside.
        if let Some(aside) = &self.aside {
            aside.focus.want(shown.iter().any(|shown| *shown));
        }
        let state = tree.state.downcast_mut::<State>();
        if !holding {
            state.place = Place { by, shorter };
        }
        state.shown = shown;
        state.focused = focused.map(|at| self.keys[at]);

        layout::Node::with_children(Size::new(widest, height + by), nodes)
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
                    // The card takes the pointer: a press on it chooses no text beneath it (RFC-169 R-9).
                    operation.custom(None, layout.bounds(), &mut crate::tab_keys::PressCover);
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
        // Whether the stack was held before this event: a hold that ends needs the layout again.
        let was_held = tree.state.downcast_ref::<State>().holds();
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
            // Where focus is when a key is pressed, before the key acts. **A key moves the stack at once**; one that is held (the
            // repeat) holds it where it is until the release, and the pointer's hold ends.
            Event::Keyboard(iced_core::keyboard::Event::KeyPressed { repeat, .. }) => {
                self.remember(tree, layout, renderer);
                let state = tree.state.downcast_mut::<State>();
                state.repeating = *repeat;
                state.pointer = false;
            }
            Event::Keyboard(iced_core::keyboard::Event::KeyReleased { .. }) => {
                tree.state.downcast_mut::<State>().repeating = false;
            }
            // A window that is not given the release must not leave the stack waiting for it.
            Event::Window(window::Event::Unfocused) => {
                let state = tree.state.downcast_mut::<State>();
                state.repeating = false;
                state.pressed = false;
            }
            // **The pointer holds the stack from when it moves on it** (not from where it happens to rest: a stack that arrives under
            // a resting pointer is not held), until it leaves or a key is pressed.
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                let on = on_stack(tree, layout, *position);
                tree.state.downcast_mut::<State>().pointer = on;
            }
            Event::Mouse(mouse::Event::CursorLeft) => {
                tree.state.downcast_mut::<State>().pointer = false;
            }
            // While a button or a finger is down on it nothing moves it: a press that lands is a press on what the pointer was on.
            Event::Mouse(mouse::Event::ButtonPressed(_)) => {
                let on = hovered.is_some();
                tree.state.downcast_mut::<State>().pressed |= on;
            }
            Event::Touch(iced_core::touch::Event::FingerPressed { position, .. }) => {
                let on = on_stack(tree, layout, *position);
                tree.state.downcast_mut::<State>().pressed |= on;
            }
            Event::Mouse(mouse::Event::ButtonReleased(_))
            | Event::Touch(
                iced_core::touch::Event::FingerLifted { .. }
                | iced_core::touch::Event::FingerLost { .. },
            ) => {
                tree.state.downcast_mut::<State>().pressed = false;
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

        // A hold that ended with this event: the stack moves now (the release, the pointer leaving, a key after the pointer).
        if was_held && !tree.state.downcast_ref::<State>().holds() {
            shell.invalidate_layout();
            shell.request_redraw();
        }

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
