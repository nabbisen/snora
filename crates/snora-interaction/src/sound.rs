//! A number handed to one of snora's own widgets, made safe for iced (audit 0.69 C's ruling 3, and the §C.2 review). A size
//! follows the rule `Tokens`' text sizes have in `snora-style`: **not finite, 0 or below is the default, and 1000 px is the
//! most.** Each widget's public page says what that is for it; this module is private.

/// The largest size drawn, in logical pixels (and, for a multiple of the text size, the largest multiple).
pub(crate) const MAX_SIZE: f32 = 1000.0;

/// A size iced can lay out: `None` for one that is not finite, 0 or below, so that the caller's default applies (cosmic-text
/// panics on a size of 0 and spins on a negative one); one past [`MAX_SIZE`] is held there.
pub(crate) fn size(v: f32) -> Option<f32> {
    (v.is_finite() && v > 0.0).then(|| v.min(MAX_SIZE))
}
