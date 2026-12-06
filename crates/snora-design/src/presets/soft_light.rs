//! Soft light preset (RFC-144 R-2).
//!
//! **Low glare, not low contrast.** The page is an off-white and the text a dark slate rather than black, the accents are
//! desaturated, and **every declared pair is still held at AA**: `text_primary` against the three surfaces is 10.3 to 11.9:1 (against
//! `light`'s 16.9 to 17.8), `text_muted` 5.5 to 6.4:1. `text_primary` also stays *under* 13:1 against each surface, snora's own
//! ceiling for Soft (no standard sets one): that is what makes it softer than `light` and not merely a different palette.
//! The values are measured, with every pair, in the RFC-144 step 1 Unit 0 request; the suites hold them.

use crate::{Color, Palette, TextContrast, Tokens};

pub(crate) fn palette() -> Palette {
    Palette {
        background: Color::rgb(0.952941, 0.941176, 0.909804),
        surface: Color::rgb(0.917647, 0.901961, 0.858824),
        surface_raised: Color::rgb(0.972549, 0.964706, 0.941176),
        text_primary: Color::rgb(0.188235, 0.196078, 0.219608),
        text_secondary: Color::rgb(0.290196, 0.301961, 0.329412),
        text_muted: Color::rgb(0.341176, 0.352941, 0.384314),
        border: Color::rgb(0.423529, 0.415686, 0.388235),
        accent: Color::rgb(0.239216, 0.360784, 0.580392),
        accent_text: Color::rgb(0.972549, 0.964706, 0.941176),
        success: Color::rgb(0.247059, 0.458824, 0.313725),
        success_text: Color::rgb(0.972549, 0.964706, 0.941176),
        warning: Color::rgb(0.541176, 0.352941, 0.078431),
        warning_text: Color::rgb(0.972549, 0.964706, 0.941176),
        danger: Color::rgb(0.576471, 0.223529, 0.196078),
        danger_text: Color::rgb(0.972549, 0.964706, 0.941176),
        info: Color::rgb(0.239216, 0.360784, 0.580392),
        info_text: Color::rgb(0.972549, 0.964706, 0.941176),
        focus: Color::rgb(0.239216, 0.360784, 0.580392),
        text_contrast: TextContrast::Aa,
    }
}

pub(crate) fn tokens() -> Tokens {
    super::assemble(palette(), 2.0, super::SHADOW_ALPHA)
}
