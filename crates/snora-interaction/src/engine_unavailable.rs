//! **What a control that cannot be used looks like on the engine path, once** (RFC-150 R-1 for the five form controls, RFC-151 R-2
//! for the button).
//!
//! The engine path is drawn from the host's own iced theme, which has no muted role and no border role. The two colors a control
//! that cannot be used needs are derived from the theme's `extended_palette`, here, and **every user of the engine path reads them
//! from here**: the five form controls (`snora-widgets`' `form.rs`) and the default look of `snora::control` while it is disabled
//! (`snora`'s `control.rs`). A second derivation would let the two drift, and a disabled checkbox and a disabled button would
//! not be the same grey.
//!
//! - [`engine_unavailable_label`]: the label's color, **at least 4.5:1 on everything it is drawn on** (the page and the tints a
//!   hovered and a pressed row put behind it), the theme's text faded toward the page only while it holds;
//! - [`engine_outline`]: the edge or mark's color, **at least 3:1 on the same three**, the theme's text where it reads and
//!   otherwise the stronger of black and white;
//! - [`held_against`]: the rule both use.
//!
//! **Not for applications:** public because `snora` and `snora-widgets` both call it, and a rule they both need cannot live in
//! either. An application's disabled look is its tokens' (`snora::design`), or iced's own `button::Style` it sets with `style`.

use iced::{Color, Theme};

use crate::contrast::{contrast_ratio, stronger_pole};

/// The colors a part of a control is drawn on when nothing is pressed: the page, and the theme's own `weak` and `strong` tiers,
/// which a hovered and a pressed row put behind it.
///
/// **Not for applications:** public because `snora-widgets`' form controls read it with [`held_against`].
#[must_use]
pub fn engine_behind(theme: &Theme) -> [Color; 3] {
    let ep = theme.extended_palette();
    [
        ep.background.base.color,
        ep.background.weak.color,
        ep.background.strong.color,
    ]
}

/// The color a mark is drawn in: `preferred` where it holds 3:1 against **every** color in `behind` (the page and the tints a
/// pointer state puts behind it), and otherwise the stronger of black and white against the weakest of them (at least 4.58:1
/// against an opaque fill, so a theme snora has never seen cannot fail).
///
/// **Not for applications:** public because `snora-widgets`' form controls hold their accent with it and [`engine_outline`]
/// holds the outline with it.
#[must_use]
pub fn held_against(behind: &[Color], preferred: Color) -> Color {
    // A hair above 3:1, so that 8-bit rounding cannot take it under.
    const FLOOR: f32 = 3.05;
    if behind
        .iter()
        .all(|b| contrast_ratio(preferred, *b) >= FLOOR)
    {
        return preferred;
    }
    // The pole that reads against the one that is hardest to read against.
    let hardest = behind
        .iter()
        .copied()
        .min_by(|a, b| contrast_ratio(preferred, *a).total_cmp(&contrast_ratio(preferred, *b)))
        .unwrap_or(preferred);
    stronger_pole(hardest)
}

/// **The outline of a control that cannot be used, on the engine path**: the theme's text color, held at 3:1 against the page and
/// the tints (the form controls' box, track and dot; a disabled button's edge).
///
/// **Not for applications:** public because `snora` (a disabled `snora::control`) and `snora-widgets` (the form controls) read it.
#[must_use]
pub fn engine_outline(theme: &Theme) -> Color {
    held_against(
        &engine_behind(theme),
        theme.extended_palette().background.base.text,
    )
}

/// **The label of a control that cannot be used, on the engine path**: at least 4.5:1 on everything it is drawn on, which is the
/// page and the tints a hovered and a pressed group put behind it. The theme has no muted role, so this is the theme's text,
/// faded toward the page only while it holds; and **a theme snora has never seen cannot fail**: if even the theme's text does not
/// hold, the stronger of black and white against the hardest of the three.
///
/// **Not for applications:** public because `snora` (a disabled `snora::control`) and `snora-widgets` (the form controls and a
/// radio option that cannot be chosen) read it.
#[must_use]
pub fn engine_unavailable_label(theme: &Theme) -> Color {
    // A little above 4.5:1, so that 8-bit rounding and a tint's blending cannot take it under: at 4.55 the frame read
    // 4.53:1 on `soft_dark`, pressed.
    const FLOOR: f32 = 4.6;
    let mix = |from: Color, to: Color, k: f32| Color {
        r: from.r + (to.r - from.r) * k,
        g: from.g + (to.g - from.g) * k,
        b: from.b + (to.b - from.b) * k,
        a: 1.0,
    };
    // A color as it is drawn on the page: one with an alpha is measured, and mixed, as the opaque color it shows.
    let on = |page: Color, c: Color| Color {
        r: c.r * c.a + page.r * (1.0 - c.a),
        g: c.g * c.a + page.g * (1.0 - c.a),
        b: c.b * c.a + page.b * (1.0 - c.a),
        a: 1.0,
    };
    let holds =
        |behind: &[Color; 3], c: Color| behind.iter().all(|b| contrast_ratio(c, *b) >= FLOOR);
    let hardest = |behind: &[Color; 3], c: Color| {
        behind
            .iter()
            .copied()
            .min_by(|a, b| contrast_ratio(c, *a).total_cmp(&contrast_ratio(c, *b)))
            .unwrap_or(c)
    };
    let behind = engine_behind(theme);
    let page = behind[0];
    let ink = on(page, theme.extended_palette().background.base.text);
    if !holds(&behind, ink) {
        return stronger_pole(hardest(&behind, ink));
    }
    // The faintest step toward the page that still holds: a hundredth of the way at a time.
    (1..=100)
        .map(|step| mix(ink, page, step as f32 / 100.0))
        .take_while(|c| holds(&behind, *c))
        .last()
        .unwrap_or(ink)
}
