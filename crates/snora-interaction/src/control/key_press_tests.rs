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
