//! Pilot button helper for Snora Design (RFC-028).
//!
//! Provides ergonomic, token-driven buttons in five variants: `primary`,
//! `secondary`, `ghost`, `danger` and `link`. Each is a `control` (RFC-116),
//! styled from the tokens.
//!
//! # Token cloning
//!
//! The returned `Button<'a, Message>` owns its style closure, which must
//! be `'a`. To avoid binding a `&'a Tokens` lifetime into the caller's `view`
//! signature, each helper clones the `Tokens` once into the closure. `Tokens`
//! is `Clone` and small; the clone cost is acceptable in a retained-mode
//! `view()` function.
//!
//! # Keyboard
//!
//! iced 0.14's `button` takes no keyboard input and registers no focus
//! target (its `Status` has no `Focused` variant), which is why these are
//! not iced buttons. Each is a focus target: Tab reaches it (`render`
//! answers the key; `snora::keyboard::answer_tab` is for a window that holds more), Enter and
//! Space press it and publish the message a click publishes, and a ring
//! (width and offset from `Tokens::focus`, color `palette.focus`) shows which has focus. A disabled button
//! (`*_maybe(.., None)`) is not a focus target, so Tab skips it. The
//! button is at least `max(24, 1.5 x its label, Tokens::targets.min)`
//! pixels in each direction (RFC-115).
//!
//! # Disabled state
//!
//! Pass `on_press: None` to disable the button: it draws with the `Disabled`
//! status, ignores the pointer and the keyboard, and is skipped by Tab. **From 0.74 it is drawn to be read** (RFC-151): no
//! fill, the palette's `border` as its edge (a ghost keeps none), a `text_muted` label, and **a slash beside the label**, in
//! room the button keeps on both sides of its label in every state, so that nothing moves when it is disabled. The pointer over
//! it is the "not allowed" sign. The `direction` argument of each `*_maybe` (required, last) says which edge the slash is at.
//!
//! # Usage
//!
//! ```rust,no_run
//! use snora_core::LayoutDirection;
//! use snora_design::Tokens;
//! use snora_widgets::design::button;
//!
//! #[derive(Clone)]
//! enum Message { Save }
//!
//! let tokens = Tokens::light();
//!
//! // Enabled
//! let save = button::primary(&tokens, "Save", Message::Save);
//!
//! // Disabled: the direction the slash is drawn for is the last argument, and required (RFC-151).
//! let save = button::primary_maybe(&tokens, "Save", None::<Message>, LayoutDirection::Ltr);
//!
//! // Among rows that arrive, leave or move: an id that stays the same keeps focus on it (RFC-149).
//! let delete: iced::Element<'_, Message> = button::danger(&tokens, "Delete", Message::Save)
//!     .id(iced::widget::Id::new("delete-42"))
//!     .into();
//! ```

use iced::{
    Element, Padding, Theme,
    widget::{Id, button, text},
};
use snora_core::LayoutDirection;
use snora_design::Tokens;
use snora_interaction::{Control, SlashFace};

use crate::style::{BUTTON_DEFAULT_PADDING, design_control, disabled_face};

use snora_style as style;

// ---- helpers ----------------------------------------------------------------

/// `direction` is where a disabled button's slash is (RFC-151). **The four variants that are never disabled** (`primary`, `secondary`,
/// `ghost`, `danger`) **pass `Ltr`**: their slash is never drawn, so it has no side, and they take no argument for it.
fn make_button<'a, Message: Clone + 'a>(
    tokens: &Tokens,
    label: impl Into<String>,
    on_press: Option<Message>,
    style_fn: fn(&Tokens, button::Status) -> button::Style,
    direction: LayoutDirection,
) -> Button<'a, Message> {
    let t = tokens.clone();
    // RFC-116: `control` in place of `button`, so every variant is a focus
    // target, Enter and Space press it, and a disabled one (`None`) is
    // skipped by Tab. Padding is `button`'s own default.
    Button {
        control: design_control(
            tokens,
            text(label.into())
                .size(style::text::label_size(tokens))
                .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
            move |_theme: &Theme, status| style_fn(&t, status),
            tokens.palette.background,
        )
        .padding(BUTTON_DEFAULT_PADDING)
        .on_press_maybe(on_press),
        face: Some(
            disabled_face(tokens, style_fn, tokens.palette.background)
                .mirrored(direction == LayoutDirection::Rtl),
        ),
    }
}

/// A design button, before it is an [`Element`].
///
/// It is what every function of this module returns. **It takes one thing: an [`id`](Self::id).** Convert it with
/// `.into()`, or hand it to anything that takes an `Into<Element>`: `row!`, `column!`, `push`. Its look is the
/// variant's alone, so no style, no padding and no size can be set on it.
///
/// Give it an id that stays the same, for a button that sits among rows that arrive, leave or move, so that focus
/// stays on it (RFC-149): `button::danger(&tokens, "Delete", msg).id(row_key)`.
#[must_use]
pub struct Button<'a, Message> {
    control: Control<'a, Message>,
    /// The slash's room (RFC-151): `None` for a [`link`], which cannot be disabled.
    face: Option<SlashFace<'a>>,
}

impl<'a, Message> Button<'a, Message> {
    /// Names this button, as `snora::control(..).id(..)` names a control: `focus(id)` reaches it, and **focus stays
    /// on it when rows arrive, leave or move, if the id stays the same** (RFC-149). Make the id once, in your
    /// state, from the row's own key; an id made anew in every `view` counts as none.
    pub fn id(mut self, id: Id) -> Self {
        self.control = self.control.id(id);
        self
    }
}

impl<'a, Message: Clone + 'a> From<Button<'a, Message>> for Element<'a, Message> {
    fn from(button: Button<'a, Message>) -> Self {
        match button.face {
            Some(face) => button.control.face(face).into(),
            None => button.control.into(),
        }
    }
}

// ---- public API -------------------------------------------------------------

/// Filled accent button (primary call to action).
///
/// Uses `palette.accent` as the background and `palette.accent_text` as the
/// foreground. Reserve for the single strongest action on a surface.
///
/// To disable, use [`primary_maybe`] with `None`.
pub fn primary<'a, Message: Clone + 'a>(
    tokens: &Tokens,
    label: impl Into<String>,
    on_press: Message,
) -> Button<'a, Message> {
    make_button(
        tokens,
        label,
        Some(on_press),
        style::button::primary,
        LayoutDirection::Ltr,
    )
}

/// Filled accent button with optional press handler.
///
/// `on_press: None` produces a disabled button styled with the `Disabled`
/// status automatically.
///
/// **`direction` is required** (RFC-151, RFC-133 Q-1: no default): a disabled button draws a slash at the start of its label,
/// and which edge that is depends on the writing direction. The button keeps room for the slash on both sides in every
/// state, so the label stays centered and nothing moves; `direction` says only which side the slash is on.
pub fn primary_maybe<'a, Message: Clone + 'a>(
    tokens: &Tokens,
    label: impl Into<String>,
    on_press: Option<Message>,
    direction: LayoutDirection,
) -> Button<'a, Message> {
    make_button(tokens, label, on_press, style::button::primary, direction)
}

/// Outlined accent button (secondary action).
///
/// Uses a transparent background with an `accent`-colored border and text.
/// Use alongside a [`primary`] button for secondary actions.
///
/// To disable, use [`secondary_maybe`] with `None`.
pub fn secondary<'a, Message: Clone + 'a>(
    tokens: &Tokens,
    label: impl Into<String>,
    on_press: Message,
) -> Button<'a, Message> {
    make_button(
        tokens,
        label,
        Some(on_press),
        style::button::secondary,
        LayoutDirection::Ltr,
    )
}

/// Outlined accent button with optional press handler.
///
/// **`direction` is required** (RFC-151, RFC-133 Q-1: no default): a disabled button draws a slash at the start of its label,
/// and which edge that is depends on the writing direction. The button keeps room for the slash on both sides in every
/// state, so the label stays centered and nothing moves; `direction` says only which side the slash is on.
pub fn secondary_maybe<'a, Message: Clone + 'a>(
    tokens: &Tokens,
    label: impl Into<String>,
    on_press: Option<Message>,
    direction: LayoutDirection,
) -> Button<'a, Message> {
    make_button(tokens, label, on_press, style::button::secondary, direction)
}

/// Ghost button (no fill or border at rest; tertiary / low-emphasis action).
///
/// **A ghost button is an action: it does something where the reader already
/// is** (Cancel, Skip, Save). If pressing it takes the reader *somewhere* — a
/// view, a document, a chooser — use [`link`], which is underlined so that
/// "this goes somewhere" is not carried by color alone. It has no underline
/// and never will: underlining it would make every tertiary action read as a
/// link.
///
/// To disable, use [`ghost_maybe`] with `None`.
pub fn ghost<'a, Message: Clone + 'a>(
    tokens: &Tokens,
    label: impl Into<String>,
    on_press: Message,
) -> Button<'a, Message> {
    make_button(
        tokens,
        label,
        Some(on_press),
        style::button::ghost,
        LayoutDirection::Ltr,
    )
}

/// Ghost button with optional press handler.
///
/// **`direction` is required** (RFC-151, RFC-133 Q-1: no default): a disabled button draws a slash at the start of its label,
/// and which edge that is depends on the writing direction. The button keeps room for the slash on both sides in every
/// state, so the label stays centered and nothing moves; `direction` says only which side the slash is on.
pub fn ghost_maybe<'a, Message: Clone + 'a>(
    tokens: &Tokens,
    label: impl Into<String>,
    on_press: Option<Message>,
    direction: LayoutDirection,
) -> Button<'a, Message> {
    make_button(tokens, label, on_press, style::button::ghost, direction)
}

/// A link: the ghost button's colors, **underlined**, for something that
/// takes the reader somewhere.
///
/// # Link or action
///
/// > A **link** takes the reader somewhere: another view, a document, a
/// > chooser. An **action** does something where the reader already is:
/// > Cancel, Skip, Save. Use `link` for the first and [`ghost`] for the second.
///
/// "Choose another folder" opens a chooser, so it is a link.
///
/// # Why underlined
///
/// Older readers do not read colored text as clickable, and color is the
/// cue that fails first as eyesight changes (WCAG 1.4.1, Use of Color). The
/// underline is drawn **in the label's color, in every state** (rest, hover,
/// pressed), and **under every line** if the label wraps (RFC-105: caller text
/// wraps and is never clipped).
///
/// **The rule.** An underline is 1/16 em thick, and its top edge is 1/16 em
/// below its line's box. Each of the two is rounded to the nearest whole pixel,
/// halves up, and is never under 1 px. Every wrapped line has its own underline,
/// and snapping to the pixel grid never moves an underline up toward its text.
/// At the default label size that is 1 px thick, 1 px below the box.
///
/// **A link's lines are spaced further apart than plain text's:** each line's
/// box is four of those units taller (1/16 em each, rounded, never under 1 px),
/// with the text centred in it, because an underline sits in the space the next
/// line's accents and tall ascenders occupy and would otherwise touch them. The
/// link is nevertheless as tall as a [`ghost`] button with the same label, and
/// its text sits where the ghost's does: the padding gives the extra height
/// back. **Two exceptions, both taller:**
///
/// - **a label of 40 px or more**, where half of the extra height exceeds the
///   button's default 5 px of padding, so there is none left to give back;
/// - **a focus ring wider than its offset.** No preset has one: every preset
///   keeps a 2 px band between a control and its ring, at every text scale.
///   An application's own `Tokens::focus` may set one, and the ring then
///   reaches inside the control, so the bottom padding keeps the underline
///   clear of it by that reach plus 1 px. The text still sits where the
///   ghost's does.
///
/// The gap is measured from the line's box, which is all iced reports: a font
/// whose descenders reach past its own line box would come closer to the
/// underline than the default font's do.
///
/// # There is no disabled link
///
/// There is no `link_maybe`, deliberately: a dimmed, underlined phrase still
/// says "you can go here" and then does nothing, which is the misunderstanding
/// this control exists to remove. When the destination is unavailable, show
/// **plain text**, or nothing.
///
/// # Keyboard
///
/// A link is a `control` like every other: Tab reaches it (`render`
/// answers the key; `snora::keyboard::answer_tab` is for a window that holds more), Enter and
/// Space press it, and the focus ring shows where it is.
pub fn link<'a, Message: Clone + 'a>(
    tokens: &Tokens,
    label: impl Into<String>,
    on_press: Message,
) -> Button<'a, Message> {
    let t = tokens.clone();
    let size = style::text::label_size(tokens);
    // The label is `reach` taller than plain text (its lines are spaced
    // further apart, the text centred in each, the underline inside), so the
    // vertical padding gives half of it back on each side: the control is then
    // exactly as tall as a ghost button, and its text sits where the ghost's
    // does. Where the text is so large that `reach / 2` exceeds the default
    // padding, there is no padding left to give and the link is taller.
    let vertical =
        (BUTTON_DEFAULT_PADDING.top - snora_interaction::Underlined::reach(size.0) / 2.0).max(0.0);
    // The underline ends at the bottom of the label, and a focus ring wider
    // than its offset reaches that far *into* the control. No preset has one
    // (each ring's offset is its width plus 2 px), but an application's own
    // tokens may, so the bottom padding keeps the underline clear of the
    // ring, plus a pixel for snapping the underline down. Only the bottom:
    // the text stays where a ghost button's is.
    let ring_inside = (crate::sound::length(tokens.focus.ring_width)
        - crate::sound::length(tokens.focus.ring_offset))
    .max(0.0);
    let bottom = vertical.max(ring_inside + 1.0);
    Button {
        control: design_control(
            tokens,
            snora_interaction::Underlined::new(label.into()).size(size),
            move |_theme: &Theme, status| style::button::ghost(&t, status),
            tokens.palette.background,
        )
        .padding(Padding {
            top: vertical,
            bottom,
            ..BUTTON_DEFAULT_PADDING
        })
        .on_press(on_press),
        face: None,
    }
}

/// Danger / destructive button (irreversible actions: delete, revoke, reset).
///
/// Uses `palette.danger` as the background and `palette.danger_text` as the
/// foreground. The `danger_text on danger` contrast pair is mandatory (RFC-023)
/// and is verified by the `snora-design` automated contrast tests.
///
/// To disable, use [`danger_maybe`] with `None`.
pub fn danger<'a, Message: Clone + 'a>(
    tokens: &Tokens,
    label: impl Into<String>,
    on_press: Message,
) -> Button<'a, Message> {
    make_button(
        tokens,
        label,
        Some(on_press),
        style::button::danger,
        LayoutDirection::Ltr,
    )
}

/// Danger button with optional press handler.
///
/// **`direction` is required** (RFC-151, RFC-133 Q-1: no default): a disabled button draws a slash at the start of its label,
/// and which edge that is depends on the writing direction. The button keeps room for the slash on both sides in every
/// state, so the label stays centered and nothing moves; `direction` says only which side the slash is on.
pub fn danger_maybe<'a, Message: Clone + 'a>(
    tokens: &Tokens,
    label: impl Into<String>,
    on_press: Option<Message>,
    direction: LayoutDirection,
) -> Button<'a, Message> {
    make_button(tokens, label, on_press, style::button::danger, direction)
}
