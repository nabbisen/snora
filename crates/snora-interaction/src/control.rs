//! [`Control`]: `button`'s behaviour, plus focus.
//!
//! Its rules are on the public page of [`Control`], which docs.rs renders; this module is private.

use iced::border::Border;
use iced::keyboard;
use iced::mouse;
use iced::touch;
use iced::window;
use iced::{
    Background, Color, Element, Event, Length, Padding, Pixels, Point, Rectangle, Shadow, Size,
    Theme, Vector,
};
use iced_core::layout::{self, Layout};
// `Renderer` is the trait that owns `fill_quad`; `text::Renderer` the
// one that owns `default_size`. Both are imported anonymously — they
// are needed in scope, not by name.
use iced_core::Renderer as _;
use iced_core::renderer::{self, Quad};
use iced_core::text::Renderer as _;
use iced_core::widget::Operation;
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Tree, tree};
use iced_core::{Clipboard, Shell, Widget, overlay, widget::Id};

use iced::widget::button;

use crate::slash_face::SlashFace;
use crate::tag::{Role, Tag, TagReport};

/// WCAG 2.5.8's minimum pointer target, in logical pixels.
///
/// Runtime rather than test-only: RFC-115's rule has to hold at layout
/// time, not only in a suite.
///
/// **Not pinned by `scripts/check-wcag-floors.sh`** — an earlier version
/// of this comment said it was, and it was not. That script pins
/// `AA_TEXT`, `NON_TEXT_MIN`, `FOCUS_MIN` and `TEXT_SIZE_MIN` only, and
/// this number has copies it does not see (the toast's
/// `CLOSE_TARGET_MIN`, and the test mirrors).
pub(crate) const MIN_TARGET: f32 = 24.0;

/// RFC-115's multiplier, at the position its Unit 0 measured as free:
/// at the default text size of 16px, `1.5 x 16 = 24`, which is exactly
/// what every target already measured, so the rule changes nothing for
/// an application that changes nothing.
///
/// A control's target is **the largest of three things**: 24 px, this
/// factor times the text it carries, and the minimum-target token the
/// design-path wrappers pass in through [`Control::min_target`]
/// (`Tokens::targets.min`). The unstyled path has no token, and passes
/// none.
pub(crate) const TARGET_PER_TEXT: f32 = 1.5;

/// The pointer target a control must reach, in both directions: **the largest of 24 px, 1.5 times
/// the text it carries, and the minimum-target token** (`0` where there is none).
///
/// The one place the rule is written: [`Control`] reads it for its own box, and [`MinTarget`](crate::MinTarget)
/// reads it for a pointer target that is not a focus target (a radio option), so the two cannot drift apart.
///
/// **Public so that a widget which needs a control's one-line height reads the one function, not a copy** (the removable chip's
/// corner radius, 0.68); like `MinTarget` and `YieldingRow` it is for snora's own crates, not for applications.
pub fn target_floor(text: Pixels, min_target: f32) -> f32 {
    MIN_TARGET.max(TARGET_PER_TEXT * text.0).max(min_target)
}

/// The pressed ring's width (RFC-151, "The ring's place").
const PRESSED_RING_WIDTH: f32 = 2.0;

/// Where the pressed ring sits: this far inside the control's edge, where the padding allows it.
const PRESSED_RING_INSET: f32 = 3.0;

/// …and this far inside where the padding is under [`PRESSED_RING_ROOM`] on any side.
const PRESSED_RING_INSET_TIGHT: f32 = 1.0;

/// The padding a ring at [`PRESSED_RING_INSET`] needs on every side: the ring and its inset are 5 px, and the padding of the
/// buttons (5 px) is the one that has just that room. The owner's ruling (2026-12-23) puts the line at 4.5.
const PRESSED_RING_ROOM: f32 = 4.5;

/// **The ring's corner radius for a style corner `corner` at `inset`:** the style's radius less the inset, never under 0 (RFC-151,
/// "The ring's place"), **except that a result over 0 and up to half the ring's width (1 px) is drawn as 0 or as just over 1 px,
/// whichever is nearer.** `iced_tiny_skia` draws a border whose radius is above 0 and not above half its width by a second path
/// (a pixmap of the quad's size in logical pixels, drawn up scaled): at scale 2 a 2 px ring came out 4 px wide and at scale 4 8
/// px, a blot, on the stock themes' checkbox (radius 4 at inset 3 is 1). The corner moves by at most half a pixel, where the
/// ring is 2 px wide and a corner that small cannot be told from a square one or from one of 1 px.
fn ring_corner(corner: f32, inset: f32) -> f32 {
    let less = (corner - inset).max(0.0);
    if less > 0.0 && less <= PRESSED_RING_WIDTH / 2.0 {
        if less < PRESSED_RING_WIDTH / 4.0 {
            0.0
        } else {
            PRESSED_RING_WIDTH / 2.0 + 0.001
        }
    } else {
        less
    }
}

/// How the control's fill is styled.
///
/// Deliberately `button::Status`, not a status of its own: it makes
/// `control` drop-in for `button` on the styling side, so the
/// sidebar's existing `sidebar_button_style` is reused unchanged. A
/// `Focused` variant would have been a new enum for every caller to
/// match on, and the ring is drawn separately anyway.
///
/// **Not for applications:** public because `snora::control` names it.
pub type StyleFn<'a> = Box<dyn Fn(&Theme, button::Status) -> button::Style + 'a>;

/// The focus ring's own appearance.
///
/// **Not for applications:** public because `snora` (`snora::control` and the toast) and `snora-widgets` pass it to
/// [`Control`].
pub struct Ring<'a> {
    /// Color, given the theme. The caller supplies it because only the
    /// caller knows what the ring will sit on — the rail, or the active
    /// item's own highlight.
    pub color: Box<dyn Fn(&Theme) -> Color + 'a>,
    /// The ring's stroke width, in logical pixels. `0` draws no ring.
    pub width: f32,
    /// How far outside the control's bounds the ring is drawn.
    pub offset: f32,
}

/// What a press publishes — the message itself, or a way to make it.
///
/// As `button`'s own: `on_press_with` builds the message **only when
/// pressed**, which matters when making it is not free (an allocation, a
/// clone of something large) and the control is drawn and hovered far
/// more often than it is pressed.
enum OnPress<'a, Message> {
    Direct(Message),
    Closure(Box<dyn Fn() -> Message + 'a>),
    /// A control that is a focus stop and publishes nothing when pressed
    /// ([`Control::focus_only`]).
    Nothing,
}

impl<Message: Clone> OnPress<'_, Message> {
    fn get(&self) -> Option<Message> {
        match self {
            OnPress::Direct(message) => Some(message.clone()),
            OnPress::Closure(f) => Some(f()),
            OnPress::Nothing => None,
        }
    }
}

/// What a key means to a control that has focus (RFC-134, RFC-146): the key and the modifiers held, and
/// the control's answer.
type KeyFn<'a, Message> =
    Box<dyn Fn(&keyboard::Key, keyboard::Modifiers) -> KeyAnswer<Message> + 'a>;

/// A focused control's answer to a key other than Enter and Space ([`Control::answer_keys`]). Every key's fate is
/// one of the three, written in one place (RFC-146 Unit 1).
///
/// The names follow iced's `event::Status`: a key a control answers with `Publish` or `Capture` is **captured**, so
/// no scrolling sheet scrolls on it and an application's `keyboard::listen()` never hears it; a key it answers
/// with `Ignore` is left **ignored**, for whoever else wants it.
///
/// **Not for applications:** public because `snora-widgets`' form controls answer keys with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyAnswer<Message> {
    /// The key is the control's and makes this message: it is published, and the key captured. An arrow that moves
    /// a radio group or a slider.
    Publish(Message),
    /// The key is the control's, and **it has nothing to send**: the key is captured, and nothing is published. An
    /// arrow with nowhere to go: a slider at its end, a radio group whose only option is already selected. Without
    /// it the key would mean "move" in one state and run the application's shortcut in another.
    Capture,
    /// The key is not the control's: it is left to the page and the application, as if the control had no
    /// handler. A chord, or a key the control does not use.
    Ignore,
}

/// What a press leaves for the tracker (RFC-120): shared with [`crate::Inert`],
/// which reads and clears it through `operation::custom`.
#[derive(Debug, Default)]
pub(crate) struct PressMark {
    /// The control published its message since the tracker last looked.
    pub(crate) acted: bool,
    /// What the control says its press does to the focus targets around it.
    pub(crate) effect: PressEffect,
    /// A press of this control is waiting for the application's rebuild (RFC-137, B-1): set by the
    /// tracker at the press, read and cleared by it at the rebuild. It lives in the control's own
    /// state, so it goes **wherever iced carries that state**: a target that has focus **and** this
    /// flag holds the focus the pressed control had, whatever the targets before it did meanwhile.
    pub(crate) pending: bool,
    /// The control had focus when its layer was covered: set by [`crate::Inert`] on the way in, read and cleared by it on the
    /// way out. **For any control** (RFC-157 A-6); before, only for one that keeps its place ([`ItemPlace::keep`](crate::ItemPlace::keep)) was flagged. In the
    /// control's own state for the reason `pending` is.
    pub(crate) parked: bool,
    /// The control is **disabled** now, as of the last pass over it (RFC-157): a disabled control reports this mark, with no focus
    /// target before it, so that the tracker can tell a pressed control that is still there, disabled, from one that went away.
    pub(crate) disabled: bool,
    /// The control was **disabled while a press of it was waiting for the rebuild** (RFC-157 A-1). Set by `diff`, read and cleared by
    /// the tracker: it stays set if the control is enabled again before the tracker looks.
    pub(crate) went_disabled: bool,
    /// The focus this control loses in the operation that is running is on its way back (set by the tracker's
    /// [`crate::inert::Unfocus`] as it reports, read and cleared by the control in the same operation): the held key
    /// press (RFC-151 Unit 2) stays. Every other operation leaves it `false`, and focus lost is the press ended.
    pub(crate) keeps_hold: bool,
}

/// A control **let go of focus by itself** (it was disabled while it had it), and has not had focus since (RFC-157 A-5). Reported to an
/// operation with the control's id, so that [`crate::follow`] does not take the id's choice back to it when it is enabled again: the id
/// was chosen while the control was focused, and the reader's place has moved on (Tab carries on from it, and focus is not given back).
#[derive(Debug)]
pub(crate) struct LetGo;

/// What a control declares about its own press, for the tracker (RFC-120, RFC-137).
///
/// **One or the other, never both:** a control that goes away cannot also keep focus, and a
/// control that keeps it removes no span of its own. The type is how that is said.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PressEffect {
    /// Targets that go with the control, before it and after it
    /// ([`Control::removes`]). `(0, 0)` is "only this one", and is the undeclared default.
    Removes(usize, usize),
    /// The control stays, and focus stays on it whatever else the press adds or removes
    /// ([`Control::keeps_focus`]); it is found again by its `Id`.
    KeepsFocus,
    /// The control stays **where it is in the widget tree**, and focus stays on it ([`ItemPlace::keep`](crate::ItemPlace::keep));
    /// it is found again by its own state and what its bar's items are called, not by an `Id` or a
    /// count.
    KeepsPlace(Place),
}

impl Default for PressEffect {
    fn default() -> Self {
        Self::Removes(0, 0)
    }
}

/// Which item of its bar a control is, by what the items are called (hashed).
///
/// **What the item is called, where it is, and what comes before it and what comes after it** (each in order): which says the same
/// as "what all the other items are called, in order", and can be made for every item of a bar in one pass ([`Places`](crate::Places),
/// RFC-157 R-3). The one way to make a `Place` for one item, [`Place::of`], is the same computation, so the two cannot differ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Place {
    /// What the item is called.
    pub(crate) name: u64,
    /// Where it is among the bar's items.
    pub(crate) index: usize,
    /// What the items **before** it are called, in order.
    pub(crate) before: u64,
    /// What the items **after** it are called, in order (read from the end).
    pub(crate) after: u64,
}

/// One step of the chain a run of names is hashed in: the hash of the run so far, then one more name. The hash of a string ends
/// itself, so a run that is longer or shorter cannot read the same. `DefaultHasher::new()` is not randomly keyed.
pub(crate) fn chain(so_far: u64, name: &str) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    so_far.hash(&mut hasher);
    name.hash(&mut hasher);
    hasher.finish()
}

/// What an item is called, as its own hash. `None` is no item (a `bar` too short for its `index`): it has a name of its own.
pub(crate) fn name_hash(name: Option<&str>) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    name.hash(&mut hasher);
    hasher.finish()
}

impl Place {
    /// The item at `index` of a bar whose items are called `bar`. **Linear in the bar, so linear per item and quadratic per bar:**
    /// [`Places`](crate::Places) makes every item's place in one pass, and is what snora's own bars use.
    pub(crate) fn of(bar: &[impl AsRef<str>], index: usize) -> Self {
        let before = bar
            .iter()
            .take(index)
            .fold(0, |so_far, item| chain(so_far, item.as_ref()));
        let after = bar
            .iter()
            .skip(index + 1)
            .rev()
            .fold(0, |so_far, item| chain(so_far, item.as_ref()));
        Self {
            name: name_hash(bar.get(index).map(AsRef::as_ref)),
            index,
            before,
            after,
        }
    }

    /// Is the control that now holds this item's state, saying `now`, still this item? It is if it
    /// has the same name, or if it is at the same place and every other item is named as before: the
    /// item alone was renamed. Otherwise the bar was reshaped and it cannot be told.
    pub(crate) fn is_still(self, now: Self) -> bool {
        now.name == self.name
            || (now.index == self.index && now.before == self.before && now.after == self.after)
    }
}

/// Declares that `control` keeps focus after what it does, **for a control whose place does not
/// move**: an item of snora's own tab bar or side bar, or a header menu's title. **Not for
/// applications**, whose own navigation declares [`Control::keeps_focus`].
///
/// `bar` is what every item of the control's bar shows, in order, and `index` is this control's
/// place in it. After a press from the keyboard, and when a menu or a modal it led to closes, focus
/// is on the control that now holds this one's state, however many controls the page added or
/// removed meanwhile, **if that control is still this item:** it shows the same name, or it is at
/// the same place and every other item shows what it did. Otherwise (the bar or the header is gone,
/// an item was put in or taken out before it, the bar was reshaped) nothing is focused: a state
/// slot is a position, so the names are what tell one item from the next.
///
/// A function and not a method, and in no re-export of `snora`: an item that moves, which an
/// application's own control may, would lose its focus whenever it did.
///
/// **Deprecated since 0.75.0, and still slow:** it names every other item of `bar` for each control it is given, so a bar of n
/// items names its items n times n (10x the items took 68x the time, RFC-157 F-2). It gives **the same place** as the new way, and
/// its signature and result do not change until it is removed in 0.78.0. Use [`Places`](crate::Places): `Places::new(&names)` names
/// the bar's items once, and each item takes its own place from it with [`ItemPlace::keep`](crate::ItemPlace::keep). Nothing in
/// snora calls this function.
#[deprecated(
    since = "0.75.0",
    note = "names every other item of the bar for each control, so n items cost n times n; use `Places::new(&names)` once per bar and `ItemPlace::keep(control)` for each item. Removed in 0.78.0."
)]
pub fn keeps_place<'a, Message>(
    mut control: Control<'a, Message>,
    bar: &[impl AsRef<str>],
    index: usize,
) -> Control<'a, Message> {
    control.effect = PressEffect::KeepsPlace(Place::of(bar, index));
    control
}

impl<Message> Control<'_, Message> {
    /// The control keeps its place, and is found again by `place` ([`crate::ItemPlace::keep`]).
    pub(crate) fn keeping_place(mut self, place: Place) -> Self {
        self.effect = PressEffect::KeepsPlace(place);
        self
    }

    /// What the control says its press does to the focus targets around it (for tests).
    #[cfg(test)]
    pub(crate) fn press_effect(&self) -> PressEffect {
        self.effect
    }
}

/// Declares that **the debug warning about a missing id never names `control`**, for one of snora's own
/// that an application cannot give an id (RFC-149): the warning asks for an id, and a control with no
/// way to take one makes the ask impossible. **It changes nothing else:** the control is followed,
/// and focus after it is pressed goes, exactly as before. For an item that also keeps its place, use
/// [`ItemPlace::keep`](crate::ItemPlace::keep), which implies this.
///
/// **Not for applications**, and in no re-export of `snora`: an application's control takes
/// [`Control::id`], which is the fix the warning names.
///
/// **Use it only where the control cannot be given an id, and say why.** Each use is a limit left open, not a limit
/// closed: the control is not followed by an id, so rows arriving above it can leave focus on another one. Today:
///
/// - **a breadcrumb's crumbs:** a press removes the crumbs after it, and a control that goes away cannot also keep its
///   place ([`ItemPlace::keep`](crate::ItemPlace::keep)); crumbs change on a press, not under the reader;
/// - **a notice's action and dismiss:** snora holds no identity for a notice to derive one from;
/// - **a menu's items** (they live in an overlay the follow does not reach) **and a `render_menu` trigger** with no title
///   list to be found by.
///
/// A toast's close mark is not here: it has an id made from the toast's own. A control that can be given an id is given
/// one, and does not come here to be quiet.
pub fn unwarned<'a, Message>(mut control: Control<'a, Message>) -> Control<'a, Message> {
    control.unwarned = true;
    control
}

/// The key that set a held key press (RFC-151 Unit 2), and how its release is told from another key's.
///
/// **The release is the key's own, not "a key's".** A press by Space is ended by Space's release; Enter's release, a
/// Shift's, or a Tab's, leaves it. The physical key identifies it when both events carry a code, because the logical
/// `key` can change between down and up (a layout group or a modifier changing what the key reads as); when either has
/// no code (`Physical::Unidentified`), the logical key does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HeldKey {
    physical: keyboard::key::Physical,
    key: keyboard::Key,
}

impl HeldKey {
    fn of(key: &keyboard::Key, physical: &keyboard::key::Physical) -> Self {
        Self {
            physical: *physical,
            key: key.clone(),
        }
    }

    /// Whether a release of `key` (at `physical`) is this key's.
    fn is_released_by(&self, key: &keyboard::Key, physical: &keyboard::key::Physical) -> bool {
        match (&self.physical, physical) {
            (keyboard::key::Physical::Code(a), keyboard::key::Physical::Code(b)) => a == b,
            _ => &self.key == key,
        }
    }
}

#[derive(Debug, Default)]
pub(crate) struct State {
    is_pressed: bool,
    /// **The key press that is held** (RFC-151 Unit 2): set by the key-down that publishes (Enter or Space, no
    /// Ctrl, Alt or logo key, not a repeat, focused, enabled), and **cleared**, never only hidden, by the release of
    /// that key, by the control losing focus (an operation too), by the window's `Unfocused`, by the control being
    /// disabled at the rebuild, by a pointer press elsewhere, and by a layer covering the control. While it is set the
    /// status is `Pressed`, wherever the cursor is.
    held: Option<HeldKey>,
    is_focused: bool,
    /// Set when the control publishes its message; read and cleared by
    /// [`crate::Inert`]'s tracker through `operation.custom` (RFC-120).
    mark: PressMark,
    /// The control let go of focus by itself, and has not had it since (RFC-157 A-5): see [`LetGo`].
    let_go: bool,
    /// A debug build has said that this control is laid out with no size (RFC-159 R-3): it says so once.
    #[cfg(debug_assertions)]
    said_no_size: bool,
    /// Its starting point was made because it was disabled **while its layer was covered** with its focus parked (RFC-157 A-6), and it
    /// is still disabled: enabling it again takes the starting point back, since then the cover gives focus back instead.
    cover_start: bool,
    /// Tab's starting point (RFC-121 R-2): set by a click on this control,
    /// cleared by a press anywhere else. It is not focus, and draws nothing.
    start: crate::sequence::Start,
    /// Tells this state from one that had its address before it (RFC-147).
    serial: crate::into_view::Serial,
}

impl Focusable for State {
    fn is_focused(&self) -> bool {
        self.is_focused
    }

    fn focus(&mut self) {
        self.is_focused = true;
        self.let_go = false;
    }

    fn unfocus(&mut self) {
        self.is_focused = false;
    }
}

/// A focusable, key-activatable control: `button` plus focus.
///
/// What it adds to iced's `button`, and nothing else:
///
/// - **`operate` registers it as a focus target** (`Focusable`), so
///   `focus_next` / `focus_previous` can land on it;
/// - **Enter and Space press it** while focused, publishing **the same
///   message a click publishes** — a control with two ways in and two
///   messages out would let an application handle one and not the
///   other, with nothing to say so — **once per press**: a held key's
///   auto-repeat presses nothing. **With Ctrl, Alt or the logo key held
///   it is a chord and not a press** (Shift does not count), and the
///   control does not capture it either, so it reaches the application's
///   shortcuts (RFC-130; the predicate is `press::is_press`, read by
///   this widget and by `Inert`'s removal observer);
/// - **a click presses it and does not focus it** (RFC-121). Focus moves
///   only by the keyboard (Tab, through `snora::keyboard::traverse`) or by
///   the application, so a ring means the keyboard is there, and no key
///   answers for a control the reader only clicked. A press anywhere else
///   takes focus away from a focused control, so at most one holds it;
/// - **a focus ring** is drawn while it is focused;
/// - **it tells the runtime when its look changes** — `button`'s own
///   mechanism, recorded status compared on each event — so a hover
///   color appears when the pointer arrives and not when something
///   else next redraws the window;
/// - **a control with no handler is disabled, and is not a focus
///   target**: reaching a control that does nothing is the confusion
///   the owner's rule forbids;
/// - **it is at least `max(24, 1.5 x its text, the minimum-target
///   token)`** in both directions, with its content centred in whatever
///   the floor adds (RFC-115's amendment): see [`Control::min_target`] and
///   [`Control::text_size`].
///
/// Everything else — padding, size, the style closure, `clip`,
/// `on_press_with` and `on_press_maybe` — is as on `button`.
///
/// **Not for applications:** public because `snora` and `snora-widgets` build their controls on it; an application's
/// control is `snora::control`.
pub struct Control<'a, Message> {
    content: Element<'a, Message>,
    /// `None` is a **disabled** control: it ignores the pointer and the
    /// keyboard, draws as `Status::Disabled`, and is not a focus target.
    on_press: Option<OnPress<'a, Message>>,
    /// What the control last drew as, recorded when a frame is about to
    /// be drawn and compared against on every other event. This is
    /// `button`'s own mechanism: it is how a widget knows its look has
    /// changed and the runtime must be told.
    status: Option<button::Status>,
    /// Whether content is drawn within this control's own bounds.
    clip: bool,
    id: Id,
    /// The application chose [`id`](Self::id) (`id` or `keeps_focus`): it is the same control's on
    /// every build. Without one, the id is made afresh each time the control is built (RFC-149).
    named: bool,
    /// snora's own, and nothing an application can name: the debug warning never asks for an id
    /// ([`unwarned`]).
    unwarned: bool,
    width: Length,
    height: Length,
    padding: Padding,
    style: StyleFn<'a>,
    ring: Ring<'a>,
    /// The minimum-target token (`Tokens::targets.min`), when the control
    /// is on the design path. `0` is "none": the unstyled path has no
    /// token, and 24 px and 1.5 x text apply regardless.
    min_target: f32,
    /// The size of the text the control carries, when it knows it (a
    /// design-path control is told its label size). `None` reads the
    /// renderer's default text size, which is what an unstyled `text`
    /// with no size of its own draws at.
    text_size: Option<Pixels>,
    /// What the control declares about its press (RFC-120, RFC-137): how many focus targets go
    /// with it, before it and after it in Tab order (`Removes(0, 0)`, "only this one", when
    /// undeclared), or that focus stays on it.
    effect: PressEffect,
    /// Which control this is, for a shortcut that is a click on it (RFC-116 R-2).
    tag: Option<Tag>,
    /// What a key other than a press means while the control has focus (RFC-134): an arrow on a
    /// radio group or a slider. `None` for every control that only presses.
    keys: Option<KeyFn<'a, Message>>,
    /// The pointer is the "not allowed" one over a control that is disabled (RFC-150 R-9).
    not_allowed: bool,
    /// How the control says it cannot be used: the slash, in its room or across a mark (RFC-151). Applied to the content when
    /// the control becomes an element, when whether it has a handler is known.
    face: Option<SlashFace<'a>>,
}

impl<Message> Control<'_, Message> {
    /// What the control looks like right now, from its state and the
    /// cursor. The same four statuses `button` has.
    fn status_now(
        &self,
        state: &State,
        cursor: mouse::Cursor,
        bounds: Rectangle,
    ) -> button::Status {
        if self.on_press.is_none() {
            button::Status::Disabled
        } else if state.held.is_some() && state.is_focused {
            // A held key press shows as a pointer's does, wherever the cursor is (RFC-151 Unit 2).
            // **`is_focused` here is one of a pair** (K, with O: the `!state.is_focused` clause in `update`). Each is redundant
            // alone, because `operate` also clears the hold on a control that has lost focus; together they are all that stops a
            // control clicked away from, with no tracker around it, from drawing pressed in the frame after the click. Keep both.
            button::Status::Pressed
        } else if cursor.is_over(bounds) {
            if state.is_pressed {
                button::Status::Pressed
            } else {
                button::Status::Hovered
            }
        } else {
            button::Status::Active
        }
    }
}

impl<'a, Message> Control<'a, Message> {
    /// A control around `content`, styled by `style`, with `ring` shown
    /// while it is focused. It has no handler yet, so it starts
    /// **disabled**; give it one with [`Control::on_press`] and friends.
    pub fn new(
        content: impl Into<Element<'a, Message>>,
        style: StyleFn<'a>,
        ring: Ring<'a>,
    ) -> Self {
        Self {
            content: content.into(),
            on_press: None,
            status: None,
            clip: false,
            id: Id::unique(),
            named: false,
            unwarned: false,
            width: Length::Shrink,
            height: Length::Shrink,
            padding: Padding::ZERO,
            style,
            ring,
            min_target: 0.0,
            text_size: None,
            effect: PressEffect::default(),
            tag: None,
            keys: None,
            not_allowed: false,
            face: None,
        }
    }

    /// Say which control this is: the `index`-th control of `role` in its widget
    /// (RFC-116 R-2). A shortcut then finds it by this, and does **exactly what a
    /// click on it does**: its message, focus taken away, and Tab's starting point
    /// set here. A disabled control reports no tag, so it cannot be found, and a
    /// shortcut to it does nothing.
    #[must_use]
    pub fn tag(mut self, role: Role, index: usize) -> Self {
        self.tag = Some(Tag::new(role, index));
        self
    }

    /// Say that pressing this control removes **`before`** focus targets before
    /// it and **`after`** after it, in Tab order, besides itself (RFC-120): a
    /// chip's × takes its label (`removes(1, 0)`); an ancestor crumb takes the
    /// crumbs after it. It is what lets focus go to the neighbour that is
    /// still there (R-1) rather than nowhere, because position and count alone
    /// cannot say which controls went. Undeclared is `(0, 0)`: only this one.
    #[must_use]
    pub fn removes(mut self, before: usize, after: usize) -> Self {
        self.effect = PressEffect::Removes(before, after);
        self
    }

    /// Say that pressing this control **never removes it**, and that after a press **from the
    /// keyboard** focus stays on it, whatever else the press adds or removes (RFC-137): a
    /// disclosure ("Advanced settings"), a tree node, a "show details" row.
    ///
    /// The control is found again by `id`, so `id` must name what the control **is**, not where
    /// it sits (a node's path, not its row number): controls added or removed before it do not
    /// matter. This sets the control's id, so it is [`id`](Self::id) plus the declaration; if
    /// `id` is called after it, that later id is the control's, and the one that is looked for.
    ///
    /// - **Misuse is safe.** If no focus target has the id after the rebuild (the control did go
    ///   away), or more than one has it, nothing is focused. Focus never falls to the neighbour
    ///   that moved into the place.
    /// - **A click is unchanged:** it focuses nothing, and Tab carries on from the clicked
    ///   control (RFC-121).
    /// - **The application's own focus wins:** a focus task in the same update, or a click into a
    ///   text input, is not overridden.
    /// - **It replaces [`removes`](Self::removes)**, and the last one declared is the one that
    ///   counts: a control either goes or stays.
    /// - A **disabled** control (no handler) registers no focus target, so there is nothing for
    ///   the declaration to act on.
    #[must_use]
    pub fn keeps_focus(mut self, id: Id) -> Self {
        self.id = id;
        self.named = true;
        self.effect = PressEffect::KeepsFocus;
        self
    }

    /// Publish `message` when pressed — by a click, a tap, or Enter or
    /// Space while focused.
    #[must_use]
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(OnPress::Direct(message));
        self
    }

    /// Publish what `message` returns, built **only when pressed**.
    ///
    /// For a message that cannot be cloned up front, or that is not free
    /// to make: the control is drawn and hovered far more often than it
    /// is pressed.
    #[must_use]
    pub fn on_press_with(mut self, message: impl Fn() -> Message + 'a) -> Self {
        self.on_press = Some(OnPress::Closure(Box::new(message)));
        self
    }

    /// Publish `message` when pressed, or — for `None` — **disable the
    /// control**: it ignores the pointer and the keyboard, and is not a
    /// focus target. Reaching a control that does nothing is the
    /// confusion the owner's rule forbids.
    #[must_use]
    pub fn on_press_maybe(mut self, message: Option<Message>) -> Self {
        self.on_press = message.map(OnPress::Direct);
        self
    }

    /// **A focus stop that publishes nothing when pressed**: Tab reaches it, a ring shows, Enter
    /// and Space are the control's own and capture nothing else, and a press on its own surface
    /// publishes nothing. For a control whose messages are made by what it holds or by its keys
    /// ([`Control::answer_keys`]): a radio group, whose options publish their own click and whose
    /// arrows publish the move, and whose Space on the option already selected is not a message
    /// (RFC-134 ruling 3). Without a handler, `on_press_maybe(None)` is still the disabled one.
    ///
    /// **Its pointer is the one its content asks for** (RFC-146): a hand over all of it would say "click" where a click does
    /// nothing. A radio group shows the hand only over an option a click would choose; a slider shows its grab hands.
    #[must_use]
    pub fn focus_only(mut self) -> Self {
        self.on_press = Some(OnPress::Nothing);
        self
    }

    /// **Over this control while it is disabled, the pointer is the "not allowed" one** (`mouse::Interaction::NotAllowed`),
    /// the operating system's own sign at the moment someone tries (RFC-150 R-9). A disabled control is otherwise
    /// as `on_press_maybe(None)` says: no key, no click, no Tab stop. Without this, a disabled control shows no
    /// pointer of its own.
    #[must_use]
    pub fn not_allowed_when_disabled(mut self) -> Self {
        self.not_allowed = true;
        self
    }

    /// **The slash** (RFC-151): the content gets [`SlashFace`]'s room on both sides, in every state, and the slash in it while the
    /// control is disabled; or, if the face says so, the slash across a mark alone. A disabled control with a face **shows the
    /// "not allowed" pointer** (RFC-150 R-9): the pointer is wherever the slash is drawn.
    ///
    /// The face is applied when the control becomes an element, so it does not matter whether the handler is given before or
    /// after.
    #[must_use]
    pub fn face(mut self, face: SlashFace<'a>) -> Self {
        self.face = Some(face);
        self.not_allowed = true;
        self
    }

    /// What a key other than Enter and Space means while this control has focus: the handler is
    /// given the key and the modifiers held, and answers [`KeyAnswer::Publish`] with a message,
    /// [`KeyAnswer::Capture`] for a key that is the control's but has nothing to send, or
    /// [`KeyAnswer::Ignore`] to leave the key to whoever else wants it. A key it publishes or
    /// captures is **captured**, and answered again while it is held (a held arrow keeps moving),
    /// and **it never presses**: no answer here counts as the control being pressed, which is what
    /// the focus rule for a removal reads (RFC-120).
    ///
    /// Used by the radio group, the slider and the select (RFC-134, RFC-146). A disabled control
    /// answers no key. This is the one key handler a control has: it is not offered through
    /// `snora`'s own `Control`, which keeps Enter and Space only (RFC-134 ruling 1).
    #[must_use]
    pub fn answer_keys(
        mut self,
        handler: impl Fn(&keyboard::Key, keyboard::Modifiers) -> KeyAnswer<Message> + 'a,
    ) -> Self {
        self.keys = Some(Box::new(handler));
        self
    }

    /// The control's `widget::Id`, chosen by the caller instead of made when it is built
    /// (RFC-127), so that iced's `focus(id)` can reach it. Without one it keeps the unique
    /// id it was made with.
    ///
    /// **Give it an id that stays the same, and focus stays on it when rows arrive** (RFC-149):
    /// name the row (its own key), not its place. An id made anew on every `view` counts as none,
    /// and so does a missing one.
    #[must_use]
    pub fn id(mut self, id: Id) -> Self {
        self.id = id;
        self.named = true;
        self
    }

    /// Draw the content within this control's own bounds, so content
    /// wider than the control is cut off at its edge rather than running
    /// on past it. As `button`'s own.
    // Public since RFC-122: `snora::control` is the dependent that needed it
    // (its builder is `button`'s, and `button` has `clip`).
    #[must_use]
    pub fn clip(mut self, clip: bool) -> Self {
        self.clip = clip;
        self
    }

    /// Padding between the control's bounds and its content.
    ///
    /// **The padding decides where the pressed ring sits** (from 0.75). While the control is pressed, by the pointer, a finger
    /// or a key, it draws a ring 2 px wide in the label's color: **3 px inside the control's bounds, or 1 px inside where this
    /// padding is under 4.5 px on any side** (the smallest of the four decides, so a ring never lands on the label). The rule
    /// reads this padding, not the gap to the content, which depends on the label and would move the ring with the words. A
    /// control of your own built from `Control` follows the same rule: give it the padding it needs, and the ring takes care of
    /// itself. A [`focus_only`](Self::focus_only) control and a disabled one draw none.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// How far inside the control's bounds the pressed ring is drawn: see [`padding`](Self::padding).
    fn pressed_ring_inset(&self) -> f32 {
        let p = self.padding;
        if p.top.min(p.right).min(p.bottom).min(p.left) < PRESSED_RING_ROOM {
            PRESSED_RING_INSET_TIGHT
        } else {
            PRESSED_RING_INSET
        }
    }

    /// The control's width.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// The control's height.
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// The minimum-target token (`Tokens::targets.min`): the control's
    /// target, in both dimensions, is never smaller than this.
    ///
    /// It **adds to** the other two inputs rather than replacing them:
    /// the target is `max(24, 1.5 x text, this)`. A value under 24
    /// therefore changes nothing, which is deliberate: WCAG 2.5.8's own
    /// 24 px is not something a token can take a target under.
    #[must_use]
    pub fn min_target(mut self, min: f32) -> Self {
        self.min_target = min;
        self
    }

    /// The size of the text this control carries, which RFC-115's
    /// `1.5 x text` is measured against.
    ///
    /// Left unset, the control reads the renderer's default text size.
    /// That is right for content with no size of its own, and wrong for
    /// a label drawn at a token's size: a design-path wrapper that sets
    /// the label's size says so here, so the target follows the text
    /// that is actually on it.
    #[must_use]
    pub fn text_size(mut self, size: impl Into<Pixels>) -> Self {
        self.text_size = Some(size.into());
        self
    }
}

/// **A debug build says that something that takes focus is laid out with no size** (RFC-159 R-3), where `what` is how to call it ("control
/// that says Save"). A release build says nothing. The caller says it once per widget, from `update`, never from a trial layout.
///
/// **Not for applications:** public because `snora-widgets`' text input, which is not a [`Control`], says it in the same words.
pub fn say_no_size(what: &str, bounds: Rectangle) {
    #[cfg(debug_assertions)]
    crate::follow::warn::say(&crate::follow::warn::no_size(what, bounds));
    // A release build compiles no warning.
    #[cfg(not(debug_assertions))]
    let _ = (what, bounds);
}

impl<Message> Control<'_, Message> {
    /// What to call this control in a message to the developer: its id when the application gave one, else its words.
    #[cfg(debug_assertions)]
    fn name_for_warning(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
    ) -> String {
        if self.named {
            return format!("with the id {:?}", self.id);
        }
        struct Words(String);
        impl Operation for Words {
            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
                operate(self);
            }
            fn text(&mut self, _id: Option<&Id>, _bounds: Rectangle, text: &str) {
                self.0.push_str(text);
                self.0.push(' ');
            }
        }
        let mut words = Words(String::new());
        self.content.as_widget_mut().operate(
            &mut tree.children[0],
            layout.children().next().expect("the control has content"),
            renderer,
            &mut words,
        );
        let words = words.0.trim().to_owned();
        if words.is_empty() {
            "with no words and no id".to_owned()
        } else {
            format!("that says \"{words}\"")
        }
    }
}

/// Laid out with no width or no height (RFC-159 R-3): under a pixel is none.
///
/// **Not for applications:** public because `snora-widgets`' text input, the one focus target that is not a [`Control`], holds the
/// same rule, and the two cannot differ.
///
/// **One pixel is the bound** (the review of RFC-159 Unit 0): a control that is a sliver of 1 to 2 px is still a target, as it was; a
/// pixel is the least that can be pressed. The rule is the control's own size after layout, never the room it was offered: a control
/// scrolled out of view has its size, and is none of this.
pub fn has_no_size(bounds: Rectangle) -> bool {
    bounds.width < 1.0 || bounds.height < 1.0
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Control<'_, Message>
where
    Message: Clone,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
        // **A control that is disabled lets go of focus, and is no longer held down, at the rebuild that disables it** (RFC-157 R-1).
        // iced calls this at every rebuild, so the outcome does not wait for an event or for an operation to come. **Having had
        // focus, it is where Tab carries on from** (Q-3), as a clicked control is.
        if self.on_press.is_none() {
            let state = tree.state.downcast_mut::<State>();
            if state.is_focused {
                state.start.set();
                state.let_go = true;
            }
            state.is_focused = false;
            state.is_pressed = false;
            // **And no key is held on it** (RFC-151 Unit 2): the held key press is let go in this one block, with the focus and
            // the pointer's press. Its state survives the rebuild, and `update` would see it only at the next event, after a
            // frame had drawn it pressed; this is the one place that sees every build.
            state.held = None;
            // A press of it is waiting for the application's rebuild: it is this control that was pressed, and it is still here.
            if state.mark.pending {
                state.mark.went_disabled = true;
            }
        }
    }

    fn size(&self) -> Size<Length> {
        Size {
            width: self.width,
            height: self.height,
        }
    }

    /// `button`'s padded layout, grown to RFC-115's floor, with the content
    /// **centred in the growth**.
    ///
    /// The target is `max(24, 1.5 x text, the token)`. The text size is
    /// the control's own (`text_size`) when it was told one, and
    /// otherwise the renderer's (`text::Renderer::default_size`), which
    /// is the host's `default_text_size` — the one setting RFC-104 made
    /// the chrome follow.
    ///
    /// **The content is laid out at its natural size, and the box grown
    /// around it.** Handing the floor to the content as a minimum (the
    /// obvious way to apply it) stretches the content's own bounds, and
    /// a mark or a label then sits in the corner of its stretched
    /// bounds: a bigger target around a mark that has drifted to one
    /// edge is a defect of its own. Only the growth the *floor* caused
    /// is split, so a control the application made wider with `width`,
    /// whose content is meant to start at the edge (a menu item), keeps
    /// it there.
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let node = layout::padded(limits, self.width, self.height, self.padding, |limits| {
            self.content
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, limits)
        });

        let text: Pixels = self.text_size.unwrap_or_else(|| renderer.default_size());
        let floor = target_floor(text, self.min_target);
        // Built from the bounds: `scripts/check-literal-sizes.sh` reads a
        // zero-argument accessor of the other name as a text size.
        let bounds = node.bounds();
        let natural = Size::new(bounds.width, bounds.height);
        let size =
            limits
                .min_width(floor)
                .min_height(floor)
                .resolve(self.width, self.height, natural);

        let grown = Vector::new(
            (size.width - natural.width).max(0.0) / 2.0,
            (size.height - natural.height).max(0.0) / 2.0,
        );
        if grown == Vector::ZERO {
            return node;
        }

        let child = node.children()[0].clone();
        let at = Point::new(child.bounds().x + grown.x, child.bounds().y + grown.y);
        layout::Node::with_children(size, vec![child.move_to(at)])
    }

    /// Registers as a focus target — **if it can be pressed.**
    ///
    /// The registration is what `button` does not do, and the whole
    /// reason Tab cannot reach a snora control today. A control with no
    /// handler does not register: Tab would land on it and show a ring
    /// around something that does nothing, which is the confusion the
    /// owner's rule forbids.
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        // As `button` does: the control's whole box is reported as a
        // container, which is how a selector or a test finds the region
        // that answers a click. Without it the only container a control's
        // region has is whatever its content happens to be.
        operation.container(None, bounds);
        // **A control laid out with no width or no height is not a target, as a disabled one is not** (RFC-159 R-3): it is not a Tab
        // stop, no shortcut finds it, Enter and Space do nothing. What cannot be seen cannot be pressed.
        let live = self.on_press.is_some() && !has_no_size(bounds);
        let state = tree.state.downcast_mut::<State>();
        if !live && self.on_press.is_some() && state.is_focused {
            // The focus it had goes as a disabled control's goes (RFC-157 R-1): Tab carries on from here. **No `let_go` here** (as there is
            // at the rebuild that disables a control): the application's id is followed by `Inert` at the next walk, and a control with no
            // size registers no focus target, so following drops the id's choice by itself; no test can tell the line from its absence.
            state.start.set();
            state.is_focused = false;
            state.is_pressed = false;
            state.held = None;
        }
        // A disabled control is no focus target and no Tab stop, but it can be Tab's starting point: it then says so, as a place
        // between the targets (RFC-157 Q-3).
        // **A control that had focus when a dialog covered the page, and is disabled while it is covered or as the cover goes, is where
        // Tab carries on from when the cover is gone** (RFC-157 A-6: *Save*, confirmed in a dialog, disabled while it saves). Under
        // the cover it gives none (`Inert` hides it); enabled again under the cover, focus is given back as before, and this is undone.
        match (state.mark.parked, !live) {
            (true, true) if !state.cover_start => {
                state.start.set();
                state.cover_start = true;
            }
            (true, false) if state.cover_start => {
                state.start.clear();
                state.cover_start = false;
            }
            (false, _) => state.cover_start = false,
            _ => {}
        }
        state.start.gap = !live;
        state.mark.disabled = !live;
        if !live {
            operation.custom(Some(&self.id), bounds, &mut state.start);
            // And, to the tracker, what a press of it left (RFC-157 A-1): with no focus target before it.
            operation.custom(Some(&self.id), bounds, &mut state.mark);
            // The tracker's `Unfocus` writes `keeps_hold` into every mark it is shown, and a disabled control has no focus to
            // lose and no key held (RFC-151 Unit 2): nothing is left waiting for a later operation to read it.
            state.mark.keeps_hold = false;
        }
        if live {
            operation.focusable(Some(&self.id), bounds, state);
            // Right after its focus target, so the one who is counting ids can take it back (RFC-157 A-5).
            if state.let_go {
                operation.custom(Some(&self.id), bounds, &mut LetGo);
            }
            // Whether the operation left this control without focus: read now, the operation is what decided.
            let lost_focus = !state.is_focused;
            // Which state this is, and how far past the bounds a scroll into view has to reach
            // (RFC-147).
            let mut report = crate::into_view::FocusReport {
                reach: if self.ring.width > 0.0 {
                    self.ring.offset
                } else {
                    0.0
                },
                serial: state.serial,
                named: self.named,
                chrome: self.unwarned || matches!(self.effect, PressEffect::KeepsPlace(_)),
            };
            operation.custom(Some(&self.id), bounds, &mut report);
            // Tab's starting point, for `sequential_focus`, keyed by the
            // same id so a hidden focus target takes no part.
            operation.custom(Some(&self.id), bounds, &mut state.start);
            // What the tracker needs to act after a press (RFC-120): whether
            // this control was just pressed, and how many targets go with it.
            state.mark.effect = self.effect;
            operation.custom(Some(&self.id), bounds, &mut state.mark);
            // **Focus taken away by an operation ends the held key press** (RFC-151 Unit 2): Tab, a focus task, the
            // cover's park and the tracker's `Unfocus` all come through here, and none of them raises an event for
            // `update` to see. It is cleared, not hidden: a control focused again later is not still pressed. The
            // one exception is the tracker taking focus off a control to give it straight back (`keeps_hold`); a
            // control left holding it that does not get focus back is cleared by the next operation over it.
            let keeps_hold = std::mem::take(&mut state.mark.keeps_hold);
            if lost_focus && !keeps_hold {
                state.held = None;
            }
            // Who this is, and (if a shortcut asks) make it Tab's starting point.
            if let Some(tag) = self.tag {
                let mut report = TagReport {
                    tag,
                    start_here: false,
                };
                operation.custom(Some(&self.id), bounds, &mut report);
                if report.start_here {
                    state.start.set();
                }
            }
        }

        operation.traverse(&mut |operation| {
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout.children().next().expect("the control has content"),
                renderer,
                operation,
            );
        });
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
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout.children().next().expect("the control has content"),
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );

        let bounds = layout.bounds();
        let enabled = self.on_press.is_some() && !has_no_size(bounds);
        let is_press = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. })
        );

        // **A debug build says, once per control, that it is laid out with no size** (RFC-159 R-3): it cannot be seen, so it takes
        // no focus and does nothing. Said where the layout is the final one (`update` is never given a trial layout), and at a redraw,
        // the frame that is about to be drawn.
        #[cfg(debug_assertions)]
        if self.on_press.is_some()
            && !enabled
            && matches!(
                event,
                Event::Window(iced_core::window::Event::RedrawRequested(_))
            )
            && !tree.state.downcast_ref::<State>().said_no_size
        {
            tree.state.downcast_mut::<State>().said_no_size = true;
            let name = self.name_for_warning(tree, layout, renderer);
            say_no_size(&format!("control {name}"), bounds);
        }

        {
            let state = tree.state.downcast_mut::<State>();

            // **A press anywhere else takes focus away from this
            // control.** Unit 0 lacked this: a press focused the control
            // it hit and nothing unfocused the one it had left, so
            // clicking A then B left both focused. `Focusable` assumes
            // one at a time, and the focus operations enforce it — but a
            // click is not an operation. `text_input` does the same.
            //
            // **Before the captured-event return below, on purpose.**
            // Every child of a row gets every event, in order: when the
            // press lands on B, B captures it, and A — earlier or later
            // in the row — must still let go.
            if is_press && state.is_focused && !cursor.is_over(bounds) {
                state.is_focused = false;
                shell.request_redraw();
            }
            // A press anywhere else clears Tab's starting point too: Tab
            // then starts from the top (or from the control that was hit).
            if is_press && !cursor.is_over(bounds) {
                state.start.clear();
            }

            // **The held key press ends with its key's release** (RFC-151 Unit 2), and another key's release
            // leaves it. Before the captured-event return below, on purpose: another widget may have captured
            // the release, and the press would stick.
            if let Event::Keyboard(keyboard::Event::KeyReleased {
                key, physical_key, ..
            }) = event
                && state
                    .held
                    .as_ref()
                    .is_some_and(|held| held.is_released_by(key, physical_key))
            {
                state.held = None;
                shell.request_redraw();
            }

            // **The other ways it ends** (RFC-151 Unit 2), all read before the captured-event return: the control
            // is not focused any more, which is also how **a pointer press elsewhere** and **being disabled** end it,
            // each let go of focus just above; or the window lost focus, and a key released while it was not ours
            // never arrives. (An operation that took focus away ends it in `operate`, where it is seen.)
            // **`!state.is_focused` is one of a pair** (O, with K: the `is_focused` in `status_now`). Each is redundant alone
            // (`operate` clears too); together they stop a bare control that was clicked away from from drawing pressed.
            if state.held.is_some()
                && (!state.is_focused || matches!(event, Event::Window(window::Event::Unfocused)))
            {
                state.held = None;
                shell.request_redraw();
            }
        }

        if shell.is_event_captured() {
            return;
        }

        match event {
            // Pointer and touch, as `button`.
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                if enabled && cursor.is_over(bounds) {
                    let state = tree.state.downcast_mut::<State>();
                    state.is_pressed = true;
                    // Tab, if the user reaches for it next, carries on from
                    // here (RFC-121 R-2): a starting point, not focus.
                    state.start.set();
                    // **A click presses and does not focus** (RFC-121).
                    // 0.55.0 focused here, "so that a pointer user who
                    // then reaches for the keyboard carries on from where
                    // they were" — and so drew a ring after every click in
                    // every application, and let Space or Enter press the
                    // control again. A pointer user's keyboard starting
                    // point is the application's to give with a focus
                    // task, as for a `text_input`.
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. }) => {
                if let Some(on_press) = &self.on_press {
                    let state = tree.state.downcast_mut::<State>();
                    if state.is_pressed {
                        state.is_pressed = false;
                        if cursor.is_over(bounds)
                            && let Some(message) = on_press.get()
                        {
                            shell.publish(message);
                            state.mark.acted = true;
                        }
                        shell.capture_event();
                    }
                }
            }
            Event::Touch(touch::Event::FingerLost { .. }) => {
                tree.state.downcast_mut::<State>().is_pressed = false;
            }
            // Enter or Space while focused emits **the same message a
            // click emits**. Not a second message: a control with two
            // ways in and two messages out would let an application
            // handle one and not the other, and nothing would say so.
            Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                physical_key,
                repeat,
                modifiers,
                ..
            }) => {
                let state = tree.state.downcast_mut::<State>();
                // **Enter or Space with no Ctrl, Alt or logo key** (RFC-130): a chord is not a
                // press, and is not captured, so it reaches the router and the application.
                let activates = crate::press::is_press(key, *modifiers);
                if let Some(on_press) = &self.on_press
                    && enabled
                    && state.is_focused
                    && activates
                {
                    // **Once per press** (RFC-121). A held key reports
                    // `repeat: true`, and a pointer press never repeats:
                    // the keyboard does what the pointer can. The repeat is
                    // still the control's key while it has focus, so it is
                    // captured and not handed to the application as if no
                    // control had taken it.
                    if !repeat && let Some(message) = on_press.get() {
                        shell.publish(message);
                        state.mark.acted = true;
                        // **The press is held until its key is let go** (RFC-151 Unit 2). The first key keeps
                        // it: a second key pressed while one is held publishes, as it always did, and does not
                        // take the hold over, so the first key's release is what ends it.
                        if state.held.is_none() {
                            state.held = Some(HeldKey::of(key, physical_key));
                        }
                    }
                    shell.capture_event();
                } else if enabled
                    && state.is_focused
                    && let Some(handler) = &self.keys
                {
                    // **A key of its own** (RFC-134): answered every time it is reported, a held
                    // arrow included, and never a press (the removal mark stays as it was). A key
                    // the control keeps with nothing to send is captured all the same (RFC-146).
                    match handler(key, *modifiers) {
                        KeyAnswer::Publish(message) => {
                            shell.publish(message);
                            shell.capture_event();
                        }
                        KeyAnswer::Capture => shell.capture_event(),
                        KeyAnswer::Ignore => {}
                    }
                }
            }
            _ => {}
        }

        // **Tell the runtime when the look has changed.** `button`'s own
        // mechanism: a frame about to be drawn records what the control
        // looks like, and any other event compares against that. Without
        // it a hover color does not appear until something else
        // happens to redraw the window — and a headless snapshot cannot
        // see the difference, because it draws on demand.
        let current = self.status_now(tree.state.downcast_ref::<State>(), cursor, bounds);
        if let Event::Window(window::Event::RedrawRequested(_)) = event {
            self.status = Some(current);
        } else if self.status.is_some_and(|drawn| drawn != current) {
            shell.request_redraw();
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_ref::<State>();

        // The recorded status, as `button`: every draw is preceded by a
        // `RedrawRequested` that records it. Before the first one the
        // control draws as disabled, which no frame ever shows.
        let style = (self.style)(theme, self.status.unwrap_or(button::Status::Disabled));

        if style.background.is_some() || style.border.width > 0.0 || style.shadow.color.a > 0.0 {
            renderer.fill_quad(
                Quad {
                    bounds,
                    border: style.border,
                    shadow: style.shadow,
                    snap: style.snap,
                },
                style
                    .background
                    .unwrap_or(Background::Color(Color::TRANSPARENT)),
            );
        }

        // `clip`: the content may draw only inside this control. As
        // `button`'s own — text, for one, clips to the area it is given.
        let content_viewport = if self.clip {
            bounds.intersection(viewport).unwrap_or(*viewport)
        } else {
            *viewport
        };

        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            &renderer::Style {
                text_color: style.text_color,
            },
            layout.children().next().expect("the control has content"),
            cursor,
            &content_viewport,
        );

        // **The pressed ring** (RFC-151, L-3, "The ring's place"): while the control draws
        // as pressed — by the pointer, a finger or a key, the same for all three — a ring
        // 2 px wide, in the label's color (the drawn style's `text_color`), inside the
        // control's own edge, so the press shows on every control whatever its fill does.
        // It is drawn after the content, in a layer of its own as the focus ring is, so a
        // neighbour cannot paint over it, and it takes no room. A `focus_only` control
        // presses nothing and draws none; a disabled one draws as `Disabled`, not pressed.
        if self.status == Some(button::Status::Pressed)
            && matches!(
                self.on_press,
                Some(OnPress::Direct(_) | OnPress::Closure(_))
            )
        {
            let inset = self.pressed_ring_inset();
            let less = |corner: f32| ring_corner(corner, inset);
            let radius = style.border.radius;
            let ring = Quad {
                bounds: Rectangle {
                    x: bounds.x + inset,
                    y: bounds.y + inset,
                    width: (bounds.width - 2.0 * inset).max(0.0),
                    height: (bounds.height - 2.0 * inset).max(0.0),
                },
                border: Border {
                    color: style.text_color,
                    width: PRESSED_RING_WIDTH,
                    radius: iced::border::Radius {
                        top_left: less(radius.top_left),
                        top_right: less(radius.top_right),
                        bottom_right: less(radius.bottom_right),
                        bottom_left: less(radius.bottom_left),
                    },
                },
                shadow: Shadow::default(),
                snap: true,
            };
            renderer.with_layer(*viewport, |renderer| {
                renderer.fill_quad(ring, Background::Color(Color::TRANSPARENT));
            });
        }

        // The focus ring last, so it is never painted over by the content. A
        // disabled control draws none even if its state says focused.
        //
        // **In a layer of its own, so a neighbour cannot paint over it.**
        // The ring is drawn outside the control, and a control whose
        // neighbour sits closer than `offset + width` (a chip's label and
        // its remove button, with nothing between) has the neighbour drawn
        // *after* it in tree order, filling the very pixels the ring is on:
        // measured, the ring lost its whole right side. Layers are
        // composited in the order they are made, whatever order the
        // widgets draw in, so the ring lands above every sibling's fill.
        if self.on_press.is_some() && state.is_focused && self.ring.width > 0.0 {
            let o = self.ring.offset;
            let ring = Quad {
                bounds: Rectangle {
                    x: bounds.x - o,
                    y: bounds.y - o,
                    width: bounds.width + 2.0 * o,
                    height: bounds.height + 2.0 * o,
                },
                border: Border {
                    color: (self.ring.color)(theme),
                    width: self.ring.width,
                    radius: style.border.radius,
                },
                shadow: Shadow::default(),
                snap: true,
            };
            renderer.with_layer(*viewport, |renderer| {
                renderer.fill_quad(ring, Background::Color(Color::TRANSPARENT));
            });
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
        match self.on_press {
            // **A `focus_only` control shows what its content asks for** (RFC-146, Unit 0's review, ruling 5): a press on
            // its own surface publishes nothing, so a hand over all of it would say "click" where a click does nothing. A
            // radio group's options ask for the hand only where a click chooses; a slider's bar asks for its grab hands,
            // and keeps the grabbing one through a drag that leaves it.
            Some(OnPress::Nothing) => self.content.as_widget().mouse_interaction(
                &tree.children[0],
                layout.children().next().expect("the control has content"),
                cursor,
                viewport,
                renderer,
            ),
            Some(_) if cursor.is_over(layout.bounds()) => mouse::Interaction::Pointer,
            None if self.not_allowed && cursor.is_over(layout.bounds()) => {
                mouse::Interaction::NotAllowed
            }
            _ => mouse::Interaction::None,
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout.children().next().expect("the control has content"),
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message> From<Control<'a, Message>> for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(mut control: Control<'a, Message>) -> Self {
        if let Some(face) = control.face.take() {
            let disabled = control.on_press.is_none();
            let content = std::mem::replace(&mut control.content, iced::widget::space().into());
            control.content = face.apply(content, disabled);
        }
        Element::new(control)
    }
}

#[cfg(test)]
mod behaviour_tests;
#[cfg(test)]
mod key_press_tests;
#[cfg(test)]
mod no_size_tests;
#[cfg(test)]
mod place_tests;
#[cfg(test)]
mod ring_tests;
#[cfg(test)]
mod sizing_tests;
#[cfg(test)]
mod target_tests;
