//! Chip primitives for Snora Design (RFC-032).
//!
//! Three variants:
//!
//! * `filter` — a toggle chip for filtering or categorizing. Solid accent
//!   background + `accent_text` foreground when selected; neutral border at
//!   rest.
//! * `removable` — a chip with a separate remove (×) button.
//! * `tag` — a read-only label: **information, not a control** (RFC-141). It is
//!   not a Tab stop, takes no press and has no hover or pressed state, and it is
//!   drawn at full contrast, as an unselected chip at rest.
//!
//! Every **control** on a chip is **focusable** (RFC-116), and a tag is not a
//! control: they are `control`s,
//! not iced buttons, and iced 0.14's `button` registers no focus target.
//! Tab reaches the label and, on a removable chip, the remove button, once
//! the application routes the key with `snora::keyboard::traverse`; Enter
//! and Space press the focused one and publish the message a click
//! publishes; a ring shows which has focus. A control given `None` is
//! disabled and is skipped.
//! The application owns selection/filter state.
//!
//! # Contrast design
//!
//! A selected chip is a solid `accent` fill with `accent_text` on it. **Its label, and an
//! unselected chip's, are held at the palette's
//! [`text_contrast`](snora_design::Palette::text_contrast) in every state, disabled included (from 0.74: a disabled
//! label is `text_muted`, or the page's color on a selected chip's muted fill, held at the preset's level by the drawn sweeps), on every
//! neutral surface.** The tests that hold it: `snora-style`'s `state/tests.rs` (the level and the
//! visible step from rest, exactly, for both chips and every preset) and `snora`'s
//! `tests/text_floor.rs` (the same, read from the pixels the widget draws).
//!
//! # Hovered and pressed (RFC-129)
//!
//! A chip's hovered and pressed fills are held to the palette's text level on every neutral
//! surface and stay visibly different from rest; see [`snora_style::chip`], where the chips'
//! style functions live (they moved there from this module, RFC-129 Q-5).
//!
//! # The remove glyph, and what a tooltip is not
//!
//! The remove button shows the text glyph `"×"`, in every build (RFC-139: a Cargo
//! feature never changes how a mark snora draws itself is drawn; before 0.66 it
//! was lucide `X` under the `lucide-icons` feature). The notice's dismiss button
//! shares the same glyph.
//!
//! [`removable_with_tooltip`](crate::design::chip::removable_with_tooltip)
//! adds a short text shown when the pointer hovers the remove button, such
//! as `"Remove tag"`. **It is a visual tooltip only. It is not exposed to
//! assistive technology:** iced 0.14 has no accessible-name API for buttons,
//! and snora has no accessibility tree. Do not rely on it as the remove
//! control's accessible name.
//!
//! # Usage
//!
//! ```rust,no_run
//! use snora_core::LayoutDirection;
//! use snora_design::Tokens;
//! use snora_widgets::design::chip;
//!
//! #[derive(Clone)]
//! enum Message { ToggleDrafts, ToggleTag, RemoveTag }
//!
//! let tokens = Tokens::light();
//! let show_drafts = true; // stands in for e.g. `self.show_drafts`
//!
//! // A chip takes an id: give it one that stays the same, and focus stays on it when chips arrive,
//! // leave or move (RFC-149). The `Chip` converts with `.into()`.
//! let _draft_chip: iced::Element<'_, Message> =
//!     chip::filter(&tokens, "Draft", show_drafts, Message::ToggleDrafts, LayoutDirection::Ltr)
//!         .id(iced::widget::Id::new("drafts"))
//!         .into();
//! let _file_type: iced::Element<'_, Message> = chip::tag(&tokens, "PDF");
//! // A chip with a remove button has two focus targets, and an id for each.
//! let _tag_chip: iced::Element<'_, Message> = chip::removable(
//!     &tokens,
//!     "Tag: Rust",
//!     true,
//!     Message::ToggleTag,
//!     Message::RemoveTag,
//!     LayoutDirection::Ltr,
//! )
//! .id(iced::widget::Id::new("rust"))
//! .remove_id(iced::widget::Id::new("rust-remove"))
//! .into();
//! ```

use iced::widget::text::Wrapping;
use iced::{
    Color, Element, Theme,
    widget::{Id, container, text, tooltip},
};
use snora_core::LayoutDirection;
use snora_design::Tokens;
use snora_interaction::{Control, SlashFace};

use snora_style as style;

use crate::direction::LogicalRow;
use crate::style::{design_control, disabled_face};

// ---------------------------------------------------------------------------
// Private helpers
// ---------------------------------------------------------------------------

/// Half the height of a one-line chip pill, which is what iced's clamp of 999 to half the height gave a one-line pill. **It follows
/// the control floor**, because the pill is a [`design_control`]: its one-line height is the larger of the label's line plus the
/// vertical padding (iced's own 1.3 relative line height, which the label text uses) and `target_floor(label size, targets.min)`,
/// the function `Control` itself reads for its box. With the shipped tokens the two agree (26.2 px, a radius of 13.1); where an
/// application raises `targets.min` (44 px, say) or the text size, the floor is the taller one and a one-line chip stays a stadium.
fn unwrapped_pill_radius(tokens: &Tokens) -> f32 {
    let label = style::text::label_size(tokens);
    let line = iced::widget::text::LineHeight::default().to_absolute(label);
    let natural = line.0 + 2.0 * crate::sound::length(tokens.spacing.xs);
    natural.max(snora_interaction::target_floor(
        label,
        crate::sound::length(tokens.targets.min),
    )) / 2.0
}

/// The `remove` button's square pointer-target size (RFC-061): computed
/// the same way its height already resolves — `line_box + 2 × spacing.xs`
/// — so the width fix tracks any future token change automatically
/// rather than hard-coding a second "24".
fn remove_btn_target_size(tokens: &Tokens) -> f32 {
    let label = style::text::label_size(tokens);
    style::text::label_line_height(tokens).to_absolute(label).0
        + 2.0 * crate::sound::length(tokens.spacing.xs)
}

/// The close glyph shared by the removable chip's remove control and the
/// notice's dismiss control (RFC-100), sized to the label text.
///
/// One function, so the two controls cannot drift apart. The × of snora's own font
/// ([`snora_interaction::MarkGlyph`]), the same in every build and on every machine
/// (RFC-139, RFC-145); it announces "×".
///
/// `color` of `None` inherits the enclosing button's text color.
pub(super) fn close_glyph<'a, Message: 'a>(
    tokens: &Tokens,
    color: Option<Color>,
) -> Element<'a, Message> {
    let size = style::text::label_size(tokens);

    snora_interaction::MarkGlyph::Cross.element(1.0, Some(size.into()), color)
}

/// Wraps a close control in a visual tooltip, or returns it unchanged when
/// there is none (RFC-100).
///
/// **Above the control** (`Position::Top`). Neither primitive knows the
/// layout direction, so `Left`/`Right` would be wrong under one direction or
/// the other. Of the two vertical positions, `Top` is iced's default, and it
/// keeps the text clear of the mouse pointer, whose arrow extends downward
/// from the hotspot and would cover part of a tooltip placed below.
///
/// The body is [`style::container::card_raised`], the popover style: its
/// `text_primary` on `surface_raised` is an existing, contrast-tested
/// palette pairing.
///
/// **Not an accessible name.** iced 0.14 has no accessible-name API for
/// buttons and snora has no accessibility tree; assistive technology does
/// not see this text.
pub(super) fn with_close_tooltip<'a, Message: 'a>(
    tokens: &Tokens,
    control: Element<'a, Message>,
    tip: Option<String>,
) -> Element<'a, Message> {
    let Some(tip) = tip else {
        return control;
    };
    let t = tokens.clone();
    tooltip(
        control,
        // Bounded and wrapped (RFC-105 R-1), the same treatment the
        // sidebar's tooltips get and through the same constant: a
        // content-sized tooltip has nothing to wrap against but the
        // viewport, so long caller text was cut off inside the overlay.
        container(
            text(tip)
                .size(style::text::label_size(tokens))
                .wrapping(Wrapping::WordOrGlyph),
        )
        .max_width(crate::style::TOOLTIP_MAX_WIDTH)
        .padding([
            crate::sound::length(tokens.spacing.xs),
            crate::sound::length(tokens.spacing.sm),
        ])
        .style(move |_| style::container::card_raised(&t)),
        tooltip::Position::Top,
    )
    .gap(crate::sound::length(tokens.spacing.xs))
    .into()
}

/// A toggle chip, before it is an [`Element`] ([`filter`]).
///
/// **It takes one thing: an [`id`](Self::id).** Convert it with `.into()`, or hand it to anything that takes an
/// `Into<Element>`: `row!`, `column!`, `push`. Its look is the chip's alone.
#[must_use]
pub struct Chip<'a, Message> {
    control: Control<'a, Message>,
    /// The slash's room (RFC-151).
    face: SlashFace<'a>,
}

impl<'a, Message> Chip<'a, Message> {
    /// Names this chip, as `snora::control(..).id(..)` names a control: `focus(id)` reaches it, and **focus stays on
    /// it when chips arrive, leave or move, if the id stays the same** (RFC-149). Make the id once, in your state,
    /// from the chip's own key; an id made anew in every `view` counts as none.
    pub fn id(mut self, id: Id) -> Self {
        self.control = self.control.id(id);
        self
    }
}

impl<'a, Message: Clone + 'a> From<Chip<'a, Message>> for Element<'a, Message> {
    fn from(chip: Chip<'a, Message>) -> Self {
        chip.control.face(chip.face).into()
    }
}

/// A chip with a remove button, before it is an [`Element`] ([`removable`], [`removable_with_tooltip`]).
///
/// **It takes two ids, one for each of its two focus targets:** [`id`](Self::id) for the label and
/// [`remove_id`](Self::remove_id) for the ×. Convert it with `.into()`, or hand it to anything that takes an
/// `Into<Element>`.
#[must_use]
pub struct Removable<'a, Message> {
    tokens: Tokens,
    label: Control<'a, Message>,
    remove: Control<'a, Message>,
    tip: Option<String>,
    direction: LayoutDirection,
}

impl<'a, Message> Removable<'a, Message> {
    /// Names the label, which toggles the chip. It is the same promise as [`Chip::id`]: **focus stays on it when
    /// chips arrive, leave or move, if the id stays the same** (RFC-149).
    pub fn id(mut self, id: Id) -> Self {
        self.label = self.label.id(id);
        self
    }

    /// Names the ×, which removes the chip. Give it an id of its own, not the label's: **an id on two controls
    /// focuses neither** (RFC-149).
    pub fn remove_id(mut self, id: Id) -> Self {
        self.remove = self.remove.id(id);
        self
    }
}

impl<'a, Message: Clone + 'a> From<Removable<'a, Message>> for Element<'a, Message> {
    fn from(chip: Removable<'a, Message>) -> Self {
        let Removable {
            tokens,
            label,
            remove,
            tip,
            direction,
        } = chip;
        let remove = with_close_tooltip(&tokens, remove.into(), tip);
        // A logical row (RFC-133): the label first, the × after it, from the start edge. **The label yields** (0.68, finding 5): the
        // × keeps its width, and the label takes what is left, wraps, and the pill grows.
        LogicalRow::new(direction)
            .push(label)
            .push(remove)
            .spacing(0)
            .first_yields()
            .into()
    }
}

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/// A toggle chip for filtering or categorizing content.
///
/// Shows a solid accent background and `accent_text` foreground when
/// `selected`; the label is held at the palette's `text_contrast` in every
/// state (a disabled chip's label is muted and held at the same level from 0.74; see the module's *Contrast design*). Emits
/// `on_toggle` when pressed. Pass `None` to disable.
///
/// For a label that is information rather than a choice, use [`tag`]: a disabled
/// filter chip has a slash beside its label (from 0.74; before, it was drawn faded), and is not read-only.
///
/// **`direction` is required** (RFC-151, RFC-133 Q-1: no default): a disabled chip draws a slash at the start of its label, and
/// which edge that is depends on the writing direction. The chip keeps room for the slash on both sides in every state, so the
/// label stays centered and nothing moves; `direction` says only which side the slash is on.
pub fn filter<'a, Message: Clone + 'a>(
    tokens: &Tokens,
    label: impl Into<String>,
    selected: bool,
    on_toggle: impl Into<Option<Message>>,
    direction: LayoutDirection,
) -> Chip<'a, Message> {
    let t = tokens.clone();
    let style_fn = if selected {
        style::chip::selected
    } else {
        style::chip::unselected
    };
    Chip {
        control: design_control(
            tokens,
            text(label.into())
                .size(style::text::label_size(tokens))
                .wrapping(Wrapping::WordOrGlyph),
            move |_theme: &Theme, status| style_fn(&t, status),
            tokens.palette.background,
        )
        .on_press_maybe(on_toggle.into())
        .padding([
            crate::sound::length(tokens.spacing.xs),
            crate::sound::length(tokens.spacing.sm),
        ]),
        face: disabled_face(tokens, style_fn, tokens.palette.background)
            .mirrored(direction == LayoutDirection::Rtl),
    }
}

/// A read-only tag: a label that is **information, not a control** (RFC-141).
///
/// Use it for a file's type, a result's status, a category: something to read, with nothing to do. It
/// **is not a Tab stop, takes no press, and has no hover or pressed state**, so the keyboard does not stop on it.
/// For a choice, use [`filter`].
///
/// **It is drawn at full contrast.** It is an unselected chip's resting style
/// ([`snora_style::chip::tag`], derived from it), so its label is held at the palette's
/// [`text_contrast`](snora_design::Palette::text_contrast) against its fill, and its boundary at 3:1 against every neutral
/// surface, as a chip's is. **It never looks selected**, because that would claim a state it does not have. A chip
/// with no handler is *disabled* (`filter`'s `None`), which is drawn muted, with a slash beside its label (from 0.74): not a
/// tag.
///
/// It has the same padding as [`filter`], so a row of tags and filter chips lines up. **It is as tall as its label and
/// that padding, and does not grow to `targets.min`**: the minimum target is for what the pointer must hit, and a tag is
/// not that. In a design that raises the minimum, a chip is taller than a tag beside it, which says which one to press.
///
/// It takes no `direction`: a single label has nothing to order.
///
/// ```rust,no_run
/// use iced::widget::row;
/// use snora_design::Tokens;
/// use snora_widgets::design::chip;
///
/// # #[derive(Clone)] enum Message {}
/// let tokens = Tokens::light();
/// let _tags: iced::Element<'_, Message> = row![chip::tag(&tokens, "PDF"), chip::tag(&tokens, "Shared")]
///     .spacing(tokens.spacing.xs)
///     .into();
/// ```
#[must_use]
pub fn tag<'a, Message: 'a>(tokens: &Tokens, label: impl Into<String>) -> Element<'a, Message> {
    let t = tokens.clone();
    container(
        text(label.into())
            .size(style::text::label_size(tokens))
            .wrapping(Wrapping::WordOrGlyph),
    )
    .padding([
        crate::sound::length(tokens.spacing.xs),
        crate::sound::length(tokens.spacing.sm),
    ])
    .style(move |_theme: &Theme| style::chip::tag(&t))
    .into()
}

/// A chip with a separate remove button.
///
/// The chip label toggles via `on_toggle`; the remove button emits
/// `on_remove`. Both controls are focusable, in that order, and Enter and
/// Space press the focused one (RFC-116). The remove button shows `"×"` in
/// every build (RFC-139).
///
/// **Where focus goes when the chip is removed (RFC-120):** if the × had focus
/// and the application removes the chip, focus moves to the **next chip's
/// label**, or else the **previous chip's ×**, within the row the chip sat in.
/// (The label goes with the chip, which is why the next chip's label and not its
/// ×: a second Enter toggles rather than removes.)
///
/// If your container is left with no control in it, snora cannot tell that it is still
/// there, and treats it as gone: focus moves to the nearest control in the container
/// around it.
///
/// To show a tooltip on the remove button, use [`removable_with_tooltip`].
///
/// **`direction`** (RFC-133): the label is at the start edge and the × after it, so under
/// [`LayoutDirection::Rtl`] the × is on the left. Tab visits the label, then the ×, under both.
pub fn removable<'a, Message: Clone + 'a>(
    tokens: &Tokens,
    label: impl Into<String>,
    selected: bool,
    on_toggle: impl Into<Option<Message>>,
    on_remove: impl Into<Option<Message>>,
    direction: LayoutDirection,
) -> Removable<'a, Message> {
    build_removable(
        tokens, label, selected, on_toggle, on_remove, None, direction,
    )
}

/// [`removable`], with a tooltip on the remove button.
///
/// `tooltip` is shown above the remove button while the pointer hovers it
/// — for example `"Remove tag"`.
///
/// **This is a visual tooltip, not an accessible name.** It is not exposed
/// to assistive technology: iced 0.14 has no accessible-name API for
/// buttons, and snora has no accessibility tree.
pub fn removable_with_tooltip<'a, Message: Clone + 'a>(
    tokens: &Tokens,
    label: impl Into<String>,
    selected: bool,
    on_toggle: impl Into<Option<Message>>,
    on_remove: impl Into<Option<Message>>,
    tooltip: impl Into<String>,
    direction: LayoutDirection,
) -> Removable<'a, Message> {
    build_removable(
        tokens,
        label,
        selected,
        on_toggle,
        on_remove,
        Some(tooltip.into()),
        direction,
    )
}

/// The one implementation behind [`removable`] and
/// [`removable_with_tooltip`].
fn build_removable<'a, Message: Clone + 'a>(
    tokens: &Tokens,
    label: impl Into<String>,
    selected: bool,
    on_toggle: impl Into<Option<Message>>,
    on_remove: impl Into<Option<Message>>,
    tip: Option<String>,
    direction: LayoutDirection,
) -> Removable<'a, Message> {
    let t_label = tokens.clone();
    let t_remove = tokens.clone();
    let style_fn = if selected {
        style::chip::selected
    } else {
        style::chip::unselected
    };

    // The pill's corner radius is the one-line pill's, **fixed**: `radius.pill` is 999, which iced clamps to half the height, so
    // a label that wraps (0.68, finding 5) would make an ever-larger stadium. A wrapped chip is a rounded rectangle with the
    // radius of the one-line pill; a one-line chip is unchanged (the radius is half its height, which is what iced clamped
    // 999 to).
    let radius = unwrapped_pill_radius(tokens);
    let label_btn = design_control(
        tokens,
        text(label.into())
            .size(style::text::label_size(tokens))
            .wrapping(Wrapping::WordOrGlyph),
        move |_theme: &Theme, status| {
            let mut s = style_fn(&t_label, status);
            s.border.radius = radius.into();
            s
        },
        tokens.palette.background,
    )
    .on_press_maybe(on_toggle.into())
    .padding([
        crate::sound::length(tokens.spacing.xs),
        crate::sound::length(tokens.spacing.sm),
    ])
    // Words: the room for the slash on both sides, in every state (RFC-151).
    .face(
        disabled_face(tokens, style_fn, tokens.palette.background)
            .mirrored(direction == LayoutDirection::Rtl),
    );

    // Pointer-target size (RFC-061): the glyph's own advance width is
    // not token-derivable (font/shaping-dependent — measured at 15.0px
    // total for the shipped fallback font at the current tokens, well
    // under the 24px WCAG 2.5.8 floor).
    // Padding alone cannot fix this
    // reliably: even bumping to `spacing.sm` only reaches 23.0px on that
    // same font, still short. Instead, the *content* box inside the
    // button is forced to a computed width and its text centered within
    // it — `iced::widget::button`'s own layout does not re-center a
    // child when the button is simply widened (see `layout::padded`),
    // so the centering has to happen one level in.
    let target_size = remove_btn_target_size(tokens);
    let content_width = target_size - 2.0 * crate::sound::length(tokens.spacing.xs);
    let remove_btn = design_control(
        tokens,
        container(close_glyph(tokens, None)).center_x(content_width),
        move |_theme: &Theme, status| style_fn(&t_remove, status),
        tokens.palette.background,
    )
    .on_press_maybe(on_remove.into())
    // Removing the chip takes its label control with it (RFC-120).
    .removes(1, 0)
    .padding([
        crate::sound::length(tokens.spacing.xs),
        crate::sound::length(tokens.spacing.xs),
    ])
    // A mark alone (RFC-151 L-5): it keeps its size and, disabled, has the slash across it.
    .face(
        disabled_face(tokens, style_fn, tokens.palette.background)
            .mirrored(direction == LayoutDirection::Rtl)
            .mark_alone(),
    );

    Removable {
        tokens: tokens.clone(),
        label: label_btn,
        remove: remove_btn,
        tip,
        direction,
    }
}

#[cfg(test)]
mod tests;
