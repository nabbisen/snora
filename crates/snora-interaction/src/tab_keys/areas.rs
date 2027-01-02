//! The scroll areas of a window, as an operation sees them: which are Tab stops, which one the four keys scroll, and how one is moved
//! (RFC-169).
//!
//! An area is an iced `scrollable` of the application's own. It has no focus state, so "this area has focus" is kept by
//! [`TabKeys`](super::TabKeys), under the **address of iced's own state for it** (the identity iced gives the area: its scroll offset
//! lives there), together with the sequence of every area's address in the window and **the area's place in the tree** (R-7). An
//! address is given again to another area once it is freed; it names the same one only where it is at the same place, under the same
//! kinds of widget. When anything differs the focus is let go of, and never moved to another area.

use crate::sequence::Start;
use iced::Rectangle;
use iced_core::Vector;
use iced_core::widget::Id;
use iced_core::widget::operation::{
    Focusable, Operation, Scrollable,
    scrollable::{AbsoluteOffset, RelativeOffset},
};

/// The id snora's own scrollables carry (a dialog's or sheet's own scrolling, a menu's or a select's list): they are not the
/// application's areas, get no stop, and scroll as before.
pub(crate) const OWN: &str = "snora-own-scroll-area";
/// The id of a dialog's and a sheet's own scrolling: an area like any other.
pub(crate) const SURFACE: &str = "snora-surface-scroll-area";

/// Said by a layer above the page that takes the pointer where it is (a toast's card), with its bounds: a press there is that layer's, and
/// chooses no area beneath it (RFC-169 R-9).
pub(crate) struct PressCover;

/// Said by a `render` with how tall a line's target is in its text, so that `answer_tab` around it turns a page as it does.
pub(crate) struct Line(pub f32);

/// Asked of an operation by a layer that is covered: does it want the areas of what is covered withheld (`true`), and told of each one
/// by [`Covered`] instead? Only an operation that answers is given less than before; an application's own `scroll_to` is not asked.
pub(crate) struct HidesCovered(pub bool);

/// "An area is here and you may not have it": its address, in the place the area would have been.
pub(crate) struct Covered(pub usize);

/// Where an area is in the tree of widgets: from the area up to the root, the index of each node among its siblings and its kind (R-7).
pub(crate) type Place = Vec<(usize, iced_core::widget::tree::Tag)>;

#[derive(Debug, Clone)]
pub(crate) struct Area {
    /// The address of iced's state for it: its identity.
    pub ptr: usize,
    pub bounds: Rectangle,
    pub content: Rectangle,
    /// How far its own content is scrolled.
    pub x: f32,
    pub y: f32,
    pub parents: Vec<usize>,
    pub controls: usize,
    pub holds_focus: bool,
    pub reachable: bool,
    /// A list, a rail or a toast of snora's: it scrolls by itself, and is here only for where its content is.
    pub own: bool,
    /// A dialog's or a sheet's own scrolling.
    pub surface: bool,
    /// Its place in the tree, where the tree holds it. **An area that the tree does not hold is not a Tab stop**: its identity could not be
    /// told from another's (R-7).
    pub place: Option<Place>,
}

impl Area {
    /// It has more to show, down the page.
    pub fn over(&self) -> bool {
        !self.own && self.content.height > self.bounds.height + 1.0
    }
    /// It is a Tab stop (R-3): it has more to show, no control in it, and room: an area a layout left no room for (0 px) is not.
    pub fn stop(&self) -> bool {
        self.over() && self.controls == 0 && self.bounds.width >= 1.0 && self.bounds.height >= 1.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Stop {
    Control(usize),
    Area(usize),
}

/// Where a starting point of Tab is, in the order of the stops: on an item, or in the gap before it (a disabled control).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum At {
    On(usize),
    Gap(usize),
}

#[derive(Default, Debug)]
pub(crate) struct Seen {
    /// Where every control is on the screen (a press on one is a press on a control).
    pub control_rects: Vec<Rectangle>,
    /// What a layer above took the pointer with (a toast's card): a press there chooses nothing beneath it (R-9).
    pub covers: Vec<Rectangle>,
    /// The tallest [`Line`] a `render` inside reports.
    pub line: f32,
    /// Every starting point a control reports (a click on it, or a disabled one that had focus), with when it was made.
    pub marks: Vec<(u64, At)>,
    /// Every area the layers hold, in order, reachable or not.
    pub areas: Vec<Area>,
    /// The Tab stops in reading order: every control, and every reachable area that has more to show and no control in it.
    pub order: Vec<Stop>,
    pub focused: Option<usize>,
    pub controls: usize,
    stack: Vec<usize>,
    pending: Option<usize>,
    asked: bool,
}

impl Seen {
    pub fn stops(&self) -> Vec<Stop> {
        self.order
            .iter()
            .copied()
            .filter(|s| match s {
                Stop::Control(_) => true,
                Stop::Area(i) => {
                    let a = &self.areas[*i];
                    a.reachable && a.stop() && a.place.is_some()
                }
            })
            .collect()
    }
    pub fn area_stops(&self) -> usize {
        self.stops()
            .iter()
            .filter(|s| matches!(s, Stop::Area(_)))
            .count()
    }
    pub fn signature(&self) -> Vec<usize> {
        self.areas
            .iter()
            .filter(|a| !a.own && !a.surface && a.reachable)
            .map(|a| a.ptr)
            .collect()
    }
    pub fn find(&self, ptr: usize) -> Option<usize> {
        self.areas.iter().position(|a| a.ptr == ptr)
    }
    /// R-2: what the keys scroll, with no area held. The innermost reachable area that scrolls around the focused control; else the
    /// only outer one; else none.
    pub fn named(&self) -> Option<usize> {
        let inner = self
            .areas
            .iter()
            .enumerate()
            .rfind(|(_, a)| a.reachable && a.holds_focus && a.over())
            .map(|(i, _)| i);
        inner.or_else(|| {
            let outer: Vec<usize> = self
                .areas
                .iter()
                .enumerate()
                .filter(|(_, a)| {
                    a.reachable
                        && a.over()
                        && !a
                            .parents
                            .iter()
                            .any(|p| self.areas[*p].reachable && self.areas[*p].over())
                })
                .map(|(i, _)| i)
                .collect();
            (outer.len() == 1).then(|| outer[0])
        })
    }
    /// R-9: the innermost area that scrolls around the press at `p`, if the press is on no control. It has to be one the pointer can reach.
    pub fn pressed(&self, p: iced::Point, window: Rectangle) -> Option<usize> {
        if self.covers.iter().any(|r| r.contains(p))
            || self.control_rects.iter().any(|r| r.contains(p))
        {
            return None;
        }
        (0..self.areas.len())
            .filter(|i| self.areas[*i].reachable && self.areas[*i].over())
            .filter(|i| self.visible(*i, window).is_some_and(|r| r.contains(p)))
            .max_by_key(|i| self.areas[*i].parents.len())
    }
    /// The part of an area that is on the screen: its bounds, cut by every area around it and by the window.
    pub fn visible(&self, i: usize, window: Rectangle) -> Option<Rectangle> {
        let mut r = self.areas[i].bounds.intersection(&window)?;
        for p in &self.areas[i].parents {
            r = r.intersection(&self.areas[*p].bounds)?;
        }
        (r.width > 0.0 && r.height > 0.0).then_some(r)
    }
}

pub(crate) fn own(id: Option<&Id>) -> bool {
    id.is_some_and(|id| *id == Id::new(OWN))
}

pub(crate) fn address(state: &mut dyn Scrollable) -> usize {
    (state as *mut dyn Scrollable).cast::<()>() as usize
}

/// Looks at every area and every control, in the order iced walks them.
pub(crate) struct Survey<'a>(pub &'a mut Seen);

impl Operation for Survey<'_> {
    fn traverse(&mut self, o: &mut dyn FnMut(&mut dyn Operation)) {
        let pushed = self.0.pending.take();
        if let Some(p) = pushed {
            self.0.stack.push(p);
        }
        o(self);
        if pushed.is_some() {
            self.0.stack.pop();
        }
    }
    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        t: Vector,
        state: &mut dyn Scrollable,
    ) {
        let own = own(id);
        let s = &mut *self.0;
        let i = s.areas.len();
        let parents = s.stack.clone();
        // iced gives the content of a scrollable the layout it has *unscrolled*: what is inside an area that has been scrolled is where it
        // would be at offset 0. So the place an area really is on screen is its layout minus what every area around it is scrolled.
        let (sx, sy) = parents.iter().fold((0.0, 0.0), |(x, y), p| {
            (x + s.areas[*p].x, y + s.areas[*p].y)
        });
        let shift = |r: Rectangle| Rectangle {
            x: r.x - sx,
            y: r.y - sy,
            ..r
        };
        s.areas.push(Area {
            ptr: address(state),
            bounds: shift(bounds),
            content: shift(content),
            x: t.x,
            y: t.y,
            parents,
            controls: 0,
            holds_focus: false,
            reachable: true,
            own,
            surface: id.is_some_and(|id| *id == Id::new(SURFACE)),
            place: None,
        });
        s.order.push(Stop::Area(i));
        s.pending = Some(i);
    }
    fn focusable(&mut self, _: Option<&Id>, bounds: Rectangle, f: &mut dyn Focusable) {
        let s = &mut *self.0;
        let n = s.controls;
        s.controls += 1;
        s.order.push(Stop::Control(n));
        // Where it really is: its layout, less what every area around it is scrolled (as for the areas).
        let (sx, sy) = s.stack.iter().fold((0.0, 0.0), |(x, y), p| {
            (x + s.areas[*p].x, y + s.areas[*p].y)
        });
        // And only the part of it that the areas around it show: a row scrolled out of a list is not where a press can be.
        let shown = s.stack.iter().try_fold(
            Rectangle {
                x: bounds.x - sx,
                y: bounds.y - sy,
                ..bounds
            },
            |r, p| r.intersection(&s.areas[*p].bounds),
        );
        s.control_rects.extend(shown);
        for a in s.stack.clone() {
            s.areas[a].controls += 1;
            s.areas[a].holds_focus |= f.is_focused();
        }
        if f.is_focused() {
            s.focused = Some(n);
        }
    }
    fn custom(&mut self, _: Option<&Id>, bounds: Rectangle, state: &mut dyn std::any::Any) {
        if let Some(start) = state.downcast_ref::<Start>().filter(|s| s.is_set()) {
            // A click on a control, or a disabled control that had focus: reported right after its focus target, or in the gap before the next.
            let s = &mut *self.0;
            let at = if start.gap {
                At::Gap(s.order.len())
            } else {
                At::On(s.order.len().saturating_sub(1))
            };
            s.marks.push((start.tick, at));
        } else if state.downcast_ref::<PressCover>().is_some() {
            self.0.covers.push(bounds);
        } else if let Some(line) = state.downcast_ref::<Line>() {
            self.0.line = self.0.line.max(line.0);
        } else if let Some(ask) = state.downcast_mut::<HidesCovered>() {
            ask.0 = true;
            self.0.asked = true;
        } else if let Some(Covered(ptr)) = state.downcast_ref::<Covered>() {
            let s = &mut *self.0;
            let i = s.areas.len();
            s.areas.push(Area {
                ptr: *ptr,
                bounds,
                content: bounds,
                x: 0.0,
                y: 0.0,
                parents: s.stack.clone(),
                controls: 0,
                holds_focus: false,
                reachable: false,
                own: false,
                surface: false,
                place: None,
            });
            s.order.push(Stop::Area(i));
        }
    }
}

/// Scrolls the area at `ptr`: by a page (`Some(dy)`), or to its start or end (`snap`).
pub(crate) struct Move {
    pub ptr: usize,
    pub by: Option<f32>,
    pub snap: Option<f32>,
}

impl Operation for Move {
    fn traverse(&mut self, o: &mut dyn FnMut(&mut dyn Operation)) {
        o(self);
    }
    fn scrollable(
        &mut self,
        _: Option<&Id>,
        b: Rectangle,
        c: Rectangle,
        _: Vector,
        s: &mut dyn Scrollable,
    ) {
        if address(s) != self.ptr {
            return;
        }
        if let Some(dy) = self.by {
            s.scroll_by(AbsoluteOffset { x: 0.0, y: dy }, b, c);
        }
        if let Some(to) = self.snap {
            s.snap_to(RelativeOffset {
                x: None,
                y: Some(to),
            });
        }
    }
}

/// Focuses the control with this ordinal (the n-th the survey counted) and unfocuses the others; with `None`, unfocuses all.
pub(crate) struct FocusOrdinal(pub Option<usize>, pub usize);

impl Operation for FocusOrdinal {
    fn traverse(&mut self, o: &mut dyn FnMut(&mut dyn Operation)) {
        o(self);
    }
    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, f: &mut dyn Focusable) {
        if self.0 == Some(self.1) {
            f.focus();
        } else {
            f.unfocus();
        }
        self.1 += 1;
    }
    fn custom(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn std::any::Any) {
        // The keyboard has taken over: every starting point is over (as `sequential_focus` does).
        if let Some(start) = state.downcast_mut::<Start>() {
            start.clear();
        }
    }
}

/// Scrolls the outermost of `ancestors` that does not show the top of `to` so that it does (Tab onto an area that is out of view). Run
/// again, after a fresh look, for the next one in.
pub(crate) struct Reveal {
    /// The areas around it, outermost first: the address of each, and where it really is on screen.
    pub ancestors: Vec<(usize, Rectangle)>,
    pub to: Rectangle,
    pub done: bool,
}

impl Operation for Reveal {
    fn traverse(&mut self, o: &mut dyn FnMut(&mut dyn Operation)) {
        o(self);
    }
    fn scrollable(
        &mut self,
        _: Option<&Id>,
        b: Rectangle,
        c: Rectangle,
        _: Vector,
        s: &mut dyn Scrollable,
    ) {
        let me = address(s);
        let Some(&(_, b_real)) = self.ancestors.iter().find(|(p, _)| *p == me) else {
            return;
        };
        if self.done {
            return;
        }
        let b_raw = b;
        let b = b_real;
        let up = self.to.y - b.y;
        let down = (self.to.y + self.to.height.min(b.height)) - (b.y + b.height);
        let dy = if up < -0.5 {
            up
        } else if down > 0.5 {
            down
        } else {
            return;
        };
        s.scroll_by(AbsoluteOffset { x: 0.0, y: dy }, b_raw, c);
        self.done = true;
    }
}
