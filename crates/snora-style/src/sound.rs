//! A number read from `Tokens`, made safe to hand to iced: a bad length or alpha in an application's tokens must never
//! panic a draw (the token inventory, coverage tranche 4 §A, ruling 1). **Every read of a `Tokens` length or alpha in this
//! crate goes through here.** Each crate that reads `Tokens` keeps its own private copy, so that no public item is added.

/// The largest length drawn, in either direction; a larger one is held here.
const MAX_LENGTH: f32 = 1.0e6;

/// A length read from `Tokens` (a spacing, a radius, a ring's width or offset, a target's minimum), safe to hand to iced:
/// NaN is 0, and a magnitude past a million pixels is held there.
pub(crate) fn length(v: f32) -> f32 {
    if v.is_nan() {
        0.0
    } else {
        v.clamp(-MAX_LENGTH, MAX_LENGTH)
    }
}

/// An alpha read from `Tokens`, safe to hand to iced: NaN is 0, and the rest is held to `0.0..=1.0`.
pub(crate) fn alpha(v: f32) -> f32 {
    if v.is_nan() { 0.0 } else { v.clamp(0.0, 1.0) }
}
