//! Soft dark preset (RFC-144 R-2).
//!
//! **Low glare, not low contrast.** The page is a dark grey rather than black and the text a warm light grey rather than white, the
//! accents are desaturated, and **every declared pair is still held at AA**: `text_primary` against the three surfaces is 10.1 to
//! 11.7:1 (against `dark`'s own 15 or more), `text_muted` 5.4 to 6.3:1. `text_primary` also stays *under* 13:1 against each surface,
//! snora's own ceiling for Soft (no standard sets one). The values are measured, with every pair, in the RFC-144 step 1 Unit 0
//! request; the suites hold them.

use crate::{Color, Palette, TextContrast, Tokens};

pub(crate) fn palette() -> Palette {
    Palette {
        background: Color::rgb(0.094118, 0.101961, 0.113725),
        surface: Color::rgb(0.117647, 0.125490, 0.137255),
        surface_raised: Color::rgb(0.145098, 0.152941, 0.172549),
        text_primary: Color::rgb(0.831373, 0.831373, 0.815686),
        text_secondary: Color::rgb(0.705882, 0.709804, 0.705882),
        text_muted: Color::rgb(0.603922, 0.611765, 0.623529),
        border: Color::rgb(0.478431, 0.490196, 0.509804),
        accent: Color::rgb(0.615686, 0.705882, 0.870588),
        accent_text: Color::rgb(0.113725, 0.121569, 0.137255),
        success: Color::rgb(0.525490, 0.721569, 0.580392),
        success_text: Color::rgb(0.113725, 0.121569, 0.137255),
        warning: Color::rgb(0.819608, 0.639216, 0.364706),
        warning_text: Color::rgb(0.113725, 0.121569, 0.137255),
        danger: Color::rgb(0.909804, 0.592157, 0.560784),
        danger_text: Color::rgb(0.113725, 0.121569, 0.137255),
        info: Color::rgb(0.615686, 0.705882, 0.870588),
        info_text: Color::rgb(0.113725, 0.121569, 0.137255),
        focus: Color::rgb(0.658824, 0.741176, 0.894118),
        text_contrast: TextContrast::Aa,
    }
}

pub(crate) fn tokens() -> Tokens {
    super::assemble(palette(), 2.0, super::SHADOW_ALPHA)
}
