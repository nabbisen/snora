//! Focus stays on the control the reader chose, when rows arrive (RFC-149, part 1).
//!
//! > **Focus stays on a control with the same id, wherever it moved.** An id the application gave
//! > counts; an id made afresh on every build does not, and neither does one that is no longer on the
//! > page. Without such an id, focus is where iced left it.
//!
//! iced keeps a widget's state by its place in the tree, and the focus flag lives in the state. Put
//! rows in above the focused control and the flag stays in its slot, which now belongs to another
//! row (RFC-147's third unit measured 206 of 390 cases pressing another control). No signal an
//! operation can read tells twins, or an input or editor with no id, from the control that was
//! there (Units 0 and 0b measured six candidate rules for it), so the application's own id is the
//! one exact way, and the keyed list of RFC-149 part 2 is the other.
//!
//! # What is chosen
//!
//! [`Inert`](crate::Inert) notes which control the reader or the application chose, at the moments
//! the choice is made and never by guessing from the page:
//!
//! - **an operation** that focuses or unfocuses a target of its layer ([`Watch`]): Tab, F6, a menu's
//!   arrows, an application's own `focus(id)`. It wins over anything following would do (R-3);
//! - **a pointer press** (what holds focus after it);
//! - **where a press left focus** (RFC-120 and RFC-137: the neighbour, the control that keeps focus).
//!
//! **Letting go is read from the key:** Escape lets an input go, and a state that was dropped and
//! made again can sit at the freed one's address, so the state cannot say it ([`judge`]'s `escaped`).
//!
//! # What following does
//!
//! At each redraw, and before an operation or a key reaches the layer after the page was rebuilt,
//! [`judge`] compares what holds focus with what was chosen. **Following never scrolls**: it
//! settles what it did, so RFC-147 sees no move.

use iced::Rectangle;
use iced_core::widget::Id;
use iced_core::widget::operation::{Focusable, Operation, Scrollable, TextInput};

use crate::into_view::{Focused, Identity, Matches};

/// The control the reader or the application last chose, as [`Inert`](crate::Inert) knows it.
#[derive(Clone, Debug)]
pub(crate) struct Chosen {
    /// The id the application gave it, if it gave one.
    pub(crate) id: Option<Id>,
    /// The widget state that held its focus when it was chosen.
    state: Identity,
}

impl Chosen {
    pub(crate) fn of(focused: &Focused) -> Self {
        Self {
            id: focused.named.clone(),
            state: focused.identity.clone(),
        }
    }

    /// This is `focused` already, so there is nothing to note again.
    pub(crate) fn is(&self, focused: &Focused) -> bool {
        self.state.same_state(&focused.identity) && self.id == focused.named
    }
}

/// What to do with focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// Leave it. What holds focus now is taken as the choice.
    Keep,
    /// Take it from where it is and give it to the focus target at this place.
    Move(usize),
    /// Take it from where it is: the chosen id is on more than one control, so which is the chosen
    /// one cannot be told.
    Nothing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Judged {
    pub(crate) verdict: Verdict,
    /// The chosen control's id is no longer on the page, so it counts as none (RFC-149 R-2): focus
    /// is where iced left it. An id made in `view` is gone at every frame.
    pub(crate) gone: bool,
}

/// Where focus should be now.
///
/// `chosen` is what was chosen last, `now` what holds focus in the layer, `escaped` that Escape was
/// pressed since the last judgement. `search` is asked only when the chosen id is not at the place
/// that holds focus, so a steady frame reads nothing beyond RFC-147's walk.
pub(crate) fn judge(
    chosen: Option<&Chosen>,
    now: Option<&Focused>,
    escaped: bool,
    search: impl FnOnce(&Id) -> Matches,
) -> Judged {
    let keep = |gone| Judged {
        verdict: Verdict::Keep,
        gone,
    };
    let Some(chosen) = chosen else {
        return keep(false);
    };
    let Some(id) = chosen.id.as_ref() else {
        return keep(false);
    };
    // At its place.
    if now.is_some_and(|now| now.named.as_ref() == Some(id)) {
        return keep(false);
    }
    // An input let go of focus by itself.
    if now.is_none() && escaped {
        return keep(false);
    }
    let found = search(id);
    match (found.count, found.first) {
        (1, Some(at)) => Judged {
            verdict: Verdict::Move(at),
            gone: false,
        },
        // An id that is gone counts as none.
        (0, _) => keep(true),
        // Two controls carry it: not an id that stays the same, and which one was chosen cannot be
        // told. Nothing is focused, rather than another control.
        _ if now.is_some() => Judged {
            verdict: Verdict::Nothing,
            gone: false,
        },
        _ => keep(false),
    }
}

/// Passes an operation through and notes whether it focused a target, or took focus from the one
/// that had it.
pub(crate) struct Watch<'a, 'b> {
    pub(crate) inner: &'a mut dyn Operation,
    pub(crate) touched: &'b mut bool,
}

/// What an operation sees in place of a target's state.
struct Spy<'a, 'b> {
    inner: &'a mut dyn Focusable,
    touched: &'b mut bool,
}

impl Focusable for Spy<'_, '_> {
    fn is_focused(&self) -> bool {
        self.inner.is_focused()
    }

    fn focus(&mut self) {
        *self.touched = true;
        self.inner.focus();
    }

    fn unfocus(&mut self) {
        *self.touched |= self.inner.is_focused();
        self.inner.unfocus();
    }
}

impl Operation for Watch<'_, '_> {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        let touched = &mut *self.touched;
        self.inner.traverse(&mut |inner| {
            operate(&mut Watch {
                inner,
                touched: &mut *touched,
            });
        });
    }

    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        self.inner.container(id, bounds);
    }

    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        content_bounds: Rectangle,
        translation: iced::Vector,
        state: &mut dyn Scrollable,
    ) {
        self.inner
            .scrollable(id, bounds, content_bounds, translation, state);
    }

    fn focusable(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        // The operation sees the spy where it would see the state. snora's own walks do not come
        // through here (they run on the layer's content), so none of them reads an address from it.
        self.inner.focusable(
            id,
            bounds,
            &mut Spy {
                inner: state,
                touched: &mut *self.touched,
            },
        );
    }

    fn text_input(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn TextInput) {
        self.inner.text_input(id, bounds, state);
    }

    fn text(&mut self, id: Option<&Id>, bounds: Rectangle, text: &str) {
        self.inner.text(id, bounds, text);
    }

    fn custom(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn std::any::Any) {
        self.inner.custom(id, bounds, state);
    }

    fn finish(&self) -> iced_core::widget::operation::Outcome<()> {
        self.inner.finish()
    }
}

#[cfg(debug_assertions)]
pub(crate) mod warn;
