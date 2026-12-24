//! **A control laid out with no size says so, once, in a debug build** (RFC-159 R-3), and **a trial layout does not set it off.**
//!
//! The rule that a control with no width or height is no target is held end to end by `crates/snora/tests/no_size_no_target.rs`. This
//! file holds what only this crate can read: the debug warning (`follow::warn::LOG`, which exists in this crate's own tests).
//!
//! **Debug builds only:** a release build compiles no warning, and these tests expect none there (`SPOKEN`).
//!
//! # Why a trial layout is the case to show
//!
//! A widget that decides between two arrangements (`Row::wrap`, `responsive`, a measuring wrapper) lays its children out more than
//! once, and in a trial a control may be given no room at all. A control that said so then would cry wolf at every frame of every
//! application that wraps. The warning is said from `update`, which is only ever given the **final** layout, and at a redraw.
//!
//! **The probe is validated first** (`the_probe_can_hear_the_warning`): the same control, laid out with no size for good, is heard.

use super::*;
use iced::widget::{container, row, space, text};
use iced::{Font, window};
use iced_core::clipboard;
use iced_core::layout::{Limits, Node};
use iced_runtime::user_interface::{self, State, UserInterface};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Press,
}

fn headless() -> iced::Renderer {
    use iced_core::renderer::Headless;
    iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        Font::DEFAULT,
        Pixels(16.0),
        Some("tiny-skia"),
    ))
    .expect("a tiny-skia renderer needs no GPU")
}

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

/// How many times a debug build says it about one control; a release build, never.
const SPOKEN: usize = if cfg!(debug_assertions) { 1 } else { 0 };

fn plain() -> StyleFn<'static> {
    Box::new(|_theme, _status| button::Style::default())
}

fn ring() -> Ring<'static> {
    Ring {
        color: Box::new(|_| Color::BLACK),
        width: 2.0,
        offset: 0.0,
    }
}

/// A control that says `words`.
fn saying(words: &str) -> Control<'static, Msg> {
    Control::new(text(words.to_owned()), plain(), ring()).on_press(Msg::Press)
}

/// `control` in a box of the given width, which is what is left for it.
fn in_room(control: Control<'static, Msg>, width: f32) -> Element<'static, Msg> {
    row![container(control).width(Length::Fixed(width)).clip(true)].into()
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
        // The trial: the child is given no room, and told its size, and that is thrown away.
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

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn iced_core::Clipboard,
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

/// The runtime's user interface around some root, drawn `frames` times.
fn frames(root: Element<'static, Msg>, frames: usize) {
    let mut renderer = headless();
    let mut ui = UserInterface::build(
        root,
        Size::new(400.0, 100.0),
        user_interface::Cache::default(),
        &mut renderer,
    );
    let mut messages = Vec::new();
    for _ in 0..frames {
        let (state, _) = ui.update(
            &[Event::Window(window::Event::RedrawRequested(
                iced_core::time::Instant::now(),
            ))],
            mouse::Cursor::Unavailable,
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        assert!(matches!(state, State::Updated { .. }));
    }
}

#[test]
fn the_probe_can_hear_the_warning() {
    let _ = said();
    frames(in_room(saying("Save"), 0.4), 1);
    let heard = said();
    assert_eq!(heard.len(), SPOKEN, "{heard:?}");
}

#[test]
fn a_control_with_no_size_says_so_once_naming_its_words() {
    let _ = said();
    frames(in_room(saying("Save the file"), 0.4), 5);
    let heard = said();
    assert_eq!(
        heard.len(),
        SPOKEN,
        "once however many frames are drawn: {heard:?}"
    );
    if cfg!(debug_assertions) {
        assert!(heard[0].contains("Save the file"), "{}", heard[0]);
        assert!(
            heard[0].contains("no room") || heard[0].contains("cannot be seen"),
            "{}",
            heard[0]
        );
    }
}

#[test]
fn a_control_with_an_id_is_named_by_it() {
    let _ = said();
    let control = saying("Save").id(Id::new("save-button"));
    frames(in_room(control, 0.4), 2);
    let heard = said();
    assert_eq!(heard.len(), SPOKEN, "{heard:?}");
    if cfg!(debug_assertions) {
        assert!(heard[0].contains("save-button"), "{}", heard[0]);
    }
}

#[test]
fn each_control_says_it_once_and_not_the_others() {
    let _ = said();
    let root: Element<'static, Msg> = row![
        container(saying("First"))
            .width(Length::Fixed(0.4))
            .clip(true),
        container(saying("Second")).width(Length::Fixed(120.0)),
        container(saying("Third"))
            .width(Length::Fixed(0.4))
            .clip(true),
    ]
    .into();
    frames(root, 3);
    let heard = said();
    assert_eq!(heard.len(), 2 * SPOKEN, "{heard:?}");
    if cfg!(debug_assertions) {
        assert!(heard.iter().any(|m| m.contains("First")));
        assert!(heard.iter().any(|m| m.contains("Third")));
        assert!(!heard.iter().any(|m| m.contains("Second")));
    }
}

/// **A trial layout does not set it off:** the control is given no room in the trial, and has its room in the layout that is used.
#[test]
fn a_trial_layout_in_which_a_control_is_briefly_no_size_says_nothing() {
    let _ = said();
    let root: Element<'static, Msg> = Trial {
        child: row![saying("Save")].into(),
    }
    .into();
    frames(root, 3);
    assert_eq!(said(), Vec::<String>::new());
}

#[test]
fn a_control_with_room_a_disabled_one_and_a_sliver_of_a_pixel_say_nothing() {
    let _ = said();
    let disabled = Control::new(text("Off"), plain(), ring()).on_press_maybe(None);
    let root: Element<'static, Msg> = row![
        container(saying("Fine")).width(Length::Fixed(120.0)),
        container(disabled).width(Length::Fixed(0.4)).clip(true),
        container(saying("Sliver"))
            .width(Length::Fixed(1.0))
            .clip(true),
        space().width(Length::Fixed(1.0)),
    ]
    .into();
    frames(root, 3);
    assert_eq!(said(), Vec::<String>::new());
}
