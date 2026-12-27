//! The held key press (RFC-151 Unit 2, R-3): **a key press of a control looks as a pointer's does, until its key is let go.**
//!
//! > Set by the key-down that publishes (focused, enabled, Enter or Space with no Ctrl, Alt or logo key, not a repeat). The status
//! > is `Pressed` while it is set, wherever the cursor is. **Cleared**, never only hidden, on each of six ways: the release of
//! > the key that set it; losing focus (an operation too); the window's `Unfocused`; being disabled at the rebuild; a pointer
//! > press elsewhere; a layer covering the control.
//!
//! # How a look is read
//!
//! Each test reads what the control **drew**, twice: the status the style closure was given (`Rig::seen`), and the pixel at the
//! centre of the control, where the style's fill is a different color for each status (the "today's pressed fill" of the
//! handoff). A control whose press draws nothing visible today has no pixel to read: its status is read, and the ring, which
//! is another unit's, will show it (the ring's drawing is not here).
//!
//! # Every test ends with the control seen at rest
//!
//! A flag that is only hidden (the status says "at rest" while it is unfocused, and the flag comes back with focus) is caught by
//! ending each "cleared" test **after focus has returned** to the control. The tests run on four layouts (an unkeyed row, a nested
//! row, a column, a keyed column): a state that follows its place and one that follows its key are not the same hazard.
//!
//! # What they would not catch
//!
//! The ring (not drawn here); a real window's own events (`Unfocused` is built by hand: a window system's order of
//! `Unfocused` and the last key release is not measured); the key identifier on a layout whose `key` changes between down and
//! up (no layout is simulated: `physical_key` and `key` are set by hand).
//!
//! **The renderer is tiny-skia, always** (a `UserInterface` needs one, and these measure behaviour: see `behaviour_tests`).

use super::*;
use crate::Inert;
use iced::keyboard::key::{Code, Named, Physical};
use iced::keyboard::{Location, Modifiers};
use iced::widget::{column, container, row, space};
use iced::{Font, Point};
use iced_core::clipboard;
use iced_core::renderer::Headless;
use iced_core::widget::operation::{self, Outcome, focusable};
use iced_runtime::user_interface::{self, UserInterface};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Press(u8),
}

const WINDOW: Size = Size::new(400.0, 200.0);

/// The fill each status draws, so a pixel says which status the control was drawn with.
const ACTIVE: [u8; 3] = [51, 179, 51];
const HOVERED: [u8; 3] = [51, 51, 230];
const PRESSED: [u8; 3] = [230, 26, 26];
const DISABLED: [u8; 3] = [128, 128, 128];

type Log = Rc<RefCell<Vec<(u8, button::Status)>>>;

fn rgb(c: [u8; 3]) -> Color {
    Color::from_rgb8(c[0], c[1], c[2])
}

/// How control `n` is built.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Plain,
    /// No handler: disabled.
    Disabled,
    /// A focus stop that publishes nothing (a radio group, a slider).
    FocusOnly,
    /// Its press leaves focus on it, found again by its id (`keeps_focus`: a toggle, a disclosure).
    Keeps,
    /// Its press leaves focus on it, found again by its place in a bar (`ItemPlace::keep`: a menu title).
    Place,
}

fn ctl(n: u8, kind: Kind, log: &Log) -> Control<'static, Msg> {
    let log = log.clone();
    let style: StyleFn<'static> = Box::new(move |_theme, status| {
        log.borrow_mut().push((n, status));
        button::Style {
            background: Some(Background::Color(rgb(match status {
                button::Status::Active => ACTIVE,
                button::Status::Hovered => HOVERED,
                button::Status::Pressed => PRESSED,
                button::Status::Disabled => DISABLED,
            }))),
            ..button::Style::default()
        }
    });
    let control = Control::new(
        space()
            .width(Length::Fixed(40.0))
            .height(Length::Fixed(30.0)),
        style,
        Ring {
            color: Box::new(|_| Color::BLACK),
            width: 2.0,
            offset: 2.0,
        },
    )
    .width(Length::Fixed(40.0))
    .height(Length::Fixed(30.0));
    match kind {
        Kind::Plain => control.on_press(Msg::Press(n)),
        Kind::Disabled => control.on_press_maybe(None),
        Kind::FocusOnly => control.focus_only(),
        Kind::Keeps => control
            .on_press(Msg::Press(n))
            .keeps_focus(Id::new(["keeps-0", "keeps-1", "keeps-2"][usize::from(n)])),
        Kind::Place => crate::Places::new(&["a", "b", "c"])
            .nth(usize::from(n))
            .expect("three items")
            .keep(control.on_press(Msg::Press(n))),
    }
}

/// The four arrangements every test runs on.
#[derive(Clone, Copy, Debug)]
enum Arrange {
    Row,
    Nested,
    Column,
    Keyed,
}

const LAYOUTS: [Arrange; 4] = [
    Arrange::Row,
    Arrange::Nested,
    Arrange::Column,
    Arrange::Keyed,
];

/// Three controls, in Tab order 0, 1, 2, each built as `kinds[i]`.
/// Three controls inside the layer that wraps a page in an application (`Inert`, uncovered), as `snora::render` builds
/// them. **Every test but the ones about the cover reads through it**: its tracker takes focus off the pressed control
/// at the redraw after a press and gives it back, and a hold cleared there would never be seen drawn.
fn three(layout: Arrange, kinds: [Kind; 3], log: &Log) -> Element<'static, Msg> {
    Inert::new(bare(layout, kinds, log), false).into()
}

fn bare(layout: Arrange, kinds: [Kind; 3], log: &Log) -> Element<'static, Msg> {
    let c = |i: usize| -> Element<'static, Msg> { ctl(i as u8, kinds[i], log).into() };
    match layout {
        Arrange::Row => row![c(0), c(1), c(2)].into(),
        Arrange::Nested => row![
            space().width(Length::Fixed(10.0)),
            container(row![c(0), row![c(1), c(2)]]).padding(5)
        ]
        .into(),
        Arrange::Column => column![c(0), c(1), c(2)].into(),
        Arrange::Keyed => {
            iced::widget::keyed::Column::with_children(vec![(0u8, c(0)), (1u8, c(1)), (2u8, c(2))])
                .into()
        }
    }
}

struct Rig {
    ui: UserInterface<'static, Msg, Theme, iced::Renderer>,
    renderer: iced::Renderer,
    messages: Vec<Msg>,
    cursor: mouse::Cursor,
    log: Log,
    /// Which control (by the id its style logs under) each focus target is, in Tab order.
    ids: Vec<u8>,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Plain => "plain",
            Kind::Disabled => "disabled",
            Kind::FocusOnly => "focus_only",
            Kind::Keeps => "keeps_focus",
            Kind::Place => "item_place_keep",
        }
    }
}

impl Rig {
    fn new(root: Element<'static, Msg>, log: &Log) -> Self {
        let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
            Font::DEFAULT,
            Pixels(16.0),
            Some("tiny-skia"),
        ))
        .expect("a tiny-skia renderer needs no GPU");
        let ui = UserInterface::build(
            root,
            WINDOW,
            user_interface::Cache::default(),
            &mut renderer,
        );
        Self {
            ui,
            renderer,
            messages: Vec::new(),
            cursor: mouse::Cursor::Unavailable,
            log: log.clone(),
            ids: vec![0, 1, 2],
        }
    }

    /// What an application's `view` does after `update`: a new tree around the **same widget state**.
    fn rebuilt(self, root: Element<'static, Msg>) -> Self {
        let mut renderer = self.renderer;
        let ui = UserInterface::build(root, WINDOW, self.ui.into_cache(), &mut renderer);
        Self {
            ui,
            renderer,
            messages: self.messages,
            cursor: self.cursor,
            log: self.log,
            ids: self.ids,
        }
    }

    /// Events as the runtime delivers them: what each one came to (captured or not) is returned.
    fn deliver(&mut self, events: &[Event]) -> Vec<iced_core::event::Status> {
        let (_, statuses) = self.ui.update(
            events,
            self.cursor,
            &mut self.renderer,
            &mut clipboard::Null,
            &mut self.messages,
        );
        statuses
    }

    fn frame(&mut self) {
        let _ = self.deliver(&[Event::Window(window::Event::RedrawRequested(
            iced_core::time::Instant::now(),
        ))]);
    }

    fn run<T: 'static>(&mut self, op: impl Operation<T> + 'static) -> Option<T> {
        let mut current: Box<dyn Operation<T>> = Box::new(op);
        loop {
            self.ui
                .operate(&self.renderer, &mut operation::black_box(current.as_mut()));
            match current.finish() {
                Outcome::None => return None,
                Outcome::Some(value) => return Some(value),
                Outcome::Chain(next) => current = next,
            }
        }
    }

    fn tab(&mut self) {
        let _ = self.run(focusable::focus_next::<()>());
    }

    fn shift_tab(&mut self) {
        let _ = self.run(focusable::focus_previous::<()>());
    }

    /// Every focus target: its bounds, and whether it has focus.
    fn targets(&mut self) -> Vec<(Rectangle, bool)> {
        struct Collect(Vec<(Rectangle, bool)>);
        impl Operation for Collect {
            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
                operate(self);
            }
            fn focusable(
                &mut self,
                _id: Option<&Id>,
                bounds: Rectangle,
                state: &mut dyn Focusable,
            ) {
                self.0.push((bounds, state.is_focused()));
            }
        }
        let mut found = Collect(Vec::new());
        self.ui.operate(&self.renderer, &mut found);
        found.0
    }

    fn focused(&mut self) -> Vec<bool> {
        self.targets().into_iter().map(|(_, f)| f).collect()
    }

    /// **What control `n` is drawn as, after a frame**: the status its style was given, and the color of the pixel at its
    /// centre. `n` counts the focus targets (`ids` says which control each is); a disabled control (no target) is read by `seen_at`.
    fn seen(&mut self, n: usize) -> (button::Status, [u8; 3]) {
        let centre = {
            let bounds = self.targets()[n].0;
            Point::new(
                bounds.x + bounds.width / 2.0,
                bounds.y + bounds.height / 2.0,
            )
        };
        self.seen_at(self.ids[n], centre)
    }

    fn seen_at(&mut self, id: u8, centre: Point) -> (button::Status, [u8; 3]) {
        self.frame();
        self.drawn(id, centre)
    }

    /// What control `id` is drawn as: **no frame event first** (a control draws as its last frame event recorded it, as
    /// `button` does; a caller that wants the frame sends it) and **no operation** (`targets` is one, and an operation
    /// can end a hold on its own).
    fn drawn(&mut self, id: u8, centre: Point) -> (button::Status, [u8; 3]) {
        self.log.borrow_mut().clear();
        self.ui.draw(
            &mut self.renderer,
            &Theme::Light,
            &renderer::Style {
                text_color: Color::BLACK,
            },
            self.cursor,
        );
        let status = self
            .log
            .borrow()
            .iter()
            .rev()
            .find(|(n, _)| *n == id)
            .map(|(_, s)| *s)
            .unwrap_or_else(|| panic!("control {id} was not drawn"));
        let rgba = Headless::screenshot(
            &mut self.renderer,
            Size::new(WINDOW.width as u32, WINDOW.height as u32),
            1.0,
            Color::WHITE,
        );
        let at = ((centre.y as usize) * (WINDOW.width as usize) + centre.x as usize) * 4;
        (status, [rgba[at], rgba[at + 1], rgba[at + 2]])
    }

    fn at_rest(&mut self, n: usize, why: &str) {
        assert_eq!(
            self.seen(n),
            (button::Status::Active, ACTIVE),
            "control {n} is at rest: {why}"
        );
    }

    fn held(&mut self, n: usize, why: &str) {
        assert_eq!(
            self.seen(n),
            (button::Status::Pressed, PRESSED),
            "control {n} is shown pressed: {why}"
        );
    }
}

fn named_code(key: Named) -> Code {
    match key {
        Named::Enter => Code::Enter,
        Named::Space => Code::Space,
        Named::Tab => Code::Tab,
        other => panic!("no code for {other:?} in this test"),
    }
}

fn down(key: Named, modifiers: Modifiers, repeat: bool) -> Event {
    Event::Keyboard(keyboard::Event::KeyPressed {
        key: keyboard::Key::Named(key),
        modified_key: keyboard::Key::Named(key),
        physical_key: Physical::Code(named_code(key)),
        location: Location::Standard,
        modifiers,
        text: None,
        repeat,
    })
}

fn up(key: Named) -> Event {
    Event::Keyboard(keyboard::Event::KeyReleased {
        key: keyboard::Key::Named(key),
        modified_key: keyboard::Key::Named(key),
        physical_key: Physical::Code(named_code(key)),
        location: Location::Standard,
        modifiers: Modifiers::empty(),
    })
}

const PLAIN: [Kind; 3] = [Kind::Plain, Kind::Plain, Kind::Plain];

/// A rig on `layout` with control 0 focused by Tab.
fn focused_rig(layout: Arrange) -> (Rig, Log) {
    let log: Log = Rc::default();
    let mut rig = Rig::new(three(layout, PLAIN, &log), &log);
    rig.tab();
    assert_eq!(
        rig.focused(),
        [true, false, false],
        "{layout:?}: premise: Tab focused the first"
    );
    rig.at_rest(0, "premise: focused and not pressed");
    (rig, log)
}

fn space_down() -> Event {
    down(Named::Space, Modifiers::empty(), false)
}

// ---------------------------------------------------------------------------------------------------------------------
// Set, the status, and the release that ends it
// ---------------------------------------------------------------------------------------------------------------------

/// **A key press shows as pressed, wherever the cursor is, and ends with its own key's release.** Enter or Space, focused:
/// the status is `Pressed` and the fill is the pressed one, with the cursor nowhere, and with it over another control (which
/// is hovered); the press published once; the release of the same key ends it and is **not captured** (a key-up is nobody's).
/// **What it would not catch:** the ring.
#[test]
fn a_key_press_shows_as_pressed_wherever_the_cursor_is_until_its_key_is_released() {
    for layout in LAYOUTS {
        for key in [Named::Space, Named::Enter] {
            let (mut rig, _log) = focused_rig(layout);
            let statuses = rig.deliver(&[down(key, Modifiers::empty(), false)]);
            assert_eq!(
                rig.messages,
                [Msg::Press(0)],
                "{layout:?} {key:?}: published once"
            );
            assert_eq!(
                statuses,
                [iced_core::event::Status::Captured],
                "{layout:?}: the press is captured"
            );
            rig.held(0, &format!("{layout:?} {key:?} down, the cursor nowhere"));

            // The cursor over control 2: it is hovered, and control 0 is still pressed.
            let over = rig.targets()[2].0;
            rig.cursor = mouse::Cursor::Available(Point::new(over.x + 5.0, over.y + 5.0));
            let _ = rig.deliver(&[Event::Mouse(mouse::Event::CursorMoved {
                position: Point::new(over.x + 5.0, over.y + 5.0),
            })]);
            rig.held(
                0,
                &format!("{layout:?} {key:?}: the cursor is over another control"),
            );
            assert_eq!(
                rig.seen(2),
                (button::Status::Hovered, HOVERED),
                "{layout:?}: premise: the cursor is over control 2"
            );

            let statuses = rig.deliver(&[up(key)]);
            assert_eq!(
                statuses,
                [iced_core::event::Status::Ignored],
                "{layout:?}: a key-up is not captured"
            );
            rig.at_rest(0, &format!("{layout:?} {key:?} released"));
            assert_eq!(
                rig.messages,
                [Msg::Press(0)],
                "{layout:?}: nothing published on the release"
            );
        }
    }
}

/// **A held key's repeats publish once, and neither set nor clear the look.**
#[test]
fn a_held_keys_repeats_publish_once_and_leave_the_look_as_it_is() {
    for layout in LAYOUTS {
        let (mut rig, _log) = focused_rig(layout);
        let _ = rig.deliver(&[space_down()]);
        for _ in 0..3 {
            let statuses = rig.deliver(&[down(Named::Space, Modifiers::empty(), true)]);
            assert_eq!(
                statuses,
                [iced_core::event::Status::Captured],
                "{layout:?}: a repeat is still the control's key"
            );
        }
        assert_eq!(
            rig.messages,
            [Msg::Press(0)],
            "{layout:?}: three repeats published nothing"
        );
        rig.held(0, &format!("{layout:?}: repeats leave the hold"));
        let _ = rig.deliver(&[up(Named::Space)]);
        rig.at_rest(0, &format!("{layout:?}: released"));
    }
}

/// **Another key's release leaves the hold; the key that set it ends it, and the first key keeps it.** Space down, Enter down
/// (it publishes, as it always did), Enter up: the press is still Space's. Then Space up: at rest. And the other order: Space
/// up first ends it, with Enter still down. **What it would not catch:** a layout where `key` changes between down and up.
#[test]
fn another_keys_release_leaves_the_hold_and_the_first_key_ends_it() {
    for layout in LAYOUTS {
        let (mut rig, _log) = focused_rig(layout);
        let _ = rig.deliver(&[space_down()]);
        let _ = rig.deliver(&[down(Named::Enter, Modifiers::empty(), false)]);
        let _ = rig.deliver(&[up(Named::Enter)]);
        rig.held(
            0,
            &format!("{layout:?}: Enter was released while Space is still held"),
        );
        let _ = rig.deliver(&[up(Named::Space)]);
        rig.at_rest(0, &format!("{layout:?}: Space was released"));

        let (mut rig, _log) = focused_rig(layout);
        let _ = rig.deliver(&[space_down()]);
        let _ = rig.deliver(&[down(Named::Enter, Modifiers::empty(), false)]);
        let _ = rig.deliver(&[up(Named::Space)]);
        rig.at_rest(
            0,
            &format!("{layout:?}: the key that set the hold was released, Enter is still down"),
        );
        let _ = rig.deliver(&[up(Named::Enter)]);
        rig.at_rest(0, &format!("{layout:?}: Enter's release after it"));
    }
}

/// **Only a key that publishes sets it:** Ctrl+Enter, Alt+Space and the logo key are chords and draw nothing (and publish
/// nothing); Shift does not count, so Shift+Enter presses.
#[test]
fn a_chord_sets_nothing_and_shift_does_not_make_one() {
    for layout in LAYOUTS {
        for (key, modifiers) in [
            (Named::Enter, Modifiers::CTRL),
            (Named::Space, Modifiers::ALT),
            (Named::Enter, Modifiers::LOGO),
            (Named::Space, Modifiers::CTRL | Modifiers::SHIFT),
        ] {
            let (mut rig, _log) = focused_rig(layout);
            let statuses = rig.deliver(&[down(key, modifiers, false)]);
            assert!(
                rig.messages.is_empty(),
                "{layout:?} {key:?} {modifiers:?}: a chord publishes nothing"
            );
            assert_eq!(
                statuses,
                [iced_core::event::Status::Ignored],
                "{layout:?}: a chord is left to the application"
            );
            rig.at_rest(
                0,
                &format!("{layout:?} {key:?} {modifiers:?}: a chord draws nothing"),
            );
        }
        let (mut rig, _log) = focused_rig(layout);
        let _ = rig.deliver(&[down(Named::Enter, Modifiers::SHIFT, false)]);
        rig.held(0, &format!("{layout:?}: Shift+Enter presses"));
    }
}

/// **A disabled control and a focus-only control draw nothing for a key.** The disabled one is no Tab stop and says
/// `Disabled`; the focus-only one is focused by Tab and a key publishes nothing and shows nothing (its press shows nothing:
/// a radio group or a slider says nothing was pressed).
#[test]
fn a_disabled_control_and_a_focus_only_control_show_no_key_press() {
    for layout in LAYOUTS {
        let log: Log = Rc::default();
        let mut rig = Rig::new(
            three(layout, [Kind::Disabled, Kind::FocusOnly, Kind::Plain], &log),
            &log,
        );
        rig.ids = vec![1, 2];
        rig.tab();
        assert_eq!(
            rig.focused(),
            [true, false],
            "{layout:?}: premise: the disabled one is no stop, the focus-only one is"
        );
        let _ = rig.deliver(&[space_down()]);
        assert!(
            rig.messages.is_empty(),
            "{layout:?}: a focus-only control publishes nothing"
        );
        rig.at_rest(
            0,
            &format!("{layout:?}: a focus-only control shows no press"),
        );
        assert_eq!(
            rig.seen_at(0, Point::new(0.0, 0.0)).0,
            button::Status::Disabled,
            "{layout:?}: the disabled one stays disabled"
        );
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Cleared: losing focus, Unfocused, a pointer press elsewhere, a cover, being disabled
// ---------------------------------------------------------------------------------------------------------------------

/// **Losing focus clears it, by an operation too, and it does not come back with focus.** Space is held on control 0; focus
/// moves to control 1 with no event between (a focus task, or a Tab whose key event came earlier); and then back. Control 0 is
/// at rest in the middle and after it has focus again. **Also with a Tab key event between**, and with the repeat of the held
/// key arriving at the control focus moved to (it publishes nothing, and control 1 is not shown pressed).
#[test]
fn tab_away_and_back_while_a_key_is_held_leaves_the_control_at_rest() {
    for layout in LAYOUTS {
        // Operations only: nothing raises an event.
        let (mut rig, _log) = focused_rig(layout);
        let _ = rig.deliver(&[space_down()]);
        rig.tab();
        rig.shift_tab();
        assert_eq!(
            rig.focused(),
            [true, false, false],
            "{layout:?}: premise: focus is back on control 0"
        );
        rig.at_rest(
            0,
            &format!("{layout:?}: Tab and back by operations, the key never released"),
        );

        // The Tab key event between, and then the held key's repeat at the control focus moved to.
        let (mut rig, _log) = focused_rig(layout);
        let _ = rig.deliver(&[space_down()]);
        let _ = rig.deliver(&[down(Named::Tab, Modifiers::empty(), false)]);
        rig.tab();
        rig.at_rest(0, &format!("{layout:?}: focus is on control 1"));
        let _ = rig.deliver(&[down(Named::Space, Modifiers::empty(), true)]);
        assert_eq!(
            rig.messages,
            [Msg::Press(0)],
            "{layout:?}: the repeat publishes nothing, at control 1"
        );
        rig.at_rest(
            1,
            &format!("{layout:?}: a repeat never sets the look on the control focus moved to"),
        );
        let _ = rig.deliver(&[up(Named::Tab)]);
        rig.shift_tab();
        let _ = rig.deliver(&[up(Named::Space)]);
        rig.at_rest(0, &format!("{layout:?}: back, the held key released"));
        rig.at_rest(1, &format!("{layout:?}: control 1 never was pressed"));
    }
}

/// **The window losing focus clears it, with the release never arriving** (alt-tab): `Unfocused` is the whole signal. At rest
/// afterwards, also when the window is focused again.
#[test]
fn the_window_losing_focus_clears_a_held_key_whose_release_never_arrives() {
    for layout in LAYOUTS {
        let (mut rig, _log) = focused_rig(layout);
        let _ = rig.deliver(&[space_down()]);
        rig.held(0, &format!("{layout:?}: premise: held"));
        let _ = rig.deliver(&[Event::Window(window::Event::Unfocused)]);
        rig.at_rest(0, &format!("{layout:?}: the window lost focus"));
        let _ = rig.deliver(&[Event::Window(window::Event::Focused)]);
        rig.at_rest(
            0,
            &format!("{layout:?}: the window has focus again, the key's release never came"),
        );
        assert_eq!(
            rig.focused(),
            [true, false, false],
            "{layout:?}: the control itself keeps its focus (only the hold ended)"
        );
    }
}

/// **A pointer press elsewhere clears it.** (The control also lets go of focus there, as it always did.)
#[test]
fn a_pointer_press_elsewhere_clears_the_hold() {
    // Bare as well as inside the page: the page's tracker runs an operation at a press, and an operation ends the hold on
    // its own, which would hide whether the press itself does.
    for (layout, wrapped) in LAYOUTS
        .into_iter()
        .flat_map(|layout| [(layout, true), (layout, false)])
    {
        let log: Log = Rc::default();
        let root = if wrapped {
            three(layout, PLAIN, &log)
        } else {
            bare(layout, PLAIN, &log)
        };
        let mut rig = Rig::new(root, &log);
        rig.tab();
        let _ = rig.deliver(&[space_down()]);
        let over = rig.targets()[2].0;
        let own = rig.targets()[0].0;
        let centre = Point::new(own.x + own.width / 2.0, own.y + own.height / 2.0);
        let position = Point::new(over.x + 5.0, over.y + 5.0);
        rig.cursor = mouse::Cursor::Available(position);
        let _ = rig.deliver(&[Event::Mouse(mouse::Event::ButtonPressed(
            mouse::Button::Left,
        ))]);
        // The window's frame event and then its draw, with no operation between (`seen` runs one): only what the press
        // itself did to the control has had a say.
        rig.frame();
        assert_eq!(
            rig.drawn(0, centre),
            (button::Status::Active, ACTIVE),
            "{layout:?} wrapped {wrapped}: drawn after a press on control 2"
        );
        rig.at_rest(0, &format!("{layout:?}: a press on control 2"));
        let _ = rig.deliver(&[Event::Mouse(mouse::Event::ButtonReleased(
            mouse::Button::Left,
        ))]);
        let _ = rig.deliver(&[up(Named::Space)]);
        rig.at_rest(
            0,
            &format!("{layout:?}: and the release of the key after it"),
        );
    }
}

/// A sibling that captures what it is shown: the key release, and the window's `Unfocused`. It sits **before** the control in
/// the row, so it sees each event first, and the control is told the event is already captured.
struct Captures;

impl Widget<Msg, Theme, iced::Renderer> for Captures {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(10.0), Length::Fixed(10.0))
    }
    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(Size::new(10.0, 10.0))
    }
    fn draw(
        &self,
        _tree: &Tree,
        _renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
    }
    fn update(
        &mut self,
        _tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Msg>,
        _viewport: &Rectangle,
    ) {
        if matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyReleased { .. })
                | Event::Window(window::Event::Unfocused)
        ) {
            shell.capture_event();
        }
    }
}

/// **The clearing is read before the captured-event return:** another widget captured the release, and the `Unfocused`, and
/// the hold ended all the same. **What it would not catch:** a widget that captures the *key-down*; the control is not
/// shown that either and the press never starts.
#[test]
fn a_release_or_unfocused_another_widget_captured_still_clears_the_hold() {
    for event in [up(Named::Space), Event::Window(window::Event::Unfocused)] {
        let log: Log = Rc::default();
        let capturing = |log: &Log| -> Element<'static, Msg> {
            row![Element::new(Captures), ctl(0, Kind::Plain, log)].into()
        };
        let mut rig = Rig::new(capturing(&log), &log);
        rig.tab();
        let _ = rig.deliver(&[space_down()]);
        rig.held(0, "premise: held");
        let statuses = rig.deliver(std::slice::from_ref(&event));
        assert_eq!(
            statuses,
            [iced_core::event::Status::Captured],
            "premise: the sibling captured {event:?}"
        );
        rig.at_rest(0, &format!("{event:?} reached the control as captured"));
    }
}

/// **A layer covering the control clears it, and it is not there when the dialog closes.** Space opens a dialog (the
/// application covers the layer): the layer parks focus and the keyboard no longer reaches it, so **the release never
/// arrives**. When the dialog closes, focus comes back to the control, and it is **at rest**.
#[test]
fn a_dialog_opened_by_the_press_and_then_closed_leaves_the_control_at_rest() {
    for layout in LAYOUTS {
        let log: Log = Rc::default();
        let view = |covered: bool, log: &Log| -> Element<'static, Msg> {
            Inert::new(bare(layout, PLAIN, log), covered).into()
        };
        let mut rig = Rig::new(view(false, &log), &log);
        rig.tab();
        rig.frame();
        let _ = rig.deliver(&[space_down()]);
        rig.held(0, &format!("{layout:?}: premise: held"));
        // The press opened a dialog: the layer is covered, and the release goes to the dialog.
        let mut rig = rig.rebuilt(view(true, &log));
        rig.frame();
        let _ = rig.deliver(&[up(Named::Space)]);
        // The dialog closes: focus comes back.
        let mut rig = rig.rebuilt(view(false, &log));
        rig.frame();
        assert_eq!(
            rig.focused(),
            [true, false, false],
            "{layout:?}: premise: the layer gave focus back to control 0"
        );
        rig.at_rest(0, &format!("{layout:?}: the dialog closed"));
    }
}

/// The same, with **the release arriving nowhere at all** and focus returning without any event between (nothing
/// but the rebuilds and frames): a hold that was only hidden while covered would be back.
#[test]
fn a_cover_clears_the_hold_it_does_not_hide_it() {
    for layout in LAYOUTS {
        let log: Log = Rc::default();
        let view = |covered: bool, log: &Log| -> Element<'static, Msg> {
            Inert::new(bare(layout, PLAIN, log), covered).into()
        };
        let mut rig = Rig::new(view(false, &log), &log);
        rig.tab();
        rig.frame();
        let _ = rig.deliver(&[space_down()]);
        let mut rig = rig.rebuilt(view(true, &log));
        rig.frame();
        let mut rig = rig.rebuilt(view(false, &log));
        rig.frame();
        assert_eq!(
            rig.focused(),
            [true, false, false],
            "{layout:?}: premise: focus is back"
        );
        rig.at_rest(
            0,
            &format!("{layout:?}: covered and uncovered, no key event at all"),
        );
    }
}

/// **Being disabled clears it at the rebuild that disables it, not at the next event.** The control is rebuilt with no handler
/// and then rebuilt with one again, **with no event between** (an application that disables for a frame): the only place
/// that can see the disabled build is `Control::diff`. At rest after.
#[test]
fn being_disabled_at_a_rebuild_clears_the_hold_before_any_event_sees_it() {
    for layout in LAYOUTS {
        let (rig, log) = focused_rig(layout);
        let mut rig = rig;
        let _ = rig.deliver(&[space_down()]);
        rig.held(0, &format!("{layout:?}: premise: held"));
        let disabled_first = [Kind::Disabled, Kind::Plain, Kind::Plain];
        let rig = rig.rebuilt(three(layout, disabled_first, &log));
        let mut rig = rig.rebuilt(three(layout, PLAIN, &log));
        // The control kept its focus (that is not this unit's: the hold is what is read).
        let looks = rig.seen(0);
        assert_ne!(
            looks.0,
            button::Status::Pressed,
            "{layout:?}: the hold survived a rebuild that disabled the control"
        );
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The held key is the control's, not the place's
// ---------------------------------------------------------------------------------------------------------------------

/// **A press that removes its own row does not leave its look on the control that takes the place.** iced keeps a control's
/// state by its place, so the neighbour that slides into the removed control's place inherits its focus **and its hold**;
/// the tracker takes the inherited focus off and gives the neighbour the focus deliberately. The neighbour is at rest and
/// stays so through the held key's repeats and its release.
#[test]
fn the_control_that_takes_a_removed_controls_place_does_not_show_the_press() {
    for layout in LAYOUTS {
        let log: Log = Rc::default();
        let view = |removed: bool, log: &Log| -> Element<'static, Msg> {
            let kinds = PLAIN;
            let two = || -> Element<'static, Msg> {
                // The same two controls, now in the places 0 and 1.
                let c = |i: u8| -> Element<'static, Msg> { ctl(i, kinds[i as usize], log).into() };
                match layout {
                    Arrange::Row => row![c(1), c(2)].into(),
                    Arrange::Nested => row![
                        space().width(Length::Fixed(10.0)),
                        container(row![c(1), row![c(2)]]).padding(5)
                    ]
                    .into(),
                    Arrange::Column => column![c(1), c(2)].into(),
                    Arrange::Keyed => {
                        iced::widget::keyed::Column::with_children(vec![(1u8, c(1)), (2u8, c(2))])
                            .into()
                    }
                }
            };
            Inert::new(
                if removed {
                    two()
                } else {
                    bare(layout, kinds, log)
                },
                false,
            )
            .into()
        };
        let mut rig = Rig::new(view(false, &log), &log);
        rig.tab();
        rig.frame();
        let _ = rig.deliver(&[space_down()]);
        assert_eq!(
            rig.messages,
            [Msg::Press(0)],
            "{layout:?}: premise: the press published"
        );
        // The application removed row 0 in response; the key is still down.
        let mut rig = rig.rebuilt(view(true, &log));
        rig.frame();
        // In Tab order the controls are now 1 and 2, at places 0 and 1.
        rig.ids = vec![1, 2];
        rig.at_rest(
            0,
            &format!("{layout:?}: the control in the removed one's place (control 1)"),
        );
        let _ = rig.deliver(&[down(Named::Space, Modifiers::empty(), true)]);
        assert_eq!(
            rig.messages,
            [Msg::Press(0)],
            "{layout:?}: a repeat publishes nothing"
        );
        rig.at_rest(0, &format!("{layout:?}: after a repeat of the held key"));
        let _ = rig.deliver(&[up(Named::Space)]);
        rig.at_rest(0, &format!("{layout:?}: after the release"));
        rig.at_rest(1, &format!("{layout:?}: the other control"));
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Which release is the key's own
// ---------------------------------------------------------------------------------------------------------------------

fn up_as(key: keyboard::Key, physical: Physical) -> Event {
    Event::Keyboard(keyboard::Event::KeyReleased {
        key: key.clone(),
        modified_key: key,
        physical_key: physical,
        location: Location::Standard,
        modifiers: Modifiers::empty(),
    })
}

fn down_as(key: keyboard::Key, physical: Physical) -> Event {
    Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: physical,
        location: Location::Standard,
        modifiers: Modifiers::empty(),
        text: None,
        repeat: false,
    })
}

/// **The release is told by `physical_key` when it is a code on both events, and by `key` otherwise** (the
/// architect's ruling). A layout or a modifier can change what a key *reads as* between its down and its up, never which key
/// it is: a release with the same code ends the hold whatever it reads as, and a release with another code leaves it
/// whatever it reads as. A key the system cannot identify (`Unidentified`) has only its `key`.
#[test]
fn the_release_is_told_by_the_physical_key_when_both_have_one_and_by_the_key_otherwise() {
    use keyboard::Key::{Character, Named as N};
    use keyboard::key::NativeCode::Xkb;
    let space = || N(Named::Space);
    for layout in LAYOUTS {
        // Same code, a different reading: the hold ends.
        let (mut rig, _log) = focused_rig(layout);
        let _ = rig.deliver(&[down_as(space(), Physical::Code(Code::Space))]);
        rig.held(0, "premise: held");
        let _ = rig.deliver(&[up_as(Character("x".into()), Physical::Code(Code::Space))]);
        rig.at_rest(
            0,
            &format!("{layout:?}: the same code, read as another key"),
        );

        // Another code, the same reading: the hold stays.
        let (mut rig, _log) = focused_rig(layout);
        let _ = rig.deliver(&[down_as(space(), Physical::Code(Code::Space))]);
        let _ = rig.deliver(&[up_as(space(), Physical::Code(Code::Enter))]);
        rig.held(0, &format!("{layout:?}: another code that reads the same"));

        // No code on the release: the key decides, and decides both ways.
        let (mut rig, _log) = focused_rig(layout);
        let _ = rig.deliver(&[down_as(space(), Physical::Code(Code::Space))]);
        let _ = rig.deliver(&[up_as(N(Named::Enter), Physical::Unidentified(Xkb(65)))]);
        rig.held(
            0,
            &format!("{layout:?}: a release with no code, another key"),
        );
        let _ = rig.deliver(&[up_as(space(), Physical::Unidentified(Xkb(65)))]);
        rig.at_rest(
            0,
            &format!("{layout:?}: a release with no code, the same key"),
        );

        // No code on the press either.
        let (mut rig, _log) = focused_rig(layout);
        let _ = rig.deliver(&[down_as(space(), Physical::Unidentified(Xkb(65)))]);
        rig.held(0, "premise: held, with no code on the press");
        let _ = rig.deliver(&[up_as(space(), Physical::Code(Code::Enter))]);
        rig.at_rest(
            0,
            &format!("{layout:?}: no code on the press, so the key decides"),
        );
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// A press that keeps focus keeps its look while its key is down
// ---------------------------------------------------------------------------------------------------------------------

/// **The tracker takes focus off the pressed control at the redraw after the rebuild, and gives it straight back, and the
/// key is still down.** A control that declares it keeps focus (`keeps_focus`, `ItemPlace::keep`: a toggle, a disclosure, a menu
/// title) must still look pressed through that, and end with its key. (Without the exception in `Unfocus`, every hold on
/// a control inside `snora::render` ended at its first frame, and nothing showed.)
#[test]
fn a_control_that_keeps_focus_keeps_its_look_through_the_trackers_refocus() {
    for layout in LAYOUTS {
        for kind in [Kind::Keeps, Kind::Place, Kind::Plain] {
            let log: Log = Rc::default();
            let kinds = [kind, Kind::Plain, Kind::Plain];
            let mut rig = Rig::new(three(layout, kinds, &log), &log);
            rig.tab();
            rig.frame();
            let _ = rig.deliver(&[space_down()]);
            // The application rebuilds the same page; the redraw after it is where the tracker acts.
            let mut rig = rig.rebuilt(three(layout, kinds, &log));
            rig.frame();
            rig.held(
                0,
                &format!(
                    "{layout:?} {}: the tracker gave focus back, the key is down",
                    kind.name()
                ),
            );
            let _ = rig.deliver(&[up(Named::Space)]);
            rig.at_rest(0, &format!("{layout:?} {}: released", kind.name()));
        }
    }
}

/// **Rows arriving before a control that keeps focus: the control that now holds its old state shows nothing.** The pressed
/// control's state, with its key, goes to the new first row (iced keeps state by place); the tracker finds the pressed
/// control again by its id and focuses it, and the stranger's hold goes with the focus it lost. (The pressed control itself
/// has another state and is at rest: its look ends early; it never shows a press it did not have. A *keyed* list keeps the
/// state with the row, so there the control keeps its look: not asserted either way.)
#[test]
fn rows_arriving_before_a_control_that_keeps_focus_show_no_press_on_the_stranger() {
    let log: Log = Rc::default();
    let page = |arrived: bool, log: &Log| -> Element<'static, Msg> {
        let first: Element<'static, Msg> = ctl(0, Kind::Keeps, log).into();
        let rest = [ctl(1, Kind::Plain, log), ctl(2, Kind::Plain, log)];
        let [one, two] = rest;
        if arrived {
            Inert::new(row![ctl(9, Kind::Plain, log), first, one, two], false).into()
        } else {
            Inert::new(row![first, one, two], false).into()
        }
    };
    let mut rig = Rig::new(page(false, &log), &log);
    rig.tab();
    rig.frame();
    let _ = rig.deliver(&[space_down()]);
    let mut rig = rig.rebuilt(page(true, &log));
    rig.ids = vec![9, 0, 1, 2];
    rig.frame();
    assert_eq!(
        rig.focused(),
        [false, true, false, false],
        "premise: the tracker focused the pressed control by its id, at its new place"
    );
    rig.at_rest(
        0,
        "the new first row, which holds the pressed control's old state",
    );
    let _ = rig.deliver(&[up(Named::Space)]);
    rig.at_rest(0, "the new first row, after the release");
    rig.at_rest(1, "the pressed control: its state is another's, so no hold");
}

// ---------------------------------------------------------------------------------------------------------------------
// Both units on one tree: RFC-151's held key and RFC-157's disabled control
// ---------------------------------------------------------------------------------------------------------------------

/// *Save* disables itself while its key is still down, and is enabled again before the release: **no pressed look, and nothing
/// focused.** (The key is the control's, and the control went; the focus went with it, and is not given back to a control that
/// was disabled for a frame.) Read after the release too.
///
/// **Run twice: with the focus read straight after the rebuild, and without.** Reading focus is an operation, and an operation over a
/// control that is not focused clears a hold it still carried, so the first run cannot see a hold the rebuild left behind; the second
/// runs `Tab` first (focus gained by an operation does not clear it) and sees it as a pressed Save.
#[test]
fn save_disabled_while_its_key_is_down_and_enabled_again_shows_nothing_and_is_not_focused() {
    for layout in LAYOUTS {
        for read_focus_first in [true, false] {
            let log: Log = Rc::default();
            let view = |save_on: bool| {
                let first = if save_on { Kind::Plain } else { Kind::Disabled };
                three(layout, [first, Kind::Plain, Kind::Plain], &log)
            };
            let how = format!("{layout:?}, focus read first: {read_focus_first}");
            let mut rig = Rig::new(view(true), &log);
            rig.tab();
            rig.frame();
            let own = rig.targets()[0].0;
            let centre = Point::new(own.x + own.width / 2.0, own.y + own.height / 2.0);
            let _ = rig.deliver(&[space_down()]);
            assert_eq!(
                rig.messages,
                [Msg::Press(0)],
                "{how}: premise: Save was pressed"
            );
            rig.held(0, &format!("{how}: premise: held"));

            // The application disables Save in response, and enables it again before the key is let go.
            let mut rig = rig.rebuilt(view(false));
            rig.frame();
            assert_eq!(
                rig.seen_at(0, centre).0,
                button::Status::Disabled,
                "{how}: premise: Save is drawn disabled"
            );
            let mut rig = rig.rebuilt(view(true));
            rig.frame();
            if read_focus_first {
                assert_eq!(
                    rig.focused(),
                    [false, false, false],
                    "{how}: nothing is focused"
                );
            }
            assert_eq!(
                rig.seen_at(0, centre),
                (button::Status::Active, ACTIVE),
                "{how}: Save, enabled again with the key still down, shows no press"
            );
            // **Tab while the old key is still down**: Save takes focus, and the key that is down was pressed on a control that
            // went (the rebuild that disabled it let go of its hold), so Save is not pressed.
            rig.tab();
            assert_eq!(
                rig.focused(),
                [true, false, false],
                "{how}: premise: Tab focused Save"
            );
            rig.at_rest(
                0,
                &format!("{how}: Save focused with the old key still down"),
            );
            let _ = rig.deliver(&[down(Named::Space, Modifiers::empty(), true)]);
            assert_eq!(
                rig.messages,
                [Msg::Press(0)],
                "{how}: a repeat publishes nothing"
            );
            rig.at_rest(0, &format!("{how}: after a repeat"));
            let _ = rig.deliver(&[up(Named::Space)]);
            rig.at_rest(0, &format!("{how}: after the release"));
        }
    }
}

/// The same with **a dialog opened by the press and closed over Save, now disabled**: the cover parks Save's focus and the key's
/// release goes to the dialog; Save is disabled under the cover and stays so as the dialog closes; it is enabled again. No
/// pressed look, nothing focused. (Run twice as the test above is, and for the same reason.)
#[test]
fn a_dialog_closing_over_a_save_that_disabled_itself_leaves_nothing_pressed_or_focused() {
    for layout in LAYOUTS {
        for read_focus_first in [true, false] {
            let log: Log = Rc::default();
            let view = |covered: bool, save_on: bool| {
                let first = if save_on { Kind::Plain } else { Kind::Disabled };
                Inert::new(
                    bare(layout, [first, Kind::Plain, Kind::Plain], &log),
                    covered,
                )
                .into()
            };
            let how = format!("{layout:?}, focus read first: {read_focus_first}");
            let mut rig = Rig::new(view(false, true), &log);
            rig.tab();
            rig.frame();
            let own = rig.targets()[0].0;
            let centre = Point::new(own.x + own.width / 2.0, own.y + own.height / 2.0);
            let _ = rig.deliver(&[space_down()]);
            rig.held(0, &format!("{how}: premise: held"));
            // The press opens a dialog; under it Save disables itself; the key is let go (the dialog has the keyboard).
            let mut rig = rig.rebuilt(view(true, true));
            rig.frame();
            let mut rig = rig.rebuilt(view(true, false));
            rig.frame();
            let _ = rig.deliver(&[up(Named::Space)]);
            // The dialog closes over Save, still disabled; then Save is enabled again.
            let mut rig = rig.rebuilt(view(false, false));
            rig.frame();
            assert_eq!(
                rig.seen_at(0, centre).0,
                button::Status::Disabled,
                "{how}: premise: Save is disabled as the dialog closes"
            );
            let mut rig = rig.rebuilt(view(false, true));
            rig.frame();
            if read_focus_first {
                assert_eq!(
                    rig.focused(),
                    [false, false, false],
                    "{how}: nothing is focused"
                );
            }
            assert_eq!(
                rig.seen_at(0, centre),
                (button::Status::Active, ACTIVE),
                "{how}: Save is at rest"
            );
            rig.tab();
            assert_eq!(
                rig.focused(),
                [true, false, false],
                "{how}: premise: Tab focused Save"
            );
            rig.at_rest(0, &format!("{how}: Save focused again, at rest"));
        }
    }
}

/// **No flag waits on a disabled control for a later operation** (the reviewer's item). The tracker's `Unfocus { keep_hold }` is shown to
/// every control, a disabled one included (it reports a mark with no focus target), and writes `keeps_hold` into the mark it is
/// shown. A disabled control resets it in the same pass, so it is not there to be read later.
///
/// **Read from the control's state**, not from behaviour: the flag is always taken by the first operation over the control once it
/// is enabled, and that operation is the one that gives it focus, so no frame could show a stale flag (this is why the reset is
/// not seen from outside: the plant that removes it changes no drawn frame). Premise: the operation does write the flag into a mark
/// it is shown.
#[test]
fn a_disabled_control_keeps_no_flag_for_a_later_operation() {
    let mut mark = PressMark::default();
    crate::inert::Unfocus { keep_hold: true }.custom(None, Rectangle::default(), &mut mark);
    assert!(
        mark.keeps_hold,
        "premise: the tracker's operation writes the flag into a mark it is shown"
    );

    let log: Log = Rc::default();
    let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        Font::DEFAULT,
        Pixels(16.0),
        Some("tiny-skia"),
    ))
    .expect("a tiny-skia renderer needs no GPU");
    let mut element: Element<'static, Msg> = ctl(0, Kind::Disabled, &log).into();
    let mut tree = Tree::new(&element);
    let size = Size::new(40.0, 30.0);
    let node = layout::Node::with_children(size, vec![layout::Node::new(size)]);
    element.as_widget_mut().operate(
        &mut tree,
        Layout::new(&node),
        &renderer,
        &mut crate::inert::Unfocus { keep_hold: true },
    );
    let state = tree.state.downcast_ref::<State>();
    assert!(
        state.mark.disabled,
        "premise: the operation reached the disabled control's mark"
    );
    assert!(
        !state.mark.keeps_hold,
        "a disabled control holds the tracker's flag until a later operation reads it"
    );
    let _ = &mut renderer;
}

/// **A control rebuilt with no handler lets go of its hold at the rebuild, in the one block that lets go of its focus and its
/// pointer press** (the reviewer's item: one block, not a second `if`). Read from the control's state: the hold is also cleared by
/// the next event (`update`), by the next operation (`operate`) and never drawn (`status_now`), so no drawn frame, and no
/// sequence of events and operations built from outside, tells the rebuild's clearing from theirs. Premise: the enabled control
/// is focused and holds the key before the rebuild.
#[test]
fn a_control_rebuilt_with_no_handler_lets_go_of_its_hold_at_the_rebuild() {
    let log: Log = Rc::default();
    let enabled: Element<'static, Msg> = ctl(0, Kind::Plain, &log).into();
    let mut tree = Tree::new(&enabled);
    {
        let state = tree.state.downcast_mut::<State>();
        state.is_focused = true;
        state.held = Some(HeldKey::of(
            &keyboard::Key::Named(Named::Space),
            &Physical::Code(Code::Space),
        ));
    }
    let same: Element<'static, Msg> = ctl(0, Kind::Plain, &log).into();
    tree.diff(same.as_widget());
    let state = tree.state.downcast_ref::<State>();
    assert!(
        state.is_focused && state.held.is_some(),
        "premise: a rebuild with a handler keeps the focus and the hold"
    );
    let disabled: Element<'static, Msg> = ctl(0, Kind::Disabled, &log).into();
    tree.diff(disabled.as_widget());
    let state = tree.state.downcast_ref::<State>();
    assert!(
        !state.is_focused,
        "the rebuild without a handler lets go of focus"
    );
    assert!(
        state.held.is_none(),
        "the rebuild without a handler lets go of the held key"
    );
}
