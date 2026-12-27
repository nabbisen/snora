//! **Form controls the keyboard can reach** (RFC-134): a checkbox, a toggle, a radio group, a
//! select and a slider.
//!
//! iced 0.14's `checkbox`, `toggler`, `radio`, `pick_list` and `slider` register no focus target,
//! so Tab cannot land on them and no key does anything to them (a slider takes ↑ ↓ only while
//! the pointer is over it). Each control here is **one**
//! [`Control`](snora_interaction::Control) around its own marks, so Tab, the focus ring, Enter and
//! Space, "a disabled control is no stop" and the 24 px target are the same ones every other snora
//! control has, and **a click and a key publish the same message** (R-3).
//!
//! | Control | Tab | Keys |
//! |---|---|---|
//! | [`checkbox`], [`toggler`] | one stop | Enter or Space toggles (a chord is not a press) |
//! | [`radio_group`] | **one stop for the group** | ↑ ↓ ← → move **and select**, wrapping, past an option that cannot be chosen; ← → follow the screen |
//! | [`select`] | one stop | Enter, Space or ↓ opens; inside, the menu's keys (↓ ↑ Home End, Enter chooses, Escape closes) |
//! | [`slider`] | one stop | ← → ↑ ↓ one step, Page Up and Page Down ten, Home and End the ends; ← → follow the screen |
//!
//! # Two paths
//!
//! The functions here are the **engine path**: colored by the host's iced theme, sized in ems of
//! the host's text, ringed as [`snora::control`](https://docs.rs/snora) is. With the `design`
//! feature the same five exist as `snora::design::{checkbox, toggler, radio_group, select,
//! slider}`, which take the tokens. They are the same types.
//!
//! # Direction
//!
//! Every constructor takes the [`LayoutDirection`] last (RFC-133): the box or switch is at the start
//! edge of its label, the toggler's thumb moves toward the end edge when on, the radio group's ← →
//! and the slider's follow the screen, and the slider fills from the start edge.
//!
//! # The select, and the engine
//!
//! Like [`render_menu`](crate::render_menu), **a select gets its ↓ ↑ Home End, its cover over the
//! page and its click-outside only inside `snora::render`**; elsewhere it gets Tab, Enter, Space
//! and Escape. And like a header's menu, **it is open when the application says so** and is closed
//! by the one `on_close_menus` message an application gives the engine: with two selects, map it to
//! "close whichever is open".

mod text_input;

pub use text_input::{TextInput, text_input};

use std::rc::Rc;

use iced::alignment::Horizontal;
use iced::keyboard::{Key, key::Named};
use iced::widget::text::Wrapping;
use iced::widget::{Id, button, column, container, mouse_area, scrollable, space, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding, Theme};
use snora_core::LayoutDirection;
use snora_interaction::{
    BarColors, EmBox, KeyAnswer, MarkGlyph, MenuAnchor, MinTarget, MirroredRow, OnEscape, SliderBar,
};

use crate::direction::LogicalRow;
use crate::menu::{dropdown_card, scrollbar_style};
use crate::style::{BUTTON_DEFAULT_PADDING, ControlGeometry, control, page_background};
use crate::whole_rows::{StartPinned, WholeRows};

use snora_interaction::contrast::readable_text;
use snora_interaction::{engine_behind, engine_outline, engine_unavailable_label, held_against};

// ---------------------------------------------------------------------------
// The two paths: what differs, and nothing else
// ---------------------------------------------------------------------------

/// What a form control is drawn from: the host's theme (engine path) or the tokens (design path).
#[derive(Clone)]
enum Look {
    Unstyled,
    #[cfg(feature = "design")]
    Designed(Rc<snora_design::Tokens>),
}

/// The colors of a control's parts, for one theme.
///
/// **A control that cannot be used has no accent** (RFC-150): its marks are in the neutral outline color, the page where the
/// accent's tick or thumb sat, and what is filled is filled in the outline color. Nothing is faded: every part holds the
/// floor an enabled mark holds.
#[derive(Clone, Copy)]
struct Colors {
    /// The box's, switch's, dot's and track's outline: held at 3:1 against the page **and against a
    /// hovered or pressed row's tint**.
    border: Color,
    /// The checked box, the switch's track when on, the selected dot, the filled part.
    accent: Color,
    /// What is drawn on `accent`: the tick, the thumb of a switch that is on.
    on_accent: Color,
    /// The thumb of a switch that is off.
    off: Color,
    /// The page, for what is drawn as a hole in it (a slider's thumb, a select's card).
    page: Color,
    /// The track's own fill.
    track: Color,
}

/// A row's style function: what a control is given for its look.
type RowStyle = Box<dyn Fn(&Theme, button::Status) -> button::Style + 'static>;

/// How one path draws the five. Cheap to clone: closures that need it clone it.
#[derive(Clone)]
pub(crate) struct Skin {
    look: Look,
    geometry: ControlGeometry,
    /// The label's size in pixels on the design path (`Typography::label`); `None` follows the
    /// host's text, which only layout can read.
    label_size: Option<f32>,
    /// Between a mark and its label.
    gap: f32,
    /// Between two options of a radio group laid out in a row (RFC-138): **twice [`gap`](Self::gap)**,
    /// on both paths, so that a label is never nearer the next option's mark than its own. Defined
    /// from `gap` and not given a token of its own, so the rule holds for any token set.
    between: f32,
    padding: Padding,
}

/// The vertical padding a checkbox's or a toggler's control keeps for itself (see [`Skin::mark_control`]): under the 4.5 px at which
/// `snora_interaction::Control` puts its pressed ring 3 px in rather than 1 px in.
const MARK_CONTROL_PADDING: f32 = 4.0;

impl Skin {
    /// The engine path: the host's theme, the host's text size, the ring's literals.
    pub(crate) fn unstyled() -> Self {
        Self {
            look: Look::Unstyled,
            geometry: ControlGeometry::unstyled(),
            label_size: None,
            gap: 8.0,
            between: 2.0 * 8.0,
            padding: BUTTON_DEFAULT_PADDING,
        }
    }

    /// The design path: every value from the tokens.
    #[cfg(feature = "design")]
    pub(crate) fn designed(tokens: &snora_design::Tokens) -> Self {
        Self {
            look: Look::Designed(Rc::new(tokens.clone())),
            geometry: ControlGeometry::from_tokens(tokens),
            label_size: Some(snora_style::text::label_size(tokens).0),
            gap: crate::sound::length(tokens.spacing.sm),
            between: 2.0 * crate::sound::length(tokens.spacing.sm),
            padding: Padding::from([
                crate::sound::length(tokens.spacing.xs),
                crate::sound::length(tokens.spacing.sm),
            ]),
        }
    }

    fn colors(&self, theme: &Theme, enabled: bool) -> Colors {
        let colors = match &self.look {
            Look::Unstyled => {
                let page = page_background(theme);
                let ep = theme.extended_palette();
                // What a mark is drawn against: the page, and the tints a hovered and a pressed row
                // put behind it (the theme's own `weak` and `strong` tiers, as `unstyled_row` draws).
                let behind = engine_behind(theme);
                // Each held against **all three** by the rule the ring uses: the theme's own color
                // where it reads, and the stronger of black and white where it does not. The outline is
                // `snora-interaction`'s, which a disabled `snora::control` reads too (RFC-151 R-2).
                let border = engine_outline(theme);
                let accent = held_against(&behind, ep.primary.strong.color);
                Colors {
                    border,
                    accent,
                    on_accent: readable_text(accent, ep.primary.strong.text),
                    off: border,
                    page,
                    track: ep.background.weak.color,
                }
            }
            #[cfg(feature = "design")]
            Look::Designed(t) => {
                let c = snora_style::color::to_iced_color;
                Colors {
                    // **Not `palette.border`**: that role is held at 3:1 against the page, and a
                    // hovered or pressed row draws a tint behind the mark, which takes 3.12:1 to
                    // 2.5:1 (the sweep read it). `text_secondary` is held at the text level.
                    border: c(t.palette.text_secondary),
                    accent: c(t.palette.accent),
                    on_accent: c(t.palette.accent_text),
                    off: c(t.palette.text_primary),
                    page: c(t.palette.background),
                    track: c(t.palette.surface),
                }
            }
        };
        if enabled {
            colors
        } else {
            Colors {
                accent: colors.border,
                on_accent: colors.page,
                off: colors.border,
                ..colors
            }
        }
    }

    /// The control's row style: nothing at rest, a tint of the label's own color hovered and pressed.
    fn row_style(&self) -> RowStyle {
        match &self.look {
            Look::Unstyled => Box::new(unstyled_row),
            #[cfg(feature = "design")]
            Look::Designed(t) => {
                let t = Rc::clone(t);
                Box::new(move |_theme, status| snora_style::form::row(&t, status))
            }
        }
    }

    /// One control around `content`, with this path's padding, ring and minimum target.
    fn control<'a, Message: Clone + 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> snora_interaction::Control<'a, Message> {
        let behind: Box<dyn Fn(&Theme) -> Color> = match &self.look {
            Look::Unstyled => Box::new(page_background),
            #[cfg(feature = "design")]
            Look::Designed(t) => {
                let page = snora_style::color::to_iced_color(t.palette.background);
                Box::new(move |_| page)
            }
        };
        control(
            content,
            self.row_style(),
            self.geometry,
            self.label_size,
            behind,
        )
        .padding(self.padding)
    }

    /// A control for a **mark that fills its line**, the checkbox's box and the toggler's track: [`control`](Self::control) with the
    /// vertical padding kept **inside** the content down to [`MARK_CONTROL_PADDING`], where the rest of it is the content's own.
    ///
    /// **Why a control whose content fills its line keeps the room inside.** The pressed ring (RFC-151 Unit 2) is placed by the control's
    /// padding: 1 px in where the smallest side is under 4.5 px, 3 px in where it is not. Such a mark has nothing between it and the
    /// control's edge but that padding, so on the engine path's stock padding of 5 the ring (3 px in, 2 wide) ended 0.4 px from the box,
    /// and where the box is drawn in the text color the two were one bar. With the control's padding 4 the ring is 1 px in, 2.4 px clear
    /// of the box, and the content is where it was: the 1 px the control gave up is the content's own padding, so **at rest nothing
    /// moves** (the bounds and the containers, `pressed_ring.rs`: `the_engine_paths_checkbox_and_toggler_are_where_they_were_at_rest`). `select` keeps its own padding inside for another reason (its outline sits inside
    /// it), and the options of a menu, which hold words, are left at their own padding: the room is theirs.
    ///
    /// A padding already under [`MARK_CONTROL_PADDING`] (the design path's) is the control's, unchanged.
    fn mark_control<'a, Message: Clone + 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> snora_interaction::Control<'a, Message> {
        let p = self.padding;
        let inside = |side: f32| (side - MARK_CONTROL_PADDING).max(0.0);
        let (top, bottom) = (inside(p.top), inside(p.bottom));
        self.control(container(content).padding(Padding {
            top,
            bottom,
            left: 0.0,
            right: 0.0,
        }))
        .padding(Padding {
            top: p.top - top,
            bottom: p.bottom - bottom,
            ..p
        })
    }

    /// A control's label. **`WordOrGlyph`** (RFC-105): a label is the caller's text, and a word wider than the room is broken
    /// inside rather than drawn past the control's own bounds and cut by the window's edge, which `Word` (iced's default) does
    /// (0.67 follow-up, Unit 5b). A line still breaks between words wherever it can.
    fn label<'a, Message: 'a>(&self, label: String) -> Element<'a, Message> {
        let t = text(label).wrapping(Wrapping::WordOrGlyph);
        match self.label_size {
            Some(px) => t.size(px).into(),
            None => t.into(),
        }
    }

    /// A square of `ems` em, around `content`: the host's em on the engine path, the label's on
    /// the design path.
    fn square<'a, Message: 'a>(
        &self,
        ems: f32,
        content: impl Into<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let inner = container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill);
        match self.label_size {
            Some(px) => container(inner)
                .width(Length::Fixed(px * ems))
                .height(Length::Fixed(px * ems))
                .into(),
            None => EmBox::new(inner, ems).into(),
        }
    }

    /// A mark from snora's own font at the label's size, the same in every build and on every machine
    /// (RFC-139, RFC-145).
    fn mark<'a, Message: 'a>(&self, mark: MarkGlyph) -> Element<'a, Message> {
        mark.element(1.0, self.label_size, None)
    }

    /// The em the bar is drawn in on the design path.
    fn unit(&self) -> Option<f32> {
        self.label_size
    }

    /// **The label of a disabled form control, and of a radio option that cannot be chosen** (RFC-146 R-3, Unit 0's review,
    /// ruling 2; RFC-150 R-1 for the other four controls): at least 4.5:1
    /// on everything it is drawn on, which is the page and the tints a hovered and a pressed group put behind it.
    ///
    /// - **Design path:** the preset's `text_muted`, moved toward `text_primary` only as far as that needs.
    /// - **Engine path:** the theme has no muted role, so the theme's text, faded toward the page only while it holds.
    /// - **Either way, a palette or theme snora has never seen cannot fail:** if even the strongest of those does not hold,
    ///   the stronger of black and white against the hardest of the three.
    fn unavailable_label(&self, theme: &Theme) -> Color {
        match &self.look {
            // The one derivation, which a disabled `snora::control` reads too (RFC-151 R-2).
            Look::Unstyled => engine_unavailable_label(theme),
            #[cfg(feature = "design")]
            Look::Designed(t) => designed_unavailable_label(t),
        }
    }

    /// A label as its control's state draws it: as given when the control can be used, and at
    /// [`unavailable_label`](Self::unavailable_label)'s level when it cannot (RFC-150).
    fn label_for<'a, Message: 'a>(&self, label: String, enabled: bool) -> Element<'a, Message> {
        if enabled {
            self.label(label)
        } else {
            self.unavailable_label_text(label)
        }
    }

    /// A label in the color [`unavailable_label`](Self::unavailable_label) gives.
    fn unavailable_label_text<'a, Message: 'a>(&self, label: String) -> Element<'a, Message> {
        let skin = self.clone();
        let t = text(label)
            .wrapping(Wrapping::WordOrGlyph)
            .style(move |theme: &Theme| text::Style {
                color: Some(skin.unavailable_label(theme)),
            });
        match self.label_size {
            Some(px) => t.size(px).into(),
            None => t.into(),
        }
    }

    /// `base` with the slash across it, dark on what is behind (the control's outline color): the mark of a control that is
    /// off, or not chosen, and cannot be used.
    fn slashed<'a, Message: 'a>(&self, base: Element<'a, Message>) -> Element<'a, Message> {
        iced::widget::Stack::new()
            .push(base)
            .push(self.slash_layer(MarkGlyph::Slash, |c| c.border))
            .into()
    }

    /// `base`, a fill, with the slash **cut out of it**: the slash in the page's color (RFC-150), the mark of a control that
    /// is on, or chosen, and cannot be used.
    fn slash_cut<'a, Message: 'a>(&self, base: Element<'a, Message>) -> Element<'a, Message> {
        iced::widget::Stack::new()
            .push(base)
            .push(self.slash_layer(MarkGlyph::Slash, |c| c.page))
            .into()
    }

    /// One of the slash's glyphs over a mark's square, **at 1/1.3 of 1.25 em** (a glyph's line is 1.3 times its
    /// size), in `ink`: one size on every control.
    fn slash_layer<'a, Message: 'a>(
        &self,
        glyph: MarkGlyph,
        ink: fn(Colors) -> Color,
    ) -> Element<'a, Message> {
        const SQUARE: f32 = 1.25;
        let skin = self.clone();
        container(glyph.element(
            SQUARE / 1.3,
            self.label_size.map(|px| px * SQUARE / 1.3),
            None,
        ))
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(move |theme: &Theme| container::Style {
            text_color: Some(ink(skin.colors(theme, true))),
            ..container::Style::default()
        })
        .into()
    }
}

/// The design path's unavailable label: the preset's `text_muted`, moved toward `text_primary` only as far as 4.5:1 on everything
/// it is drawn on needs (see [`Skin::unavailable_label`]).
#[cfg(feature = "design")]
fn designed_unavailable_label(t: &snora_design::Tokens) -> Color {
    use snora_interaction::contrast::{contrast_ratio, stronger_pole};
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
    let c = snora_style::color::to_iced_color;
    let page = c(t.palette.background);
    let over = |status| {
        let fill = match snora_style::form::row(t, status).background {
            Some(Background::Color(fill)) => fill,
            _ => Color::TRANSPARENT,
        };
        Color {
            r: fill.r * fill.a + page.r * (1.0 - fill.a),
            g: fill.g * fill.a + page.g * (1.0 - fill.a),
            b: fill.b * fill.a + page.b * (1.0 - fill.a),
            a: 1.0,
        }
    };
    let behind = [
        page,
        over(button::Status::Hovered),
        over(button::Status::Pressed),
    ];
    let (muted, primary) = (
        on(page, c(t.palette.text_muted)),
        on(page, c(t.palette.text_primary)),
    );
    // The nearest step from muted toward primary that holds: a hundredth of the way at a time.
    (0..=100)
        .map(|step| mix(muted, primary, step as f32 / 100.0))
        .find(|c| holds(&behind, *c))
        .unwrap_or_else(|| stronger_pole(hardest(&behind, primary)))
}

/// The engine path's row style: nothing at rest, the theme's own `weak` and `strong` tiers (with
/// the text iced pairs with them) hovered and pressed.
fn unstyled_row(theme: &Theme, status: button::Status) -> button::Style {
    let ep = theme.extended_palette();
    let (background, text_color) = match status {
        button::Status::Active => (None, ep.background.base.text),
        button::Status::Hovered => (
            Some(Background::Color(ep.background.weak.color)),
            ep.background.weak.text,
        ),
        button::Status::Pressed => (
            Some(Background::Color(ep.background.strong.color)),
            ep.background.strong.text,
        ),
        // Not faded (RFC-150 R-4): the five draw a disabled label at its own level, and nothing here is dimmed.
        button::Status::Disabled => (None, ep.background.base.text),
    };
    button::Style {
        background,
        text_color,
        border: Border::default().rounded(4.0),
        shadow: iced::Shadow::default(),
        snap: true,
    }
}

/// The outline every mark has: 1 px in `border`.
fn outline(colors: Colors, radius: f32) -> Border {
    Border {
        color: colors.border,
        width: 1.0,
        radius: radius.into(),
    }
}

// ---------------------------------------------------------------------------
// Checkbox
// ---------------------------------------------------------------------------

/// A checkbox the keyboard can reach: Tab lands on it once, and Enter or Space toggles it.
///
/// Made by [`checkbox`] (engine path) or `snora::design::checkbox` (design path). Give it a label
/// and a handler, and turn it into an element with `.into()`.
///
/// ```
/// # use snora_widgets::checkbox;
/// # use snora_core::LayoutDirection;
/// # #[derive(Clone)] enum Message { Remember(bool) }
/// # fn view<'a>(remember: bool) -> iced::Element<'a, Message> {
/// // iced::widget::checkbox(remember).label("Remember me").on_toggle(Message::Remember)
/// checkbox(remember, LayoutDirection::Ltr)
///     .label("Remember me")
///     .on_toggle(Message::Remember)
///     .into()
/// # }
/// ```
///
/// **Disabled when it has no handler to publish with** (`on_toggle`, or `on_toggle_maybe(None)`),
/// as `snora::control` and iced's own are: it is no Tab stop, nothing toggles it, and it is drawn legibly with the slash (RFC-150): *filled means on, empty means off, the slash means unavailable*.
#[must_use = "a checkbox does nothing until it is added to a view"]
pub struct Checkbox<'a, Message> {
    skin: Skin,
    is_checked: bool,
    label: Option<String>,
    on_toggle: Option<Box<dyn Fn(bool) -> Message + 'a>>,
    direction: LayoutDirection,
    id: Option<Id>,
}

/// A checkbox on the engine path (the host's theme). `is_checked` is the application's state.
///
/// `direction` puts the box at the start edge of its label (RFC-133).
pub fn checkbox<'a, Message>(
    is_checked: bool,
    direction: LayoutDirection,
) -> Checkbox<'a, Message> {
    Checkbox::with_skin(Skin::unstyled(), is_checked, direction)
}

impl<'a, Message> Checkbox<'a, Message> {
    pub(crate) fn with_skin(skin: Skin, is_checked: bool, direction: LayoutDirection) -> Self {
        Self {
            skin,
            is_checked,
            label: None,
            on_toggle: None,
            direction,
            id: None,
        }
    }

    /// The text beside the box. It is part of the target: a click on it toggles.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// What toggling makes: the new state. A click and Enter or Space publish **this** message.
    pub fn on_toggle(mut self, on_toggle: impl Fn(bool) -> Message + 'a) -> Self {
        self.on_toggle = Some(Box::new(on_toggle));
        self
    }

    /// Like [`on_toggle`](Self::on_toggle), and `None` disables the checkbox.
    pub fn on_toggle_maybe(mut self, on_toggle: Option<impl Fn(bool) -> Message + 'a>) -> Self {
        self.on_toggle = on_toggle.map(|f| Box::new(f) as Box<dyn Fn(bool) -> Message + 'a>);
        self
    }

    /// The control's `widget::Id`, so that iced's `focus(id)` reaches it (RFC-127).
    pub fn id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }
}

impl<'a, Message: Clone + 'a> From<Checkbox<'a, Message>> for Element<'a, Message> {
    fn from(c: Checkbox<'a, Message>) -> Self {
        let skin = c.skin;
        let enabled = c.on_toggle.is_some();
        let checked = c.is_checked;

        // A box that cannot be used has no tick (RFC-150): its value is the fill, and the slash is cut out of it.
        let tick = if checked && enabled {
            let inner = skin.mark(MarkGlyph::Tick);
            let for_colors = skin.clone();
            container(inner)
                .style(move |theme: &Theme| container::Style {
                    text_color: Some(for_colors.colors(theme, enabled).on_accent),
                    ..container::Style::default()
                })
                .into()
        } else {
            Element::from(space())
        };
        let for_box = skin.clone();
        let mark = skin.square(1.25, tick);
        let mark = container(mark).style(move |theme: &Theme| {
            let colors = for_box.colors(theme, enabled);
            container::Style {
                background: checked.then_some(Background::Color(colors.accent)),
                border: outline(
                    Colors {
                        border: if checked {
                            colors.accent
                        } else {
                            colors.border
                        },
                        ..colors
                    },
                    3.0,
                ),
                ..container::Style::default()
            }
        });

        // **The slash** (RFC-150): across an empty box, dark on the page; cut out of a filled one, in the page's color.
        let mark: Element<'a, Message> = match (enabled, checked) {
            (true, _) => mark.into(),
            (false, false) => skin.slashed(mark.into()),
            (false, true) => skin.slash_cut(mark.into()),
        };
        let mut row = LogicalRow::new(c.direction)
            .spacing(skin.gap)
            .align_y(Alignment::Center)
            .push(mark);
        if let Some(label) = c.label {
            row = row.push(skin.label_for(label, enabled));
        }
        let mut control = skin.mark_control(row).not_allowed_when_disabled();
        if let Some(on_toggle) = c.on_toggle {
            control = control.on_press_with(move || on_toggle(!checked));
        }
        if let Some(id) = c.id {
            control = control.id(id);
        }
        control.into()
    }
}

// ---------------------------------------------------------------------------
// Toggler
// ---------------------------------------------------------------------------

/// A toggle (a switch) the keyboard can reach: Tab lands on it once, and Enter or Space flips it.
///
/// Made by [`toggler`] or `snora::design::toggler`. The thumb is at the **start edge** when off and
/// the end edge when on: the left and the right under LTR, the reverse under RTL.
///
/// ```
/// # use snora_widgets::toggler;
/// # use snora_core::LayoutDirection;
/// # #[derive(Clone)] enum Message { DarkMode(bool) }
/// # fn view<'a>(dark: bool) -> iced::Element<'a, Message> {
/// toggler(dark, LayoutDirection::Ltr)
///     .label("Dark mode")
///     .on_toggle(Message::DarkMode)
///     .into()
/// # }
/// ```
///
/// **Disabled when it has no handler to publish with** (`on_toggle`, or `on_toggle_maybe(None)`): it
/// is no Tab stop, nothing flips it, and it is drawn legibly with the slash (RFC-150).
#[must_use = "a toggler does nothing until it is added to a view"]
pub struct Toggler<'a, Message> {
    skin: Skin,
    is_toggled: bool,
    label: Option<String>,
    on_toggle: Option<Box<dyn Fn(bool) -> Message + 'a>>,
    direction: LayoutDirection,
    id: Option<Id>,
}

/// A toggle on the engine path. `is_toggled` is the application's state.
pub fn toggler<'a, Message>(is_toggled: bool, direction: LayoutDirection) -> Toggler<'a, Message> {
    Toggler::with_skin(Skin::unstyled(), is_toggled, direction)
}

impl<'a, Message> Toggler<'a, Message> {
    pub(crate) fn with_skin(skin: Skin, is_toggled: bool, direction: LayoutDirection) -> Self {
        Self {
            skin,
            is_toggled,
            label: None,
            on_toggle: None,
            direction,
            id: None,
        }
    }

    /// The text beside the switch. It is part of the target.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// What flipping makes: the new state. A click and Enter or Space publish **this** message.
    pub fn on_toggle(mut self, on_toggle: impl Fn(bool) -> Message + 'a) -> Self {
        self.on_toggle = Some(Box::new(on_toggle));
        self
    }

    /// Like [`on_toggle`](Self::on_toggle), and `None` disables the toggle.
    pub fn on_toggle_maybe(mut self, on_toggle: Option<impl Fn(bool) -> Message + 'a>) -> Self {
        self.on_toggle = on_toggle.map(|f| Box::new(f) as Box<dyn Fn(bool) -> Message + 'a>);
        self
    }

    /// The control's `widget::Id`, so that iced's `focus(id)` reaches it (RFC-127).
    pub fn id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }
}

impl<'a, Message: Clone + 'a> From<Toggler<'a, Message>> for Element<'a, Message> {
    fn from(t: Toggler<'a, Message>) -> Self {
        let skin = t.skin;
        let enabled = t.on_toggle.is_some();
        let on = t.is_toggled;

        // Two square slots side by side; the thumb sits in the first when off and the second when
        // on. A `LogicalRow` puts the first at the start edge, so RTL needs no code of its own.
        let for_thumb = skin.clone();
        let thumb = |skin: &Skin| -> Element<'a, Message> {
            let for_thumb = for_thumb.clone();
            let disc = container(space())
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |theme: &Theme| {
                    let colors = for_thumb.colors(theme, enabled);
                    container::Style {
                        background: Some(Background::Color(if on {
                            colors.on_accent
                        } else {
                            colors.off
                        })),
                        border: Border {
                            radius: 1000.0.into(),
                            ..Border::default()
                        },
                        ..container::Style::default()
                    }
                });
            skin.square(1.25, container(disc).padding(3))
        };
        let empty = |skin: &Skin| -> Element<'a, Message> { skin.square(1.25, space()) };
        let inside = if on {
            LogicalRow::new(t.direction)
                .push(empty(&skin))
                .push(thumb(&skin))
        } else {
            LogicalRow::new(t.direction)
                .push(thumb(&skin))
                .push(empty(&skin))
        };
        let for_track = skin.clone();
        let track = container(inside).style(move |theme: &Theme| {
            let colors = for_track.colors(theme, enabled);
            container::Style {
                background: on.then_some(Background::Color(colors.accent)),
                border: outline(
                    Colors {
                        border: if on { colors.accent } else { colors.border },
                        ..colors
                    },
                    1000.0,
                ),
                ..container::Style::default()
            }
        });
        // **The slash, in the end the knob is not at** (RFC-150): the same two slots, the knob's whole and the slash in the
        // other one, dark on the page when off and cut out of the fill when on. The `LogicalRow` puts the slots at the same
        // ends as the knob's, so under RTL the slash is still in the end the knob is not at.
        let track: Element<'a, Message> = if enabled {
            track.into()
        } else {
            let slot = |skin: &Skin| -> Element<'a, Message> {
                let slash = if on {
                    skin.slash_layer(MarkGlyph::Slash, |c| c.page)
                } else {
                    skin.slash_layer(MarkGlyph::Slash, |c| c.border)
                };
                skin.square(1.25, slash)
            };
            let slash_row = if on {
                LogicalRow::new(t.direction)
                    .push(slot(&skin))
                    .push(empty(&skin))
            } else {
                LogicalRow::new(t.direction)
                    .push(empty(&skin))
                    .push(slot(&skin))
            };
            iced::widget::Stack::new()
                .push(track)
                .push(slash_row)
                .into()
        };

        let mut row = LogicalRow::new(t.direction)
            .spacing(skin.gap)
            .align_y(Alignment::Center)
            .push(track);
        if let Some(label) = t.label {
            row = row.push(skin.label_for(label, enabled));
        }
        let mut control = skin.mark_control(row).not_allowed_when_disabled();
        if let Some(on_toggle) = t.on_toggle {
            control = control.on_press_with(move || on_toggle(!on));
        }
        if let Some(id) = t.id {
            control = control.id(id);
        }
        control.into()
    }
}

// ---------------------------------------------------------------------------
// Radio group
// ---------------------------------------------------------------------------

/// A group of radio options the keyboard can reach: **one Tab stop for the group**, and ↑ ↓ ← →
/// move the selection **and select** (a radio group's arrows are the choice), wrapping at the ends.
/// ← → follow the screen: under RTL ← is forward.
///
/// Made by [`radio_group`] or `snora::design::radio_group`. A click on an option selects it, and
/// publishes the message an arrow does. **A click on the option already selected, and Space or
/// Enter on the group, publish nothing**: it is already the choice, and a message that changes
/// nothing is noise to every handler that logs or saves.
///
/// ```
/// # use snora_widgets::radio_group;
/// # use snora_core::LayoutDirection;
/// # #[derive(Clone)] enum Message { Size(&'static str) }
/// # fn view<'a>(size: &'a &'static str) -> iced::Element<'a, Message> {
/// radio_group(["Small", "Medium", "Large"], Some(size), Message::Size, LayoutDirection::Ltr)
///     .into()
/// # }
/// ```
///
/// With nothing selected, Tab still lands on the group, and → or ↓ selects the first option and ←
/// or ↑ the last.
///
/// **An arrow is always the group's while it has focus** (RFC-146): where it has nowhere to go (the
/// only option that can be chosen is the selected one) it publishes nothing, as a click on the
/// selected option does, and it does not run an application's shortcut on that key either. An arrow
/// with Shift, Ctrl, Alt or the logo key is not the group's, and reaches the application.
///
/// **Some options can be unavailable: [`disabled_options`](Self::disabled_options).** They are shown
/// in their place with a slash across the ring, a click does nothing and the arrows skip them.
///
/// **Disabled by [`disabled(true)`](Self::disabled)**, because its handler is a required argument
/// (as iced's own shape has it). **A disabled group, and one with no option that can be chosen, are
/// one state:** no Tab stop, no key, no click, and every option is drawn as unavailable, legibly, the
/// selected one as both selected and unavailable so that it can still be read. A group with no
/// options is that state too.
///
/// **In a column, or in a row: [`horizontal(true)`](Self::horizontal).** The column is the default.
#[must_use = "a radio group does nothing until it is added to a view"]
pub struct RadioGroup<'a, T, Message> {
    skin: Skin,
    options: Rc<[T]>,
    selected: Option<usize>,
    on_select: Rc<dyn Fn(T) -> Message + 'a>,
    direction: LayoutDirection,
    disabled: bool,
    /// One per option: listed by [`disabled_options`](RadioGroup::disabled_options).
    unavailable: Vec<bool>,
    horizontal: bool,
    id: Option<Id>,
}

/// A radio group on the engine path: `options`, the selected one (`None` for none), and what
/// choosing an option makes.
///
/// `options` may be an array, a `Vec` or a slice; the label of each is `to_string()`.
pub fn radio_group<'a, T, Message>(
    options: impl Into<Vec<T>>,
    selected: Option<&T>,
    on_select: impl Fn(T) -> Message + 'a,
    direction: LayoutDirection,
) -> RadioGroup<'a, T, Message>
where
    T: ToString + PartialEq + Clone,
{
    RadioGroup::with_skin(Skin::unstyled(), options, selected, on_select, direction)
}

impl<'a, T, Message> RadioGroup<'a, T, Message>
where
    T: ToString + PartialEq + Clone,
{
    pub(crate) fn with_skin(
        skin: Skin,
        options: impl Into<Vec<T>>,
        selected: Option<&T>,
        on_select: impl Fn(T) -> Message + 'a,
        direction: LayoutDirection,
    ) -> Self {
        let options: Rc<[T]> = Rc::from(options.into());
        let selected = selected.and_then(|s| options.iter().position(|o| o == s));
        Self {
            skin,
            unavailable: vec![false; options.len()],
            options,
            selected,
            on_select: Rc::new(on_select),
            direction,
            disabled: false,
            horizontal: false,
            id: None,
        }
    }

    /// Lays the options out in a row that wraps (RFC-138). **The column is the default**: with
    /// `horizontal(false)` the group is drawn exactly as it is without the call, so a responsive layout
    /// can pass its own condition (`.horizontal(window_is_wide)`).
    ///
    /// ```
    /// # use snora_widgets::radio_group;
    /// # use snora_core::LayoutDirection;
    /// # #[derive(Clone)] enum Message { ViewAs(&'static str) }
    /// # fn view<'a>(view: &'a &'static str) -> iced::Element<'a, Message> {
    /// radio_group(["List", "Grid"], Some(view), Message::ViewAs, LayoutDirection::Ltr)
    ///     .horizontal(true)
    ///     .into()
    /// # }
    /// ```
    ///
    /// - **The row always wraps.** When the options do not fit the room the group has, it continues on
    ///   the next line; there is no setting to turn wrapping off.
    /// - **The options keep their logical order, line by line,** and sit at the start edge of each
    ///   line. Under right-to-left each line is mirrored: the first option is at the right end of the
    ///   first line, and a shorter line starts from the right edge too.
    /// - **The space between options is twice the space between a mark and its label**, so a label
    ///   never reads as belonging to the next option. The lines are stacked at the column's pitch.
    /// - **The keys are the same in either layout**: one Tab stop; ↓ and → move to the next option and
    ///   ↑ and ← to the previous one, wrapping at the ends, with ← → following the screen. **There is
    ///   no two-dimensional movement in a wrapped row: ↓ is "next", not "the option below".**
    /// - **One limit, shared with the column:** a line breaks between options, never inside one. An
    ///   option that alone is wider than the room is laid out as the column lays it out: its label
    ///   wraps inside the room, **and breaks inside a word when the word cannot fit** (a form
    ///   control's label does, since 0.67), so no part of it is drawn past the option or cut by the
    ///   window's edge.
    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = horizontal;
        self
    }

    /// A disabled group is no Tab stop, takes no key and ignores a click. **It is the same state as a
    /// group whose every option is listed in [`disabled_options`](Self::disabled_options), and it is
    /// drawn as that one is:** every option unavailable, legibly, the selected one as both selected and
    /// unavailable. It is not dimmed (RFC-146), and nor are the other form controls (RFC-150).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// **The options that cannot be chosen now**, by value (RFC-146): an option whose value equals one
    /// listed. A value that is not an option is ignored. Called again, the new list replaces the old.
    ///
    /// ```
    /// # use snora_widgets::radio_group;
    /// # use snora_core::LayoutDirection;
    /// # #[derive(Clone)] enum Message { Mode(&'static str) }
    /// # fn view<'a>(mode: &'a &'static str) -> iced::Element<'a, Message> {
    /// radio_group(["Auto", "Keyword", "By meaning"], Some(mode), Message::Mode, LayoutDirection::Ltr)
    ///     .disabled_options(["By meaning"])
    ///     .into()
    /// # }
    /// ```
    ///
    /// An unavailable option:
    ///
    /// - **is shown in its place,** with a slash across its ring and its label at least 4.5:1 on
    ///   everything it is drawn on, and **takes the same room**, so nothing moves when it becomes
    ///   available;
    /// - **is not chosen by a click,** and the pointer over it is not the hand;
    /// - **is skipped by the arrows,** in both directions and when wrapping, past several in a row; with
    ///   nothing selected, an arrow takes the first or last option that can be chosen.
    ///
    /// **A selected option that becomes unavailable stays selected,** drawn as both: snora never changes
    /// the application's state. The arrows move off it to the next option that can be chosen.
    ///
    /// **With no option left that can be chosen, the group is disabled:** the same state, look and
    /// behaviour as [`disabled(true)`](Self::disabled).
    ///
    /// **Say why, in text after the group** (the book's recipe, *An option that cannot be chosen yet*,
    /// [online](https://nabbisen.github.io/snora/design/recipes/unavailable-option.html)). snora cannot know the
    /// reason, and a reader shown an option they cannot choose should not have to guess. **After, not before:**
    /// iced keeps a widget's state by its place, so a reason removed from before the group, when the option
    /// becomes available, would take the group's focus with it.
    pub fn disabled_options(mut self, values: impl IntoIterator<Item = T>) -> Self {
        let values: Vec<T> = values.into_iter().collect();
        self.unavailable = self.options.iter().map(|o| values.contains(o)).collect();
        self
    }

    /// The control's `widget::Id`, so that iced's `focus(id)` reaches it (RFC-127).
    pub fn id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }
}

impl<'a, T, Message> From<RadioGroup<'a, T, Message>> for Element<'a, Message>
where
    T: ToString + PartialEq + Clone + 'a,
    Message: Clone + 'a,
{
    fn from(g: RadioGroup<'a, T, Message>) -> Self {
        let skin = g.skin;
        // Which options a click or an arrow can choose. **None, for whatever reason (disabled, every option listed, no
        // option at all), is one state** (RFC-146, amendment A): the disabled one.
        let available: Rc<[bool]> = (0..g.options.len())
            .map(|i| !g.disabled && !g.unavailable.get(i).copied().unwrap_or(false))
            .collect();
        let enabled = available.iter().any(|a| *a);
        let direction = g.direction;

        let rows = g.options.iter().enumerate().map(|(i, option)| {
            let is_selected = g.selected == Some(i);
            let is_available = available[i];
            let for_dot = skin.clone();
            let ring = container(
                container(space())
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(move |theme: &Theme| {
                        // An option's own state, not the group's: an option that cannot be chosen is drawn legibly (RFC-146),
                        // in the neutral color with no accent (RFC-150), and its dot is not drawn at all (below).
                        let colors = for_dot.colors(theme, is_available);
                        container::Style {
                            background: is_selected.then_some(Background::Color(colors.accent)),
                            border: Border {
                                radius: 1000.0.into(),
                                ..Border::default()
                            },
                            ..container::Style::default()
                        }
                    }),
            )
            .padding(4);
            // **An option that cannot be chosen** (RFC-150): not chosen, the ring with the slash across it; **chosen, the whole
            // disc filled, with the slash cut out of it** in the page's color, and no dot. The slash is whole, and never
            // covers the value: the value is the fill, and the slash is cut out of it. It is drawn in the same square: nothing
            // moves.
            let ring: Element<'a, Message> = if is_available {
                ring.into()
            } else if is_selected {
                skin.slash_cut(space().width(Length::Fill).height(Length::Fill).into())
            } else {
                skin.slashed(ring.into())
            };
            let for_ring = skin.clone();
            let dot = container(skin.square(1.25, ring)).style(move |theme: &Theme| {
                let colors = for_ring.colors(theme, is_available);
                container::Style {
                    // The disc, when chosen and not available: the whole circle, in the outline color.
                    background: (is_selected && !is_available)
                        .then_some(Background::Color(colors.border)),
                    border: outline(
                        Colors {
                            border: if is_selected {
                                colors.accent
                            } else {
                                colors.border
                            },
                            ..colors
                        },
                        1000.0,
                    ),
                    ..container::Style::default()
                }
            });
            let content = LogicalRow::new(direction)
                .spacing(skin.gap)
                .align_y(Alignment::Center)
                .padding(Padding::from([6.0, 0.0]))
                .push(dot)
                .push(if is_available {
                    skin.label(option.to_string())
                } else {
                    skin.unavailable_label_text(option.to_string())
                });
            // The option is a pointer target and not a focus target (the group is the one stop), so it does not get
            // `Control`'s floor with its box: it is put under the same floor here, at layout, where the host's text size
            // can be read. At the default text size nothing moves (the option is 30.2 px tall, over the 24).
            let reach =
                MinTarget::new(content, skin.geometry.min_target).align_x(match direction {
                    LayoutDirection::Ltr => Horizontal::Left,
                    LayoutDirection::Rtl => Horizontal::Right,
                });
            let reach = match skin.label_size {
                Some(px) => reach.text_size(px),
                None => reach,
            };
            let mut area = mouse_area(reach);
            // A click on the option already selected publishes nothing, as Space and Enter do: a
            // message that changes nothing is noise to every handler that logs or saves (RFC-134
            // ruling 3, and R-3: a click and a key are one action with one result).
            if is_available && !is_selected {
                area = area
                    .on_press((g.on_select)(option.clone()))
                    .interaction(iced::mouse::Interaction::Pointer);
            }
            // **The pointer over an option that cannot be chosen is "not allowed"** (RFC-150 R-9).
            if !is_available {
                area = area.interaction(iced::mouse::Interaction::NotAllowed);
            }
            Element::from(area)
        });
        // The options hug the start edge of the group, as a menu's items do.
        let group: Element<'a, Message> = if g.horizontal {
            // A row that wraps, its direct children the options in logical order: `MirroredRow`
            // reflects each child's x within the row's width, which is, line by line, the mirror
            // image under RTL (a shorter line starts from the right edge too). The tree is never
            // reversed. The space between lines is the column's: each option carries its own
            // vertical padding, so there is none here.
            let wrapped = iced::widget::Row::with_children(rows)
                .spacing(skin.between)
                .wrap()
                .vertical_spacing(0.0);
            MirroredRow::new(wrapped, direction == LayoutDirection::Rtl).into()
        } else {
            column(rows)
                .align_x(match direction {
                    LayoutDirection::Ltr => Alignment::Start,
                    LayoutDirection::Rtl => Alignment::End,
                })
                .into()
        };

        let mut control = skin.control(group).width(Length::Shrink);
        if enabled {
            let options = Rc::clone(&g.options);
            let on_select = Rc::clone(&g.on_select);
            let selected = g.selected;
            let available = Rc::clone(&available);
            control = control.focus_only().answer_keys(move |key, mods| {
                // A chord is the application's, an arrow included.
                if !mods.is_empty() {
                    return KeyAnswer::Ignore;
                }
                let forward = match key {
                    Key::Named(Named::ArrowDown) => true,
                    Key::Named(Named::ArrowUp) => false,
                    Key::Named(Named::ArrowRight) => direction == LayoutDirection::Ltr,
                    Key::Named(Named::ArrowLeft) => direction == LayoutDirection::Rtl,
                    _ => return KeyAnswer::Ignore,
                };
                let n = options.len();
                // **The arrows skip an option that cannot be chosen** (RFC-146 R-2), in both directions and when
                // wrapping, past several in a row: the next one that can be, at most `n` steps on. From the selected
                // option, whether it can be chosen or not; with nothing selected, the first or the last that can be.
                let step = |k: usize, from: usize| {
                    if forward {
                        (from + k) % n
                    } else {
                        (from + n - k % n) % n
                    }
                };
                let to = match selected {
                    Some(i) => (1..=n).map(|k| step(k, i)).find(|j| available[*j]),
                    None if forward => (0..n).find(|j| available[*j]),
                    None => (0..n).rev().find(|j| available[*j]),
                };
                // **An arrow with nowhere to go is the group's, and sends nothing** (RFC-146, Unit 0
                // ruling 4): the only option that can be chosen is the selected one, as a click on it sends
                // nothing.
                match to {
                    Some(to) if selected != Some(to) => {
                        KeyAnswer::Publish(on_select(options[to].clone()))
                    }
                    _ => KeyAnswer::Capture,
                }
            });
        } else {
            control = control.on_press_maybe(None).not_allowed_when_disabled();
        }
        if let Some(id) = g.id {
            control = control.id(id);
        }
        control.into()
    }
}

// ---------------------------------------------------------------------------
// Slider
// ---------------------------------------------------------------------------

/// A slider the keyboard can reach: Tab lands on it once; ← → ↑ ↓ move it one step, Page Up and
/// Page Down ten steps, Home and End to the ends. ← → follow the screen (under RTL → lowers), and
/// the fill runs from the start edge.
///
/// Made by [`slider`] or `snora::design::slider`. A click or a drag publishes the value under the
/// pointer, snapped to the step, and **a key publishes through the same handler**.
///
/// ```
/// # use snora_widgets::slider;
/// # use snora_core::LayoutDirection;
/// # #[derive(Clone)] enum Message { Volume(f32) }
/// # fn view<'a>(volume: f32) -> iced::Element<'a, Message> {
/// // iced::widget::slider(0.0..=100.0, volume, Message::Volume)
/// slider(0.0..=100.0, volume, Message::Volume, LayoutDirection::Ltr)
///     .step(5.0)
///     .into()
/// # }
/// ```
///
/// **The step** is the amount a key moves and the grid a pointer snaps to. Unless said it is **one
/// hundredth of the range**, so a 0 to 1 slider moves by 0.01 and a 0 to 100 slider by 1. A move
/// that would not change the value (an arrow at the end) publishes nothing, and **the key is still
/// the slider's** (RFC-146): it does not run an application's shortcut on that key, and it does not
/// scroll a sheet the slider is in. A key with Shift, Ctrl, Alt or the logo key is not the slider's.
///
/// Values are `f32`. (iced's slider is generic over the number type; this one is not, and an
/// integer value is `value as f32`.)
///
/// **The range:** a reversed one (`100.0..=0.0`) is swapped. **A number the slider cannot show draws it
/// disabled**, with the thumb at the start, whatever [`disabled`](Self::disabled) says: a bound that is
/// NaN or infinite, two finite bounds so far apart that their distance is not (`f32::MIN..=f32::MAX`),
/// or a NaN value. A value outside the range, an infinite one included, is held at the nearer end.
///
/// **Disabled by [`disabled(true)`](Self::disabled)**, because its handler is a required argument (as
/// iced's own shape has it): it is no Tab stop, takes no key, ignores the pointer (which shows `NotAllowed`) and is drawn legibly with the slash (RFC-150).
#[must_use = "a slider does nothing until it is added to a view"]
pub struct Slider<'a, Message> {
    skin: Skin,
    range: (f32, f32),
    value: f32,
    on_change: Rc<dyn Fn(f32) -> Message + 'a>,
    step: Option<f32>,
    direction: LayoutDirection,
    disabled: bool,
    /// A number given cannot be shown: disabled, whatever `disabled` says.
    unusable: bool,
    width: Length,
    id: Option<Id>,
}

/// A slider on the engine path: `range`, the current `value`, and what a new value makes.
///
/// See [`Slider`] for the keys, the step and the range.
///
/// # Panics
///
/// Never, whatever the numbers. A range or a value computed from data can hold a NaN (an empty set's
/// average, a division of zero by zero), and a view is no place to stop the application: such a slider
/// is drawn disabled, where it is seen.
pub fn slider<'a, Message>(
    range: std::ops::RangeInclusive<f32>,
    value: f32,
    on_change: impl Fn(f32) -> Message + 'a,
    direction: LayoutDirection,
) -> Slider<'a, Message> {
    Slider::with_skin(Skin::unstyled(), range, value, on_change, direction)
}

impl<'a, Message> Slider<'a, Message> {
    pub(crate) fn with_skin(
        skin: Skin,
        range: std::ops::RangeInclusive<f32>,
        value: f32,
        on_change: impl Fn(f32) -> Message + 'a,
        direction: LayoutDirection,
    ) -> Self {
        let (start, end) = (*range.start(), *range.end());
        let (start, end) = if start <= end {
            (start, end)
        } else {
            (end, start)
        };
        // A NaN or infinite bound makes the distance NaN or infinite too. A NaN value has no place
        // on the track (the software renderer panics on it). Such a slider keeps a range that can
        // be drawn, with the thumb at its start.
        let unusable = !(end - start).is_finite() || value.is_nan();
        let (start, end, value) = if unusable {
            (0.0, 1.0, 0.0)
        } else {
            (start, end, value)
        };
        Self {
            skin,
            range: (start, end),
            value: value.clamp(start, end),
            on_change: Rc::new(on_change),
            step: None,
            direction,
            disabled: false,
            unusable,
            width: Length::Fill,
            id: None,
        }
    }

    /// The amount a key moves, and the grid a click or drag snaps to. Unset: a hundredth of the range.
    ///
    /// **It takes effect only when it is finite and greater than zero.** Any other step (zero,
    /// negative, NaN or infinite) is as if none had been given.
    pub fn step(mut self, step: f32) -> Self {
        self.step = (step.is_finite() && step > 0.0).then_some(step);
        self
    }

    /// A disabled slider is no Tab stop, takes no key and ignores the pointer, and is drawn legibly with the slash (RFC-150).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The slider's width. `Fill` unless said.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// The control's `widget::Id`, so that iced's `focus(id)` reaches it (RFC-127).
    pub fn id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }
}

/// `value` snapped to the grid `start + k * step`, inside `start..=end`. The end itself is a stop
/// even when the range is not a whole number of steps.
fn snapped(value: f32, start: f32, end: f32, step: f32) -> f32 {
    if step <= 0.0 || !step.is_finite() {
        return value.clamp(start, end);
    }
    let k = ((value - start) / step).round();
    let on_grid = (start + k * step).clamp(start, end);
    // Within half a step of the end means the end.
    if (end - value).abs() <= step / 2.0 && (end - on_grid).abs() <= step {
        end
    } else {
        on_grid
    }
}

impl<'a, Message: Clone + 'a> From<Slider<'a, Message>> for Element<'a, Message> {
    fn from(s: Slider<'a, Message>) -> Self {
        let skin = s.skin;
        let enabled = !s.disabled && !s.unusable;
        let (start, end) = s.range;
        let step = s.step.unwrap_or((end - start) / 100.0);
        let value = s.value;
        let direction = s.direction;
        let rtl = direction == LayoutDirection::Rtl;
        let span = end - start;
        let fraction = if span > 0.0 {
            (value - start) / span
        } else {
            0.0
        };

        // What the pointer means: the value under it, snapped, and nothing if that is the value
        // the slider already has.
        let on_change = Rc::clone(&s.on_change);
        let from_pointer = move |f: f32| -> Option<Message> {
            let v = snapped(start + f * span, start, end, step);
            ((v - value).abs() > f32::EPSILON * span.abs().max(1.0)).then(|| on_change(v))
        };
        let for_colors = skin.clone();
        let mut bar = SliderBar::new(
            fraction,
            rtl,
            move |theme: &Theme| {
                let colors = for_colors.colors(theme, enabled);
                BarColors {
                    outline: colors.border,
                    track: colors.track,
                    fill: colors.accent,
                    thumb: colors.page,
                    thumb_outline: colors.border,
                }
            },
            from_pointer,
        )
        .enabled(enabled)
        .width(s.width);
        if let Some(unit) = skin.unit() {
            bar = bar.unit(unit);
        }
        // **The slash on the thumb** (RFC-150): the value, the thumb's place and the fill, is never under it.
        if !enabled {
            let for_slash = skin.clone();
            bar = bar.slash(move |theme: &Theme| for_slash.colors(theme, true).border);
        }

        let mut control = skin.control(bar).width(s.width);
        if enabled {
            let on_change = Rc::clone(&s.on_change);
            let page = step * 10.0;
            control = control.focus_only().answer_keys(move |key, mods| {
                if !mods.is_empty() {
                    return KeyAnswer::Ignore;
                }
                // ← → by the screen: under RTL the right arrow lowers.
                let right = if rtl { -1.0 } else { 1.0 };
                let to = match key {
                    Key::Named(Named::ArrowRight) => value + right * step,
                    Key::Named(Named::ArrowLeft) => value - right * step,
                    Key::Named(Named::ArrowUp) => value + step,
                    Key::Named(Named::ArrowDown) => value - step,
                    Key::Named(Named::PageUp) => value + page,
                    Key::Named(Named::PageDown) => value - page,
                    Key::Named(Named::Home) => start,
                    Key::Named(Named::End) => end,
                    _ => return KeyAnswer::Ignore,
                };
                let to = to.clamp(start, end);
                // **At its end the key is still the slider's** (RFC-146): captured with nothing to
                // send, so it means the same in every state, and a scrolling sheet does not scroll
                // on Page Up, Page Down, Home or End (RFC-144 step 2).
                if (to - value).abs() > f32::EPSILON * span.abs().max(1.0) {
                    KeyAnswer::Publish(on_change(to))
                } else {
                    KeyAnswer::Capture
                }
            });
        } else {
            control = control.on_press_maybe(None).not_allowed_when_disabled();
        }
        if let Some(id) = s.id {
            control = control.id(id);
        }
        control.into()
    }
}

// ---------------------------------------------------------------------------
// Select
// ---------------------------------------------------------------------------

/// A select (a pick list) the keyboard can reach: Tab lands on its trigger once; Enter, Space or ↓
/// opens it; inside, ↓ ↑ Home End move, Enter chooses and Escape closes, and focus returns to the
/// trigger.
///
/// **↓ ↑ Home End, the cover over the page and the click-outside work only inside
/// `snora::render`** (or `snora::design::render`), as a header's menu does; elsewhere a select
/// gets Tab, Enter, Space and Escape. **It is open when the application says so**, and it is
/// closed by the one `on_close_menus` message the application gives the engine: with two
/// selects, map that message to "close whichever is open".
///
/// Made by [`select`] or `snora::design::select`. **It is open when the application says so**
/// ([`opened`](Self::opened)), and says so back through [`on_open_change`](Self::on_open_change):
/// the trigger, Enter, Space, ↓ and Escape publish `on_open_change(true or false)`, and choosing an
/// item publishes `on_select(item)` and **nothing else**: close it there. One message per action.
///
/// ```
/// # use snora_widgets::select;
/// # use snora_core::LayoutDirection;
/// # #[derive(Clone)] enum Message { Fruit(&'static str), Open(bool) }
/// # fn view<'a>(fruit: Option<&'a &'static str>, open: bool) -> iced::Element<'a, Message> {
/// select(["Apple", "Banana", "Cherry"], fruit, Message::Fruit, LayoutDirection::Ltr)
///     .opened(open)
///     .on_open_change(Message::Open)
///     .into()
/// # }
/// ```
///
/// **Disabled when it has no handler to publish with** (`on_open_change`), as `snora::control` is: it
/// is no Tab stop, nothing opens it and it is drawn legibly with the slash (RFC-150).
#[must_use = "a select does nothing until it is added to a view"]
pub struct Select<'a, T, Message> {
    skin: Skin,
    options: Vec<T>,
    selected: Option<usize>,
    on_select: Rc<dyn Fn(T) -> Message + 'a>,
    on_open_change: Option<Rc<dyn Fn(bool) -> Message + 'a>>,
    open: bool,
    placeholder: Option<String>,
    direction: LayoutDirection,
    id: Option<Id>,
}

/// A select on the engine path: `options`, the selected one, and what choosing makes.
///
/// The label of each is `to_string()`.
pub fn select<'a, T, Message>(
    options: impl Into<Vec<T>>,
    selected: Option<&T>,
    on_select: impl Fn(T) -> Message + 'a,
    direction: LayoutDirection,
) -> Select<'a, T, Message>
where
    T: ToString + PartialEq + Clone,
{
    Select::with_skin(Skin::unstyled(), options, selected, on_select, direction)
}

impl<'a, T, Message> Select<'a, T, Message>
where
    T: ToString + PartialEq + Clone,
{
    pub(crate) fn with_skin(
        skin: Skin,
        options: impl Into<Vec<T>>,
        selected: Option<&T>,
        on_select: impl Fn(T) -> Message + 'a,
        direction: LayoutDirection,
    ) -> Self {
        let options = options.into();
        let selected = selected.and_then(|s| options.iter().position(|o| o == s));
        Self {
            skin,
            options,
            selected,
            on_select: Rc::new(on_select),
            on_open_change: None,
            open: false,
            placeholder: None,
            direction,
            id: None,
        }
    }

    /// Whether the list is open. The application's state, closed by `on_open_change(false)` and by
    /// the engine's `on_close_menus`.
    pub fn opened(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// What opening and closing make: `true` from the trigger, Enter, Space and ↓, `false` from
    /// Escape and from the trigger when open. Without it the select is disabled.
    pub fn on_open_change(mut self, on_open_change: impl Fn(bool) -> Message + 'a) -> Self {
        self.on_open_change = Some(Rc::new(on_open_change));
        self
    }

    /// What the trigger says while nothing is selected.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// The trigger's `widget::Id`, so that iced's `focus(id)` reaches it (RFC-127).
    pub fn id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }
}

impl<'a, T, Message> From<Select<'a, T, Message>> for Element<'a, Message>
where
    T: ToString + PartialEq + Clone + 'a,
    Message: Clone + 'a,
{
    fn from(s: Select<'a, T, Message>) -> Self {
        let skin = s.skin;
        let direction = s.direction;
        let enabled = s.on_open_change.is_some();
        let open = s.open;

        // ---- the trigger: the chosen label and a chevron, in an outline ----
        let label = s
            .selected
            .map(|i| s.options[i].to_string())
            .or(s.placeholder)
            .unwrap_or_default();
        let for_outline = skin.clone();
        let face = container(
            LogicalRow::new(direction)
                .spacing(skin.gap)
                .align_y(Alignment::Center)
                .push(skin.label_for(label, enabled))
                .push(space().width(Length::Fixed(12.0)))
                .push(if enabled {
                    skin.mark(MarkGlyph::Chevron)
                } else {
                    // **The slash in place of the chevron** (RFC-150): "this opens" is false while the select cannot be
                    // used, so the chevron is laid out, for the room it takes, and not drawn; the slash is drawn where it
                    // was.
                    let hidden =
                        container(skin.mark(MarkGlyph::Chevron)).style(|_| container::Style {
                            text_color: Some(Color::TRANSPARENT),
                            ..container::Style::default()
                        });
                    skin.slashed(hidden.into())
                })
                // The label yields (0.68, finding 5): the chevron keeps its width, the label takes what is left and wraps,
                // and the trigger grows to hold it.
                .first_yields(),
        )
        .padding(skin.padding)
        .style(move |theme: &Theme| container::Style {
            border: outline(for_outline.colors(theme, enabled), 4.0),
            ..container::Style::default()
        });
        // The control's own padding is the sides' only, and the outline sits inside it: the outline's
        // start edge is where every other control's mark starts, in a column of the five.
        let mut trigger = skin
            .control(face)
            .padding(Padding {
                top: 0.0,
                bottom: 0.0,
                ..skin.padding
            })
            .not_allowed_when_disabled();
        if let Some(on_open_change) = &s.on_open_change {
            let publish = Rc::clone(on_open_change);
            trigger = trigger.on_press_with(move || publish(!open));
            if !open {
                let publish = Rc::clone(on_open_change);
                trigger = trigger.answer_keys(move |key, mods| {
                    if mods.is_empty() && matches!(key, Key::Named(Named::ArrowDown)) {
                        KeyAnswer::Publish(publish(true))
                    } else {
                        KeyAnswer::Ignore
                    }
                });
            }
        }
        if let Some(id) = s.id {
            trigger = trigger.id(id);
        }

        // ---- the dropdown, when open ----
        let dropdown = (open && enabled).then(|| {
            let reach = skin.geometry_ring_offset();
            let items = s.options.iter().enumerate().map(|(i, option)| {
                let chosen = s.selected == Some(i);
                let for_tick = skin.clone();
                let tick: Element<'a, Message> = if chosen {
                    container(skin.mark(MarkGlyph::Tick))
                        .style(move |theme: &Theme| container::Style {
                            text_color: Some(for_tick.colors(theme, true).accent),
                            ..container::Style::default()
                        })
                        .into()
                } else {
                    space().into()
                };
                let content = LogicalRow::new(direction)
                    .spacing(skin.gap)
                    .align_y(Alignment::Center)
                    .push(skin.square(1.0, tick))
                    .push(skin.label(option.to_string()));
                // The row is as wide as the card (RFC-162 R-1), and the label stays against the start edge of it.
                let content = StartPinned::new(
                    content,
                    match direction {
                        LayoutDirection::Ltr => Horizontal::Left,
                        LayoutDirection::Rtl => Horizontal::Right,
                    },
                );
                skin.control(content)
                    .on_press((s.on_select)(option.clone()))
                    .into()
            });
            let items: Vec<Element<'a, Message>> = items.collect();
            let card: Element<'a, Message> = container(
                // `spacing` puts the scrollbar **beside** the items when the list overflows (iced draws it over them otherwise, over
                // the end side of an item's ring); a list that fits is laid out as before.
                scrollable(container(WholeRows::new(items)).padding(reach))
                    .spacing(0)
                    .style(scrollbar_style),
            )
            .style(dropdown_card)
            .into();
            card
        });

        let anchored = MenuAnchor::new(
            trigger,
            dropdown,
            direction == LayoutDirection::Rtl,
            skin.geometry_ring_offset(),
        );
        let close = s.on_open_change.as_ref().map(|f| f(false));
        OnEscape::maybe(anchored, close.filter(|_| open)).into()
    }
}

impl Skin {
    /// How far outside a control its ring is drawn.
    fn geometry_ring_offset(&self) -> f32 {
        self.geometry.ring_offset
    }
}
