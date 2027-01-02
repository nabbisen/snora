//! Tab after a click carries on from the clicked control (RFC-121 R-2).
//!
//! # The rule
//!
//! > After a click on a control, **Tab moves to the control after it**, and
//! > Shift+Tab to the one before it. After a press anywhere else, Tab starts
//! > from the top.
//!
//! **A control that is disabled while it has focus is a starting point too** (RFC-157 Q-3): focus is let go, nothing is focused,
//! and Tab carries on from the control, to the one after it, Shift+Tab to the one before. It is the same starting point, and
//! **there is one at a time: the latest made wins** (a click, or a control letting go). At the ends it goes round, as from a
//! focused control (RFC-163). Enabling the control again gives focus back to nobody.
//!
//! A click does not focus a control (RFC-121 R-1), but the pointer user who
//! then reaches for the keyboard should not start again from the top. Browsers
//! meet this without focusing: a click sets a **starting point for Tab**, and
//! the next Tab moves from it (HTML's "sequential focus navigation starting
//! point"). This is that.
//!
//! # How
//!
//! A click marks the control in its **own state** (and a press anywhere else
//! clears the mark, as it clears focus). The runtime's own `focus_next` knows
//! nothing of marks, so `render`'s Tab answer runs [`sequential_focus`]
//! instead: the same two passes (count, then act), except that **when nothing
//! has focus** it starts from the marked control rather than from the top. When
//! something has focus, it moves to the next control, and **goes round** (RFC-163): after the last comes the first, and before the
//! first comes the last, where `focus_next` and `focus_previous` would let focus go. While there is a focus target a press leaves
//! something focused.
//!
//! The mark is reported to an operation as a [`custom`] value keyed by the
//! control's `Id`, so a control whose focus target is hidden (a covered layer,
//! RFC-119) does not take part: its mark names no target. **A disabled
//! control has no focus target to be found by**: it reports its mark as a **place between the focus targets** (how many
//! it has seen so far), and `Inert` hides that report from a covered layer, so a covered control gives none. The marks carry
//! when they were made, which is what "the latest wins" reads.
//!
//! [`custom`]: iced_core::widget::Operation::custom

use iced_core::Rectangle;
use iced_core::widget::Id;
use iced_core::widget::operation::{self, Focusable, Operation, Outcome};
use std::any::Any;
use std::sync::atomic::{AtomicU64, Ordering};

/// The order starting points are made in: **the latest wins** (RFC-157 Q-3). Process-wide, because two controls that never met
/// (one clicked, one that let go of focus) still have an order; it is only ever compared, never shown.
static TICKS: AtomicU64 = AtomicU64::new(1);

/// Tab's starting point **in a control's own state** (RFC-121 R-2, RFC-157 Q-3), reported to an operation as one `custom` value.
///
/// `tick` is when it was made (0: it is not). `gap` is that the control is **disabled**: it says where it is **between** the
/// focus targets without being one, so a disabled control is a starting point and never a Tab stop.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Start {
    pub(crate) tick: u64,
    pub(crate) gap: bool,
}

/// A tick later than every one made before: the time of a starting point (a click in a control, or in a text: RFC-169 R-9).
pub(crate) fn next_tick() -> u64 {
    TICKS.fetch_add(1, Ordering::Relaxed)
}

impl Start {
    /// Makes this the starting point, later than every one made before.
    pub(crate) fn set(&mut self) {
        self.tick = next_tick();
    }

    pub(crate) fn clear(&mut self) {
        self.tick = 0;
    }

    pub(crate) fn is_set(&self) -> bool {
        self.tick != 0
    }
}

/// A control that is **not** a [`Control`](crate::Control) says where Tab carries on from when it is disabled (RFC-157 A-4): the one
/// thing `snora::text_input`, which is iced's input in a wrapper, needs to say it.
///
/// It is the same starting point a disabled `Control` reports, with the same rules: the latest wins, a covered one gives none, a Tab
/// or a click elsewhere ends it, and it is no focus target.
///
/// **Not for applications:** public because `snora-widgets`' text input keeps one in its state.
#[derive(Debug, Default)]
pub struct StartMark {
    start: Start,
    /// It let go of focus by itself and has not had it since ([`crate::control`]'s `LetGo`, RFC-157 A-5).
    let_go: bool,
}

impl StartMark {
    /// A mark that is not set.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// At a rebuild that disables the control: if it `had_focus`, it lets go of it by itself, and is where Tab carries on from.
    pub fn disabled(&mut self, had_focus: bool) {
        if had_focus {
            self.start.set();
            self.let_go = true;
        }
    }

    /// At a layout that gives the control **no size** (RFC-159 R-3): if it `had_focus`, it lets go of it, and is where Tab carries on from.
    /// **Unlike [`disabled`](Self::disabled) it does not mark the control as one that let go**: following by the application's id drops
    /// the choice by itself at the next walk, since a control with no size registers no focus target.
    pub fn without_size(&mut self, had_focus: bool) {
        if had_focus {
            self.start.set();
        }
    }

    /// From `operate` of a control that is disabled: says where it is, between the focus targets, with no focus target of its own.
    pub fn report_disabled(&mut self, operation: &mut dyn Operation, bounds: Rectangle) {
        self.start.gap = true;
        operation.custom(None, bounds, &mut self.start);
    }

    /// From `operate` of a control that is enabled, **right after its focus target** (`id` is the one it registers; `focused` whether
    /// it has focus now): it is still where Tab carries on from, until a Tab or a click elsewhere ends that, and a control that let go
    /// of focus by itself is not given the id's choice back.
    pub fn report_enabled(
        &mut self,
        operation: &mut dyn Operation,
        id: &Id,
        bounds: Rectangle,
        focused: bool,
    ) {
        if focused {
            self.let_go = false;
        }
        self.start.gap = false;
        operation.custom(Some(id), bounds, &mut self.start);
        if self.let_go {
            operation.custom(Some(id), bounds, &mut crate::control::LetGo);
        }
    }
}

/// Where a starting point is: on a focus target, or in the gap before target `n` (where a disabled control is).
#[derive(Clone, Copy)]
enum At {
    On(usize),
    Gap(usize),
}

/// What the first pass learned.
struct Survey {
    forward: bool,
    total: usize,
    focused: Option<usize>,
    marked: Option<At>,
}

/// First pass: count the focus targets, and find the focused one and the
/// marked one.
struct Look {
    forward: bool,
    ids: Vec<Option<Id>>,
    focused: Option<usize>,
    /// Every starting point reported, with when it was made: on the control with this id, or in the gap before this target.
    marks: Vec<(u64, Result<Id, usize>)>,
}

impl Operation<Survey> for Look {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<Survey>)) {
        operate(self);
    }

    fn focusable(&mut self, id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if state.is_focused() && self.focused.is_none() {
            self.focused = Some(self.ids.len());
        }
        self.ids.push(id.cloned());
    }

    fn custom(&mut self, id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if let Some(start) = state.downcast_ref::<Start>().filter(|s| s.is_set()) {
            if start.gap {
                self.marks.push((start.tick, Err(self.ids.len())));
            } else if let Some(id) = id {
                self.marks.push((start.tick, Ok(id.clone())));
            }
        }
    }

    fn finish(&self) -> Outcome<Survey> {
        // A mark on a control whose focus target was hidden names no target, and takes no part. Of the rest, the latest wins.
        let marked = self
            .marks
            .iter()
            .filter_map(|(tick, at)| match at {
                Err(gap) => Some((*tick, At::Gap(*gap))),
                Ok(id) => self
                    .ids
                    .iter()
                    .position(|i| i.as_ref() == Some(id))
                    .map(|n| (*tick, At::On(n))),
            })
            .max_by_key(|(tick, _)| *tick)
            .map(|(_, at)| at);
        Outcome::Some(Survey {
            forward: self.forward,
            total: self.ids.len(),
            focused: self.focused,
            marked,
        })
    }
}

/// Second pass: take focus from the focused control and give it to the target,
/// and clear every mark (the keyboard has taken over).
struct Act {
    focused: Option<usize>,
    target: Option<usize>,
    current: usize,
}

impl<T> Operation<T> for Act {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<T>)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if Some(self.current) == self.focused {
            state.unfocus();
        }
        if Some(self.current) == self.target {
            state.focus();
        }
        self.current += 1;
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if let Some(mark) = state.downcast_mut::<Start>() {
            mark.clear();
        }
    }
}

/// Where focus goes, from what the first pass found.
///
/// **Tab goes round** (RFC-163): while there is a focus target there is an answer. After the last comes the first, and before the
/// first comes the last, from a focused control, a clicked one, and one that was disabled while it had focus. With one control it
/// stays on it. With no target there is none.
///
/// A focused control wins; otherwise a marked one is the starting point; otherwise the top (or, backwards, the bottom).
fn target(survey: &Survey) -> Option<usize> {
    let Survey {
        forward,
        total,
        focused,
        marked,
    } = *survey;
    if total == 0 {
        return None;
    }
    // A starting point on a target is that target. One in a gap is between two: forward is the target after the gap, back the one
    // before it. At the ends the move goes round: the gap after the last target is before the first, and the gap before the first
    // is after the last.
    Some(match (focused.map(At::On).or(marked), forward) {
        (Some(At::On(from)), true) => (from + 1) % total,
        (Some(At::Gap(gap)), true) => gap % total,
        (Some(At::On(from)), false) => (from + total - 1) % total,
        (Some(At::Gap(gap)), false) => (gap + total - 1) % total,
        (None, true) => 0,
        (None, false) => total - 1,
    })
}

/// Moves focus one control forward or back, **starting from the control last
/// clicked** when nothing has focus (RFC-121 R-2). Run it where `focus_next`
/// and `focus_previous` would be: `render`'s Tab answer does.
///
/// **Not for applications:** public because `TabKeys` (inside `render` and `snora::keyboard::answer_tab`) runs it.
pub fn sequential_focus<T>(forward: bool) -> impl Operation<T>
where
    T: Send + 'static,
{
    operation::then(
        Look {
            forward,
            ids: Vec::new(),
            focused: None,
            marks: Vec::new(),
        },
        |survey| Act {
            focused: survey.focused,
            target: target(&survey),
            current: 0,
        },
    )
}
