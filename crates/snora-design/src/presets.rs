//! Built-in token presets. Reached via `Tokens::{light,dark,...}`.

pub(crate) mod dark;
pub(crate) mod dark_aaa;
pub(crate) mod high_contrast_dark;
pub(crate) mod high_contrast_light;
pub(crate) mod light;
pub(crate) mod light_aaa;
pub(crate) mod soft_dark;
pub(crate) mod soft_light;

use crate::{
    Density, Elevation, FocusTokens, Palette, Radius, Spacing, TargetTokens, Tokens, Typography,
};

/// The band of surface between a control and its focus ring (logical pixels), in every preset: the ring's `ring_offset` is its
/// width plus this (4 for the 2 px rings, 5 for the 3 px ones of the high-contrast presets).
const FOCUS_GAP: f32 = 2.0;

/// The alpha of a raised surface's shadow in every preset that draws one (it was the card's own literal until RFC-144).
const SHADOW_ALPHA: f32 = 0.12;

/// Shared assembly: combine a palette, a focus-ring width and a shadow alpha with the default
/// spacing/typography/radius scales and comfortable density.
pub(crate) fn assemble(palette: Palette, ring_width: f32, shadow_alpha: f32) -> Tokens {
    // **A ring never touches its control** (0.68): the ring's outer edge is its width plus [`FOCUS_GAP`] from the control, so a
    // band of the surface (the control's own neighbour on that side) separates them, whatever the control's fill is.
    // `ring_color` is deprecated (0.75, RFC-153) and not drawn; the presets keep filling it with `palette.focus` until it is removed
    // in 0.78, so that a read of it on a preset returns the color drawn.
    #[allow(deprecated)]
    let focus = FocusTokens {
        ring_width,
        ring_offset: ring_width + FOCUS_GAP,
        ring_color: palette.focus,
    };
    Tokens {
        palette,
        spacing: Spacing::comfortable(),
        typography: Typography::default_roles(),
        radius: Radius::default_roles(),
        focus,
        // WCAG 2.5.8's own figure, in every preset: choosing a preset
        // must not move a size.
        targets: TargetTokens::new(24.0),
        density: Density::Comfortable,
        elevation: Elevation::new(shadow_alpha),
        text_scale: crate::TextScale::Percent100,
    }
}
