//! Focus by key: the two helpers [`ToastStack`](crate::ToastStack) uses to put focus back on the toast it was on.
//!
//! `Keyed`, the list widget these served first (RFC-120 D-2), was deprecated in 0.69.0, when the engine began to build
//! `ToastStack` instead, and removed in 0.72.0. Nothing else used it.

use iced::Rectangle;
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Id, Operation};

/// Which focus targets are focused, in Tab order.
#[derive(Default)]
pub(crate) struct Flags(pub(crate) Vec<bool>);

impl Operation for Flags {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        self.0.push(state.is_focused());
    }
}

/// Where focus belongs after the keys changed: the item it was on, else its
/// neighbour that is still there (next in the old order, else previous), else
/// nowhere.
pub(crate) fn belongs_on(old: &[u64], now: &[u64], focused: u64) -> Option<usize> {
    if let Some(at) = now.iter().position(|k| *k == focused) {
        return Some(at);
    }
    let was = old.iter().position(|k| *k == focused)?;
    let survivor = |k: &&u64| now.contains(*k);
    let neighbour = old[was + 1..]
        .iter()
        .find(survivor)
        .or_else(|| old[..was].iter().rev().find(survivor))?;
    now.iter().position(|k| k == neighbour)
}

#[cfg(test)]
mod tests {
    use super::belongs_on;

    #[test]
    fn focus_stays_on_its_item_when_another_goes() {
        assert_eq!(belongs_on(&[3, 2, 1], &[2, 1], 2), Some(0));
        assert_eq!(belongs_on(&[3, 2, 1], &[3, 1], 1), Some(1));
    }

    #[test]
    fn a_removed_item_hands_focus_to_the_next_then_the_previous() {
        // Middle: the one after it.
        assert_eq!(belongs_on(&[3, 2, 1], &[3, 1], 2), Some(1));
        // First: the one after it.
        assert_eq!(belongs_on(&[3, 2, 1], &[2, 1], 3), Some(0));
        // Last: the one before it.
        assert_eq!(belongs_on(&[3, 2, 1], &[3, 2], 1), Some(1));
    }

    #[test]
    fn nothing_left_is_nowhere() {
        assert_eq!(belongs_on(&[1], &[], 1), None);
    }

    #[test]
    fn the_nearest_survivor_is_used_when_the_next_one_went_too() {
        // 2 and the one after it (1) both went; 3 is what is left.
        assert_eq!(belongs_on(&[3, 2, 1], &[3], 2), Some(0));
    }
}
