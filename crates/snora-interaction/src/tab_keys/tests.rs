//! What [`TabKeys`] takes, what it leaves, and what a debug build says (RFC-161).
//!
//! The behaviour of the move itself (the same stops in the same order as `traverse`, through menus and lists) is held end to end by
//! `crates/snora/tests/tab_answered.rs`, which has a whole window to draw. This file holds what only this crate can read: the plain-Tab
//! rule, the per-thread depth, and the debug note (`follow::warn::LOG`, which exists in this crate's own tests).
//!
//! **Debug builds only for the note:** a release build compiles none of it, and these tests expect none there (`SPOKEN`).
//!
//! **The probe is validated first** (`the_probe_can_hear_the_note`): the same widget, in a window it does not fill, is heard.
//!
//! **A trial layout does not set it off.** A widget that lays its child out more than once (`responsive`, a wrapping row) gives it
//! other sizes than the window's in the trial. The note is said from `update`, which is only ever given the final layout, and only for a
//! Tab. `a_trial_layout_says_nothing` lays a `TabKeys` out twice, the first time in no room at all, and presses Tab where it fills.

use super::*;
use crate::{Control, Ring, StyleFn};
use iced::keyboard::key::{Code, Physical};
use iced::keyboard::{Location, Modifiers};
use iced::widget::button;
use iced::widget::{column, container, text};
use iced::{Color, Font, Pixels};
use iced_core::clipboard;
use iced_core::layout::{Limits, Node};
use iced_core::renderer::Headless;
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Id, Operation};
use iced_runtime::user_interface::{self, UserInterface};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Press,
}

const WINDOW: Size = Size::new(400.0, 200.0);

/// How many times a debug build says it; a release build, never.
const SPOKEN: usize = if cfg!(debug_assertions) { 1 } else { 0 };

fn said() -> Vec<String> {
    #[cfg(debug_assertions)]
    {
        crate::follow::warn::LOG.with(|log| std::mem::take(&mut *log.borrow_mut()))
    }
    #[cfg(not(debug_assertions))]
    {
        Vec::new()
    }
}

fn headless() -> iced::Renderer {
    iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        Font::DEFAULT,
        Pixels(16.0),
        Some("tiny-skia"),
    ))
    .expect("a tiny-skia renderer needs no GPU")
}

fn control(words: &str) -> Element<'static, Msg> {
    let style: StyleFn<'static> = Box::new(|_theme, _status| button::Style::default());
    Control::new(
        text(words.to_owned()),
        style,
        Ring {
            color: Box::new(|_| Color::BLACK),
            width: 2.0,
            offset: 0.0,
        },
    )
    .on_press(Msg::Press)
    .into()
}

/// Three controls in a column, as wide and as high as they need and no more.
fn three() -> Element<'static, Msg> {
    column![control("one"), control("two"), control("three")].into()
}

/// The same, made to fill the window.
fn three_filling() -> Element<'static, Msg> {
    container(three())
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

struct Rig {
    ui: UserInterface<'static, Msg, Theme, iced::Renderer>,
    renderer: iced::Renderer,
    messages: Vec<Msg>,
}

impl Rig {
    fn new(root: Element<'static, Msg>) -> Self {
        let mut renderer = headless();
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
        }
    }

    /// The press of `key` with `modifiers`, as the window loop delivers it, and what it came to.
    fn key(&mut self, key: Named, modifiers: Modifiers) -> (iced_core::event::Status, bool) {
        let event = Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(key),
            modified_key: keyboard::Key::Named(key),
            physical_key: Physical::Code(Code::Tab),
            location: Location::Standard,
            modifiers,
            repeat: false,
            text: None,
        });
        let (state, statuses) = self.ui.update(
            &[event],
            mouse::Cursor::Unavailable,
            &mut self.renderer,
            &mut clipboard::Null,
            &mut self.messages,
        );
        let redraw = matches!(
            state,
            user_interface::State::Updated {
                redraw_request: iced_core::window::RedrawRequest::NextFrame,
                ..
            }
        );
        (statuses[0], redraw)
    }

    fn tab(&mut self) -> (iced_core::event::Status, bool) {
        self.key(Named::Tab, Modifiers::empty())
    }

    /// Which focus targets have focus, in `operate`'s order.
    fn focused(&mut self) -> Vec<usize> {
        struct Collect(Vec<bool>);
        impl Operation for Collect {
            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
                operate(self);
            }
            fn focusable(
                &mut self,
                _id: Option<&Id>,
                _bounds: Rectangle,
                state: &mut dyn Focusable,
            ) {
                self.0.push(state.is_focused());
            }
        }
        let mut found = Collect(Vec::new());
        self.ui.operate(&self.renderer, &mut found);
        found
            .0
            .iter()
            .enumerate()
            .filter(|(_, f)| **f)
            .map(|(i, _)| i)
            .collect()
    }
}

/// A widget that takes every plain Tab, as an editor with a binding for it does.
struct Takes;
impl Widget<Msg, Theme, iced::Renderer> for Takes {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(10.0), Length::Fixed(10.0))
    }
    fn layout(&mut self, _: &mut Tree, _: &iced::Renderer, limits: &Limits) -> Node {
        Node::new(limits.resolve(Length::Fixed(10.0), Length::Fixed(10.0), Size::ZERO))
    }
    fn update(
        &mut self,
        _: &mut Tree,
        event: &Event,
        _: Layout<'_>,
        _: mouse::Cursor,
        _: &iced::Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Msg>,
        _: &Rectangle,
    ) {
        if plain_tab(event).is_some() {
            shell.capture_event();
        }
    }
    fn draw(
        &self,
        _: &Tree,
        _: &mut iced::Renderer,
        _: &Theme,
        _: &renderer::Style,
        _: Layout<'_>,
        _: mouse::Cursor,
        _: &Rectangle,
    ) {
    }
}

/// A widget that lays its child out **twice**: first with no room at all (the trial), then with the room it was given.
struct Trial<'a> {
    child: Element<'a, Msg>,
}

impl Widget<Msg, Theme, iced::Renderer> for Trial<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::stateless()
    }

    fn state(&self) -> tree::State {
        tree::State::None
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.child)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.child));
    }

    fn size(&self) -> Size<Length> {
        self.child.as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &iced::Renderer, limits: &Limits) -> Node {
        let _ = self.child.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &Limits::new(Size::ZERO, Size::ZERO),
        );
        let node = self
            .child
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        Node::with_children(node.size(), vec![node])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.child.as_widget_mut().operate(
            &mut tree.children[0],
            layout.children().next().expect("the trial has a child"),
            renderer,
            operation,
        );
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Msg>,
        viewport: &Rectangle,
    ) {
        self.child.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout.children().next().expect("the trial has a child"),
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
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
        self.child.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout.children().next().expect("the trial has a child"),
            cursor,
            viewport,
        );
    }
}

impl<'a> From<Trial<'a>> for Element<'a, Msg> {
    fn from(trial: Trial<'a>) -> Self {
        Element::new(trial)
    }
}

// ---------------------------------------------------------------------------------------------
// The key: which presses are Tab
// ---------------------------------------------------------------------------------------------

fn press(key: Named, modifiers: Modifiers) -> Event {
    Event::Keyboard(keyboard::Event::KeyPressed {
        key: keyboard::Key::Named(key),
        modified_key: keyboard::Key::Named(key),
        physical_key: Physical::Code(Code::Tab),
        location: Location::Standard,
        modifiers,
        repeat: false,
        text: None,
    })
}

/// **Plain Tab and Shift+Tab are Tab, and nothing else is** (RFC-116 R-2): Ctrl, Alt or the logo key, alone or with Shift, make it
/// not Tab, and neither is another key. The direction is Shift's.
#[test]
fn only_a_plain_tab_is_tab() {
    assert_eq!(
        plain_tab(&press(Named::Tab, Modifiers::empty())),
        Some(true)
    );
    assert_eq!(plain_tab(&press(Named::Tab, Modifiers::SHIFT)), Some(false));
    for modifier in [Modifiers::CTRL, Modifiers::ALT, Modifiers::LOGO] {
        assert_eq!(
            plain_tab(&press(Named::Tab, modifier)),
            None,
            "{modifier:?}"
        );
        assert_eq!(
            plain_tab(&press(Named::Tab, modifier | Modifiers::SHIFT)),
            None,
            "{modifier:?} with Shift"
        );
    }
    assert_eq!(plain_tab(&press(Named::F6, Modifiers::empty())), None);
    assert_eq!(plain_tab(&press(Named::Escape, Modifiers::SHIFT)), None);
    assert_eq!(
        plain_tab(&Event::Keyboard(keyboard::Event::KeyReleased {
            key: keyboard::Key::Named(Named::Tab),
            modified_key: keyboard::Key::Named(Named::Tab),
            physical_key: Physical::Code(Code::Tab),
            location: Location::Standard,
            modifiers: Modifiers::empty(),
        })),
        None,
        "the release is not Tab"
    );
}

// ---------------------------------------------------------------------------------------------
// What it takes, and what it leaves
// ---------------------------------------------------------------------------------------------

/// A `TabKeys` that fills the window takes Tab, moves focus one stop, and asks for the next frame (RFC-147: the ring and the scroll
/// into view are made at that redraw).
#[test]
fn a_page_that_fills_the_window_takes_tab_and_asks_for_the_next_frame() {
    let _ = said();
    let mut rig = Rig::new(TabKeys::new(three_filling()).into());
    assert_eq!(rig.focused(), Vec::<usize>::new());
    let (status, redraw) = rig.tab();
    assert_eq!(status, iced_core::event::Status::Captured);
    assert!(redraw, "a taken Tab must ask for the next frame");
    assert_eq!(rig.focused(), vec![0]);
    let _ = rig.tab();
    assert_eq!(rig.focused(), vec![1]);
    let _ = rig.key(Named::Tab, Modifiers::SHIFT);
    assert_eq!(rig.focused(), vec![0], "Shift+Tab goes back");
    assert!(said().is_empty(), "nothing to say where it fills");
}

/// Ctrl, Alt and the logo key with Tab are **not taken**: they reach the application, and focus stays. The premise sits beside them in
/// the same rig: the plain Tab is taken and moves, and F5, which nothing takes, asks for no redraw.
#[test]
fn ctrl_alt_and_logo_with_tab_reach_the_application() {
    let mut rig = Rig::new(TabKeys::new(three_filling()).into());
    let (status, _) = rig.tab();
    assert_eq!(
        (status, rig.focused()),
        (iced_core::event::Status::Captured, vec![0]),
        "the premise: a plain Tab is taken and moves"
    );
    for modifier in [Modifiers::CTRL, Modifiers::ALT, Modifiers::LOGO] {
        for shift in [Modifiers::empty(), Modifiers::SHIFT] {
            let (status, redraw) = rig.key(Named::Tab, modifier | shift);
            assert_eq!(status, iced_core::event::Status::Ignored, "{modifier:?}");
            assert!(!redraw, "{modifier:?}");
            assert_eq!(rig.focused(), vec![0], "{modifier:?} moved focus");
        }
    }
    let (status, redraw) = rig.key(Named::F5, Modifiers::empty());
    assert_eq!((status, redraw), (iced_core::event::Status::Ignored, false));
}

/// A widget in the content that takes the key keeps it: `TabKeys` offers the content the event first and leaves a captured one alone.
#[test]
fn a_content_that_takes_tab_keeps_it() {
    let taker: Element<'static, Msg> = Element::new(Takes);
    let root: Element<'static, Msg> =
        TabKeys::new(iced::widget::stack![three_filling(), taker]).into();
    let mut rig = Rig::new(root);
    let (status, redraw) = rig.tab();
    assert_eq!(status, iced_core::event::Status::Captured);
    assert!(!redraw, "it was not TabKeys that took it");
    assert_eq!(
        rig.focused(),
        Vec::<usize>::new(),
        "focus moved though a widget took Tab"
    );
}

/// **Only the outermost acts.** Two `TabKeys`, one inside the other: one press moves one stop, not two; and the inner one, which does not
/// fill the window, says nothing, because it is not the one that would have to.
#[test]
fn only_the_outermost_acts_and_the_inner_one_says_nothing() {
    let _ = said();
    let inner = TabKeys::new(three());
    let root: Element<'static, Msg> = TabKeys::whole_view(inner).into();
    let mut rig = Rig::new(root);
    let (status, _) = rig.tab();
    assert_eq!(status, iced_core::event::Status::Captured);
    assert_eq!(rig.focused(), vec![0], "one stop for one press");
    let _ = rig.tab();
    assert_eq!(rig.focused(), vec![1]);
    assert!(said().is_empty(), "{:?}", said());
}

/// The depth is given back whatever happens in between: after a content that panics, the next `TabKeys` is not nested.
#[test]
fn the_depth_is_given_back_after_a_panic() {
    let (_outer, nested) = Inside::enter();
    assert!(!nested);
    {
        let (_inner, nested) = Inside::enter();
        assert!(nested, "inside one, another is nested");
    }
    drop(_outer);
    let panicked = std::panic::catch_unwind(|| {
        let (_guard, nested) = Inside::enter();
        assert!(!nested);
        panic!("the content failed");
    });
    assert!(panicked.is_err());
    let (_again, nested) = Inside::enter();
    assert!(!nested, "a panic left the depth raised");
}

// ---------------------------------------------------------------------------------------------
// `render` that is not the whole window, and the application's own whole view
// ---------------------------------------------------------------------------------------------

/// **The probe can hear the note.** A page that does not fill its window, Tab pressed: it is not taken, focus does not move, and a
/// debug build says so.
#[test]
fn the_probe_can_hear_the_note() {
    let _ = said();
    let mut rig = Rig::new(TabKeys::new(three()).into());
    let (status, redraw) = rig.tab();
    assert_eq!(
        status,
        iced_core::event::Status::Ignored,
        "the key goes on to the application"
    );
    assert!(!redraw);
    assert_eq!(
        rig.focused(),
        Vec::<usize>::new(),
        "focus must not move: the page is not the whole window"
    );
    let heard = said();
    assert_eq!(heard.len(), SPOKEN, "{heard:?}");
    if cfg!(debug_assertions) {
        assert!(
            heard[0].contains("answer_tab"),
            "it must name the function: {}",
            heard[0]
        );
    }
}

/// **Once, however many presses** (and not for a key that is not Tab).
#[test]
fn the_note_is_said_once() {
    let _ = said();
    let mut rig = Rig::new(TabKeys::new(three()).into());
    let _ = rig.key(Named::F5, Modifiers::empty());
    assert!(said().is_empty(), "a key that is not Tab says nothing");
    for _ in 0..5 {
        let _ = rig.tab();
    }
    let _ = rig.key(Named::Tab, Modifiers::SHIFT);
    let heard = said();
    assert_eq!(heard.len(), SPOKEN, "{heard:?}");
}

/// **A press that the application's own widget took is not the note's:** the note is for a Tab that nothing took. The widget that
/// takes it is beside the page in a column, which offers an event to every child, the taken one too, so the page is given a Tab that is
/// already captured. (A `stack` stops at the first layer that takes an event, and would never give it to the page at all.)
#[test]
fn a_tab_that_was_taken_before_says_nothing() {
    let _ = said();
    let taker: Element<'static, Msg> = Element::new(Takes);
    let root: Element<'static, Msg> = column![taker, Element::from(TabKeys::new(three()))].into();
    let mut rig = Rig::new(root);
    let (status, redraw) = rig.tab();
    assert_eq!(status, iced_core::event::Status::Captured);
    assert!(!redraw, "it was not TabKeys that took it");
    assert_eq!(rig.focused(), Vec::<usize>::new());
    assert!(said().is_empty(), "{:?}", said());
}

/// **The application's own whole view acts wherever it is,** whatever its size: no note, one stop per press.
#[test]
fn a_whole_view_acts_where_it_does_not_fill_the_window() {
    let _ = said();
    let mut rig = Rig::new(TabKeys::whole_view(three()).into());
    let (status, redraw) = rig.tab();
    assert_eq!((status, redraw), (iced_core::event::Status::Captured, true));
    assert_eq!(rig.focused(), vec![0]);
    assert!(said().is_empty());
}

/// **A trial layout does not set it off.** The page is laid out twice, the first time in no room at all, and fills the window in the
/// layout that is used: Tab is taken, focus moves, and nothing is said. The probe that can hear is `the_probe_can_hear_the_note`.
#[test]
fn a_trial_layout_says_nothing() {
    let _ = said();
    let root: Element<'static, Msg> = Trial {
        child: TabKeys::new(three_filling()).into(),
    }
    .into();
    let mut rig = Rig::new(root);
    let (status, _) = rig.tab();
    assert_eq!(status, iced_core::event::Status::Captured);
    assert_eq!(rig.focused(), vec![0]);
    assert!(said().is_empty(), "{:?}", said());
}
