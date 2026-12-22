//! Bringing the focused control into view (RFC-147).
//!
//! [`Inert`](crate::Inert) asks, at each redraw, which widget state holds focus ([`find`]). When it
//! is another one than before ([`Focused::moved`]), focus has moved, and [`scroll`] moves every
//! scrollable that holds the control by the least distance that shows it, grown by its ring's reach.

use std::sync::atomic::{AtomicU64, Ordering};

use iced::{Rectangle, Size, Vector};
use iced_core::layout::Layout;
use iced_core::widget::operation::{Focusable, Operation, Scrollable, scrollable::AbsoluteOffset};
use iced_core::widget::{Id, Tree};

/// A number no other control state has had, taken when one is made. The address of a freed state
/// can be the next one's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Serial(u64);

impl Default for Serial {
    fn default() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

/// What a [`Control`](crate::Control) reports to an operation right after it registers as a focus
/// target.
pub(crate) struct FocusReport {
    /// How far its focus ring reaches outside its bounds.
    pub(crate) reach: f32,
    pub(crate) serial: Serial,
    /// The application chose the id it registers with: a control made without one registers a new
    /// id on every build, which names nothing (RFC-149).
    pub(crate) named: bool,
    /// An item of snora's own bars or header, followed by its place and its name (RFC-137), or a control
    /// of snora's own that an application cannot give an id ([`unwarned`](crate::unwarned)): the
    /// warning is never about it.
    pub(crate) chrome: bool,
}

/// Which focus target a widget state is. iced keeps a widget's state in place while the widget stays
/// in the tree, so the same address has not moved, whatever was added above it. Another address, or
/// another serial, is another target. A widget that reports no serial (not a
/// [`Control`](crate::Control): iced's `text_input` and `text_editor`) is also another target where
/// the id registered at its address is another one **and no focus target registers the old one any
/// more**: while the old id is on the page, rows were put in or moved around the same inputs. Having
/// no id counts as an id here.
#[derive(Clone, Debug)]
pub(crate) struct Identity {
    address: usize,
    serial: Option<Serial>,
    /// Kept only where there is no serial: a `Control`'s id may be new on every `view`.
    id: Option<Id>,
}

impl Identity {
    /// Which state this is, as something to remember it by.
    #[cfg(debug_assertions)]
    pub(crate) fn key(&self) -> (usize, Option<u64>) {
        (self.address, self.serial.map(|serial| serial.0))
    }

    /// The same widget state: the same address and the same serial. Where the page went is not read.
    pub(crate) fn same_state(&self, other: &Self) -> bool {
        self.address == other.address && self.serial == other.serial
    }
}

/// The focused widget, and what holds it.
pub(crate) struct Focused {
    pub(crate) identity: Identity,
    /// The id **the application gave** it, if it gave one (RFC-149). A `Control` made without one
    /// has none: the id it registers with is new on every build.
    pub(crate) named: Option<Id>,
    /// An item of snora's own bars or header.
    pub(crate) chrome: bool,
    /// It is another target than the one [`find`] was told it saw last.
    pub(crate) moved: bool,
    /// Its laid-out bounds, which no scrolling moves.
    bounds: Rectangle,
    /// 0 for a widget that reports none.
    reach: f32,
    /// The scrollables around it, outermost first.
    areas: Vec<Area>,
}

#[derive(Clone, Copy)]
struct Area {
    /// Its place among the tree's scrollables, in walk order.
    at: usize,
    bounds: Rectangle,
    content: Size,
    translation: Vector,
}

#[derive(Default)]
struct Find<'a> {
    /// The target seen last, if it is one that is told by its id.
    last: Option<&'a Identity>,
    /// Some focus target still registers `last`'s id.
    last_id_met: bool,
    /// The scrollables around what is being walked.
    around: Vec<Area>,
    /// A scrollable just met: what it traverses next is inside it.
    entering: Option<Area>,
    scrollables: usize,
    found: Option<Focused>,
    /// The last focus target seen is the focused one: what is reported now is its.
    awaiting_report: bool,
}

impl Operation for Find<'_> {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        let entered = self.entering.take();
        if let Some(area) = entered {
            self.around.push(area);
        }
        operate(self);
        if entered.is_some() {
            self.around.pop();
        }
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        content_bounds: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        self.entering = Some(Area {
            at: self.scrollables,
            bounds,
            content: Size::new(content_bounds.width, content_bounds.height),
            translation,
        });
        self.scrollables += 1;
    }

    fn focusable(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        self.awaiting_report = false;
        if let Some(last) = self.last {
            self.last_id_met |= id == last.id.as_ref();
        }
        if self.found.is_none() && state.is_focused() {
            self.found = Some(Focused {
                identity: Identity {
                    address: std::ptr::from_mut(state).cast::<u8>().addr(),
                    serial: None,
                    id: id.cloned(),
                },
                // An input registers the id the application gave, or none; a control says below
                // whether the id it registers is one.
                named: id.cloned(),
                chrome: false,
                moved: true,
                bounds,
                reach: 0.0,
                areas: self.around.clone(),
            });
            self.awaiting_report = true;
        }
    }

    fn custom(&mut self, id: Option<&Id>, _bounds: Rectangle, state: &mut dyn std::any::Any) {
        if self.awaiting_report
            && let Some(report) = state.downcast_mut::<FocusReport>()
            && let Some(found) = self.found.as_mut()
        {
            found.reach = report.reach;
            found.identity.serial = Some(report.serial);
            found.identity.id = None;
            found.named = id.filter(|_| report.named).cloned();
            found.chrome = report.chrome;
            self.awaiting_report = false;
        }
    }
}

/// The focused widget in `content`, if one is. [`Focused::moved`] compares it with `last`.
pub(crate) fn find<Message>(
    last: Option<&Identity>,
    content: &mut iced::Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &iced::Renderer,
) -> Option<Focused> {
    let mut walk = Find {
        last: last.filter(|last| last.serial.is_none()),
        ..Find::default()
    };
    content
        .as_widget_mut()
        .operate(tree, layout, renderer, &mut walk);
    let mut found = walk.found?;
    found.moved = last.is_none_or(|last| {
        let now = &found.identity;
        now.address != last.address
            || now.serial != last.serial
            || (now.id != last.id && !walk.last_id_met)
    });
    Some(found)
}

/// How many focus targets register an id, and the first one's place among the focus targets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Matches {
    pub(crate) count: usize,
    pub(crate) first: Option<usize>,
}

struct Search<'a> {
    id: &'a Id,
    seen: usize,
    matches: Matches,
    /// The last target that carries the id, counted when the next one comes or the walk ends: a control that **let go of focus by
    /// itself** is then not a match (RFC-157 A-5).
    held: Option<usize>,
}

impl Search<'_> {
    fn commit(&mut self) {
        if let Some(at) = self.held.take() {
            self.matches.count += 1;
            self.matches.first.get_or_insert(at);
        }
    }
}

impl Operation for Search<'_> {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, id: Option<&Id>, _bounds: Rectangle, _state: &mut dyn Focusable) {
        self.commit();
        if id == Some(self.id) {
            self.held = Some(self.seen);
        }
        self.seen += 1;
    }

    fn custom(&mut self, id: Option<&Id>, _bounds: Rectangle, state: &mut dyn std::any::Any) {
        // A control reports it right after its focus target.
        if id == Some(self.id) && state.is::<crate::control::LetGo>() {
            self.held = None;
        }
    }
}

/// Where `id` is among `content`'s focus targets (RFC-149). A `Control` made without an id of its
/// own registers one nobody else has, so only an id the application gave can match.
pub(crate) fn search<Message>(
    id: &Id,
    content: &mut iced::Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &iced::Renderer,
) -> Matches {
    let mut walk = Search {
        id,
        seen: 0,
        matches: Matches::default(),
        held: None,
    };
    content
        .as_widget_mut()
        .operate(tree, layout, renderer, &mut walk);
    walk.commit();
    walk.matches
}

/// How far one axis has to scroll for `lo..hi` to be inside `from..to`. A span longer than the
/// viewport shows its start: `lo`, or `hi` where reading starts at the far side.
fn needed(lo: f32, hi: f32, from: f32, to: f32, start_is_far: bool) -> f32 {
    if hi - lo > to - from {
        if start_is_far { hi - to } else { lo - from }
    } else if lo < from {
        lo - from
    } else if hi > to {
        hi - to
    } else {
        0.0
    }
}

/// iced draws a scrollable at its translation rounded to whole pixels: round away from where it
/// is, or a fraction of the ring stays outside.
fn whole(now: f32, by: f32) -> f32 {
    if by > 0.0 {
        (now + by - 0.001).ceil()
    } else if by < 0.0 {
        (now + by + 0.001).floor()
    } else {
        now
    }
}

/// One scrollable's move, as translations: where its content is, and where it should be.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Move {
    at: usize,
    from: Vector,
    to: Vector,
}

/// The moves that bring `focused` into view, innermost scrollable first. None for one that shows it
/// already.
fn plan(focused: &Focused, right_to_left: bool) -> Vec<Move> {
    let mut moves = Vec::new();
    // Where the scrollables inside the one at hand will have their content.
    let mut inside = Vector::ZERO;
    for area in focused.areas.iter().rev() {
        // As this scrollable's viewport sees it: the translations further out move both alike.
        let seen = (focused.bounds - (inside + area.translation)).expand(focused.reach);
        let view = area.bounds;
        let by = Vector::new(
            needed(
                seen.x,
                seen.x + seen.width,
                view.x,
                view.x + view.width,
                right_to_left,
            ),
            needed(
                seen.y,
                seen.y + seen.height,
                view.y,
                view.y + view.height,
                false,
            ),
        );
        let most = Vector::new(
            (area.content.width - view.width).max(0.0),
            (area.content.height - view.height).max(0.0),
        );
        let to = Vector::new(
            whole(area.translation.x, by.x).clamp(0.0, most.x),
            whole(area.translation.y, by.y).clamp(0.0, most.y),
        );
        // Less than half a pixel is the rounding of what is already there.
        if (to.x - area.translation.x).abs() >= 0.5 || (to.y - area.translation.y).abs() >= 0.5 {
            moves.push(Move {
                at: area.at,
                from: area.translation,
                to,
            });
        }
        inside += to;
    }
    moves
}

/// What is left to scroll one axis by, after `scroll_by` was given `to - from` and the translation
/// reads `now`. An operation is not told a scrollable's anchor, and on an end-anchored one
/// `scroll_by` runs backwards: if the content did not go the way it was sent, the rest, in the
/// sense an end anchor takes it.
fn still_to_go(from: f32, to: f32, now: f32) -> f32 {
    let (wanted, went) = (to - from, now - from);
    if wanted.abs() >= 0.5 && went * wanted <= 0.0 {
        went - wanted
    } else {
        0.0
    }
}

/// Moves each planned scrollable; with `correcting`, only what ran backwards.
struct Apply<'a> {
    moves: &'a [Move],
    seen: usize,
    correcting: bool,
}

impl Operation for Apply<'_> {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        content_bounds: Rectangle,
        translation: Vector,
        state: &mut dyn Scrollable,
    ) {
        if let Some(planned) = self.moves.iter().find(|m| m.at == self.seen) {
            let (from, to) = (planned.from, planned.to);
            let by = if self.correcting {
                AbsoluteOffset {
                    x: still_to_go(from.x, to.x, translation.x),
                    y: still_to_go(from.y, to.y, translation.y),
                }
            } else {
                AbsoluteOffset {
                    x: to.x - from.x,
                    y: to.y - from.y,
                }
            };
            if by.x != 0.0 || by.y != 0.0 {
                state.scroll_by(by, bounds, content_bounds);
            }
        }
        self.seen += 1;
    }
}

/// Brings `focused` into view. `true` if anything was scrolled.
pub(crate) fn scroll<Message>(
    focused: &Focused,
    right_to_left: bool,
    content: &mut iced::Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &iced::Renderer,
) -> bool {
    let moves = plan(focused, right_to_left);
    if moves.is_empty() {
        return false;
    }
    for correcting in [false, true] {
        let mut apply = Apply {
            moves: &moves,
            seen: 0,
            correcting,
        };
        content
            .as_widget_mut()
            .operate(tree, layout, renderer, &mut apply);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A span in view needs nothing; one outside needs the least; one longer than the viewport
    /// shows its start, which under right-to-left is its right-hand end.
    #[test]
    fn the_least_scroll_that_shows_a_span() {
        assert_eq!(needed(10.0, 20.0, 0.0, 100.0, false), 0.0);
        assert_eq!(needed(0.0, 100.0, 0.0, 100.0, false), 0.0);
        assert_eq!(needed(-5.0, 5.0, 0.0, 100.0, false), -5.0);
        assert_eq!(needed(95.0, 105.0, 0.0, 100.0, false), 5.0);
        assert_eq!(needed(40.0, 240.0, 0.0, 100.0, false), 40.0);
        assert_eq!(needed(40.0, 240.0, 0.0, 100.0, true), 140.0);
    }

    /// `scroll_by` that went the way it was sent needs no correction; one that went the other way,
    /// or was stopped at the end it was not sent to, is moved by what is missing, reversed.
    #[test]
    fn only_a_scroll_that_ran_backwards_is_corrected() {
        assert_eq!(still_to_go(10.0, 30.0, 30.0), 0.0);
        assert_eq!(still_to_go(30.0, 10.0, 10.0), 0.0);
        assert_eq!(still_to_go(100.0, 120.0, 80.0), -40.0);
        assert_eq!(still_to_go(100.0, 80.0, 100.0), 20.0);
    }
}
