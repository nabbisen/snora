//! The trigger of an open list stays in the keyboard's reach (RFC-164 F-6).
//!
//! Its rules are on the public page of [`Inert::beneath_menus`](super::Inert::beneath_menus), which docs.rs renders; this module is
//! private. A layer covered by an open list hides every focus target, **except the trigger of that list**: it keeps its focus and its
//! ring, and Enter or Space on it reach it. Everything else beneath stays covered, and the pointer's rules do not change.

use std::any::Any;
use std::sync::atomic::{AtomicBool, Ordering};

use iced::Rectangle;
use iced_core::widget::Operation;
use iced_core::widget::operation::Focusable;

use crate::menu_keys::{Mark, Part};

/// Is the walk inside the trigger of **an open list**? Told by the marks the anchor puts around its trigger, and only while its list
/// is open (`Mark::open`).
#[derive(Default)]
pub(super) struct Inside(AtomicBool);

impl Inside {
    /// Reads a mark passing by.
    pub(super) fn note(&self, state: &mut dyn Any) {
        if let Some(mark) = state.downcast_ref::<Mark>()
            && mark.part == Part::Trigger
        {
            self.0.store(mark.enter && mark.open, Ordering::Relaxed);
        }
    }

    pub(super) fn get(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// Said just before the focus target of an open list's trigger that a covered layer lets through: **it is there for Tab and for the
/// keys, not for a jump between zones.** F6 does not land on it (`zones`), as the book says: it does nothing under an open list.
#[derive(Debug)]
pub(crate) struct CoveredTrigger;

/// Is the trigger of an open list focused? (Asked before Enter or Space is let through a cover: only then is it let through.)
#[derive(Default)]
pub(super) struct TriggerFocused {
    inside: Inside,
    pub(super) focused: bool,
}

impl Operation for TriggerFocused {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(
        &mut self,
        _id: Option<&iced_core::widget::Id>,
        _bounds: Rectangle,
        state: &mut dyn Focusable,
    ) {
        if self.inside.get() {
            self.focused |= state.is_focused();
        }
    }

    fn custom(
        &mut self,
        _id: Option<&iced_core::widget::Id>,
        _bounds: Rectangle,
        state: &mut dyn Any,
    ) {
        self.inside.note(state);
    }
}

/// What parking does under a menu's cover: takes focus from every target **but the trigger of an open list**, as [`Unfocus`] does for
/// the rest (a held key press ends with the focus it was held on).
///
/// What was focused is noted by the survey before this runs, so focus comes back where it was when the cover goes (an item chosen,
/// Escape).
///
/// [`Unfocus`]: super::Unfocus
#[derive(Default)]
pub(super) struct UnfocusButTrigger {
    inside: Inside,
}

impl Operation for UnfocusButTrigger {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(
        &mut self,
        _id: Option<&iced_core::widget::Id>,
        _bounds: Rectangle,
        state: &mut dyn Focusable,
    ) {
        if !self.inside.get() {
            state.unfocus();
        }
    }

    fn custom(
        &mut self,
        _id: Option<&iced_core::widget::Id>,
        _bounds: Rectangle,
        state: &mut dyn Any,
    ) {
        self.inside.note(state);
        if !self.inside.get()
            && let Some(mark) = state.downcast_mut::<crate::control::PressMark>()
        {
            mark.keeps_hold = false;
        }
    }
}
