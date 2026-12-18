//! Visible-focus styling tokens ([`FocusTokens`]).

use crate::Color;

/// Tokens describing a focus ring.
///
/// These are design *vocabulary*, with a **present-day audience**: any
/// application that already owns focus as its own state (a focus-zone enum
/// cycled by Tab, say) can read that state inside its own `container` style
/// closure — an arbitrary `Fn(&iced::Theme) -> Style` — and set border
/// color and width from these tokens, with the color from
/// [`Palette::focus`](crate::Palette::focus) (from 0.75: the ring's color is the palette's, and
/// is **drawn and checked** there at 4.5:1). That is not blocked by iced 0.14.
///
/// **The geometry is here; the color is `palette.focus`.** [`FocusTokens::ring_width`] and [`FocusTokens::ring_offset`] are the
/// ring's width and offset. (`ring_color` is deprecated since 0.75 and removed in 0.78.)
///
/// **[`FocusTokens::ring_width`] maps directly; [`FocusTokens::ring_offset`] does not.** `iced::Border` carries exactly `color`, `width` and `radius` — there
/// is no offset — so a ring drawn *outside* the control's edge is not
/// expressible as a container border alone. Honour the offset with padding or
/// a nested container, or accept an inset ring and decide that deliberately;
/// inset rings read differently against dense content.
///
/// What iced 0.14 does not support is **standard** `button`/`container`
/// styling telling its *own* style closure that the widget is focused —
/// iced does not report that state, so a closure that does not already
/// know it cannot draw a ring from it. This affects only iced's own
/// widgets; snora's controls draw their own ring from these tokens, and
/// applications with their own focus state are not affected.
///
/// **To build your own:** copy a preset's and set its fields. The color is `palette.focus`, not a field here.
///
/// ```
/// use snora_design::Tokens;
/// let mut tokens = Tokens::light();
/// tokens.focus.ring_width = 2.0;
/// tokens.focus.ring_offset = 4.0; // the width plus 2: the ring never touches its control
/// assert_eq!(tokens.focus.ring_width, 2.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FocusTokens {
    /// Focus-ring thickness (logical pixels).
    pub ring_width: f32,
    /// How far out the ring's **outer** edge is from the control's edge (logical pixels): the room a
    /// layout reserves outside a control. **The stroke is drawn inward from there**, so the ring's
    /// inner edge is `ring_offset - ring_width` from the control, and that difference is a band of the
    /// surface between the control and its ring.
    ///
    /// **Every preset's value is `ring_width + 2`** (4 for the 2 px rings, 5 for the 3 px ones of the
    /// high-contrast presets) at 100 % text, and [`Tokens::with_text_scale`](crate::Tokens::with_text_scale) moves this by as
    /// much as it widens the ring, so the 2 px band holds at every scale. An application building its own tokens should keep
    /// `ring_offset >= ring_width + 2`. The band is what gives the ring **one neighbour**: the surface
    /// the control stands on, which is what the ring's color is chosen against. A ring that touches its
    /// control has two (the surface and the control's own fill), and no one color clears 3:1 against
    /// both for a fill the library has not seen: a focused primary button whose ring is the same blue
    /// as its fill is the same button, a little larger. Measured in a frame, on both paths,
    /// by snora's own tests.
    pub ring_offset: f32,
    /// Focus-ring color. **Deprecated since 0.75, and not drawn: the ring is [`Palette::focus`](crate::Palette::focus).**
    ///
    /// The presets still fill it with `palette.focus`, so a read of it on a preset returns the color drawn; setting it changes
    /// nothing. It is removed in 0.78.
    #[deprecated(
        since = "0.75.0",
        note = "Not drawn from 0.75: the ring is `palette.focus`. Removed in 0.78."
    )]
    pub ring_color: Color,
}

impl FocusTokens {
    /// Constructs focus tokens from a width, offset, and ring color.
    ///
    /// **Deprecated since 0.75:** the color is `palette.focus`, and the ring's color given here is not drawn.
    #[deprecated(
        since = "0.75.0",
        note = "Copy a preset's `focus` and set its fields; the color is `palette.focus`. Removed in 0.78."
    )]
    #[must_use]
    pub const fn new(ring_width: f32, ring_offset: f32, ring_color: Color) -> Self {
        // The deprecated field is still filled until it is removed.
        #[allow(deprecated)]
        Self {
            ring_width,
            ring_offset,
            ring_color,
        }
    }
}

#[cfg(test)]
mod tests;
