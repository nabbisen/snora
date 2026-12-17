// Token types (enumerated, not glob).
pub use snora_design::{
    Appearance, Color, ContrastLevel, Density, Elevation, FocusTokens, Palette, PaletteFailure,
    PaletteProblem, PaletteReport, Radius, RoleUsage, Scheme, Spacing, TargetTokens, TextContrast,
    TextRole, TextScale, ThresholdClass, Tokens, Tone, Typography,
};

/// Pure-Rust WCAG contrast utilities, re-exported from `snora-design`.
///
/// Available through the `snora::design` facade so that applications do
/// not need a direct `snora-design` dependency to use the contrast
/// utilities alongside the rest of the design system.
///
/// Functions:
///
/// * [`contrast_ratio`] — WCAG 2.1 contrast ratio between two opaque
///   colors (range 1.0–21.0; AA body text threshold is 4.5).
/// * [`relative_luminance`] — WCAG 2.1 relative luminance of a color
///   (range 0.0–1.0).
/// * [`composite_over`] — alpha-composite a translucent foreground over
///   an opaque background before contrast checking.
///
/// [`contrast_ratio`]: snora_design::contrast::contrast_ratio
/// [`relative_luminance`]: snora_design::contrast::relative_luminance
/// [`composite_over`]: snora_design::contrast::composite_over
pub mod contrast {
    pub use snora_design::contrast::{composite_over, contrast_ratio, relative_luminance};
}

/// The modal dim the design path draws behind a dialog or sheet.
///
/// Available through the `snora::design` facade, like [`contrast`], so that an
/// application drawing its own scrim can match snora's without a direct
/// `snora-design` dependency.
///
/// * [`DIM_ALPHA`] — the dim's alpha, `0.44`, the same on both paths.
/// * [`modal_dim`] — the dim's color for a token bundle.
///
/// [`DIM_ALPHA`]: snora_design::surfaces::DIM_ALPHA
/// [`modal_dim`]: snora_design::surfaces::modal_dim
pub mod surfaces {
    pub use snora_design::surfaces::{DIM_ALPHA, modal_dim};
}

/// iced style functions derived from Snora Design tokens.
///
/// Reaches [`snora_style`] directly (RFC-055) — available whenever
/// `design` is enabled, independent of `widgets`. Not gated: unlike the
/// modules below, this one does not depend on `snora-widgets` at all.
pub mod style {
    pub use snora_style::button;
    pub use snora_style::chip;
    pub use snora_style::color;
    pub use snora_style::container;
    pub use snora_style::form;
    pub use snora_style::progress;
    pub use snora_style::tab;
    pub use snora_style::text;
}

/// Your own content as a control the keyboard can reach, on the design path
/// (RFC-122): the focus ring and the minimum target from `tokens`, and `ghost` until
/// [`style`](crate::Control::style) says otherwise.
///
/// Everything else is [`snora::control`](crate::control())'s, whose documentation lists
/// what is built in; this function differs only in what it reads from `tokens`:
///
/// | | from `tokens` |
/// |---|---|
/// | the ring | `Tokens::focus` (kept where it reads against `palette.background`) |
/// | the target floor | `Tokens::targets.min`, beside `max(24, 1.5 × label size)` |
/// | the label size the floor is measured against | `typography.label.size` |
/// | the default style | [`style::button::ghost`] |
///
/// ```
/// # use iced::widget::text;
/// # use snora::design::Tokens;
/// # #[derive(Clone)] enum Message { Open }
/// # fn view<'a>(tokens: &Tokens) -> iced::Element<'a, Message> {
/// snora::design::control(tokens, text("Open"), snora::LayoutDirection::Ltr)
///     .on_press(Message::Open)
///     .into()
/// # }
/// ```
///
/// **`direction` is required, as the last argument** (RFC-151, RFC-133 Q-1: no default, and not in `Tokens`): a disabled control
/// draws a slash at the start of its content, and which edge that is depends on the writing direction. Pass the one the
/// application's [`AppLayout`](crate::AppLayout) has.
///
/// Needs the `design` feature only, not `widgets`.
pub fn control<'a, Message: Clone + 'a>(
    tokens: &Tokens,
    content: impl Into<iced::Element<'a, Message>>,
    direction: crate::LayoutDirection,
) -> crate::Control<'a, Message> {
    crate::control::designed(tokens, content, direction)
}

/// Token-derived `iced::Theme` emission (RFC-038).
///
/// [`theme`] derives a complete `iced::Theme` from a [`Tokens`] bundle so
/// stock iced widgets and the window background follow the same palette as
/// snora's design primitives — without letting iced substitute its own
/// heuristically-corrected colors for the contrast-tested ones the preset
/// guarantees. See [`theme`] for the full mapping and usage example.
///
/// Reaches [`snora_style`] directly (RFC-055 round 2) — available
/// whenever `design` is enabled, independent of `widgets`, matching
/// [`style`] above. Not `widgets`-gated: `theme.rs` imports nothing
/// from the widget layer either (it styles *stock* iced widgets —
/// `text_input`, `pick_list`, `scrollable` — not snora's own prefab
/// ones), and the one known consumer of it has zero
/// `snora::widget::*` call sites, so gating it behind `widgets` would
/// have made design-without-widgets incomplete for exactly the
/// consumer it exists to serve.
pub use snora_style::theme::theme;

/// Token-derived engine surface styling: the dialog card and the modal
/// dim (RFC-039).
///
/// [`render()`] is a sibling to [`crate::render::render`] (`snora::render`),
/// not a replacement — see [`render()`]'s own documentation for the
/// derivation and the gating-invariant guarantee.
///
/// [`responsive_render`] is the `design`-path pair to
/// [`crate::responsive::responsive_render`] (`snora::responsive_render`)
/// — width-aware layout that keeps the styled dialog card and derived
/// modal dim, where the engine-path function would silently drop them
/// (RFC-053).
pub mod render;
pub use render::{render, responsive_render};

/// Token-derived chrome geometry: styled variants of the header, sidebar,
/// footer, tab bar, and breadcrumb (RFC-040).
///
/// Each function takes `&Tokens` first, then the same parameters as its
/// unstyled `snora::widget::*` counterpart. Colors already follow the
/// theme (RFC-038); these additionally map padding, gaps, and corner
/// radii to `tokens.spacing`/`tokens.radius`. See
/// `snora_widgets::design::widget`'s module documentation for the full
/// mapping table and rationale.
///
/// `widgets`-gated (RFC-055): this is a widget, not a style function —
/// it returns a composed `Element`, and depends on `snora-widgets`'s own
/// prefab building blocks.
#[cfg(feature = "widgets")]
pub mod widget {
    pub use snora_widgets::SideBarLabels;
    pub use snora_widgets::design::widget::{
        app_breadcrumb, app_footer, app_header, app_side_bar, app_side_bar_with, app_tab_bar,
    };
}

/// Pilot button helpers (RFC-028).
///
/// Each function returns a snora [`control`](crate::control), not an
/// `iced::widget::button`: a focus target that Enter and Space press, drawn
/// with Snora Design token styling. Token ownership is handled internally via
/// `Clone`; callers do not need to annotate lifetimes.
///
/// `widgets`-gated (RFC-055): see [`style::button`] for the underlying
/// style functions these wrap, which work without `widgets`.
#[cfg(feature = "widgets")]
pub mod button {
    pub use snora_widgets::design::button::{
        Button, danger, danger_maybe, ghost, ghost_maybe, link, primary, primary_maybe, secondary,
        secondary_maybe,
    };
}

/// Pilot card helpers (RFC-029).
///
/// Each function wraps `iced::widget::container` with Snora Design token
/// styling. Cards are non-interactive visual grouping surfaces;
/// application behaviour lives outside the card.
///
/// `widgets`-gated (RFC-055): see [`style::container`] for the
/// underlying style functions these wrap, which work without `widgets`
/// — the same ones [`crate::design::render()`]'s dialog card uses.
#[cfg(feature = "widgets")]
pub mod card {
    pub use snora_widgets::design::card::{raised, selected, surface};
}

/// Notice banner primitive (RFC-032).
///
/// Builder: `Notice::new(tokens, tone, body, direction).title(…).action(…).dismiss(…).render()`.
///
/// `widgets`-gated (RFC-055).
#[cfg(feature = "widgets")]
pub mod notice {
    pub use snora_widgets::design::notice::Notice;
}

/// Filter and removable chip primitives (RFC-032), and the read-only [`tag`](chip::tag) (RFC-141).
///
/// `widgets`-gated (RFC-055).
#[cfg(feature = "widgets")]
pub mod chip {
    pub use snora_widgets::design::chip::{
        Chip, Removable, filter, removable, removable_with_tooltip, tag,
    };
}

/// Progress row and card primitives (RFC-032).
///
/// `widgets`-gated (RFC-055): see [`style::progress`] for the underlying
/// style functions, which work without `widgets`.
#[cfg(feature = "widgets")]
pub mod progress {
    pub use snora_widgets::design::progress::{card, row};
}

/// The five form controls on the design path (RFC-134): a checkbox, a toggle, a radio group, a
/// select and a slider that the keyboard can reach, drawn from the tokens, **and the text input (from 0.74)**.
///
/// The engine path's are `snora::checkbox`, `snora::toggler`, `snora::radio_group`,
/// `snora::select`, `snora::slider` and `snora::text_input`; these are the same types, made with the tokens first.
/// `widgets`-gated.
#[cfg(feature = "widgets")]
pub use snora_widgets::design::form::{checkbox, radio_group, select, slider, text_input, toggler};

#[cfg(test)]
mod tests;
