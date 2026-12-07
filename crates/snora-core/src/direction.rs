//! Logical layout direction — the foundation of ABDD (Accessible By
//! Default and by Design).
//!
//! snora expresses layout in terms of **logical edges** ([`Edge::Start`] /
//! [`Edge::End`]) rather than physical directions (left / right). An
//! application picks a [`LayoutDirection`] at runtime, and the engine maps
//! logical edges to physical positions accordingly.

/// Reading direction of the application's layout.
///
/// This is a framework-level setting. Individual widgets do not need to be
/// re-authored for RTL — the engine consumes this value at every point
/// where "left" or "right" would otherwise be hardcoded (sidebar side, toast
/// anchor, header end-controls, etc.).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LayoutDirection {
    /// Left-to-right (e.g. English, Japanese, most languages).
    #[default]
    Ltr,
    /// Right-to-left (e.g. Arabic, Hebrew, Persian).
    Rtl,
}

impl LayoutDirection {
    /// Flip the direction. Useful for a user-facing "Flip LTR / RTL" toggle
    /// during development or accessibility preference changes.
    ///
    /// # Example
    ///
    /// ```
    /// use snora_core::LayoutDirection;
    ///
    /// assert_eq!(LayoutDirection::Ltr.flipped(), LayoutDirection::Rtl);
    /// assert_eq!(LayoutDirection::Rtl.flipped(), LayoutDirection::Ltr);
    /// // Flipping is its own inverse.
    /// assert_eq!(LayoutDirection::Ltr.flipped().flipped(), LayoutDirection::Ltr);
    /// ```
    #[must_use]
    pub fn flipped(self) -> Self {
        match self {
            LayoutDirection::Ltr => LayoutDirection::Rtl,
            LayoutDirection::Rtl => LayoutDirection::Ltr,
        }
    }

    /// Returns `true` if the logical [`Edge::Start`] maps to the *physical*
    /// left side of the screen under this direction.
    ///
    /// Useful for engines when they need to decide whether a start-anchored
    /// element should be pushed first or last in a horizontal row.
    #[must_use]
    pub fn start_is_left(self) -> bool {
        matches!(self, LayoutDirection::Ltr)
    }
}

/// A logical position along a primary axis.
///
/// `Start` is the side a reader's eye begins at; `End` is where it finishes.
/// In LTR this maps to (Left, Right); in RTL it maps to (Right, Left).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Edge {
    /// The side a reader's eye begins at — physically left under
    /// [`LayoutDirection::Ltr`], right under [`LayoutDirection::Rtl`].
    Start,
    /// The side a reader's eye finishes at — physically right under
    /// [`LayoutDirection::Ltr`], left under [`LayoutDirection::Rtl`].
    End,
}

impl Edge {
    /// Resolve this logical edge to a physical side for a given direction.
    ///
    /// Returns `true` for "left", `false` for "right".
    #[must_use]
    pub fn is_left_under(self, direction: LayoutDirection) -> bool {
        match (direction, self) {
            (LayoutDirection::Ltr, Edge::Start) => true,
            (LayoutDirection::Ltr, Edge::End) => false,
            (LayoutDirection::Rtl, Edge::Start) => false,
            (LayoutDirection::Rtl, Edge::End) => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_mapping_is_consistent() {
        assert!(Edge::Start.is_left_under(LayoutDirection::Ltr));
        assert!(!Edge::End.is_left_under(LayoutDirection::Ltr));
        assert!(!Edge::Start.is_left_under(LayoutDirection::Rtl));
        assert!(Edge::End.is_left_under(LayoutDirection::Rtl));
    }

    #[test]
    fn flipping_is_idempotent_twice() {
        let d = LayoutDirection::Ltr;
        assert_eq!(d, d.flipped().flipped());
    }

    // 0.69 coverage, tranche 3 (K1). The default is a promise to every
    // application that never says a direction: left-to-right, as before. Two
    // separate facts, each with its own way to change: the type's `#[default]`,
    // and the value `AppLayout::new` starts with (which is written as a call to
    // that default today, and could be written as a literal tomorrow).

    #[test]
    fn the_default_direction_is_left_to_right() {
        assert_eq!(LayoutDirection::default(), LayoutDirection::Ltr);
    }

    #[test]
    fn a_new_layout_starts_left_to_right() {
        let layout = crate::layout::AppLayout::<(), ()>::new(());
        assert_eq!(layout.direction, LayoutDirection::Ltr);
    }
}
