//! Chip style functions (RFC-032, RFC-129).
//!
//! * [`selected`]: a solid `accent` fill with `accent_text` on it;
//! * [`unselected`]: the `surface` fill, a `border` outline and a `text_secondary` label;
//! * [`tag`]: a read-only tag (RFC-141), a **container** style that is an unselected chip's resting style.
//!
//! These were `snora-widgets`' private `chip_style_selected` and `chip_style_unselected`, and
//! moved here (RFC-129 Q-5) with the rest of the style functions (RFC-055): they are pure
//! functions of [`Tokens`] and a [`button::Status`], and the widget layer consumes them.
//!
//! # Hovered and pressed (RFC-129)
//!
//! A chip's hovered and pressed fills used to be a fixed darkening (selected: 0.06 and 0.12;
//! unselected: 0.04 and 0.08 of `surface`), which took the label under its preset's level on
//! `light_aaa` and `dark_aaa` and drew **nothing at all** for an unselected chip on
//! `high_contrast_dark` (its `surface` is black). They are now held to the palette's
//! [`text_contrast`](snora_design::Palette::text_contrast) on every neutral surface and stay
//! visibly different from rest, by the rule the buttons use: the fixed darkening where it holds,
//! another shift where it does not. **Disabled is not part of this rule, and is not exempt from reading** (RFC-151, from 0.74): an
//! unselected chip has no fill and a `palette.border` edge, a selected one keeps a muted fill (`text_muted`) with the page's color on
//! it, and neither is faded.
//!
//! **In an application, give these to `snora::design::control`**, which Tab reaches and Enter
//! and Space press. iced's own `button` takes no keyboard input in iced 0.14; the example below
//! uses it only because this crate sits under `snora` and cannot name `control`.
//!
//! ```rust,no_run
//! use snora_design::Tokens;
//! use snora_style::chip;
//!
//! let tokens = Tokens::light();
//! let chip_button = iced::widget::button("Filter")
//!     .style(move |_theme, status| chip::selected(&tokens, status));
//! # let _: iced::widget::Button<'_, (), iced::Theme, iced::Renderer> = chip_button;
//! ```

use iced::{
    Border, Color, Shadow,
    widget::{button, container},
};
use snora_design::Tokens;

use super::color::to_iced_color;
use super::state::{Knob, Pair, shifted};

/// A chip's hovered or pressed fill (RFC-129): `fill` shifted by the first candidate that keeps
/// `label` at the palette's text level on every neutral surface, `today` (a darkening, always,
/// before RFC-129) first.
fn fill_in_state(tokens: &Tokens, label: Color, fill: Color, today: f32) -> Color {
    let rest = Pair { label, fill };
    shifted(&tokens.palette, Knob::Fill, today, rest, rest).fill
}

/// Selected chip style: a solid `accent` fill with `accent_text` on it.
///
/// **The label is held at the palette's [`text_contrast`](snora_design::Palette::text_contrast)** in
/// every state but disabled, on every neutral surface: at rest by the palette's own pairs, and
/// hovered and pressed by the rule in the [module](self) section. The suites that hold it are
/// this crate's own tests (level and visible step, exactly) and `text_floor.rs` in `snora` (as drawn).
#[must_use]
pub fn selected(tokens: &Tokens, status: button::Status) -> button::Style {
    let accent = to_iced_color(tokens.palette.accent);
    let accent_text = to_iced_color(tokens.palette.accent_text);
    let bg = match status {
        button::Status::Active => accent,
        button::Status::Hovered => fill_in_state(tokens, accent_text, accent, -0.06),
        button::Status::Pressed => fill_in_state(tokens, accent_text, accent, -0.12),
        // **A disabled chip keeps a muted fill when it is selected** (RFC-151 L-1): for a chip, as for a checkbox, the fill means
        // "on", and the slash is cut out of it in the page's color. The label is the page's color on it. Not faded.
        button::Status::Disabled => return disabled_selected(tokens),
    };
    button::Style {
        background: Some(bg.into()),
        text_color: accent_text,
        border: Border::default()
            .rounded(crate::sound::length(tokens.radius.pill))
            .color(accent)
            .width(1.0),
        shadow: Shadow::default(),
        snap: true,
    }
}

/// Unselected chip style: the `surface` fill, a `border` outline and a `text_secondary` label.
///
/// Hovered and pressed shift the fill by the rule in the [module](self) section: the darkening
/// the chip has always made where that holds the palette's level and is a visible step, another
/// shift where it does not (on `high_contrast_dark` the `surface` is black and cannot darken).
/// The label is held at the palette's [`text_contrast`](snora_design::Palette::text_contrast) in
/// every state but disabled, on every neutral surface.
#[must_use]
pub fn unselected(tokens: &Tokens, status: button::Status) -> button::Style {
    let border_col = to_iced_color(tokens.palette.border);
    let text_col = to_iced_color(tokens.palette.text_secondary);
    let surface = to_iced_color(tokens.palette.surface);
    let bg = match status {
        button::Status::Active => surface,
        button::Status::Hovered => fill_in_state(tokens, text_col, surface, -0.04),
        button::Status::Pressed => fill_in_state(tokens, text_col, surface, -0.08),
        // **No fill, the palette's `border` as the edge and a `text_muted` label** (RFC-151 L-1), at full strength: the same look
        // as a disabled button's. An unselected chip is "off", and "off" is empty.
        button::Status::Disabled => return disabled_unselected(tokens),
    };
    button::Style {
        background: Some(bg.into()),
        text_color: text_col,
        border: Border::default()
            .rounded(crate::sound::length(tokens.radius.pill))
            .color(border_col)
            .width(1.0),
        shadow: Shadow::default(),
        snap: true,
    }
}

/// A selected chip, disabled (RFC-151 L-1): a `text_muted` fill with the page's color on it, and an edge the fill's own color, so
/// the chip is the same size and shape as ever.
fn disabled_selected(tokens: &Tokens) -> button::Style {
    let muted = to_iced_color(tokens.palette.text_muted);
    button::Style {
        background: Some(muted.into()),
        text_color: to_iced_color(tokens.palette.background),
        border: Border::default()
            .rounded(crate::sound::length(tokens.radius.pill))
            .color(muted)
            .width(1.0),
        shadow: Shadow::default(),
        snap: true,
    }
}

/// An unselected chip, disabled (RFC-151 L-1): no fill, the palette's `border` as the edge, a `text_muted` label.
fn disabled_unselected(tokens: &Tokens) -> button::Style {
    button::Style {
        background: Some(Color::TRANSPARENT.into()),
        text_color: to_iced_color(tokens.palette.text_muted),
        border: Border::default()
            .rounded(crate::sound::length(tokens.radius.pill))
            .color(to_iced_color(tokens.palette.border))
            .width(1.0),
        shadow: Shadow::default(),
        snap: true,
    }
}

/// A read-only tag's style (RFC-141): [`unselected`]'s resting style, as a **container** style.
///
/// A tag is information, not a control, so it has no hovered, pressed or disabled state, and it is drawn **at full
/// contrast**: its label is the resting chip's, `text_secondary` on `surface`, which the palette holds at its
/// [`text_contrast`](snora_design::Palette::text_contrast) on every neutral surface, and its boundary is the resting
/// chip's `border`, held at 3:1 as a chip's is. It is **derived from `unselected(tokens, Status::Active)`**, field by
/// field, and not written out again, so the tag and the resting chip cannot drift apart, and so that the tag never looks
/// selected (a selected chip is a state the tag does not have).
///
/// ```rust,no_run
/// use snora_design::Tokens;
/// use snora_style::chip;
///
/// let tokens = Tokens::light();
/// let tag = iced::widget::container("PDF").style(move |_theme| chip::tag(&tokens));
/// # let _: iced::widget::Container<'_, (), iced::Theme, iced::Renderer> = tag;
/// ```
#[must_use]
pub fn tag(tokens: &Tokens) -> container::Style {
    let rest = unselected(tokens, button::Status::Active);
    container::Style {
        text_color: Some(rest.text_color),
        background: rest.background,
        border: rest.border,
        shadow: rest.shadow,
        snap: rest.snap,
    }
}

#[cfg(test)]
mod tests;
