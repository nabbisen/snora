//! **snora's text input** (RFC-151 Unit 1b, from 0.74): one field that shows its state, on both paths, beside the five.
//!
//! It is **iced's own `text_input`**, with iced's caret, selection, clipboard, word movement and input method, and with the
//! look and the room iced's does not give it. The look is the point: iced's field draws a 1.54 to 1.65:1 edge, a 1.00 to
//! 1.10:1 hint and a 1.02 to 1.35:1 disabled value (RFC-151 Unit 0), and a disabled one with no cue but its color.
//!
//! # What it draws
//!
//! | | |
//! |---|---|
//! | **The edge** | 3:1 or more in every state (R-5): the control's outline color at rest and disabled, the accent hovered (1 px), and **the focus ring's color and width when focused** (`palette.focus` from 0.75, and `Tokens::focus`'s width: the ring every control draws, as an edge: 2 px, wider on the high-contrast presets). A disabled field keeps its edge. |
//! | **The hint** | iced's own placeholder, **in italic at the value's size, in the muted level** (R-6, L-4), so it is told from typed text by shape and not by color alone. A font with no italic face draws it upright, with no error: iced 0.14 asks for no synthetic slant. **A hint in a script with no italic (Arabic, Hebrew, Chinese, Japanese and the rest) is drawn upright**: asked for an italic, iced 0.14 draws such a hint not at all. |
//! | **The disabled value** | the muted level, 4.5:1 or more (R-7), with **the slash** (RFC-150's, the same color the five draw it in) in the room at the start. |
//! | **The room** | at the **start** edge, in **every** state: 1.25 em plus 2 px, the one rule for every control that has a slash (RFC-151 L-2). The value, the hint and the caret all start after it, and a long value is clipped at its edge by iced: **nothing moves** between states (R-4). |
//!
//! # One structure
//!
//! Every field is **one** iced `text_input`, in the same shape whether it is empty, filled, enabled or disabled, so the first key
//! typed into an empty field loses neither its focus nor its place. The room is iced's own `icon` (the slash, transparent while
//! the field can be used); the hint's italic is the field's one `font`, switched by emptiness; the look is iced's `style`, by
//! `Status`. What the host's text size and font are can only be read by a layout, so the iced input is **built when the field is
//! first laid out** (`Field::layout`), once, and kept for the view's life: the status iced keeps for the edge's hover and focus
//! edges is kept with it (RFC-151 Unit 1b, request §Build).
//!
//! # A field that cannot be used is inert
//!
//! With no [`on_input`](TextInput::on_input) the field is **disabled**, as iced's is and as the five are, and it is **inert**: no
//! Tab stop, no pointer focus, no caret, no selection and no copy, and the `NotAllowed` pointer. iced's own field with no
//! `on_input` is a Tab stop that a click focuses and whose value can be selected and copied. A value people copy but cannot
//! change is [`text`](iced::widget::text), not a disabled field. A field that is **disabled while it is focused loses its
//! focus** at the next rebuild.

use iced::widget::text_input::{self, Status};
use iced::widget::{Id, text_input as iced_text_input};
use iced::{
    Alignment, Background, Border, Color, Element, Font, Length, Padding, Pixels, Rectangle, Size,
    Theme,
};
use iced_core::layout::{self, Layout, Limits};
use iced_core::text::Renderer as _;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{Clipboard, Event, Shell, Widget, mouse, renderer};
use snora_core::LayoutDirection;
use snora_interaction::contrast::readable_text;
use snora_interaction::{
    MarkGlyph, SLASH_ADVANCE_EM, SlashRoom, StartMark, marks_font, slash_room,
};

use super::{Colors, Look, Skin};

/// A glyph's line is this many times its size, so the slash is drawn at `1 / LINE` of its square: one size on every control.
/// (The room's square and gap are not here: `snora_interaction::slash_room` is the one place they are written, RFC-151 R-3.)
const LINE: f32 = 1.3;
/// The largest text size drawn, as everywhere in snora.
const MAX_SIZE: f32 = 1000.0;

type Paragraph = <iced::Renderer as iced_core::text::Renderer>::Paragraph;
/// The state iced keeps for a `text_input`.
type InputState = text_input::State<Paragraph>;
type Input<'a, Message> = text_input::TextInput<'a, Message>;

/// A text input: one line, with a hint, that **shows what state it is in**.
///
/// Made by [`text_input()`] (engine path) or `snora::design::text_input` (design path).
///
/// ```
/// # use snora_widgets::text_input;
/// # use snora_core::LayoutDirection;
/// # #[derive(Clone)] enum Message { Query(String), Search }
/// # fn view<'a>(query: &str) -> iced::Element<'a, Message> {
/// // iced::widget::text_input("Search", query).on_input(Message::Query)
/// text_input(query, LayoutDirection::Ltr)
///     .hint("Search")
///     .on_input(Message::Query)
///     .on_submit(Message::Search)
///     .into()
/// # }
/// ```
///
/// **Disabled when it has no handler to publish with** (`on_input`, or `on_input_maybe(None)`): it is **inert**, no Tab stop,
/// no focus, no selection or copy, with the `NotAllowed` pointer, and it is drawn legibly with the slash (RFC-151).
///
/// # The keyboard route (RFC-151)
///
/// - **Tab and Shift+Tab reach an enabled field**, once; a disabled one is no stop.
/// - **A focused field keeps every arrow** (← → move the caret; snora's own arrow routes stand aside), and Home, End, Backspace,
///   Delete, Ctrl+A, Ctrl+C, Ctrl+X and Ctrl+V are iced's.
/// - **Enter publishes only if the application asks** for it with [`on_submit`](Self::on_submit).
/// - **Inside a modal, Tab is bounded to the modal.**
/// - It takes an [`id`](Self::id), so that iced's `focus(id)` reaches it.
///
/// # The hint is not a label
///
/// A hint is **an example of what to type**, shown while the field is empty and gone once it is not. What a reader must know
/// goes in a label beside the field. `select`'s `.placeholder(..)` is a different thing: the prompt to choose.
#[must_use = "a text input does nothing until it is added to a view"]
pub struct TextInput<'a, Message> {
    skin: Skin,
    value: String,
    hint: String,
    on_input: Option<Box<dyn Fn(String) -> Message + 'a>>,
    on_submit: Option<Message>,
    direction: LayoutDirection,
    id: Option<Id>,
    width: Length,
    secure: bool,
}

/// A text input on the engine path (the host's theme and text size). `value` is the application's state.
///
/// `direction` puts the room, and the slash in it, at the start edge, and starts the value there (RFC-133).
pub fn text_input<'a, Message>(value: &str, direction: LayoutDirection) -> TextInput<'a, Message> {
    TextInput::with_skin(Skin::unstyled(), value, direction)
}

impl<'a, Message> TextInput<'a, Message> {
    pub(crate) fn with_skin(skin: Skin, value: &str, direction: LayoutDirection) -> Self {
        Self {
            skin,
            value: value.to_owned(),
            hint: String::new(),
            on_input: None,
            on_submit: None,
            direction,
            id: None,
            width: Length::Fill,
            secure: false,
        }
    }

    /// What typing makes: the whole new value. **Without it the field is disabled.**
    pub fn on_input(mut self, on_input: impl Fn(String) -> Message + 'a) -> Self {
        self.on_input = Some(Box::new(on_input));
        self
    }

    /// Like [`on_input`](Self::on_input), and `None` disables the field.
    pub fn on_input_maybe(mut self, on_input: Option<impl Fn(String) -> Message + 'a>) -> Self {
        self.on_input = on_input.map(|f| Box::new(f) as Box<dyn Fn(String) -> Message + 'a>);
        self
    }

    /// An example of what to type, shown in italic while the field is empty (from 0.74). **Not a label.**
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
    }

    /// What Enter publishes. **Enter publishes nothing unless this is given.** A conditional submit is
    /// `if ok { field.on_submit(message) } else { field }`.
    pub fn on_submit(mut self, message: Message) -> Self {
        self.on_submit = Some(message);
        self
    }

    /// The field's `widget::Id`, so that iced's `focus(id)` reaches it (RFC-127).
    pub fn id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }

    /// The field's width. The default is `Length::Fill`, as iced's.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// A password field: the value is drawn as dots, cannot be copied or cut, and the input method is told it is secret.
    pub fn secure(mut self, secure: bool) -> Self {
        self.secure = secure;
        self
    }
}

impl<'a, Message: Clone + 'a> From<TextInput<'a, Message>> for Element<'a, Message> {
    fn from(t: TextInput<'a, Message>) -> Self {
        let announced = match (t.value.is_empty(), t.secure) {
            (true, _) => Some(t.hint.clone()).filter(|h| !h.is_empty()),
            (false, true) => None,
            (false, false) => Some(t.value.clone()),
        };
        Element::new(Field {
            announced,
            width: t.width,
            enabled: t.on_input.is_some(),
            id: t.id.clone().unwrap_or_else(Id::unique),
            seed: Some(t),
            inner: None,
        })
    }
}

// ---------------------------------------------------------------------------
// What the room is
// ---------------------------------------------------------------------------

// The room at the start edge is `snora_interaction::slash_room(size).total()`: **the slash's square (1.25 em) and 2 px**, the one
// rule every control with a slash reads. It grows with the text, and it is the same in every state.

/// The size the slash is drawn at, in the room: 1/1.3 of its square, as on every control.
fn slash_size(room: SlashRoom) -> f32 {
    room.square / LINE
}

/// What iced's `icon` is given as `spacing`, so that the slash's advance and this make the room's [`SlashRoom::total`]. The
/// slash's advance is [`SLASH_ADVANCE_EM`] of the size it is drawn at, which a test reads from the marks font.
fn spacing(room: SlashRoom) -> f32 {
    (room.total() - SLASH_ADVANCE_EM * slash_size(room)).max(0.0)
}

// ---------------------------------------------------------------------------
// Which hints are italic
// ---------------------------------------------------------------------------

/// Whether a hint is drawn in italic: **only if every letter in it is of a script that has an italic** (Latin, Greek or Cyrillic).
///
/// A hint in another script (Arabic, Hebrew, Chinese, Japanese, Thai, Devanagari, and the rest) is drawn **upright**. It is not a
/// matter of taste: asked for an italic, iced 0.14's text shaping picks a face that has the script **and** the slant, and where
/// none does it draws **nothing**. Measured on this machine (Noto Sans and DejaVu Sans): an Arabic hint in the italic cut is not
/// drawn at all, so a reader sees an empty field. Those scripts have no italic tradition, and what tells their hint from a value is
/// its muted color alone, as for a font with no italic face.
///
/// Digits, spaces and punctuation belong to every script and are not read. **A hint that mixes scripts is upright.**
fn has_italic(hint: &str) -> bool {
    hint.chars().filter(|c| c.is_alphabetic()).all(|c| {
        matches!(
            c as u32,
            // Latin, with its extensions
            0x41..=0x24F | 0x1E00..=0x1EFF | 0x2C60..=0x2C7F | 0xA720..=0xA7FF
            // Greek
            | 0x370..=0x3FF | 0x1F00..=0x1FFF
            // Cyrillic
            | 0x400..=0x52F | 0x1C80..=0x1C8F | 0x2DE0..=0x2DFF | 0xA640..=0xA69F
        )
    })
}

// ---------------------------------------------------------------------------
// The look, for a theme and a status
// ---------------------------------------------------------------------------

/// The colors a field is drawn in, for one theme.
struct Ink {
    /// The edge at rest, and while disabled; **also the slash's color**, the one the five draw it in.
    edge: Color,
    /// The edge hovered: stronger, never weaker.
    edge_strong: Color,
    /// The edge focused: **the ring's color** (`palette.focus` on the design path, from 0.75, RFC-153; the theme's text color on the
    /// engine path), kept only where it holds 4.5:1 against the page and black or white where it does not, as every control's ring is
    /// (RFC-114 Unit 3b), and **the ring's width** (`Tokens::focus`) (2 px, 3 px on the high-contrast presets, growing with the text scale).
    focus: Color,
    focus_width: f32,
    fill: Color,
    value: Color,
    /// The hint, and a disabled value: the muted level, 4.5:1 or more.
    muted: Color,
    selection: Color,
    radius: f32,
}

impl Skin {
    fn field_ink(&self, theme: &Theme) -> Ink {
        let Colors {
            border: edge, page, ..
        } = self.colors(theme, true);
        let muted = self.unavailable_label(theme);
        // The ring's own rule, for the edge that stands in for the ring: the preferred color (the token, or on the engine path the
        // theme's text color), readable against what is behind, at the ring's width. The edge is drawn inside the field's bounds,
        // so a wider one moves nothing.
        let focus = readable_text(
            page,
            self.geometry
                .ring_preferred
                .unwrap_or(theme.extended_palette().background.base.text),
        );
        let focus_width = self.geometry.ring_width;
        match &self.look {
            Look::Unstyled => {
                let ep = theme.extended_palette();
                Ink {
                    edge,
                    edge_strong: super::held_against(&[page], ep.primary.strong.color),
                    focus,
                    focus_width,
                    fill: page,
                    value: ep.background.base.text,
                    muted,
                    selection: ep.primary.weak.color,
                    radius: 4.0,
                }
            }
            #[cfg(feature = "design")]
            Look::Designed(t) => {
                let c = snora_style::color::to_iced_color;
                Ink {
                    edge,
                    edge_strong: c(t.palette.accent),
                    focus,
                    focus_width,
                    fill: page,
                    value: c(t.palette.text_primary),
                    muted,
                    selection: Color {
                        a: 0.3,
                        ..c(t.palette.accent)
                    },
                    radius: crate::sound::length(t.radius.md),
                }
            }
        }
    }
}

/// The style of an iced `text_input` for `status`. **An enabled field is never drawn as `Disabled`**: iced draws a field as
/// `Disabled` until its first `RedrawRequested` has told it the status, and for a field that can be used that first frame is
/// drawn as `Active`.
fn style(skin: &Skin, theme: &Theme, status: Status, enabled: bool) -> text_input::Style {
    let ink = skin.field_ink(theme);
    let status = match status {
        Status::Disabled if enabled => Status::Active,
        s => s,
    };
    let (edge, width) = match status {
        Status::Active | Status::Disabled => (ink.edge, 1.0),
        Status::Hovered => (ink.edge_strong, 1.0),
        Status::Focused { .. } => (ink.focus, ink.focus_width),
    };
    let disabled = status == Status::Disabled;
    text_input::Style {
        background: Background::Color(ink.fill),
        border: Border {
            color: edge,
            width,
            radius: ink.radius.into(),
        },
        // **The slash is in the room of every field, and drawn only while the field cannot be used.**
        icon: if disabled {
            ink.edge
        } else {
            Color::TRANSPARENT
        },
        placeholder: ink.muted,
        value: if disabled { ink.muted } else { ink.value },
        selection: ink.selection,
    }
}

// ---------------------------------------------------------------------------
// The widget
// ---------------------------------------------------------------------------

/// The thin widget the text input is: it builds iced's `text_input` where the host's text size and font are known, and passes
/// everything to it, **except that a field which cannot be used is given nothing**.
struct Field<'a, Message> {
    /// What the field says to an operation that asks for text: the hint while it is empty, the value once it is not, and
    /// **nothing for a secure field that holds a value**.
    announced: Option<String>,
    /// What the iced input is built from, until it is built (at the first layout).
    seed: Option<TextInput<'a, Message>>,
    /// iced's input, built once, **kept for the life of this view**, so that what iced keeps in the widget itself (the status its
    /// edge is drawn from) is not lost to a relayout.
    inner: Option<Input<'a, Message>>,
    width: Length,
    enabled: bool,
    /// The id iced's input registers: the one the application gave, or one of the field's own (RFC-157 A-4, A-5). A starting point is
    /// found among the focus targets by it, and a field with none could not say where it is.
    id: Id,
}

/// What the field keeps in its own state (RFC-157 A-4): **where Tab carries on from when the field is disabled.** iced's input state,
/// which holds the value's cursor and its focus, is the field's one child, so that nothing of iced's is changed and a mark has a place.
#[derive(Debug, Default)]
struct FieldState {
    start: StartMark,
    /// A debug build has said that this field is laid out with no size (RFC-159 R-3): it says so once.
    said_no_size: bool,
}

impl<'a, Message: Clone + 'a> Field<'a, Message> {
    /// iced's input, in the one shape every state has.
    fn build(
        seed: TextInput<'a, Message>,
        id: Id,
        renderer: &iced::Renderer,
    ) -> Input<'a, Message> {
        let TextInput {
            skin,
            value,
            hint,
            on_input,
            on_submit,
            direction,
            width,
            secure,
            ..
        } = seed;
        let enabled = on_input.is_some();
        let size = skin
            .label_size
            .filter(|px| px.is_finite() && *px > 0.0)
            .unwrap_or_else(|| renderer.default_size().0)
            .min(MAX_SIZE);
        // The hint is drawn from the field's one font while the value is empty: **the same font, italic**. A family with no
        // italic face draws it upright, with no error.
        let host = renderer.default_font();
        let font = if value.is_empty() && has_italic(&hint) {
            Font {
                style: iced::font::Style::Italic,
                ..host
            }
        } else {
            host
        };
        // The vertical padding is the path's, and at least what the path's minimum target needs.
        let line = size * LINE;
        let vertical = skin
            .padding
            .top
            .max((skin.geometry.min_target - line) / 2.0);
        let padding = Padding {
            top: vertical,
            bottom: vertical,
            ..skin.padding
        };
        let rtl = direction == LayoutDirection::Rtl;
        let for_style = skin.clone();
        let room = slash_room(size);
        let mut input = iced_text_input(&hint, &value)
            .font(font)
            .size(Pixels(size))
            .padding(padding)
            .width(width)
            .secure(secure)
            .icon(text_input::Icon {
                font: marks_font(),
                code_point: MarkGlyph::Slash.code_point(),
                size: Some(Pixels(slash_size(room))),
                spacing: spacing(room),
                side: if rtl {
                    text_input::Side::Right
                } else {
                    text_input::Side::Left
                },
            })
            .style(move |theme: &Theme, status| style(&for_style, theme, status, enabled));
        if rtl {
            input = input.align_x(Alignment::End);
        }
        input = input.id(id);
        if let Some(on_input) = on_input {
            input = input.on_input(on_input);
        }
        input.on_submit_maybe(on_submit)
    }
}

impl<'a, Message: Clone + 'a> Widget<Message, Theme, iced::Renderer> for Field<'a, Message> {
    // The field's own state is where Tab carries on from (RFC-157 A-4); **iced's input state is its one child**, with iced's own tag,
    // so what `Inert`, the router and `focus(id)` reach (they reach the operations iced's input answers, not the tree) is unchanged.
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<FieldState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(FieldState::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree {
            tag: tree::Tag::of::<InputState>(),
            state: tree::State::new(InputState::new()),
            children: Vec::new(),
        }]
    }

    fn diff(&self, tree: &mut Tree) {
        if let Some(inner) = &self.inner {
            Widget::diff(inner, &mut tree.children[0]);
        }
        // **A field that cannot be used has no focus.** It was focused while it could be, and now is not usable: its caret
        // would be drawn nowhere and a key would be taken by a field nobody can type in. **Having had focus, it is where Tab carries
        // on from** (RFC-157 A-4), as a disabled control is.
        if !self.enabled {
            let input = tree.children[0].state.downcast_mut::<InputState>();
            let had = input.is_focused();
            input.unfocus();
            tree.state.downcast_mut::<FieldState>().start.disabled(had);
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &Limits,
    ) -> layout::Node {
        if self.inner.is_none()
            && let Some(seed) = self.seed.take()
        {
            self.inner = Some(Self::build(seed, self.id.clone(), renderer));
        }
        match &mut self.inner {
            Some(inner) => Widget::layout(inner, &mut tree.children[0], renderer, limits),
            None => layout::Node::new(Size::ZERO),
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        // What is drawn is announced as text, as `text` and `Glyph` announce theirs, so that the sweeps (and a selector) find the
        // hint and the value where they are drawn: in the text's own bounds, after the room.
        if let (Some(text), Some(bounds)) = (&self.announced, layout.children().next()) {
            operation.text(None, bounds.bounds(), text);
        }
        // The slash, while the field cannot be used, announces the character it looks like, as the five's slash does.
        if !self.enabled
            && let Some(icon) = layout.children().nth(1)
        {
            operation.text(None, icon.bounds(), "/");
        }
        // A field that cannot be used reports no focus target: it is no Tab stop. It says where it is, if it is where Tab carries on from.
        // **So does one laid out with no width or no height** (RFC-159 R-3): what cannot be seen cannot be typed in. It lets go of focus
        // as a field that is disabled does, and is where Tab carries on from.
        let live = self.enabled && !snora_interaction::has_no_size(layout.bounds());
        if self.enabled && !live {
            let input = tree.children[0].state.downcast_mut::<InputState>();
            let had = input.is_focused();
            input.unfocus();
            tree.state
                .downcast_mut::<FieldState>()
                .start
                .without_size(had);
        }
        if live {
            if let Some(inner) = &mut self.inner {
                Widget::operate(inner, &mut tree.children[0], layout, renderer, operation);
            }
            let focused = tree.children[0]
                .state
                .downcast_ref::<InputState>()
                .is_focused();
            tree.state
                .downcast_mut::<FieldState>()
                .start
                .report_enabled(operation, &self.id, layout.bounds(), focused);
        } else {
            tree.state
                .downcast_mut::<FieldState>()
                .start
                .report_disabled(operation, layout.bounds());
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        // **A debug build says, once per field, that it is laid out with no size** (RFC-159 R-3), at a redraw: `update` is only ever given
        // the layout that is used, never a trial one.
        if self.enabled
            && snora_interaction::has_no_size(layout.bounds())
            && matches!(
                event,
                Event::Window(iced::window::Event::RedrawRequested(_))
            )
            && !tree.state.downcast_ref::<FieldState>().said_no_size
        {
            tree.state.downcast_mut::<FieldState>().said_no_size = true;
            let name = match &self.announced {
                Some(words) if !words.is_empty() => format!("that says \"{words}\""),
                _ => format!("with the id {:?}", self.id),
            };
            snora_interaction::say_no_size(&format!("text input {name}"), layout.bounds());
        }
        // A field that cannot be used is given no event: no pointer focus, no selection, no key. **Nor is one with no size** (R-3).
        if self.enabled
            && !snora_interaction::has_no_size(layout.bounds())
            && let Some(inner) = &mut self.inner
        {
            Widget::update(
                inner,
                &mut tree.children[0],
                event,
                layout,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if let Some(inner) = &self.inner {
            Widget::draw(
                inner,
                &tree.children[0],
                renderer,
                theme,
                style,
                layout,
                cursor,
                viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        if self.enabled {
            match &self.inner {
                Some(inner) => Widget::mouse_interaction(
                    inner,
                    &tree.children[0],
                    layout,
                    cursor,
                    viewport,
                    renderer,
                ),
                None => mouse::Interaction::default(),
            }
        } else if cursor.is_over(layout.bounds()) {
            mouse::Interaction::NotAllowed
        } else {
            mouse::Interaction::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Which hints are italic** (the rule is the function's; the drawn tests read what iced does with it).
    ///
    /// **What it would not catch:** a script this list gets wrong that no case here names.
    #[test]
    fn a_hint_is_italic_only_if_every_letter_is_of_a_script_with_an_italic() {
        for italic in [
            "holiday",
            "Search…",
            "name@example.com",
            "διακοπές",
            "отпуск",
            "Ça va?",
            "12, 34 - 5!",
            "",
        ] {
            assert!(has_italic(italic), "`{italic}` should be italic");
        }
        for upright in [
            "عطلة",
            "חג",
            "休日",
            "ภาษาไทย",
            "हिन्दी",
            "holiday عطلة",
            "عطلة 2026",
        ] {
            assert!(!has_italic(upright), "`{upright}` should be upright");
        }
    }

    /// The room is the rule (1.25 em and 2 px) whatever the size, and the slash is the one every control draws.
    #[test]
    fn the_room_is_a_square_of_1_25_em_and_2_px() {
        for size in [12.0_f32, 16.0, 24.0, 32.0] {
            let r = slash_room(size);
            let room = SLASH_ADVANCE_EM * slash_size(r) + spacing(r);
            assert!(
                (room - (1.25 * size + 2.0)).abs() < 0.001,
                "at {size} px the room is {room}"
            );
            assert!((slash_size(r) - size * 1.25 / 1.3).abs() < 0.001);
        }
    }
}
