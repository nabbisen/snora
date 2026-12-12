//! A length made safe to hand to iced: a bad length must never panic a draw. **Every read of a `Tokens` length or alpha in
//! this crate goes through here** (the token inventory, coverage tranche 4 §A, ruling 1), and so does the padding an
//! application gives [`Control`](crate::Control) (§C.2). Each crate that needs it keeps its own private copy, so that no
//! public item is added.

/// The largest length drawn, in either direction; a larger one is held here.
const MAX_LENGTH: f32 = 1.0e6;

/// A length (a spacing, a padding, a radius, a ring's width or offset, a target's minimum), safe to hand to iced:
/// NaN is 0, and a magnitude past a million pixels is held there.
pub(crate) fn length(v: f32) -> f32 {
    if v.is_nan() {
        0.0
    } else {
        v.clamp(-MAX_LENGTH, MAX_LENGTH)
    }
}
