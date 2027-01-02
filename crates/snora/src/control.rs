//! The public control: [`Control`], and the two functions that make one. The
//! documentation is on the type, because this module is private.

use iced::widget::{self, button};
use iced::{Color, Element, Length, Padding, Theme};
use snora_core::LayoutDirection;
use snora_interaction::contrast::readable_text;
use snora_interaction::{
    Ring, SlashFace, StyleFn, engine_outline, engine_unavailable_label, slash_colors,
};

/// What a press publishes: the message itself, or a way to make it.
enum OnPress<'a, Message> {
    Direct(Message),
    With(Box<dyn Fn() -> Message + 'a>),
}

/// How the ring is drawn on one path.
#[derive(Clone, Copy)]
struct RingConfig {
    width: f32,
    offset: f32,
    /// The color the design path prefers (`Tokens::focus`); `None` prefers the
    /// theme's own text color.
    preferred: Option<Color>,
    /// What the ring must be readable against: the design path's page background,
    /// or the theme's, which is what a control sits on unless the application says
    /// otherwise.
    behind: Option<Color>,
}

impl RingConfig {
    /// The ring's color on `theme`: the preferred one where it reads against what
    /// is behind the control (4.5:1, the shared rule), and the stronger of black and
    /// white where it does not. At least 4.58:1 against an opaque `behind`, which is
    /// how it clears 3:1 against that surface on a theme snora has never seen.
    fn color(self, theme: &Theme) -> Color {
        let palette = theme.extended_palette();
        let behind = self.behind.unwrap_or(palette.background.base.color);
        let preferred = self.preferred.unwrap_or(palette.background.base.text);
        readable_text(behind, preferred)
    }
}

/// The ring of an area with the focus (RFC-169 R-3): the same width, offset and color rule as a control's.
pub(crate) fn page_ring(
    width: f32,
    offset: f32,
    preferred: Option<Color>,
    behind: Option<Color>,
) -> Ring<'static> {
    let config = RingConfig {
        width,
        offset,
        preferred,
        behind,
    };
    Ring {
        color: Box::new(move |theme: &Theme| config.color(theme)),
        width,
        offset,
    }
}

/// **Your own content, as a control the keyboard can reach** (RFC-122).
///
/// iced 0.14's `button` handles the mouse and touch and registers no focus target,
/// so a row, a card or an icon-and-label that an application makes pressable with
/// `button` cannot be reached with Tab, and Enter and Space press nothing. snora's
/// own controls (the sidebar, the chips, the toast's close mark, …) are built on a
/// control that does all of it; [`control()`](fn@control) is that control, around whatever content
/// an application draws.
///
/// # One name changes
///
/// ```
/// # use iced::widget::{row, text};
/// # #[derive(Clone)] enum Message { Open }
/// # fn view<'a>() -> iced::Element<'a, Message> {
/// // before: iced::widget::button(row![text("📂"), text("Open")]).on_press(Message::Open)
/// snora::control(row![text("📂"), text("Open")], snora::LayoutDirection::Ltr)
///     .on_press(Message::Open)
///     .padding([6, 12])
///     .into()
/// # }
/// ```
///
/// The builder is `button`'s: [`on_press`](Control::on_press),
/// [`on_press_maybe`](Control::on_press_maybe) (where `None` is disabled and
/// Tab skips it), [`on_press_with`](Control::on_press_with),
/// [`padding`](Control::padding), [`width`](Control::width),
/// [`height`](Control::height), [`clip`](Control::clip) and
/// [`style`](Control::style), which takes iced's own
/// `Fn(&Theme, button::Status) -> button::Style`, so an existing style closure, and
/// iced's own style functions (`iced::widget::button::primary`), work unchanged. The
/// builder has two more methods that `button` does not: [`id`](Control::id), which
/// iced's `focus(id)` and `is_focused(id)` reach (RFC-127), and
/// [`keeps_focus`](Control::keeps_focus), for a control that shows or hides others after it
/// (RFC-137).
///
/// `snora::design::style::button::*` take the tokens and not the theme
/// (`fn(&Tokens, button::Status) -> button::Style`), so they go in a closure that
/// supplies the tokens:
///
/// ```
/// # #[cfg(feature = "design")]
/// # {
/// # use iced::widget::text;
/// # #[derive(Clone)] enum Message { Save }
/// # fn view<'a>(tokens: snora::design::Tokens) -> iced::Element<'a, Message> {
/// snora::control(text("Save"), snora::LayoutDirection::Ltr)
///     .on_press(Message::Save)
///     .style(move |_theme, status| snora::design::style::button::secondary(&tokens, status))
///     .into()
/// # }
/// # }
/// ```
///
/// On the design path, `snora::design::control` already draws as `ghost` and takes the
/// tokens itself.
///
/// # What is built in, with nothing to set
///
/// - a focus target: Tab and Shift+Tab reach it, in the order the content is laid out;
/// - Enter and Space press it, once per key press, **unless Ctrl, Alt or the logo key is held**
///   (Shift does not count): a chord is not a press, and the control does not capture it, so
///   it reaches the shortcuts router and your `keyboard::listen()`, as it does when nothing is
///   focused. If you relied on `Ctrl+Enter` pressing a focused control, bind the action to plain
///   Enter (RFC-130);
/// - a click presses it and does **not** focus it, so Tab carries on from where it was;
/// - a focus ring while it is focused, and none under the pointer;
/// - a target no smaller than `max(24, 1.5 × the label's text size)` (WCAG 2.5.8);
/// - out of reach while a dialog or sheet is open over it;
/// - when it goes away after being pressed, focus follows snora's rule for a
///   removal (RFC-120); a control that **stays** while it shows or hides others (a
///   disclosure) says so with [`keeps_focus`](Control::keeps_focus), and keeps focus (RFC-137).
///
/// ## The ring
///
/// The ring is at least 3:1 against the page and every neutral surface snora's tokens
/// define; on the engine path, against the theme's background tiers except
/// SolarizedDark's `strongest` (2.91:1). On a colored fill of your own, check it.
///
/// On the engine path a dialog has no card of its own: put its content on a container with
/// the theme's background. A control or text placed directly on the dim may not be legible,
/// and its focus ring may fall under 3:1. (A sheet has a surface of its own: the theme's
/// background.)
///
/// ## The target
///
/// The target follows the *label's* size, not the size of whatever you put inside.
/// Content with larger text of its own should set its own `padding`.
///
/// # Built on `snora-interaction`
///
/// This is a thin layer over `snora-interaction`'s `Control`, which snora's own
/// widgets use and which applications do not depend on: depend on `snora`. The
/// internal control's other settings (its tag, the span of a removal, the minimum
/// target and text size, the focus-change messages) are not offered, on purpose.
///
/// # Two paths
///
/// [`control()`](fn@control) is the **engine path**: no tokens, iced's own default style
/// (`button::primary`, what `iced::widget::button` draws with, **except while disabled: from 0.74 that look is snora's own**, see
/// *A disabled control on the engine path* below), a 2 px ring whose outer edge is
/// 4 px out (the width plus a 2 px band, so it never touches the control) in the theme's text color, and no target token. With the `design` feature,
/// `snora::design::control` takes the ring and the minimum target from your
/// `Tokens` and draws as `ghost` until you say otherwise.
///
/// # A disabled control on the engine path
///
/// **From 0.74 a disabled `snora::control` with no `style` of yours is drawn to be read, not faded** (RFC-151): no fill, a 1 px
/// edge, a label, and a slash beside the content, in room the control keeps on both sides (say
/// [`mark_alone`](Control::mark_alone) for content that is a mark). The label and the edge are **the five form controls'**:
/// the theme's text, faded toward the page only while the label holds 4.5:1 on the page and on the tints a pointer puts behind
/// it, and the theme's text where it holds 3:1 for the edge (the stronger of black and white where it does not). Only the
/// disabled look changes; enabled, hovered and pressed are iced's `button::primary`. Held at 4.5:1 and 3:1 on iced's `Light` and
/// `Dark` at 100 % and 200 % text, and the edge at 3:1 on all 22 stock themes. A `style` of yours draws the disabled look it
/// says, iced's own included (`button::primary` as a `style` is iced's half-strength fade).
///
/// Made by [`control()`](fn@control) (engine path) or `snora::design::control` (design
/// path). It is not a widget on its own: convert it with `.into()` or use it where an
/// `Element` is expected.
#[must_use = "a control does nothing until it is added to a view"]
pub struct Control<'a, Message> {
    content: Element<'a, Message>,
    on_press: Option<OnPress<'a, Message>>,
    padding: Padding,
    width: Length,
    height: Length,
    clip: bool,
    style: StyleFn<'a>,
    ring: RingConfig,
    min_target: f32,
    text_size: Option<f32>,
    /// Chosen by the application (RFC-127); `None` keeps the one the control makes.
    id: Option<widget::Id>,
    /// Declared with [`keeps_focus`](Control::keeps_focus) (RFC-137).
    keeps_focus: bool,
    /// Declared with [`mark_alone`](Control::mark_alone) (RFC-151).
    mark_alone: bool,
    /// The writing direction, which the application gave (RFC-151, RFC-133 Q-1): which edge is the start, for the slash a disabled
    /// control draws beside its content.
    direction: LayoutDirection,
}

/// **The engine path's default style** (RFC-151 R-2): iced's own `button::primary` in every status but one.
///
/// While disabled, iced draws `primary` at half strength, which reads 1.41:1 on iced's `Light` and 3.22:1 on `Dark`. From 0.74 the
/// disabled look is the one the five form controls have on the engine path, **from the same two derivations**
/// ([`snora_interaction::engine_unavailable_label`], [`snora_interaction::engine_outline`]): no fill, a 1 px edge in the outline
/// color (at least 3:1), the theme's text faded toward the page only while it holds 4.5:1, and no shadow. Its shape (iced's
/// radius) is the enabled one's.
fn engine_default(theme: &Theme, status: button::Status) -> button::Style {
    let primary = button::primary(theme, status);
    if status != button::Status::Disabled {
        return primary;
    }
    button::Style {
        background: None,
        text_color: engine_unavailable_label(theme),
        border: iced::Border {
            color: engine_outline(theme),
            width: 1.0,
            radius: primary.border.radius,
        },
        shadow: iced::Shadow::default(),
        snap: primary.snap,
    }
}

/// Make `content` a control the keyboard can reach. The **engine path**: no tokens.
///
/// The one-line move from iced's `button`:
///
/// ```
/// # use iced::widget::text;
/// # #[derive(Clone)] enum Message { Open }
/// # fn view<'a>() -> iced::Element<'a, Message> {
/// // iced::widget::button(text("Open")).on_press(Message::Open)
/// snora::control(text("Open"), snora::LayoutDirection::Ltr).on_press(Message::Open).into()
/// # }
/// ```
///
/// Without [`on_press`](Control::on_press) (or with `on_press_maybe(None)`) the
/// control is disabled: it draws as `button::Status::Disabled`, Tab skips it and
/// nothing presses it. See [`Control`] for everything that is built in, and for the ring's
/// guarantee.
///
/// **`direction` is required, as the last argument** (RFC-151, RFC-133 Q-1: no default): a control with no press handler can
/// always be disabled, a disabled control draws a slash at the start of its content, and which edge that is depends on the
/// writing direction. Pass the one the application's [`AppLayout`](crate::AppLayout) has.
pub fn control<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
    direction: LayoutDirection,
) -> Control<'a, Message> {
    Control {
        content: content.into(),
        on_press: None,
        // What `iced::widget::button` pads its content with.
        padding: Padding::from([5.0, 10.0]),
        width: Length::Shrink,
        height: Length::Shrink,
        clip: false,
        // iced's own default, so a move from `button` changes one name only; **while disabled it is snora's** (RFC-151 R-2).
        style: Box::new(engine_default),
        ring: RingConfig {
            width: 2.0,
            // 4 out: the width plus the 2 px band of surface every preset leaves (a ring never touches its control).
            offset: 4.0,
            preferred: None,
            behind: None,
        },
        min_target: 0.0,
        text_size: None,
        id: None,
        keeps_focus: false,
        mark_alone: false,
        direction,
    }
}

/// The design path (`design` feature): the ring and the minimum target from `tokens`,
/// `ghost` by default. Reached as `snora::design::control`.
#[cfg(feature = "design")]
pub(crate) fn designed<'a, Message: Clone + 'a>(
    tokens: &snora_design::Tokens,
    content: impl Into<Element<'a, Message>>,
    direction: LayoutDirection,
) -> Control<'a, Message> {
    let for_style = tokens.clone();
    Control {
        content: content.into(),
        on_press: None,
        padding: Padding::from([5.0, 10.0]),
        width: Length::Shrink,
        height: Length::Shrink,
        clip: false,
        style: Box::new(move |_theme, status| snora_style::button::ghost(&for_style, status)),
        ring: RingConfig {
            width: crate::sound::length(tokens.focus.ring_width),
            offset: crate::sound::length(tokens.focus.ring_offset),
            preferred: Some(snora_style::color::to_iced_color(tokens.palette.focus)),
            behind: Some(snora_style::color::to_iced_color(tokens.palette.background)),
        },
        min_target: crate::sound::length(tokens.targets.min),
        // The target is measured against the text the control carries, which on
        // this path is drawn at the label size.
        text_size: Some(snora_style::text::label_size(tokens).0),
        id: None,
        keeps_focus: false,
        mark_alone: false,
        direction,
    }
}

impl<'a, Message: Clone + 'a> Control<'a, Message> {
    /// The message published when the control is pressed: by a click, or by Enter or
    /// Space while it is focused.
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(OnPress::Direct(message));
        self
    }

    /// Like [`on_press`](Self::on_press), and `None` leaves the control disabled:
    /// Tab skips it and nothing presses it.
    pub fn on_press_maybe(mut self, message: Option<Message>) -> Self {
        self.on_press = message.map(OnPress::Direct);
        self
    }

    /// Like [`on_press`](Self::on_press), with the message made when the press
    /// happens, for a message that is costly to build.
    pub fn on_press_with(mut self, message: impl Fn() -> Message + 'a) -> Self {
        self.on_press = Some(OnPress::With(Box::new(message)));
        self
    }

    /// The control's `widget::Id`, so that iced's own tasks can reach it: `focus(id)` puts focus
    /// on it, and `is_focused(id)` reports whether it has it (RFC-127). snora adds no focus API of
    /// its own; this is the pattern `text_input` already has. Without an id, the control makes
    /// its own, which nothing outside can name.
    ///
    /// A control focused this way behaves as one reached by Tab: its ring is drawn, Enter and
    /// Space (without Ctrl, Alt or the logo key) press it, and Tab carries on from it.
    ///
    /// # Choosing where focus starts when a dialog opens
    ///
    /// ```
    /// # use iced::widget::{operation, text};
    /// # #[derive(Clone)] enum Message { Cancel }
    /// # struct App { confirm: bool }
    /// # impl App {
    /// // view: the dialog's safe choice has an id.
    /// fn cancel<'a>(&self) -> iced::Element<'a, Message> {
    ///     snora::control(text("Cancel"), snora::LayoutDirection::Ltr)
    ///         .id("confirm-cancel")
    ///         .on_press(Message::Cancel)
    ///         .into()
    /// }
    ///
    /// // update: the same update that opens the dialog asks for the focus.
    /// fn open_dialog(&mut self) -> iced::Task<Message> {
    ///     self.confirm = true;
    ///     operation::focus("confirm-cancel")
    /// }
    /// # }
    /// ```
    ///
    /// **The task runs on the new view, so it can name a control in the dialog that the same
    /// update opens.** The window loop builds the interface from the new `view` first and runs the
    /// update's tasks on it afterwards. A task that runs *before* the dialog is in the view
    /// (returned by an earlier message, say) finds no such control.
    ///
    /// # What `focus(id)` does when it finds nothing
    ///
    /// - **The id must be unique in the window**, as for iced's `text_input`: `focus(id)` focuses
    ///   every control that has it, and `is_focused(id)` answers for the last one in tree order.
    /// - **An id that no reachable control has** focuses nothing and **leaves nothing focused**:
    ///   iced's `focus` unfocuses every control it reaches that does not have the id, even one that
    ///   held focus a moment ago. `is_focused(id)` then **gives no answer at all** (not `false`),
    ///   so an application that waits for its message waits forever.
    /// - **A control that is covered is such an id.** Under an open dialog or sheet, or a menu
    ///   with its backdrop, the page is out of reach of the keyboard (RFC-119), so `focus(id)` for
    ///   one of its controls cannot put focus beneath the cover. It focuses nothing, and
    ///   leaves nothing focused: Tab starts again inside the dialog.
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// **A disclosure keeps focus** (RFC-137): pressing this control never removes it, and after a
    /// press **from the keyboard** focus stays on it, whatever else the press adds or removes. It
    /// is found by `id`, so the id must name what the control is, not where it sits.
    ///
    /// A *disclosure* is a control that stays where it is when pressed and shows or hides other
    /// controls after it: "Advanced settings", a tree node, a "show details" row.
    ///
    /// ```
    /// # use iced::widget::text;
    /// # #[derive(Clone)] enum Message { ToggleAdvanced }
    /// # fn view<'a>() -> iced::Element<'a, Message> {
    /// snora::control(text("Advanced settings"), snora::LayoutDirection::Ltr)
    ///     .on_press(Message::ToggleAdvanced)
    ///     .keeps_focus("advanced-settings")
    ///     .into()
    /// # }
    /// ```
    ///
    /// # What it does
    ///
    /// - It is [`id`](Self::id) plus the declaration, so `focus(id)` reaches the control too. If
    ///   `id` is called **after** it, that later id is the control's and the one that is looked
    ///   for.
    /// - After a press **from the keyboard** (Tab to it, Enter or Space), focus goes to the one
    ///   focus target that has this id, **wherever it now is in Tab order**: controls added or
    ///   removed before it do not matter, and the number of controls is not read.
    /// - **Name the item, not its place:** a tree node's path, not its row number. A row number
    ///   names a different node after one above it opens.
    /// - **The application's own focus still wins:** a focus task from the same `update`, or a
    ///   click into a text input, is not overridden.
    /// - **A click is unchanged.** It focuses nothing, and Tab carries on from the clicked
    ///   control (RFC-121).
    ///
    /// # What it does when the declaration is false
    ///
    /// - **If no focus target has the id after the rebuild** (the control went away after all),
    ///   **nothing is focused.** Focus never falls to the neighbour that moved into its place.
    /// - **If two focus targets have the id, nothing is focused.** Ids must be unique in the
    ///   window, as for `focus(id)`.
    /// - A **disabled** control (no handler, or `on_press_maybe(None)`) is not a focus target, so
    ///   the declaration has no effect on it.
    ///
    /// Without this, a press that changes how many controls follow leaves **nothing** focused
    /// (RFC-120): snora cannot tell a disclosure, which stays, from a replacement, which goes. A
    /// control that **replaces itself** ("Show more", which goes and leaves new items in its
    /// place) is not a disclosure: do not declare it, and focus the first new item by its id in
    /// the same `update`.
    pub fn keeps_focus(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self.keeps_focus = true;
        self
    }

    /// **This control's content is a mark alone** (an icon, a ×), not words (RFC-151).
    ///
    /// A disabled control says so by a slash. **By default the slash goes beside the content, in room the control keeps on both
    /// sides of it in every state** (a square of 1.25 × the text size at each end), so the slash never crosses a word and nothing
    /// moves when the control is enabled or disabled. A control that is **only a mark** has no words to keep clear of, and the room
    /// would make it twice as wide: say so with this, and it **keeps its own size** and, while disabled, has the slash across the
    /// mark, with a gap around the slash so the mark stays readable.
    ///
    /// **It changes only where the slash goes, never whether it is drawn:** a disabled control always shows it, and always shows
    /// the "not allowed" pointer.
    ///
    /// An icon alone cannot say why it is unavailable. Leave it enabled and say why, or remove it (see *An option that cannot be
    /// chosen*, in the book).
    ///
    /// ```
    /// # use iced::widget::text;
    /// # #[derive(Clone)] enum Message { Close }
    /// # fn view<'a>() -> iced::Element<'a, Message> {
    /// snora::control(text("×"), snora::LayoutDirection::Ltr)
    ///     .mark_alone()
    ///     .on_press_maybe(None::<Message>)
    ///     .into()
    /// # }
    /// ```
    pub fn mark_alone(mut self) -> Self {
        self.mark_alone = true;
        self
    }

    /// Padding between the control's bounds and its content. Defaults to
    /// `[5, 10]`, what `iced::widget::button` pads with.
    ///
    /// Each side is a length: one that is NaN is 0, and one past a million pixels, either way, is held there.
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        let padding = padding.into();
        self.padding = Padding {
            top: crate::sound::length(padding.top),
            right: crate::sound::length(padding.right),
            bottom: crate::sound::length(padding.bottom),
            left: crate::sound::length(padding.left),
        };
        self
    }

    /// The control's width.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// The control's height.
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// Cut the content off at the control's own edge rather than letting it run on
    /// past it. As `button`'s.
    pub fn clip(mut self, clip: bool) -> Self {
        self.clip = clip;
        self
    }

    /// How the control looks in each state: iced's own `button::Status` in and
    /// `button::Style` out, so every existing `button` style closure, and
    /// `snora::design::style::button::*`, works unchanged. Replaces the default
    /// (`button::primary` on the engine path, with snora's own disabled look; `ghost` on the design path).
    ///
    /// The ring is not part of the style: it is drawn by the control, at the
    /// guarantee in [`Control`]'s documentation, whatever the style says.
    pub fn style(mut self, style: impl Fn(&Theme, button::Status) -> button::Style + 'a) -> Self {
        self.style = Box::new(style);
        self
    }
}

impl<'a, Message: Clone + 'a> From<Control<'a, Message>> for Element<'a, Message> {
    fn from(control: Control<'a, Message>) -> Self {
        let ring = control.ring;
        // The style is read twice: to draw the control, and for the slash's colors, which are the ones the style draws a **disabled**
        // control in (RFC-151): the edge's, or the page's where the style keeps a fill, so the slash is cut out of it.
        let style = std::rc::Rc::new(control.style);
        let drawn = style.clone();
        let page = move |theme: &Theme| {
            ring.behind
                .unwrap_or(theme.extended_palette().background.base.color)
        };
        let (for_ink, for_ground) = (style.clone(), style);
        let mut face = SlashFace::new(
            move |theme: &Theme| {
                slash_colors(&for_ink(theme, button::Status::Disabled), page(theme)).0
            },
            move |theme: &Theme| {
                slash_colors(&for_ground(theme, button::Status::Disabled), page(theme)).1
            },
        )
        .mirrored(control.direction == LayoutDirection::Rtl);
        if let Some(size) = control.text_size {
            face = face.label_size(size);
        }
        if control.mark_alone {
            face = face.mark_alone();
        }
        let mut inner = snora_interaction::Control::new(
            control.content,
            Box::new(move |theme: &Theme, status| drawn(theme, status)),
            Ring {
                color: Box::new(move |theme: &Theme| ring.color(theme)),
                width: ring.width,
                offset: ring.offset,
            },
        )
        .face(face)
        .min_target(control.min_target)
        .padding(control.padding)
        .width(control.width)
        .height(control.height)
        .clip(control.clip);
        if let Some(size) = control.text_size {
            inner = inner.text_size(size);
        }
        if let Some(id) = control.id {
            inner = if control.keeps_focus {
                inner.keeps_focus(id)
            } else {
                inner.id(id)
            };
        }
        inner = match control.on_press {
            Some(OnPress::Direct(message)) => inner.on_press(message),
            Some(OnPress::With(make)) => inner.on_press_with(make),
            None => inner,
        };
        inner.into()
    }
}

#[cfg(test)]
mod tests {
    //! What the wrapper decides on its own: the default style of each path, that
    //! `style` replaces it, and the ring's color, against the surfaces the rustdoc
    //! promises it for. What the control *does* (focus, keys, clicks, the floor) is
    //! `tests/every_control.rs`'s and `tests/public_control.rs`'s, through a real
    //! window loop.
    use super::*;
    use iced::widget::text;
    use snora_interaction::contrast::contrast_ratio;

    #[derive(Clone)]
    struct Msg;

    const STATUSES: [button::Status; 4] = [
        button::Status::Active,
        button::Status::Hovered,
        button::Status::Pressed,
        button::Status::Disabled,
    ];

    /// The engine path draws as iced's own `button::primary`, so a move from `button`
    /// changes one name; `style` replaces it. **Disabled is the one status that is snora's** (RFC-151 R-2): the five form
    /// controls' derivation, and not iced's half-strength fade.
    #[test]
    fn the_engine_default_is_iced_primary_but_disabled_and_style_replaces_it() {
        for theme in Theme::ALL {
            let default = control::<Msg>(text("x"), LayoutDirection::Ltr);
            let replaced = control::<Msg>(text("x"), LayoutDirection::Ltr).style(button::danger);
            for status in STATUSES {
                if status == button::Status::Disabled {
                    let own = (default.style)(theme, status);
                    assert_eq!(
                        own.background, None,
                        "{theme:?}: a disabled default has a fill"
                    );
                    assert_eq!(
                        own.text_color,
                        engine_unavailable_label(theme),
                        "{theme:?}: the disabled label is not the five's"
                    );
                    assert_eq!(
                        (own.border.color, own.border.width),
                        (engine_outline(theme), 1.0),
                        "{theme:?}: the disabled edge is not the five's outline, 1 px"
                    );
                    assert_ne!(
                        own,
                        button::primary(theme, status),
                        "{theme:?}: the disabled default is iced's fade"
                    );
                } else {
                    assert_eq!(
                        (default.style)(theme, status),
                        button::primary(theme, status),
                        "{theme:?} / {status:?}: the engine default is not iced's primary"
                    );
                }
                assert_eq!(
                    (replaced.style)(theme, status),
                    button::danger(theme, status),
                    "{theme:?} / {status:?}: `style` did not replace the default"
                );
            }
            assert_ne!(
                (default.style)(theme, button::Status::Active),
                (replaced.style)(theme, button::Status::Active),
                "{theme:?}: primary and danger look the same, so the check cannot tell"
            );
        }
    }

    /// The design path draws as `ghost`, on every preset and in every status;
    /// `style` replaces it.
    #[cfg(feature = "design")]
    #[test]
    fn the_design_default_is_ghost_and_style_replaces_it() {
        for (preset, tokens) in snora_design::Tokens::presets() {
            let theme = snora_style::theme::theme(&tokens);
            let default = designed::<Msg>(&tokens, text("x"), LayoutDirection::Ltr);
            let for_style = tokens.clone();
            let replaced = designed::<Msg>(&tokens, text("x"), LayoutDirection::Ltr)
                .style(move |_theme, status| snora_style::button::primary(&for_style, status));
            for status in STATUSES {
                assert_eq!(
                    (default.style)(&theme, status),
                    snora_style::button::ghost(&tokens, status),
                    "{preset} / {status:?}: the design default is not ghost"
                );
                assert_eq!(
                    (replaced.style)(&theme, status),
                    snora_style::button::primary(&tokens, status),
                    "{preset} / {status:?}: `style` did not replace the default"
                );
            }
            assert_ne!(
                (default.style)(&theme, button::Status::Active),
                (replaced.style)(&theme, button::Status::Active),
                "{preset}: ghost and primary look the same at rest, so the check cannot tell"
            );
        }
    }

    /// **The rustdoc's ring guarantee, as a test**, so the sentence cannot go stale:
    ///
    /// - engine path, in the 22 stock themes: at least 3:1 against each of the
    ///   theme's eight background tiers, **except SolarizedDark's `strongest`**, which
    ///   is the one measured miss (2.91:1) and is asserted to still be one, so that
    ///   the day it clears, the sentence is shortened;
    /// - design path, in the 8 presets: at least 3:1 against `background`, `surface`
    ///   and `surface_raised`.
    ///
    /// Not asserted, and not promised: a colored fill (an accent, a status color,
    /// a primary button's base). The sentence says "check it"; they measure under 3:1 and
    /// are not placements snora makes (RFC-122 Unit 0).
    #[test]
    fn the_ring_guarantee_in_the_rustdoc_holds() {
        let mut misses = Vec::new();
        for theme in Theme::ALL {
            let ring = control::<Msg>(text("x"), LayoutDirection::Ltr)
                .ring
                .color(theme);
            let b = &theme.extended_palette().background;
            for (tier, color) in [
                ("base", b.base.color),
                ("weakest", b.weakest.color),
                ("weaker", b.weaker.color),
                ("weak", b.weak.color),
                ("neutral", b.neutral.color),
                ("strong", b.strong.color),
                ("stronger", b.stronger.color),
                ("strongest", b.strongest.color),
            ] {
                let ratio = contrast_ratio(ring, color);
                if ratio < 3.0 {
                    misses.push((format!("{theme:?}"), tier, ratio));
                }
            }
        }
        assert_eq!(
            misses.len(),
            1,
            "the rustdoc names exactly one engine-path exception, SolarizedDark's \
             `strongest`; found {misses:?}. Change the sentence in the module \
             documentation with this assertion"
        );
        let (theme, tier, ratio) = &misses[0];
        assert_eq!((theme.as_str(), *tier), ("SolarizedDark", "strongest"));
        assert!(
            (2.9..3.0).contains(ratio),
            "the rustdoc says 2.91:1; it is {ratio:.2}:1"
        );
    }

    /// **The fallback itself.** No stock theme or preset ever needs it (their own
    /// text color and `Tokens::focus` already read against the page), so the table
    /// above cannot tell the rule from "always the preferred color". This can: a
    /// preferred color that does not read against what is behind it is replaced by
    /// a pole that does, and one that does is kept.
    #[test]
    fn a_preferred_color_that_does_not_read_is_replaced_by_a_pole() {
        let behind = Color::from_rgb(0.5, 0.5, 0.5);
        let theme = Theme::Light;
        let weak = RingConfig {
            width: 2.0,
            offset: 2.0,
            preferred: Some(Color::from_rgb(0.55, 0.55, 0.55)),
            behind: Some(behind),
        };
        let chosen = weak.color(&theme);
        assert!(
            contrast_ratio(chosen, behind) >= 4.5,
            "a ring of {chosen:?} on {behind:?} was kept at {:.2}:1",
            contrast_ratio(chosen, behind)
        );
        assert!(chosen == Color::BLACK || chosen == Color::WHITE);

        let strong = RingConfig {
            preferred: Some(Color::from_rgb(1.0, 0.0, 0.0)),
            behind: Some(Color::WHITE),
            ..weak
        };
        // Red on white is 4.0:1, under the floor: replaced. Dark red is 9.6:1: kept.
        assert!(strong.color(&theme) == Color::BLACK);
        let kept = RingConfig {
            preferred: Some(Color::from_rgb(0.5, 0.0, 0.0)),
            ..strong
        };
        assert_eq!(kept.color(&theme), Color::from_rgb(0.5, 0.0, 0.0));
    }

    #[cfg(feature = "design")]
    #[test]
    fn the_design_ring_clears_the_page_and_every_neutral_surface() {
        let to_iced = snora_style::color::to_iced_color;
        for (preset, tokens) in snora_design::Tokens::presets() {
            let theme = snora_style::theme::theme(&tokens);
            let ring = designed::<Msg>(&tokens, text("x"), LayoutDirection::Ltr)
                .ring
                .color(&theme);
            let p = &tokens.palette;
            for (name, color) in [
                ("background", p.background),
                ("surface", p.surface),
                ("surface_raised", p.surface_raised),
            ] {
                let ratio = contrast_ratio(ring, to_iced(color));
                assert!(
                    ratio >= 3.0,
                    "{preset}: the ring is {ratio:.2}:1 against {name}; the rustdoc promises 3:1"
                );
            }
        }
    }
}
