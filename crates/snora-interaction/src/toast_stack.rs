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
//! - a toast taller than the room is laid out in the room there is, and its
//!   text is cut at the bottom of its box.
//!
//! A waiting toast is not drawn, takes no event and reports nothing to an
//! operation, so it is no focus target.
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

use iced::{Element, Length, Rectangle, Size, Theme, Vector};
use iced_core::layout::{self, Layout};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{Clipboard, Event, Point, Shell, Widget};
use iced_core::{mouse, overlay, renderer, window};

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
    /// What the application was last told of each key: is it waiting?
    told: Vec<(u64, bool)>,
    /// Whether this stack has reported yet. One just built has not.
    introduced: bool,
}

/// What a [`ToastStack`] tells about one of its toasts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastReport {
    /// There is no room for it.
    Waiting,
    /// It is on screen.
    Shown,
    /// Keyboard focus is not on it. Said only by a stack just built.
    FocusLost,
    /// The pointer is not on it. Said only by a stack just built.
    PointerLeft,
}

/// What the stack tells the application: the toast's key, and what about it.
type Report<'a, Message> = Box<dyn Fn(u64, ToastReport) -> Message + 'a>;

/// A column of toasts that shows those that fit, and follows each by its key.
pub struct ToastStack<'a, Message> {
    children: Vec<Element<'a, Message>>,
    keys: Vec<u64>,
    newest_first: bool,
    spacing: f32,
    report: Option<Report<'a, Message>>,
}

impl<'a, Message> ToastStack<'a, Message> {
    /// `toasts` in the order they are drawn, top to bottom, each with its key.
    /// `newest_first` says that the first of them is the newest (a stack at the
    /// top of the window); otherwise the last is.
    pub fn new(toasts: Vec<(u64, Element<'a, Message>)>, newest_first: bool, spacing: f32) -> Self {
        let (keys, children) = toasts.into_iter().unzip();
        Self {
            children,
            keys,
            newest_first,
            spacing,
            report: None,
        }
    }

    /// Tell the application when a toast starts waiting and when a waiting one
    /// is shown. A toast that never waited is not told, **except by a stack just
    /// built,** which tells the whole state of every toast, once.
    pub fn report(mut self, report: impl Fn(u64, ToastReport) -> Message + 'a) -> Self {
        self.report = Some(Box::new(report));
        self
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
        let shown = tree.state.downcast_ref::<State>().shown.clone();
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
        tree.state.downcast_mut::<State>().focused = focused;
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

impl<Message> Widget<Message, Theme, iced::Renderer> for ToastStack<'_, Message> {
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
            let mut old: Vec<(u64, Tree)> = state
                .keys
                .iter()
                .copied()
                .zip(tree.children.drain(..))
                .collect();
            tree.children = self
                .keys
                .iter()
                .zip(&self.children)
                .map(|(key, child)| {
                    old.iter()
                        .position(|(old, _)| old == key)
                        .map_or_else(|| Tree::new(child), |at| old.swap_remove(at).1)
                })
                .collect();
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
        // As a column does for a child that does not fill.
        let child_limits = |height: f32| {
            layout::Limits::with_compression(
                Size::ZERO,
                Size::new(max.width, height),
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
            Event::Window(window::Event::RedrawRequested(_)) => {
                self.remember(tree, layout, renderer);
                if let Some(report) = &self.report {
                    let state = tree.state.downcast_mut::<State>();
                    // **A stack just built says all it has.** It cannot know what
                    // an earlier one said (the application's view may wrap
                    // `snora::render` differently from one frame to the next), and a
                    // hold left in the application's books is never let go: of a
                    // toast that was waiting, or one the reader was on.
                    let first = !std::mem::replace(&mut state.introduced, true);
                    let mut told = Vec::with_capacity(self.keys.len());
                    for (i, &key) in self.keys.iter().enumerate() {
                        // Not for the toast the reader is on now: what its controls
                        // said of that may already be in the application's books.
                        if first && state.focused != Some(key) {
                            shell.publish(report(key, ToastReport::FocusLost));
                        }
                        if first && state.hovered != Some(key) {
                            shell.publish(report(key, ToastReport::PointerLeft));
                        }
                        let waiting = state.shown.get(i) != Some(&true);
                        let was = state.told.iter().find(|(k, _)| *k == key).map(|t| t.1);
                        // After that, news is a change: started waiting, or stopped.
                        if first || waiting != was.unwrap_or(false) {
                            let news = if waiting {
                                ToastReport::Waiting
                            } else {
                                ToastReport::Shown
                            };
                            shell.publish(report(key, news));
                        }
                        told.push((key, waiting));
                    }
                    state.told = told;
                }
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

impl<'a, Message: 'a> From<ToastStack<'a, Message>> for Element<'a, Message> {
    fn from(stack: ToastStack<'a, Message>) -> Self {
        Element::new(stack)
    }
}
