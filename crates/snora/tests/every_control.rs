//! Every snora control can be reached and pressed from the keyboard, shows
//! where it is, and is as big as RFC-115 says (RFC-116 R-1 Unit 3).
//!
//! The second half of this file (from "sizes") is the target and icon rules;
//! the first is the keyboard probe, described next.
//!
//! # What each control must do
//!
//! Unit 0's probe, applied to every control that used to be a `button`:
//!
//! 1. **Tab reaches it.** The runtime's own `focus_next`, run against the
//!    rendered tree, lands on it, and `find_focused` returns *its* id.
//! 2. **Enter and Space press it, and publish what a click publishes.**
//!    Two ways in must not mean two messages out. Nothing is published
//!    before the control has focus.
//! 3. **The ring draws at 3:1 or better against what it covers**, read
//!    from the pixels (WCAG 1.4.11), in every stock theme on the unstyled
//!    path and in every preset on the design path.
//! 4. **A disabled control is not a focus target** (design `*_maybe`
//!    with `None`).
//!
//! # How the controls are found
//!
//! Not by name. The tree reports every focus target and where it is, in
//! tree order, so each subject says how many targets it has and what each
//! one publishes. A control that stopped registering would make the count
//! come up short, and one that registered under the wrong id would fail
//! `find_focused`.
//!
//! # How the ring is measured
//!
//! The control is focused by Tab, the cursor is parked away so no
//! hover is in the frame, and two frames are compared: the pixels that
//! changed *are* the ring. On each of the control's four sides, the
//! changed pixels are compared with what was under them in the unfocused
//! frame, and the weakest is the figure. That reads "the ring against what
//! it covers" for any control on any surface, without the test having to
//! know what is behind it.
//!
//! # The renderer
//!
//! Focus and key tests use tiny-skia through the runtime's own
//! `UserInterface`, which needs no GPU, and do not follow
//! `ICED_TEST_BACKEND`. The ring tests do (they use the simulator).

#![cfg(feature = "widgets")]

use iced::widget::{column, row, space};
use iced::{Element, Font, Length, Pixels, Point, Rectangle, Size, Theme, mouse};
use iced_runtime::core::clipboard;
use iced_runtime::core::widget::operation::{self, Outcome, focusable};
use iced_runtime::core::widget::{Id, Operation};
use iced_runtime::core::{Event, renderer::Headless, widget::operation::Focusable};
use iced_runtime::user_interface::{self, UserInterface};

use snora::{AppLayout, LayoutDirection, render};

mod common;
#[cfg(feature = "design")]
use common::subjects::designed;
use common::subjects::{
    AWAY, MENU_MESSAGES, Msg, ON_MENU, ON_TAB, Subject, WINDOW, menu, msg, rail, subject, tab_bar,
    toast_layout, unstyled,
};
use common::tab_router::tab_router;
use common::{Frame, NON_TEXT_MIN, color_of, contrast_ratio, frame_pixels, simulator};

// ---- the runtime's own interface ------------------------------------------

struct Rig {
    ui: UserInterface<'static, Msg, Theme, iced::Renderer>,
    renderer: iced::Renderer,
    messages: Vec<Msg>,
    cursor: mouse::Cursor,
}

impl Rig {
    fn new(root: Element<'static, Msg>) -> Self {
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
        }
    }

    /// Rebuilds around a different root, **keeping the widget tree's
    /// state** — what happens every time an application's `view` runs
    /// after its `update`.
    fn rebuilt(self, root: Element<'static, Msg>) -> Self {
        let mut renderer = self.renderer;
        let ui = UserInterface::build(root, WINDOW, self.ui.into_cache(), &mut renderer);
        Self {
            ui,
            renderer,
            messages: self.messages,
            cursor: self.cursor,
        }
    }

    fn deliver(&mut self, events: &[Event]) {
        let _ = self.ui.update(
            events,
            self.cursor,
            &mut self.renderer,
            &mut clipboard::Null,
            &mut self.messages,
        );
    }

    /// A rig that draws on the renderer the run asked for (`ICED_TEST_BACKEND`, default
    /// tiny-skia), for the ring tests, which follow it.
    fn for_frames(root: Element<'static, Msg>) -> Self {
        let wanted = std::env::var("ICED_TEST_BACKEND").unwrap_or_else(|_| "tiny-skia".to_owned());
        let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
            Font::DEFAULT,
            Pixels(16.0),
            Some(&wanted),
        ))
        .expect("the requested renderer starts");
        assert_eq!(
            Headless::name(&renderer),
            wanted,
            "another renderer drew: not the pixels under test"
        );
        let ui = UserInterface::build(
            root,
            WINDOW,
            user_interface::Cache::default(),
            &mut renderer,
        );
        let mut rig = Self {
            ui,
            renderer,
            messages: Vec::new(),
            cursor: mouse::Cursor::Unavailable,
        };
        // What the runtime sends before every draw: it is also what lets the overlay's
        // layout exist before the first frame.
        rig.deliver(&[Event::Window(
            iced_runtime::core::window::Event::RedrawRequested(
                iced_runtime::core::time::Instant::now(),
            ),
        )]);
        rig
    }

    /// The frame as drawn now, in the units [`Frame`] uses (scale 2).
    fn frame(&mut self, theme: &Theme) -> Frame {
        use iced::theme::Base;
        let base = theme.base();
        self.ui.draw(
            &mut self.renderer,
            theme,
            &iced_runtime::core::renderer::Style {
                text_color: base.text_color,
            },
            self.cursor,
        );
        let scale = Frame::SCALE;
        let (width, height) = (
            (WINDOW.width * scale) as u32,
            (WINDOW.height * scale) as u32,
        );
        let rgba = Headless::screenshot(
            &mut self.renderer,
            Size::new(width, height),
            scale,
            base.background_color,
        );
        Frame {
            renderer: Headless::name(&self.renderer),
            width,
            height,
            rgba,
        }
    }

    fn key(&mut self, key: iced::keyboard::key::Named) {
        self.deliver(&[iced_test::simulator::press_key(key, None)]);
    }

    /// A plain named key, and the `Status` the interface gave it.
    fn press(&mut self, key: iced::keyboard::key::Named) -> iced_runtime::core::event::Status {
        self.press_with(key, iced::keyboard::Modifiers::empty())
    }

    fn press_with(
        &mut self,
        key: iced::keyboard::key::Named,
        modifiers: iced::keyboard::Modifiers,
    ) -> iced_runtime::core::event::Status {
        let event = Event::Keyboard(iced::keyboard::Event::KeyPressed {
            key: iced::keyboard::Key::Named(key),
            modified_key: iced::keyboard::Key::Named(key),
            physical_key: iced::keyboard::key::Physical::Unidentified(
                iced::keyboard::key::NativeCode::Unidentified,
            ),
            location: iced::keyboard::Location::Standard,
            modifiers,
            text: None,
            repeat: false,
        });
        let (_, statuses) = self.ui.update(
            &[event],
            self.cursor,
            &mut self.renderer,
            &mut clipboard::Null,
            &mut self.messages,
        );
        statuses[0]
    }

    fn click(&mut self, at: Point) {
        self.cursor = mouse::Cursor::Available(at);
        self.deliver(&[Event::Mouse(mouse::Event::CursorMoved { position: at })]);
        self.deliver(&[Event::Mouse(mouse::Event::ButtonPressed(
            mouse::Button::Left,
        ))]);
        self.deliver(&[Event::Mouse(mouse::Event::ButtonReleased(
            mouse::Button::Left,
        ))]);
    }

    /// Runs an operation to completion, as the window loop does:
    /// `focus_next` is two-pass, and one pass focuses nothing.
    fn run<T: 'static>(&mut self, operation: impl Operation<T> + 'static) -> Option<T> {
        let mut current: Box<dyn Operation<T>> = Box::new(operation);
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

    fn targets(&mut self) -> Vec<Target> {
        let mut found = Collect::default();
        self.ui.operate(&self.renderer, &mut found);
        found.0
    }

    fn tab(&mut self, times: usize) {
        for _ in 0..times {
            let _ = self.run(focusable::focus_next::<()>());
        }
    }

    /// Tab **as the router hands it to the runtime**: `snora::keyboard::traverse`, whose task is taken apart and the operation inside
    /// run on this interface. `tab` is iced's own `focus_next`; an application that wires `traverse` (the book's recipe) is moved by
    /// this one, and a control that `traverse` skips is reached by the other and not by this.
    fn traverse_tab(&mut self, times: usize) {
        use iced::futures::StreamExt;
        for _ in 0..times {
            let task = snora::keyboard::traverse::<Msg>(
                iced::keyboard::Key::Named(iced::keyboard::key::Named::Tab),
                iced::keyboard::Modifiers::empty(),
            )
            .expect("Tab is claimed");
            let mut stream = iced_runtime::task::into_stream(task).expect("a task with work in it");
            let Some(iced_runtime::Action::Widget(op)) =
                iced::futures::executor::block_on(stream.next())
            else {
                panic!("traverse did not produce a widget operation");
            };
            let _ = self.run(op);
        }
    }

    fn tab_by(&mut self, how: Tabbing, times: usize) {
        match how {
            Tabbing::FocusNext => self.tab(times),
            Tabbing::Traverse => self.traverse_tab(times),
        }
    }
}

/// What moves focus in a keyboard test.
#[derive(Clone, Copy, Debug)]
enum Tabbing {
    /// iced's `focus_next`: every focusable in the tree.
    FocusNext,
    /// `snora::keyboard::traverse`: what the router hands the runtime for Tab. Built by the design-gated test only.
    #[cfg_attr(not(feature = "design"), allow(dead_code))]
    Traverse,
}

struct Target {
    id: Option<Id>,
    bounds: Rectangle,
    focused: bool,
}

#[derive(Default)]
struct Collect(Vec<Target>);

impl Operation for Collect {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        self.0.push(Target {
            id: id.cloned(),
            bounds,
            focused: state.is_focused(),
        });
    }
}

/// Tab, Enter and Space, for every target of one subject. Returns what
/// went wrong, so one run reports everything.
fn keyboard_failures(context: &str, subject: &Subject) -> Vec<String> {
    keyboard_failures_by(context, subject, Tabbing::FocusNext)
}

/// The same, with the Tab that is asked for.
fn keyboard_failures_by(context: &str, subject: &Subject, how: Tabbing) -> Vec<String> {
    use iced::keyboard::key::Named;

    let mut failures = Vec::new();
    let n = subject.publishes.len();
    let fresh = || Rig::new(subject.element());

    let mut rig = fresh();
    let targets = rig.targets();
    if targets.len() != n {
        failures.push(format!(
            "{context} / {}: {} focus target(s), expected {n} — Tab cannot reach what is \
             not registered, or reaches something that does nothing",
            subject.name,
            targets.len(),
        ));
        return failures;
    }
    if targets.iter().any(|t| t.id.is_none()) {
        failures.push(format!("{context} / {}: a target has no id", subject.name));
        return failures;
    }
    if rig.run(focusable::find_focused()).is_some() {
        failures.push(format!(
            "{context} / {}: something is focused before any Tab",
            subject.name
        ));
    }

    // Nothing focused: Enter publishes nothing.
    rig.key(Named::Enter);
    if !rig.messages.is_empty() {
        failures.push(format!(
            "{context} / {}: Enter published {:?} with nothing focused",
            subject.name, rig.messages
        ));
    }

    for k in 0..n {
        let want = &subject.publishes[k];

        // Tab lands on target k, and the runtime agrees which it is.
        let mut rig = fresh();
        rig.tab_by(how, k + 1);
        let now = rig.targets();
        let flags: Vec<bool> = now.iter().map(|t| t.focused).collect();
        let expected: Vec<bool> = (0..n).map(|i| i == k).collect();
        if flags != expected {
            failures.push(format!(
                "{context} / {} #{k}: after {} Tab(s) the focus flags are {flags:?}, expected {expected:?}",
                subject.name,
                k + 1,
            ));
            continue;
        }
        // The id comes from this same tree: a control's id is made when it
        // is built, so another build's would never match.
        if rig.run(focusable::find_focused()).as_ref() != now[k].id.as_ref() {
            failures.push(format!(
                "{context} / {} #{k}: Tab focused target {k}, but find_focused returns another id",
                subject.name,
            ));
        }

        // Enter and Space publish what a click publishes.
        for (name, key) in [("Enter", Named::Enter), ("Space", Named::Space)] {
            let mut rig = fresh();
            rig.tab_by(how, k + 1);
            rig.key(key);
            let expected = if subject.silent_press {
                Vec::new()
            } else {
                vec![want.clone()]
            };
            if rig.messages != expected {
                failures.push(format!(
                    "{context} / {} #{k}: {name} published {:?}, expected {expected:?}",
                    subject.name, rig.messages
                ));
            }
        }
        let mut rig = fresh();
        let at = rig.targets()[k].bounds.center();
        rig.click(at);
        if rig.messages != vec![want.clone()] {
            failures.push(format!(
                "{context} / {} #{k}: a click published {:?}, expected {want:?}",
                subject.name, rig.messages
            ));
        }
    }
    failures
}

// ---- the zones (RFC-126) -----------------------------------------------------

/// One control in each of the four zones of the frame, inset so that a ring is not cut by the window.
/// F6 must reach each in turn, with the ring at the same 3:1 floor as for Tab.
fn zone_layout(
    control: impl Fn(&'static str) -> Element<'static, Msg>,
) -> AppLayout<Element<'static, Msg>, Msg> {
    let boxed = |label: &'static str| -> Element<'static, Msg> {
        iced::widget::container(control(label)).padding(24).into()
    };
    AppLayout::new(boxed("body"))
        .header(boxed("header"))
        .side_bar(boxed("sidebar"))
        .footer(boxed("footer"))
}

impl Rig {
    /// F6 (or Shift+F6) through the public binding, as an application routes it.
    fn f6(&mut self, shift: bool) {
        use iced::futures::StreamExt;
        let modifiers = if shift {
            iced::keyboard::Modifiers::SHIFT
        } else {
            iced::keyboard::Modifiers::empty()
        };
        let cycle = snora::keyboard::cycle_zones(
            iced::keyboard::Key::Named(iced::keyboard::key::Named::F6),
            modifiers,
        )
        .expect("F6 is claimed");
        let task = snora::keyboard::focus_zone::<Msg>(cycle);
        let mut stream = iced_runtime::task::into_stream(task).expect("a task with work in it");
        while let Some(action) = iced::futures::executor::block_on(stream.next()) {
            let mut op = match action {
                iced_runtime::Action::Widget(op) => op,
                // The redraw a focus task asks for after its operation (RFC-147).
                iced_runtime::Action::Window(iced_runtime::window::Action::RedrawAll) => continue,
                _ => panic!("focus_zone produced something other than a focus move and a redraw"),
            };
            loop {
                self.ui
                    .operate(&self.renderer, &mut operation::black_box(op.as_mut()));
                match op.finish() {
                    Outcome::None | Outcome::Some(()) => break,
                    Outcome::Chain(next) => op = next,
                }
            }
        }
    }
}

fn zone_failures(
    context: &str,
    theme: &Theme,
    scene: &dyn Fn() -> Element<'static, Msg>,
) -> Vec<String> {
    // Logical order: header, sidebar, body, footer; the tree's order differs (the sidebar is
    // beside the body), so find each control by its place in the tree.
    let mut failures = Vec::new();
    let mut plain_rig = Rig::for_frames(scene());
    let targets = plain_rig.targets();
    if targets.len() != 4 {
        return vec![format!(
            "{context} / zones: {} focus targets, expected 4",
            targets.len()
        )];
    }
    let plain = plain_rig.frame(theme);
    // Tree order is header, sidebar, body, footer in LTR.
    for (k, zone) in ["header", "sidebar", "body", "footer"].iter().enumerate() {
        let mut rig = Rig::for_frames(scene());
        for _ in 0..=k {
            rig.f6(false);
        }
        let flags: Vec<bool> = rig.targets().iter().map(|t| t.focused).collect();
        let expected: Vec<bool> = (0..4).map(|i| i == k).collect();
        if flags != expected {
            failures.push(format!(
                "{context} / {zone}: after {} F6 the focus flags are {flags:?}, expected {expected:?}",
                k + 1
            ));
            continue;
        }
        let focused = rig.frame(theme);
        match ring_contrast(&plain, &focused, targets[k].bounds, 10.0) {
            Err(why) => failures.push(format!("{context} / {zone}: {why}")),
            Ok(ratio) if ratio < NON_TEXT_MIN => failures.push(format!(
                "{context} / {zone}: the ring is {ratio:.2}:1 against what it covers, under {NON_TEXT_MIN}"
            )),
            Ok(_) => {}
        }
    }
    // Shift+F6 from nothing is the last zone; and it never presses.
    let mut rig = Rig::for_frames(scene());
    rig.f6(true);
    let last: Vec<bool> = rig.targets().iter().map(|t| t.focused).collect();
    if last != vec![false, false, false, true] {
        failures.push(format!(
            "{context} / Shift+F6 from nothing focused {last:?}, expected the footer"
        ));
    }
    if !rig.messages.is_empty() {
        failures.push(format!("{context}: F6 published {:?}", rig.messages));
    }
    failures
}

#[test]
fn every_zone_is_reached_by_f6_with_its_ring_on_every_stock_theme() {
    let mut failures = Vec::new();
    for theme in Theme::ALL {
        failures.extend(zone_failures(&format!("stock {theme}"), theme, &|| {
            render(zone_layout(|label| {
                snora::control(iced::widget::text(label), snora::LayoutDirection::Ltr)
                    .on_press(msg(label))
                    .into()
            }))
        }));
    }
    assert_no_failures("zone", failures);
}

#[cfg(feature = "design")]
#[test]
fn every_zone_is_reached_by_f6_with_its_ring_in_every_preset() {
    let mut failures = Vec::new();
    for (preset, tokens) in presets() {
        let theme = snora::design::theme(tokens);
        failures.extend(zone_failures(preset, &theme, &|| {
            snora::design::render(
                zone_layout(move |label| {
                    snora::design::control(
                        tokens,
                        iced::widget::text(label),
                        snora::LayoutDirection::Ltr,
                    )
                    .on_press(msg(label))
                    .into()
                }),
                tokens,
            )
        }));
    }
    assert_no_failures("zone", failures);
}

// ---- an id (RFC-127) ---------------------------------------------------------

/// A `snora::control` given an id: iced's `focus(id)` must focus it, show its ring (at the same
/// 3:1 floor as for Tab), and Enter must then press it once.
struct IdSubject {
    name: &'static str,
    id: &'static str,
    publishes: &'static str,
    build: Box<dyn Fn() -> Element<'static, Msg>>,
}

fn id_subjects() -> Vec<IdSubject> {
    vec![
        IdSubject {
            name: "control: plain text",
            id: "plain",
            publishes: "plain",
            build: Box::new(|| {
                iced::widget::container(
                    snora::control(iced::widget::text("Open"), snora::LayoutDirection::Ltr)
                        .on_press(msg("plain"))
                        .id("plain"),
                )
                .padding(24)
                .into()
            }),
        },
        IdSubject {
            name: "control: glyph beside a label",
            id: "glyph",
            publishes: "open",
            build: Box::new(|| {
                iced::widget::container(common::aaai_cases::glyph_label_engine_id(
                    msg("open"),
                    "glyph",
                ))
                .padding(24)
                .into()
            }),
        },
        IdSubject {
            name: "control: file-tree row, Fill",
            id: "tree",
            publishes: "tree",
            build: Box::new(|| {
                iced::widget::container(common::aaai_cases::tree_row_engine_id(msg("tree"), "tree"))
                    .padding(24)
                    .into()
            }),
        },
    ]
}

#[cfg(feature = "design")]
fn designed_id_subjects(tokens: &'static snora::design::Tokens) -> Vec<IdSubject> {
    vec![
        IdSubject {
            name: "design control: plain text",
            id: "plain",
            publishes: "plain",
            build: Box::new(move || {
                iced::widget::container(
                    snora::design::control(
                        tokens,
                        iced::widget::text("Open"),
                        snora::LayoutDirection::Ltr,
                    )
                    .on_press(msg("plain"))
                    .id("plain"),
                )
                .padding(24)
                .into()
            }),
        },
        IdSubject {
            name: "design control: glyph beside a label, primary",
            id: "glyph",
            publishes: "open",
            build: Box::new(move || {
                iced::widget::container(common::aaai_cases::glyph_label_design_id(
                    tokens,
                    msg("open"),
                    "glyph",
                ))
                .padding(24)
                .into()
            }),
        },
        IdSubject {
            name: "design control: file-tree row, Fill",
            id: "tree",
            publishes: "tree",
            build: Box::new(move || {
                iced::widget::container(common::aaai_cases::tree_row_design_id(
                    tokens,
                    msg("tree"),
                    "tree",
                ))
                .padding(24)
                .into()
            }),
        },
    ]
}

/// Focused by `focus(id)`: one focus target, focused; Enter publishes what a click does, once;
/// and the ring clears the non-text floor against what it covers (the same method as for Tab).
fn id_failures(context: &str, theme: &Theme, subject: &IdSubject) -> Vec<String> {
    let mut failures = Vec::new();
    let mut plain_rig = Rig::for_frames((subject.build)());
    let targets = plain_rig.targets();
    if targets.len() != 1 {
        return vec![format!(
            "{context} / {}: {} focus targets, expected 1",
            subject.name,
            targets.len()
        )];
    }
    let target = targets[0].bounds;
    let plain = plain_rig.frame(theme);

    let mut rig = Rig::for_frames((subject.build)());
    rig.run(focusable::focus::<()>(Id::from(subject.id)));
    if !rig.targets()[0].focused {
        return vec![format!(
            "{context} / {}: focus(id) did not focus the control",
            subject.name
        )];
    }
    let focused = rig.frame(theme);
    match ring_contrast(&plain, &focused, target, 10.0) {
        Err(why) => failures.push(format!("{context} / {}: {why}", subject.name)),
        Ok(ratio) if ratio < NON_TEXT_MIN => failures.push(format!(
            "{context} / {}: the ring is {ratio:.2}:1 against what it covers, under {NON_TEXT_MIN}",
            subject.name
        )),
        Ok(_) => {}
    }
    rig.key(iced::keyboard::key::Named::Enter);
    if rig.messages != vec![msg(subject.publishes)] {
        failures.push(format!(
            "{context} / {}: Enter after focus(id) published {:?}, expected {:?}",
            subject.name, rig.messages, subject.publishes
        ));
    }
    failures
}

#[test]
fn every_unstyled_control_given_an_id_is_focused_by_it_with_its_ring() {
    let mut failures = Vec::new();
    for theme in Theme::ALL {
        for s in id_subjects() {
            failures.extend(id_failures(&format!("stock {theme}"), theme, &s));
        }
    }
    assert_no_failures("id", failures);
}

#[cfg(feature = "design")]
#[test]
fn every_design_control_given_an_id_is_focused_by_it_with_its_ring() {
    let mut failures = Vec::new();
    for (preset, tokens) in presets() {
        let theme = snora::design::theme(tokens);
        for s in designed_id_subjects(tokens) {
            failures.extend(id_failures(preset, &theme, &s));
        }
    }
    assert_no_failures("id", failures);
}

// ---- the arrows (RFC-123) ---------------------------------------------------

/// A menu rendered **through the engine** (`snora::render`), which is what answers the arrows:
/// the subjects above are the widgets alone, and a `render_menu` outside the engine gets Tab,
/// Enter and Space only. The menu has a trigger and two items, in that order among its focus
/// targets (the page is empty), so the items are the last two.
struct MenuSubject {
    name: &'static str,
    build: Box<dyn Fn() -> Element<'static, Msg>>,
    /// How many items the menu has: they are the last focus targets (after the trigger).
    items: usize,
}

fn engine_body() -> Element<'static, Msg> {
    space().width(Length::Fill).height(Length::Fill).into()
}

fn menu_subjects() -> Vec<MenuSubject> {
    vec![
        MenuSubject {
            name: "header menu (dropdown)",
            build: Box::new(|| {
                render(
                    AppLayout::new(engine_body())
                        .header(snora::widget::app_header(
                            "App",
                            vec![menu()],
                            &ON_MENU,
                            Some(&0),
                            None,
                            LayoutDirection::Ltr,
                        ))
                        .on_close_menus(msg("close")),
                )
            }),
            items: 2,
        },
        MenuSubject {
            name: "context menu (inline)",
            build: Box::new(|| {
                render(
                    AppLayout::new(engine_body())
                        .context_menu(snora::widget::render_menu(
                            menu(),
                            &ON_MENU,
                            true,
                            snora::LayoutDirection::Ltr,
                        ))
                        .on_close_menus(msg("close")),
                )
            }),
            items: 2,
        },
    ]
}

#[cfg(feature = "design")]
fn designed_menu_subjects(tokens: &'static snora::design::Tokens) -> Vec<MenuSubject> {
    vec![
        MenuSubject {
            name: "design header menu (dropdown)",
            build: Box::new(move || {
                snora::design::render(
                    AppLayout::new(engine_body())
                        .header(snora::design::widget::app_header(
                            tokens,
                            "App",
                            vec![menu()],
                            &ON_MENU,
                            Some(&0),
                            None,
                            LayoutDirection::Ltr,
                        ))
                        .on_close_menus(msg("close")),
                    tokens,
                )
            }),
            items: 2,
        },
        // 0.68 F15 (M-051): the design path's context menu answers the arrows as the engine path's does. `design::render` is a
        // sibling of `snora::render`, not a wrapper of it in every respect, and a menu layer it composed without the arrow handler
        // would be reachable by Tab and Enter and not by ↓ ↑ Home End.
        MenuSubject {
            name: "design context menu (inline)",
            build: Box::new(move || {
                snora::design::render(
                    AppLayout::new(engine_body())
                        .context_menu(snora::widget::render_menu(
                            menu(),
                            &ON_MENU,
                            true,
                            snora::LayoutDirection::Ltr,
                        ))
                        .on_close_menus(msg("close")),
                    tokens,
                )
            }),
            items: 2,
        },
    ]
}

/// The arrow rules for one menu: ↓ from nothing is the first item, then the next, wrapping;
/// ↑ from the first is the last; Home and End; every answered key is captured; Enter then
/// presses the focused item and publishes what a click on it does; Shift+↓ is not answered.
fn arrow_failures(context: &str, subject: &MenuSubject) -> Vec<String> {
    use iced::keyboard::key::Named::{ArrowDown, ArrowUp, End, Home};

    let mut failures = Vec::new();
    let mut rig = Rig::new((subject.build)());
    let n = rig.targets().len();
    let first = n - subject.items;
    let focus_flags = |rig: &mut Rig| -> Vec<usize> {
        rig.targets()
            .iter()
            .enumerate()
            .filter(|(_, t)| t.focused)
            .map(|(i, _)| i)
            .collect()
    };
    if !focus_flags(&mut rig).is_empty() {
        failures.push(format!(
            "{context} / {}: focused before any key",
            subject.name
        ));
    }
    // Each step: the key, and the item (0-based among the items) that must hold focus.
    let steps = [
        (ArrowDown, 0usize, "↓ from nothing"),
        (ArrowDown, 1, "↓"),
        (ArrowDown, 0, "↓ wraps to the first"),
        (ArrowUp, 1, "↑ wraps to the last"),
        (ArrowUp, 0, "↑"),
        (End, 1, "End"),
        (Home, 0, "Home"),
    ];
    for (key, item, label) in steps {
        let status = rig.press(key);
        let got = focus_flags(&mut rig);
        if got != vec![first + item] {
            failures.push(format!(
                "{context} / {} {label}: focus is {got:?}, expected [{}]",
                subject.name,
                first + item
            ));
        }
        if status != iced_runtime::core::event::Status::Captured {
            failures.push(format!(
                "{context} / {} {label}: the key was {status:?}, not Captured",
                subject.name
            ));
        }
    }
    // Enter presses the focused item (Home left it on the first): what a click on it publishes.
    rig.messages.clear();
    rig.key(iced::keyboard::key::Named::Enter);
    if rig.messages != vec![msg(MENU_MESSAGES[1])] {
        failures.push(format!(
            "{context} / {}: Enter on the first item published {:?}, expected {:?}",
            subject.name, rig.messages, MENU_MESSAGES[1]
        ));
    }
    // Space presses it too, through the engine (0.68 F14, M-033): the engine's menu keys answer the arrows, Home and End, and a
    // handler that consumed Space there would leave the item reachable by Enter and not by Space. The same focused item, the same
    // message as a click.
    rig.messages.clear();
    rig.key(iced::keyboard::key::Named::Space);
    if rig.messages != vec![msg(MENU_MESSAGES[1])] {
        failures.push(format!(
            "{context} / {}: Space on the first item published {:?}, expected {:?}",
            subject.name, rig.messages, MENU_MESSAGES[1]
        ));
    }
    // Moving never presses.
    let mut rig = Rig::new((subject.build)());
    rig.press(ArrowDown);
    rig.press(ArrowDown);
    if !rig.messages.is_empty() {
        failures.push(format!(
            "{context} / {}: moving published {:?}",
            subject.name, rig.messages
        ));
    }
    // Shift+↓ is not answered.
    let shifted = rig.press_with(ArrowDown, iced::keyboard::Modifiers::SHIFT);
    if shifted != iced_runtime::core::event::Status::Ignored {
        failures.push(format!(
            "{context} / {}: Shift+↓ was {shifted:?}, not Ignored",
            subject.name
        ));
    }
    failures
}

#[test]
fn every_unstyled_menu_answers_the_arrows() {
    let mut failures = Vec::new();
    for s in menu_subjects() {
        failures.extend(arrow_failures("unstyled", &s));
    }
    assert_no_failures("arrow", failures);
}

#[cfg(feature = "design")]
#[test]
fn every_design_menu_answers_the_arrows_in_every_preset() {
    let mut failures = Vec::new();
    for (preset, tokens) in presets() {
        for s in designed_menu_subjects(tokens) {
            failures.extend(arrow_failures(preset, &s));
        }
    }
    assert_no_failures("arrow", failures);
}

fn assert_no_failures(what: &str, failures: Vec<String>) {
    assert!(
        failures.is_empty(),
        "{} {what} failure(s):\n  {}",
        failures.len(),
        failures.join("\n  "),
    );
}

#[test]
fn every_unstyled_control_is_reached_and_pressed_from_the_keyboard() {
    let mut failures = Vec::new();
    for s in unstyled() {
        failures.extend(keyboard_failures("unstyled", &s));
    }
    assert_no_failures("keyboard", failures);
}

#[cfg(feature = "design")]
fn presets() -> Vec<(&'static str, &'static snora::design::Tokens)> {
    common::par::presets()
        .into_iter()
        .map(|(name, tokens)| (name, &*Box::leak(Box::new(tokens))))
        .collect()
}

#[cfg(feature = "design")]
#[test]
fn every_design_control_is_reached_and_pressed_from_the_keyboard() {
    let mut failures = Vec::new();
    for (preset, tokens) in presets() {
        for s in designed(tokens) {
            failures.extend(keyboard_failures(preset, &s));
        }
    }
    assert_no_failures("keyboard", failures);
}

/// **Every design control is reached and pressed through `traverse`**, the Tab an application wires (B3-008, B3-018, B3-041): the
/// test above drives iced's `focus_next`, which walks every focusable in the tree. `snora::keyboard::traverse` is a different
/// operation, and a control it skipped (a ghost button, say) would be reached by the one and not by the other. Every subject, every
/// preset: Tab lands on target k, and Enter, Space and a click publish what a click publishes.
#[cfg(feature = "design")]
#[test]
fn every_design_control_is_reached_and_pressed_through_traverse() {
    let mut failures = Vec::new();
    for (preset, tokens) in presets() {
        for s in designed(tokens) {
            failures.extend(keyboard_failures_by(preset, &s, Tabbing::Traverse));
        }
    }
    assert_no_failures("keyboard through traverse", failures);
}

/// **A notice's and a chip's controls are snora controls** (B2-063, B2-064, B2-069): `design_control` is what makes a control a
/// focus target, take Enter and Space, and draw the ring, and the plain `iced::widget::button` does none of the three. The keyboard
/// and ring tests above show the effect for the subjects they list; this says where it comes from, so a notice or a chip built
/// with the plain button is named at its file and not only found when its subject count is off. A source check, and the doc says
/// what it cannot see: a different widget (a `mouse_area`) would pass it, and the effect tests catch that.
#[test]
fn a_notice_and_a_chip_build_their_controls_through_design_control() {
    for file in ["design/notice.rs", "design/chip.rs"] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../snora-widgets/src")
            .join(file);
        let src =
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        // Doc and line comments are not code.
        let code: String = src
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            code.contains("design_control("),
            "{file}: builds no control through `design_control`"
        );
        for banned in ["widget::button", "button::Button", "button(", "mouse_area"] {
            assert!(
                !code.contains(banned),
                "{file}: uses `{banned}`, which is not a focus target; build the control with `design_control`"
            );
        }
    }
}

/// **There is no `link_maybe`** (V2-062, B-004; the book says so, `design/buttons.md`): a dimmed underlined phrase still looks
/// like a link, so a link that cannot be followed is plain text. A source check over every crate's `src`, because the absence of a
/// function is not something a rendered test can show.
#[test]
fn there_is_no_link_maybe() {
    fn walk(dir: &std::path::Path, found: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, found);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                if text.lines().any(|l| {
                    let l = l.trim_start();
                    !l.starts_with("//") && l.contains("fn link_maybe")
                }) {
                    found.push(path.display().to_string());
                }
            }
        }
    }
    let mut found = Vec::new();
    for krate in [
        "snora",
        "snora-widgets",
        "snora-style",
        "snora-core",
        "snora-interaction",
        "snora-design",
    ] {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(krate)
            .join("src");
        if src.is_dir() {
            walk(&src, &mut found);
        }
    }
    assert!(
        found.is_empty(),
        "a `link_maybe` exists (the book says there is none): {found:?}"
    );
}

// ---- the ring ---------------------------------------------------------------

/// The weakest contrast, over a control's four sides, between the pixels
/// the ring changed and what was under them. `Err` names a side with no
/// ring at all.
fn ring_contrast(
    plain: &Frame,
    focused: &Frame,
    bounds: Rectangle,
    reach: f32,
) -> Result<f32, String> {
    let s = Frame::SCALE;
    let centre = bounds.center();
    // Each side is a short scan outward from the control's edge.
    let sides: [(&str, Vec<(u32, u32)>); 4] = {
        let scan = |points: Vec<(f32, f32)>| -> Vec<(u32, u32)> {
            points
                .into_iter()
                .filter(|(x, y)| *x >= 0.0 && *y >= 0.0)
                .map(|(x, y)| ((x * s) as u32, (y * s) as u32))
                .collect()
        };
        let steps = (reach * s) as usize;
        let at = |i: usize| i as f32 / s;
        [
            (
                "left",
                scan((1..=steps).map(|i| (bounds.x - at(i), centre.y)).collect()),
            ),
            (
                "right",
                scan(
                    (0..steps)
                        .map(|i| (bounds.x + bounds.width + at(i), centre.y))
                        .collect(),
                ),
            ),
            (
                "top",
                scan((1..=steps).map(|i| (centre.x, bounds.y - at(i))).collect()),
            ),
            (
                "bottom",
                scan(
                    (0..steps)
                        .map(|i| (centre.x, bounds.y + bounds.height + at(i)))
                        .collect(),
                ),
            ),
        ]
    };

    let mut weakest = f32::MAX;
    for (side, points) in sides {
        let mut best: Option<f32> = None;
        let mut changed_any = false;
        for (x, y) in points {
            let (Some(a), Some(b)) = (plain.pixel(x, y), focused.pixel(x, y)) else {
                continue;
            };
            if a[..3] != b[..3] {
                changed_any = true;
                let ratio = contrast_ratio(color_of(b), color_of(a));
                // The ring's own color is the strongest pixel on this
                // side; blended edge pixels are weaker by construction.
                best = Some(best.map_or(ratio, |r| r.max(ratio)));
            }
        }
        if !changed_any {
            return Err(format!("no ring on the {side} side"));
        }
        weakest = weakest.min(best.unwrap_or(0.0));
    }
    Ok(weakest)
}

/// **The band between a control and its ring** (0.68: a ring never touches its control). Every preset, and the engine path,
/// holds the ring's inner edge this far (logical px) from the control.
const RING_GAP: f32 = 2.0;

/// **The ring against what its inner edge touches**, on each of the four sides (the review's section 4: a ring flush with a
/// control's fill read 1.00:1 against it, in every preset, on `button::primary`). The ring is whatever the focus changed; this
/// finds the nearest changed pixel on a side, and
///
/// - `Err` if it is nearer the control than [`RING_GAP`] less one physical pixel: **the ring touches the control**, so it has
///   two neighbours and no one color is promised against both;
/// - otherwise the weakest, over the four sides, contrast between the ring's color (the strongest changed pixel on that side)
///   and the pixel its inner edge touches (the unchanged pixel just inside the first changed one).
fn ring_gap_contrast(plain: &Frame, focused: &Frame, bounds: Rectangle) -> Result<f32, String> {
    let s = Frame::SCALE;
    let step = 1.0 / s;
    let c = bounds.center();
    // (side, the point `d` out from it, the first `d` that is outside the control: the left and top sides start one pixel out)
    type Side<'a> = (&'static str, Box<dyn Fn(f32) -> (f32, f32) + 'a>, f32);
    let sides: [Side; 4] = [
        ("left", Box::new(|d| (bounds.x - d, c.y)), step),
        (
            "right",
            Box::new(|d| (bounds.x + bounds.width + d, c.y)),
            0.0,
        ),
        ("top", Box::new(|d| (c.x, bounds.y - d)), step),
        (
            "bottom",
            Box::new(|d| (c.x, bounds.y + bounds.height + d)),
            0.0,
        ),
    ];
    let at = |f: &Frame, x: f32, y: f32| {
        (x >= 0.0 && y >= 0.0)
            .then(|| f.pixel((x * s) as u32, (y * s) as u32))
            .flatten()
    };
    let mut weakest = f32::MAX;
    for (side, point, start) in &sides {
        let mut first: Option<f32> = None;
        let mut ring: Option<(f32, iced::Color)> = None;
        let mut d = *start;
        while d < 10.0 {
            let (x, y) = point(d);
            if let (Some(p), Some(f)) = (at(plain, x, y), at(focused, x, y))
                && p[..3] != f[..3]
            {
                first.get_or_insert(d);
                let q = contrast_ratio(color_of(f), color_of(p));
                if !matches!(ring, Some((best, _)) if best >= q) {
                    ring = Some((q, color_of(f)));
                }
            }
            d += step;
        }
        let (Some(first), Some((_, ring))) = (first, ring) else {
            return Err(format!("no ring on the {side} side"));
        };
        if first < RING_GAP - step {
            return Err(format!(
                "the ring touches the control on the {side} side: the first changed pixel is {first:.1} px out, the band is {RING_GAP} px"
            ));
        }
        // The pixel the ring's inner edge touches: the one just inside the first changed pixel (unchanged, so not the ring's own
        // blended edge). The review's section 4 read this pixel, and it is where a ring flush with a fill read 1.00:1.
        let (x, y) = point(first - step);
        if let Some(p) = at(plain, x, y) {
            weakest = weakest.min(contrast_ratio(ring, color_of(p)));
        }
    }
    Ok(weakest)
}

/// The ring of a subject whose controls are in an overlay, on the runtime's own
/// interface (the simulator and `tab_router` cannot reach an overlay). Same method as
/// [`ring_failures`]: Tab to the control, two frames, the changed pixels are the ring.
fn ring_failures_on_the_runtime(
    context: &str,
    theme: &Theme,
    subject: &Subject,
    out: &mut Vec<String>,
) {
    let mut plain_rig = Rig::for_frames(subject.element());
    let bounds: Vec<Rectangle> = plain_rig.targets().iter().map(|t| t.bounds).collect();
    assert_eq!(
        bounds.len(),
        subject.publishes.len(),
        "{context} / {}: the runtime rig finds {} focus targets, expected {}",
        subject.name,
        bounds.len(),
        subject.publishes.len()
    );
    let plain = plain_rig.frame(theme);
    for (k, target) in bounds.iter().enumerate() {
        let mut rig = Rig::for_frames(subject.element());
        rig.tab(k + 1);
        let focused = rig.frame(theme);
        match ring_contrast(&plain, &focused, *target, 10.0) {
            Err(why) => out.push(format!("{context} / {} #{k}: {why}", subject.name)),
            Ok(ratio) if ratio < NON_TEXT_MIN => out.push(format!(
                "{context} / {} #{k}: the ring is {ratio:.2}:1 against what it covers, \
                 under {NON_TEXT_MIN}",
                subject.name
            )),
            Ok(_) => {}
        }
        match ring_gap_contrast(&plain, &focused, *target) {
            Err(why) => out.push(format!("{context} / {} #{k}: {why}", subject.name)),
            Ok(ratio) if ratio < NON_TEXT_MIN => out.push(format!(
                "{context} / {} #{k}: the ring is {ratio:.2}:1 against what its inner edge touches, under {NON_TEXT_MIN}",
                subject.name
            )),
            Ok(_) => {}
        }
    }
}

fn ring_failures(context: &str, theme: &Theme, subject: &Subject, out: &mut Vec<String>) {
    if subject.publishes.is_empty() {
        return;
    }
    if subject.hosts_overlay {
        return ring_failures_on_the_runtime(context, theme, subject, out);
    }
    // Where the controls are **in the simulator's own layout**. The runtime
    // rig lays out with its own headless renderer, and text widths differ
    // between the two by a few pixels, which is the difference between
    // clicking the middle of a control and measuring a ring around the
    // wrong box.
    let mut bounds = Vec::new();
    let _ = simulator(subject.element()).find(|candidate: iced_test::selector::Candidate<'_>| {
        if let iced_test::selector::Candidate::Focusable { bounds: b, .. } = candidate {
            bounds.push(b);
        }
        None::<()>
    });

    let mut ui = simulator(subject.element());
    ui.point_at(AWAY);
    let plain = frame_pixels(
        &mut ui,
        theme,
        &format!("ctl-plain-{context}-{}", subject.name),
    );

    for (k, target) in bounds.iter().enumerate() {
        // Focused by Tab (a click no longer focuses, RFC-121): target `k` is the
        // (k + 1)th, so that many Tabs reach it from nothing focused.
        let mut ui = simulator(tab_router(subject.element()));
        for _ in 0..=k {
            let _ = ui.tap_key(iced::keyboard::key::Named::Tab);
        }
        ui.point_at(AWAY);
        let focused = frame_pixels(
            &mut ui,
            theme,
            &format!("ctl-focused-{context}-{}-{k}", subject.name),
        );

        match ring_contrast(&plain, &focused, *target, 10.0) {
            Err(why) => out.push(format!("{context} / {} #{k}: {why}", subject.name)),
            Ok(ratio) if ratio < NON_TEXT_MIN => out.push(format!(
                "{context} / {} #{k}: the ring is {ratio:.2}:1 against what it covers, \
                 under {NON_TEXT_MIN}",
                subject.name
            )),
            Ok(_) => {}
        }
        match ring_gap_contrast(&plain, &focused, *target) {
            Err(why) => out.push(format!("{context} / {} #{k}: {why}", subject.name)),
            Ok(ratio) if ratio < NON_TEXT_MIN => out.push(format!(
                "{context} / {} #{k}: the ring is {ratio:.2}:1 against what its inner edge touches, under {NON_TEXT_MIN}",
                subject.name
            )),
            Ok(_) => {}
        }
    }
}

#[test]
fn the_focus_ring_of_every_unstyled_control_clears_the_non_text_floor() {
    let mut failures = Vec::new();
    for theme in Theme::ALL {
        for s in unstyled() {
            ring_failures(&format!("stock {theme}"), theme, &s, &mut failures);
        }
    }
    assert_no_failures("focus-ring", failures);
}

#[cfg(feature = "design")]
#[test]
fn the_focus_ring_of_every_design_control_clears_the_non_text_floor() {
    let mut failures = Vec::new();
    for (preset, tokens) in presets() {
        let theme = snora::design::theme(tokens);
        for s in designed(tokens) {
            ring_failures(preset, &theme, &s, &mut failures);
        }
    }
    assert_no_failures("focus-ring", failures);
}

/// **A bare `snora::control` on the engine's modal dim draws a ring under 3:1 in exactly the recorded 18 of the 22 stock
/// themes** (the 0.62 audit's O-050, O-051; the finding of RFC-122's first unit; 0.68 tranche 1). The book says so
/// (`overlays.md`: "may be illegible", "18 of the 22"): a control on the dim is the application's to place on a card of the
/// theme's own `weak` tier, as the subject above does. Nothing held the figure, and nothing would notice the dim, the ring
/// color rule or a theme change moving it.
///
/// **When this fails: iced added or changed a theme, or the dim or the ring color changed. Re-measure** (the set printed
/// below is the new one), then update `UNDER_3_ON_THE_BARE_DIM` here **and the book's figure in the same commit**: the
/// number "18 of the 22" in `docs/src/guides/overlays.md`, and the RFC-122 sentences that repeat it.
#[test]
fn a_bare_control_on_the_dim_has_a_ring_under_3_to_1_in_exactly_the_recorded_themes() {
    // Measured at 0.67 with this test's method (the ring's weakest side against what it covers).
    const UNDER_3_ON_THE_BARE_DIM: [&str; 18] = [
        "Dark",
        "Nord",
        "Solarized Light",
        "Solarized Dark",
        "Catppuccin Latte",
        "Catppuccin Frappé",
        "Catppuccin Macchiato",
        "Catppuccin Mocha",
        "Tokyo Night",
        "Tokyo Night Storm",
        "Tokyo Night Light",
        "Kanagawa Wave",
        "Kanagawa Dragon",
        "Kanagawa Lotus",
        "Moonfly",
        "Nightfly",
        "Oxocarbon",
        "Ferra",
    ];
    let bare = subject("a bare control on the dim", &["dialog"], || {
        render(
            snora::AppLayout::new(space().into()).dialog(snora::Dialog::new(
                common::aaai_cases::glyph_label_engine(msg("dialog")),
            )),
        )
    });
    let mut under = Vec::new();
    let mut clear = Vec::new();
    for theme in Theme::ALL {
        let mut out = Vec::new();
        ring_failures("bare dim", theme, &bare, &mut out);
        if out.iter().any(|f| f.contains("under")) {
            under.push(theme.to_string());
        } else if out.is_empty() {
            clear.push(theme.to_string());
        } else {
            panic!("{theme}: the ring could not be measured: {out:?}");
        }
    }
    let recorded: Vec<String> = UNDER_3_ON_THE_BARE_DIM
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    assert_eq!(
        Theme::ALL.len(),
        22,
        "the book says 22 stock themes; iced now has {}: re-measure, then update this test and the book's figure together",
        Theme::ALL.len()
    );
    assert_eq!(
        under,
        recorded,
        "the themes whose bare-dim ring is under 3:1 changed. Measured now: {} under ({under:?}), {} clear ({clear:?}). \
         Re-measure, then update UNDER_3_ON_THE_BARE_DIM here AND the figure at docs/src/guides/overlays.md:209 (\"measured in 18 of the 22\") in the same commit",
        under.len(),
        clear.len()
    );
}

/// The instrument checks itself: a control that is not focused draws no
/// ring, so two unfocused frames are identical. If this failed, every
/// figure above would be measuring noise.
#[test]
fn two_unfocused_frames_are_identical() {
    let theme = Theme::Light;
    let build = || -> Element<'static, Msg> {
        column![
            row![snora::widget::app_tab_bar(
                tab_bar(),
                &ON_TAB,
                LayoutDirection::Ltr
            )],
            space().height(Length::Fill)
        ]
        .into()
    };
    let mut ui = simulator(build());
    ui.point_at(AWAY);
    let a = frame_pixels(&mut ui, &theme, "ctl-control-a");
    let mut ui = simulator(build());
    ui.point_at(AWAY);
    let b = frame_pixels(&mut ui, &theme, "ctl-control-b");
    assert!(
        (0..a.height).all(|y| (0..a.width).all(|x| a.pixel(x, y) == b.pixel(x, y))),
        "two frames of the same unfocused tab bar differ, so the ring measurement is reading noise"
    );
}

// ---- sizes (RFC-115's amendment) --------------------------------------------

fn settings_at(host: f32) -> iced::Settings {
    iced::Settings {
        default_text_size: host.into(),
        ..iced::Settings::default()
    }
}

/// Every control's box in the simulator's own layout, at a host text size.
fn control_boxes(element: Element<'static, Msg>, host: f32) -> Vec<Rectangle> {
    let mut found = Vec::new();
    let mut ui = iced_test::Simulator::with_settings(settings_at(host), element);
    let _ = ui.find(|candidate: iced_test::selector::Candidate<'_>| {
        if let iced_test::selector::Candidate::Focusable { bounds, .. } = candidate {
            found.push(bounds);
        }
        None::<()>
    });
    found
}

/// **A target is at least `max(24, 1.5 x text)`**, in both dimensions, for
/// every unstyled control, at the default text size and at 24.
///
/// At 16 the rule is 24 and costs nothing; at 24 it is 36, and the controls
/// that were smaller (the toast's close mark was a fixed 24) now grow.
#[test]
fn every_unstyled_control_is_at_least_one_and_a_half_times_the_text() {
    let mut failures = Vec::new();
    for host in [16.0_f32, 24.0] {
        let floor = 24.0_f32.max(1.5 * host);
        for s in unstyled() {
            for (k, b) in control_boxes(s.element(), host).iter().enumerate() {
                if b.width < floor - 0.01 || b.height < floor - 0.01 {
                    failures.push(format!(
                        "host {host}px / {} #{k}: {:.1} x {:.1}, under the {floor}px rule",
                        s.name, b.width, b.height
                    ));
                }
            }
        }
    }
    assert_no_failures("target-size", failures);
}

/// **The 24 px floor stands alone** (the 0.62 audit's H-1, R-087). The test above runs at host text
/// 16 and 24, where `1.5 x text` is 24 or more, so the `24` in `max(24, 1.5 x text)` never decides
/// anything: `MIN_TARGET` 24 -> 10 failed no test. At host text 10 and 12 the multiple is 15 and 18,
/// and the floor alone is what keeps every unstyled control at 24 x 24.
#[test]
fn every_unstyled_control_keeps_the_24px_floor_where_the_text_multiple_is_under_it() {
    let mut failures = Vec::new();
    for host in [10.0_f32, 12.0] {
        assert!(
            1.5 * host < 24.0,
            "premise: the multiple is under the floor"
        );
        for s in unstyled() {
            for (k, b) in control_boxes(s.element(), host).iter().enumerate() {
                if b.width < 23.99 || b.height < 23.99 {
                    failures.push(format!(
                        "host {host}px / {} #{k}: {:.1} x {:.1}, under the 24px floor",
                        s.name, b.width, b.height
                    ));
                }
            }
        }
    }
    assert_no_failures("24px floor, unstyled", failures);
}

/// The same on the design path, where the floor is `max(24, 1.5 x label size, the token)`: a label
/// of 10 or 12 px and a token of 0 leave `24` alone to decide it.
#[cfg(feature = "design")]
#[test]
fn every_design_control_keeps_the_24px_floor_with_a_small_label_and_no_token() {
    let mut failures = Vec::new();
    for (preset, tokens) in common::par::presets() {
        for label in [10.0_f32, 12.0] {
            let mut tokens = tokens.clone();
            tokens.targets.min = 0.0;
            tokens.typography.label.size = label;
            assert!(
                1.5 * label < 24.0,
                "premise: the multiple is under the floor"
            );
            let tokens: &'static snora::design::Tokens = Box::leak(Box::new(tokens));
            for s in designed(tokens) {
                for (k, b) in control_boxes(s.element(), 12.0).iter().enumerate() {
                    if b.width < 23.99 || b.height < 23.99 {
                        failures.push(format!(
                            "{preset} label {label}px / {} #{k}: {:.1} x {:.1}",
                            s.name, b.width, b.height
                        ));
                    }
                }
            }
        }
    }
    assert_no_failures("24px floor, design", failures);
}

/// **The minimum-target token is honoured**: at 44, every design control is
/// 44 x 44 or more. A token that was read and then ignored would leave the
/// small ones at 24-30.
#[cfg(feature = "design")]
#[test]
fn the_minimum_target_token_raises_every_design_control() {
    let mut failures = Vec::new();
    for (preset, tokens) in common::par::presets() {
        let mut tokens = tokens;
        tokens.targets.min = 44.0;
        let tokens: &'static snora::design::Tokens = Box::leak(Box::new(tokens));
        for s in designed(tokens) {
            for (k, b) in control_boxes(s.element(), 16.0).iter().enumerate() {
                if b.width < 43.99 || b.height < 43.99 {
                    failures.push(format!(
                        "{preset} / {} #{k}: {:.1} x {:.1}, under a 44px minimum-target token",
                        s.name, b.width, b.height
                    ));
                }
            }
        }
    }
    assert_no_failures("minimum-target token", failures);
}

/// **The minimum-target token is honoured above the side bar's own 48 px** (the 0.63 audit's A-049; 0.68 tranche 1). The
/// rail's buttons are a fixed 48 px; at 44 the token is under that and the existing sweep reads nothing, so a rail that
/// ignored the token would pass it. At 60 the token is the larger, and every rail item must follow it, both sides, in all
/// three label forms.
#[cfg(feature = "design")]
#[test]
fn the_minimum_target_token_raises_the_design_side_bar_above_its_own_48() {
    let mut failures = Vec::new();
    let mut seen = 0;
    for (preset, tokens) in common::par::presets() {
        let mut tokens = tokens;
        tokens.targets.min = 60.0;
        let tokens: &'static snora::design::Tokens = Box::leak(Box::new(tokens));
        for s in designed(tokens)
            .into_iter()
            .filter(|s| s.name.starts_with("design side bar"))
        {
            for (k, b) in control_boxes(s.element(), 16.0).iter().enumerate() {
                seen += 1;
                if b.width < 59.99 || b.height < 59.99 {
                    failures.push(format!(
                        "{preset} / {} #{k}: {:.1} x {:.1}, under a 60px minimum-target token",
                        s.name, b.width, b.height
                    ));
                }
            }
        }
    }
    // The premise: three label forms, three items each, six presets.
    assert_eq!(
        seen,
        3 * 3 * common::par::presets().len(),
        "the rail's items were not all found"
    );
    assert_no_failures("minimum-target token above the rail's 48", failures);
}

/// **Every scene the sweeps draw keeps its targets at `max(24, the token)`** (the 0.63 audit's V1-091; 0.68 tranche 1).
/// The lists above (`unstyled()`, `designed()`) are hand-written: a control that is in the sweeps' scenes and not in
/// those lists was never read. `common/sweep.rs`'s scenes are the other inventory (its completeness is tripwired by
/// `text_sweep.rs`), so this reads every focus target of every scene, with the token at 0 and at 44, in every preset.
#[cfg(feature = "design")]
#[test]
fn every_sweep_scene_keeps_its_targets_at_the_minimum_in_every_preset() {
    use common::sweep::{build, leak, scenes};
    let mut failures = Vec::new();
    let mut targets = 0;
    let n_scenes = scenes().len();
    for (preset, tokens) in common::par::presets() {
        for token in [0.0_f32, 44.0] {
            let mut t = tokens.clone();
            t.targets.min = token;
            let t = leak(t);
            let floor = 24.0_f32.max(token);
            for sc in scenes() {
                let mut rig =
                    common::removal::Rig::new(build(&sc, t, "surface", LayoutDirection::Ltr));
                for (k, tg) in rig.targets().iter().enumerate() {
                    targets += 1;
                    if tg.bounds.width < floor - 0.01 || tg.bounds.height < floor - 0.01 {
                        failures.push(format!(
                            "{preset} / token {token} / scene {:?} #{k}: {:.1} x {:.1}, under {floor}",
                            sc.name, tg.bounds.width, tg.bounds.height
                        ));
                    }
                }
            }
        }
    }
    // The premise: the scenes were found and drew targets.
    assert!(
        n_scenes >= 15,
        "only {n_scenes} scenes: the inventory shrank or was not read"
    );
    assert!(
        targets >= 200,
        "only {targets} focus targets were read across every scene, preset and token"
    );
    assert_no_failures("every sweep scene's targets", failures);
}

/// **Every region that answers the pointer with a hand lies inside a focus target** (D3-11): a thing the pointer can press and the
/// keyboard cannot reach is the gap the keyboard requirement exists to close (RFC-116). The 0.68 radio inventory found the
/// regions by drawing (the pointer on every point of a grid, `Interaction::Pointer`) and every one was a focus target or an option
/// of a radio group, which is one focus stop and holds its options in its box; this keeps that true for every scene of the sweep
/// (`common/sweep.rs`, whose completeness `text_sweep.rs` tripwires), in both directions where a widget has them.
///
/// **Tiny-skia only, and why that is right**: the cursor an interface reports is layout and interaction, and no pixel is read; it
/// is the same on both renderers (the A-a ruling), and a grid of this size on wgpu would only cost the critical-path job time.
/// The grid is 6 px, so a region narrower than that can fall between points; the floor is 24 px, and a region the pointer can
/// hit with a hand is a control.
#[cfg(feature = "design")]
#[test]
fn every_region_that_answers_the_pointer_is_inside_a_focus_target() {
    use common::sweep::{build, leak, scenes};
    if skip_layout_only_test_on_wgpu(
        "every_region_that_answers_the_pointer_is_inside_a_focus_target",
    ) {
        return;
    }
    let (_, tokens) = common::par::presets().into_iter().next().expect("a preset");
    let t = leak(tokens);
    let step = 6.0_f32;
    let (mut failures, mut hands, mut seen) = (Vec::new(), 0, 0);
    for sc in scenes() {
        let dirs: &[LayoutDirection] = if sc.directional {
            &[LayoutDirection::Ltr, LayoutDirection::Rtl]
        } else {
            &[LayoutDirection::Ltr]
        };
        for &dir in dirs {
            let mut rig = common::removal::Rig::new(build(&sc, t, "surface", dir));
            let targets: Vec<Rectangle> = rig.targets().iter().map(|x| x.bounds).collect();
            seen += 1;
            let mut y = 1.0;
            while y < common::removal::WINDOW.height {
                let mut x = 1.0;
                while x < common::removal::WINDOW.width {
                    let at = Point::new(x, y);
                    if rig.interaction_at(at) == mouse::Interaction::Pointer {
                        hands += 1;
                        if !targets.iter().any(|b| b.contains(at)) {
                            failures.push(format!(
                                "scene {:?} {dir:?}: the pointer is a hand at ({x}, {y}), and no focus target is there",
                                sc.name
                            ));
                        }
                    }
                    x += step;
                }
                y += step;
            }
        }
    }
    assert!(
        seen >= 15,
        "only {seen} scene drawings were read: the inventory shrank"
    );
    assert!(
        hands >= 500,
        "only {hands} points answered with a hand: the read is not looking at the controls"
    );
    failures.truncate(12);
    assert_no_failures("a pointer region outside every focus target", failures);
}

/// **A test that reads layout bounds only runs on tiny-skia** (0.68 tranche 1): the bounds a simulator reports do not depend
/// on the renderer (the text is laid out by the same shaper under both), and under wgpu every simulator creates a renderer:
/// measured, `a_design_target_is_the_largest_of_the_token_24_and_one_and_a_half_labels` is 198 s on wgpu (0.02 s on
/// tiny-skia) and `choosing_a_preset_changes_no_size` 25 s, on the job that is the critical path of `ci.yaml`. The drawn
/// frames are what renderer parity covers.
#[cfg(feature = "design")]
fn skip_layout_only_test_on_wgpu(name: &str) -> bool {
    let backend = std::env::var("ICED_TEST_BACKEND").unwrap_or_else(|_| "tiny-skia".to_owned());
    if backend != "tiny-skia" {
        eprintln!("{name}: reads layout bounds only; run on tiny-skia, skipped on {backend}");
        return true;
    }
    false
}

/// **A design target is at least the largest of the token, 24 px and 1.5 x its label, and a control with nothing of its own
/// to size it is exactly that** (the 0.63 audit's V1-092, V2-079; the 0.62 audit's A-044 and B-014; 0.68 tranche 1).
///
/// The tests above hold the 24 (a small label, no token) and the token (44); the `1.5 x label` term of the rule was held
/// only for `design::control`. Here the label token is 10, 16, 30 and 40 (1.5 x is 15 to 60) and the target token 0 and 44,
/// in every preset: **every design control** (buttons, chips, tabs, the form controls, the rail) is at least
/// `max(token, 24, 1.5 x label)` on both sides, and `design::control` around a 1 x 1 content, which has nothing to make it
/// larger, **is** that and no more, so a floor that decides by more than it should, or by less, is read either way.
#[cfg(feature = "design")]
#[test]
fn a_design_target_is_the_largest_of_the_token_24_and_one_and_a_half_labels() {
    if skip_layout_only_test_on_wgpu(
        "a_design_target_is_the_largest_of_the_token_24_and_one_and_a_half_labels",
    ) {
        return;
    }
    let mut failures = Vec::new();
    let mut read = 0;
    for (preset, tokens) in common::par::presets() {
        for label in [10.0_f32, 16.0, 30.0, 40.0] {
            for token in [0.0_f32, 44.0] {
                let mut t = tokens.clone();
                t.targets.min = token;
                t.typography.label.size = label;
                let t: &'static snora::design::Tokens = Box::leak(Box::new(t));
                let floor = token.max(24.0).max(1.5 * label);
                for s in designed(t) {
                    // One subject is not read by this rule, for a stated reason: the toast's close mark is a glyph that
                    // follows the **body** text (`design_toast_mark::the_close_target_follows_the_body_text_too`), not the
                    // label token.
                    if s.name == "design toast close" {
                        continue;
                    }
                    for (k, b) in control_boxes(s.element(), 12.0).iter().enumerate() {
                        read += 1;
                        if b.width < floor - 0.01 || b.height < floor - 0.01 {
                            failures.push(format!(
                                "{preset} label {label} token {token} / {} #{k}: {:.1} x {:.1}, under max(token, 24, 1.5 x label) = {floor}",
                                s.name, b.width, b.height
                            ));
                        }
                    }
                }
                // Nothing of its own to size it: exactly the floor.
                let bare = snora::design::control(
                    t,
                    space().width(1).height(1),
                    snora::LayoutDirection::Ltr,
                )
                .mark_alone()
                .on_press(msg("bare"));
                let boxes = control_boxes(Element::from(bare), 12.0);
                assert_eq!(
                    boxes.len(),
                    1,
                    "{preset}: the bare design control is one focus target"
                );
                if (boxes[0].width - floor).abs() > 0.01 || (boxes[0].height - floor).abs() > 0.01 {
                    failures.push(format!(
                        "{preset} label {label} token {token} / design::control around nothing: {:.2} x {:.2}, expected exactly {floor}",
                        boxes[0].width, boxes[0].height
                    ));
                }
            }
        }
    }
    assert!(
        read >= 1500,
        "only {read} targets were read: the sweep shrank"
    );
    // The engine path: the same rule with the host's text in place of the label token.
    for host in [10.0_f32, 16.0, 24.0, 40.0] {
        let floor = 24.0_f32.max(1.5 * host);
        let bare = snora::control(space().width(1).height(1), snora::LayoutDirection::Ltr)
            .mark_alone()
            .on_press(msg("bare"));
        let boxes = control_boxes(Element::from(bare), host);
        assert_eq!(boxes.len(), 1);
        if (boxes[0].width - floor).abs() > 0.01 || (boxes[0].height - floor).abs() > 0.01 {
            failures.push(format!(
                "host {host} / snora::control around nothing: {:.2} x {:.2}, expected exactly {floor}",
                boxes[0].width, boxes[0].height
            ));
        }
    }
    assert_no_failures("target = the largest of three", failures);
}

/// **Choosing a preset changes no size** (the 0.63 audit's V1-096; 0.68 tranche 1). The tokens say it (`targets.min` is 24 in
/// every preset, the roles share one scale); this reads the rendered boxes: every design control's focus targets, at the
/// default settings, are the same width and height in all six presets.
#[cfg(feature = "design")]
#[test]
fn choosing_a_preset_changes_no_size() {
    if skip_layout_only_test_on_wgpu("choosing_a_preset_changes_no_size") {
        return;
    }
    /// One subject's name and the (width, height) of each of its focus targets.
    type Sizes = Vec<(String, Vec<(f32, f32)>)>;
    let mut first: Option<(&str, Sizes)> = None;
    let mut failures = Vec::new();
    for (preset, tokens) in presets() {
        let sizes: Sizes = designed(tokens)
            .into_iter()
            .map(|s| {
                let boxes = control_boxes(s.element(), 16.0);
                (
                    s.name.to_owned(),
                    boxes.iter().map(|b| (b.width, b.height)).collect(),
                )
            })
            .collect();
        match &first {
            None => first = Some((preset, sizes)),
            Some((p0, base)) => {
                assert_eq!(sizes.len(), base.len(), "the same subjects in every preset");
                for ((name, a), (_, b)) in sizes.iter().zip(base) {
                    if a.len() != b.len() {
                        failures.push(format!(
                            "{preset} / {name}: {} targets, {p0} has {}",
                            a.len(),
                            b.len()
                        ));
                        continue;
                    }
                    for (k, ((w, h), (w0, h0))) in a.iter().zip(b).enumerate() {
                        if (w - w0).abs() > 0.01 || (h - h0).abs() > 0.01 {
                            failures.push(format!("{preset} / {name} #{k}: {w:.1} x {h:.1}, {p0} has {w0:.1} x {h0:.1}"));
                        }
                    }
                }
            }
        }
    }
    assert!(
        first.is_some_and(|(_, v)| v.len() >= 30),
        "the design subjects were not all read"
    );
    assert_no_failures("a preset changes a size", failures);
}

/// And at the preset's own 24 nothing is under 24: the rule's floor holds
/// on the design path as well.
#[cfg(feature = "design")]
#[test]
fn every_design_control_is_at_least_24_in_every_preset() {
    let mut failures = Vec::new();
    for (preset, tokens) in presets() {
        for s in designed(tokens) {
            for (k, b) in control_boxes(s.element(), 16.0).iter().enumerate() {
                if b.width < 23.99 || b.height < 23.99 {
                    failures.push(format!(
                        "{preset} / {} #{k}: {:.1} x {:.1}",
                        s.name, b.width, b.height
                    ));
                }
            }
        }
    }
    assert_no_failures("24px floor", failures);
}

// ---- icons ------------------------------------------------------------------

fn bounds_of(element: Element<'static, Msg>, label: &str, host: f32) -> Rectangle {
    let mut ui = iced_test::Simulator::with_settings(settings_at(host), element);
    ui.find(label)
        .unwrap_or_else(|_| panic!("{label:?} is not rendered"))
        .visible_bounds()
        .unwrap_or_else(|| panic!("{label:?} is not visible"))
}

fn same_size(a: Rectangle, b: Rectangle) -> bool {
    (a.width - b.width).abs() <= 0.1 && (a.height - b.height).abs() <= 0.1
}

/// What the toast's close mark announces, in every build (RFC-139); it is drawn from snora's own font (RFC-145).
const CLOSE_GLYPH: &str = "×";

fn reference_text(content: &str, size: Option<f32>) -> Element<'static, Msg> {
    let mut t = iced::widget::text(content.to_owned());
    if let Some(size) = size {
        t = t.size(size);
    }
    t.into()
}

/// **A pictogram is 1 em of the text it sits with**: the same box as a
/// `text` with no size of its own, at the default text size and at 24. It
/// was a literal 14, which is neither.
#[test]
fn an_unstyled_pictogram_is_one_em_of_the_host_text() {
    let icon = snora::Icon::Text("A".into());
    for host in [16.0_f32, 24.0] {
        let got = bounds_of(snora::widget::icon_element(&icon), "A", host);
        let want = bounds_of(reference_text("A", None), "A", host);
        assert!(
            same_size(got, want),
            "host {host}px: the icon is {:.1} x {:.1}, 1 em is {:.1} x {:.1}",
            got.width,
            got.height,
            want.width,
            want.height,
        );
    }
}

/// The three rail forms agree: Beneath, Beside and Tooltip each draw their
/// icons at 1 em of the host's text, so an icon does not change size when
/// the labels move.
#[test]
fn every_unstyled_rail_form_draws_its_icons_at_one_em() {
    use snora::widget::SideBarLabels;
    use snora::{SideBar, SideBarItem};
    for host in [16.0_f32, 24.0] {
        for (form, labels) in [
            ("Beneath", SideBarLabels::Beneath),
            ("Beside", SideBarLabels::Beside),
            ("Tooltip", SideBarLabels::Tooltip),
        ] {
            let bar = SideBar {
                items: vec![SideBarItem {
                    view_id: 0u8,
                    icon: snora::Icon::Text("Q".into()),
                    tooltip: "Home".to_owned(),
                    on_press: msg("go"),
                }],
                active: 0u8,
            };
            let rail = snora::widget::app_side_bar_with(bar, LayoutDirection::Ltr, labels);
            let got = bounds_of(rail, "Q", host);
            let want = bounds_of(reference_text("Q", None), "Q", host);
            assert!(
                same_size(got, want),
                "{form} at host {host}px: the icon is {:.1} x {:.1}, 1 em is {:.1} x {:.1}",
                got.width,
                got.height,
                want.width,
                want.height,
            );
        }
    }
}

/// The line box of text at `size`: iced's default line height. **The height says what size a mark was asked for**, on
/// every machine; its width is the mark's own advance in snora's font (RFC-145), so it is not compared with a typed "×".
/// What the mark looks like at that size is `snora_marks.rs`'s.
fn line_box(size: f32) -> f32 {
    1.3 * size
}

/// **The × is 1.125 em**: 18 px at the default 16, and 27 at 24. The figure is written here, not read from the
/// production constant, so a wrong ratio there cannot also be the reference.
#[test]
fn the_toast_close_mark_is_one_and_an_eighth_em() {
    for host in [16.0_f32, 24.0] {
        let got = bounds_of(render(toast_layout()), CLOSE_GLYPH, host);
        let want = line_box(1.125 * host);
        assert!(
            (got.height - want).abs() <= 0.1,
            "host {host}px: the close mark's line is {:.2} tall, 1.125 em's is {want:.2}",
            got.height,
        );
    }
}

/// Design-path icons are unchanged: they follow their label token, not the
/// host's text.
#[cfg(feature = "design")]
#[test]
fn a_design_path_icon_is_its_label_token_not_the_hosts_text() {
    use snora::design::style::text::label_size;
    let (_, tokens) = &common::par::presets()[0];
    let label = label_size(tokens).0;
    let icon = snora::Icon::Text("A".into());
    for host in [16.0_f32, 24.0] {
        let got = bounds_of(snora::widget::icon_element_sized(&icon, label), "A", host);
        let want = bounds_of(reference_text("A", Some(label)), "A", host);
        assert!(same_size(got, want), "host {host}px");
    }
}

// ---- focus survives the press -------------------------------------------------

/// **Pressing a tab from the keyboard must not lose the focus it was
/// pressed with.**
///
/// Found in a real window: Tab, then Space made the second tab active, and
/// its ring vanished. The active tab used to be wrapped in a `stack` that
/// the others were not, so when a tab became active its position in the
/// tree held a different widget, the runtime could not carry the state
/// over, and the focus went with it. A keyboard user who presses Enter on
/// a tab and finds nothing focused has to Tab from the start again.
///
/// The view is rebuilt with the second tab active, around the same tree
/// state, exactly as an application's `view` does after `update`.
#[test]
fn a_tab_keeps_its_focus_when_it_becomes_the_active_tab() {
    let bar = |active: u8| -> Element<'static, Msg> {
        let mut bar = tab_bar();
        bar.active = active;
        snora::widget::app_tab_bar(bar, &ON_TAB, LayoutDirection::Ltr)
    };

    let mut rig = Rig::new(bar(0));
    rig.tab(2);
    let before: Vec<bool> = rig.targets().iter().map(|t| t.focused).collect();
    assert_eq!(
        before,
        vec![false, true],
        "the premise: the second tab has focus"
    );

    let mut rig = rig.rebuilt(bar(1));
    let after: Vec<bool> = rig.targets().iter().map(|t| t.focused).collect();
    assert_eq!(
        after,
        vec![false, true],
        "the second tab became the active tab and lost its focus: a keyboard user pressing \
         Enter on a tab is left with nothing focused"
    );
}

/// The same for a menu trigger: pressing it opens the menu, and the trigger
/// is the control the user pressed, so it must still be the one with focus.
#[test]
fn a_menu_trigger_keeps_its_focus_when_its_menu_opens() {
    let header = |open: bool| -> Element<'static, Msg> {
        snora::widget::app_header(
            "App",
            vec![menu()],
            &ON_MENU,
            open.then_some(&0),
            None,
            LayoutDirection::Ltr,
        )
    };

    let mut rig = Rig::new(header(false));
    rig.tab(1);
    assert_eq!(
        rig.targets().iter().map(|t| t.focused).collect::<Vec<_>>(),
        vec![true],
        "the premise: the closed menu's trigger has focus",
    );

    let mut rig = rig.rebuilt(header(true));
    let flags: Vec<bool> = rig.targets().iter().map(|t| t.focused).collect();
    assert_eq!(
        flags,
        vec![true, false, false],
        "the menu opened and the trigger lost its focus (flags: trigger, item, item)"
    );
}

/// **An SVG icon is 1 em too**, which needs a number of pixels that only
/// layout can compute: `icon_element` puts it in a square of 1 em of the
/// host's text, filled. The file need not exist — the box is sized by the
/// host, not by the image.
#[cfg(feature = "svg-icons")]
#[test]
fn an_svg_icon_is_a_square_of_one_em() {
    let icon = snora::Icon::Svg("no-such-icon.svg".into());
    for host in [16.0_f32, 24.0] {
        let element: Element<'static, Msg> =
            iced::widget::container(snora::widget::icon_element(&icon)).into();
        let mut boxes = Vec::new();
        let mut ui = iced_test::Simulator::with_settings(settings_at(host), element);
        let _ = ui.find(|candidate: iced_test::selector::Candidate<'_>| {
            if let iced_test::selector::Candidate::Container { bounds, .. } = candidate {
                boxes.push(bounds);
            }
            None::<()>
        });
        let smallest = boxes
            .iter()
            .map(|b| (b.width, b.height))
            .fold((f32::MAX, f32::MAX), |a, b| (a.0.min(b.0), a.1.min(b.1)));
        // The outer container is the window; the inner shrinks to the icon.
        assert!(
            (smallest.0 - host).abs() <= 0.01 && (smallest.1 - host).abs() <= 0.01,
            "host {host}px: the SVG icon's box is {smallest:?}, 1 em is {host} x {host}",
        );
    }
}

// ---- focus survives the press, for every control that survives its press -------

/// The shape of `a_tab_keeps_its_focus_when_it_becomes_the_active_tab`, once,
/// for any control: focus it, **press it from the keyboard**, rebuild the view
/// with the state that press implies, and ask whether it still has focus.
///
/// `build(false)` is the view before the press and `build(true)` the view the
/// application would draw after handling its message. `which` is the control
/// pressed, among `count` focus targets, in tree order.
///
/// The class this guards: the runtime keeps a widget's state by its place in the
/// tree, so a press that reshapes the control's place drops its state, and its
/// focus with it. A keyboard user is left with nothing focused.
fn assert_keeps_focus_after_its_press(
    context: &str,
    build: &dyn Fn(bool) -> Element<'static, Msg>,
    which: usize,
    count: usize,
) {
    use iced::keyboard::key::Named;

    let mut rig = Rig::new(build(false));
    rig.tab(which + 1);
    rig.key(Named::Enter);
    assert!(
        !rig.messages.is_empty(),
        "{context}: Enter published nothing, so the press this test is about did not happen",
    );

    let mut rig = rig.rebuilt(build(true));
    let flags: Vec<bool> = rig.targets().iter().map(|t| t.focused).collect();
    let expected: Vec<bool> = (0..count).map(|i| i == which).collect();
    assert_eq!(
        flags, expected,
        "{context}: the control lost its focus when its own press changed how it looks"
    );
}

/// A sidebar item becomes the active one when it is pressed, in all three forms
/// of the rail and on both paths.
#[test]
fn a_sidebar_item_keeps_its_focus_when_it_becomes_active() {
    use snora::widget::SideBarLabels;
    for (form, labels) in [
        ("Beneath", SideBarLabels::Beneath),
        ("Beside", SideBarLabels::Beside),
        ("Tooltip", SideBarLabels::Tooltip),
    ] {
        assert_keeps_focus_after_its_press(
            &format!("unstyled rail, {form}"),
            &move |after| {
                let active = if after { 1 } else { 0 };
                snora::widget::app_side_bar_with(rail(active, labels), LayoutDirection::Ltr, labels)
            },
            1,
            3,
        );
    }
}

#[cfg(feature = "design")]
#[test]
fn a_design_sidebar_item_keeps_its_focus_when_it_becomes_active() {
    use snora::widget::SideBarLabels;
    for (preset, tokens) in presets() {
        for (form, labels) in [
            ("Beneath", SideBarLabels::Beneath),
            ("Beside", SideBarLabels::Beside),
            ("Tooltip", SideBarLabels::Tooltip),
        ] {
            assert_keeps_focus_after_its_press(
                &format!("{preset} rail, {form}"),
                &move |after| {
                    let active = if after { 1 } else { 0 };
                    snora::design::widget::app_side_bar_with(
                        tokens,
                        rail(active, labels),
                        LayoutDirection::Ltr,
                        labels,
                    )
                },
                1,
                3,
            );
        }
    }
}

/// A filter chip toggles to selected when it is pressed, and the selected chip
/// is drawn in a different style: the one place a control's *look* changes
/// with its own press on the design path.
#[cfg(feature = "design")]
#[test]
fn a_filter_chip_keeps_its_focus_when_it_becomes_selected() {
    for (preset, tokens) in presets() {
        assert_keeps_focus_after_its_press(
            &format!("{preset} chip::filter"),
            &move |selected| {
                snora::design::chip::filter(
                    tokens,
                    "Rust",
                    selected,
                    msg("toggle"),
                    snora::LayoutDirection::Ltr,
                )
                .into()
            },
            0,
            1,
        );
    }
}

/// The same for a removable chip's label, which toggles; its remove button is
/// beside it and must not be disturbed.
#[cfg(feature = "design")]
#[test]
fn a_removable_chips_label_keeps_its_focus_when_it_becomes_selected() {
    for (preset, tokens) in presets() {
        assert_keeps_focus_after_its_press(
            &format!("{preset} chip::removable"),
            &move |selected| {
                snora::design::chip::removable(
                    tokens,
                    "Rust",
                    selected,
                    msg("toggle"),
                    msg("remove"),
                    snora::LayoutDirection::Ltr,
                )
                .into()
            },
            0,
            2,
        );
    }
}

// ---- the toast's close mark, on the design path ---------------------------------

/// **On the design path the × follows the toast's own text**, `Typography::body`,
/// at 1.125 em — and not the host's `default_text_size`, which the design
/// path's text does not use.
///
/// Two results nobody would predict if it did not: raising `body` would grow
/// the message and leave the ×, and raising the host with default tokens would
/// grow the × and leave the message.
#[cfg(feature = "design")]
mod design_toast_mark {
    use super::*;

    fn tokens_with_body(size: f32) -> &'static snora::design::Tokens {
        let mut tokens = snora::design::Tokens::light();
        tokens.typography.body.size = size;
        Box::leak(Box::new(tokens))
    }

    fn mark(tokens: &'static snora::design::Tokens, host: f32) -> Rectangle {
        bounds_of(
            snora::design::render(toast_layout(), tokens),
            CLOSE_GLYPH,
            host,
        )
    }

    #[test]
    fn raising_the_body_text_grows_the_mark_with_it() {
        for body in [14.0_f32, 20.0, 28.0] {
            let got = mark(tokens_with_body(body), 16.0);
            let want = line_box(1.125 * body);
            assert!(
                (got.height - want).abs() <= 0.1,
                "body {body}px: the mark's line is {:.2} tall, 1.125 em of the body's is {want:.2}",
                got.height,
            );
        }
    }

    #[test]
    fn raising_the_host_text_with_default_tokens_leaves_the_mark_alone() {
        let tokens = tokens_with_body(14.0);
        let at_16 = mark(tokens, 16.0);
        let at_24 = mark(tokens, 24.0);
        assert!(
            same_size(at_16, at_24),
            "the host's text went 16 -> 24 and the design path's mark went from {:.2} x {:.2} \
             to {:.2} x {:.2}, following a size the toast's own text does not use",
            at_16.width,
            at_16.height,
            at_24.width,
            at_24.height,
        );
    }

    /// The control's target is measured against the same text: a body of 28
    /// makes `1.5 x 28 = 42`.
    #[test]
    fn the_close_target_follows_the_body_text_too() {
        let tokens = tokens_with_body(28.0);
        for b in control_boxes(snora::design::render(toast_layout(), tokens), 16.0) {
            assert!(
                b.width >= 41.99 && b.height >= 41.99,
                "the close target is {:.1} x {:.1}, under 1.5 x a 28px body",
                b.width,
                b.height,
            );
        }
    }
}

// ---- RFC-155 batch B2: the icon's size in the widgets that carry one -----------------------------------------------

/// Every text run of `element` with its box, laid out at a host text size (the engine path's `default_text_size`).
fn b2_runs(element: Element<'static, Msg>, host: f32) -> Vec<(String, Rectangle)> {
    common::removal::Rig::sized_hosted(element, Size::new(800.0, 600.0), host).text_runs()
}

/// The box of the one run reading `label`.
fn b2_run(runs: &[(String, Rectangle)], label: &str) -> Rectangle {
    let found: Vec<_> = runs.iter().filter(|(t, _)| t == label).collect();
    assert_eq!(
        found.len(),
        1,
        "exactly one run reads {label:?}, in {:?}",
        runs.iter().map(|r| &r.0).collect::<Vec<_>>()
    );
    found[0].1
}

/// The height of a lone `text(label)` at `size` (`None`: the host's default), at `host`: **an independent reference**, not
/// the production helper's own output.
fn b2_reference_height(size: Option<f32>, host: f32, label: &str) -> f32 {
    b2_run(&b2_runs(reference_text(label, size), host), label).height
}

fn b2_menu_with_icon(trigger_icon: bool, item_icon: bool) -> snora::Menu<u8, u8> {
    snora::Menu {
        id: 0u8,
        label: "File".to_owned(),
        icon: trigger_icon.then(|| snora::Icon::Text("Q".into())),
        items: vec![snora::MenuItem {
            menu_id: 0u8,
            id: 0u8,
            label: "Open".to_owned(),
            icon: item_icon.then(|| snora::Icon::Text("Q".into())),
        }],
    }
}

fn b2_tab_with_icon() -> snora::TabBar<u8> {
    snora::TabBar {
        tabs: vec![snora::Tab {
            id: 0u8,
            label: "Home".to_owned(),
            icon: Some(snora::Icon::Text("Q".into())),
        }],
        active: 0,
    }
}

/// **A2-077. A text icon in a tab, a header menu's trigger and a menu's item is the same size as the labels around it on the
/// unstyled path: 1 em of the host's text.** The sentence it holds (`docs/src/guides/icons.md:111`, "Sizing": "An icon is 1 em
/// of the text it sits with ... 16 px at iced's default and 24 px if your application sets 24"): at a host text size
/// of 16 and of 24, the `Q` of each is as tall as a lone `text("Q")` with no size of its own. The bare helper and the rail are
/// `an_unstyled_pictogram_is_one_em_of_the_host_text` and `every_unstyled_rail_form_draws_its_icons_at_one_em`; nothing read these three.
///
/// The height is the line box (`1.3 x` the size), the same on every machine; **the width is not read** (it is the glyph's advance).
///
/// **What it would not catch:** an icon given a size that happens to be the host's at 16 and 24 only through a literal that equals
/// neither (the two hosts differ, so a literal fails one of them); the menu's item icon in a menu that is not open (the item is
/// read in the context-menu form, which draws its items).
#[test]
fn an_unstyled_tab_menu_trigger_and_menu_item_icon_is_one_em_of_the_host_text() {
    for host in [16.0_f32, 24.0] {
        let want = b2_reference_height(None, host, "Q");
        let cases: Vec<(&str, Element<'static, Msg>)> = vec![
            (
                "tab",
                snora::widget::app_tab_bar(b2_tab_with_icon(), &ON_TAB, LayoutDirection::Ltr),
            ),
            (
                "header menu trigger",
                snora::widget::app_header(
                    "App",
                    vec![b2_menu_with_icon(true, false)],
                    &ON_MENU,
                    None,
                    None,
                    LayoutDirection::Ltr,
                ),
            ),
            (
                "menu item",
                snora::widget::render_menu(
                    b2_menu_with_icon(false, true),
                    &ON_MENU,
                    true,
                    LayoutDirection::Ltr,
                ),
            ),
        ];
        for (what, element) in cases {
            let got = b2_run(&b2_runs(element, host), "Q").height;
            assert!(
                (got - want).abs() <= 0.1,
                "unstyled {what} at host {host}px: the icon is {got:.2} tall, 1 em of the host's text is {want:.2}"
            );
        }
    }
}

/// **A2-091. On the design path the widgets draw an icon at the label token, not at the host's text and not at a fixed 14.** The
/// sentence it holds (`docs/src/guides/icons.md:114`: "On the design path, snora's widgets draw their icons at the label token
/// (`Typography::label`, 14), unchanged"): with the
/// label role at **21** (not the default 14, so a literal 14 fails) and at a host text size of 16 and of 24 (so the host's text fails),
/// the `Q` of the design side bar in each of its three forms, the tab, the header menu's trigger and an open menu's item is as
/// tall as a lone `text("Q")` at `label_size(&tokens)`. `a_design_path_icon_is_its_label_token_not_the_hosts_text` reads the helper
/// alone; these are the widgets.
///
/// **What it would not catch:** the form-control marks (a `design::control`'s checkbox glyph is not an `Icon`); an icon
/// given a size of its own by the caller (there is none to give); the width.
#[cfg(feature = "design")]
#[test]
fn the_design_widgets_draw_their_icons_at_the_label_token() {
    use snora::design::style::text::label_size;
    use snora::widget::SideBarLabels;
    let mut tokens = snora::design::Tokens::light();
    tokens.typography.label.size = 21.0;
    let t: &'static snora::design::Tokens = Box::leak(Box::new(tokens));
    let label = label_size(t).0;
    assert_eq!(label, 21.0, "the premise: the label token is 21");
    for host in [16.0_f32, 24.0] {
        let want = b2_reference_height(Some(label), host, "Q");
        let rail = |labels| {
            snora::design::widget::app_side_bar_with(
                t,
                snora::SideBar {
                    items: vec![snora::SideBarItem {
                        view_id: 0u8,
                        icon: snora::Icon::Text("Q".into()),
                        tooltip: "Home".to_owned(),
                        on_press: msg("go"),
                    }],
                    active: 0u8,
                },
                LayoutDirection::Ltr,
                labels,
            )
        };
        let cases: Vec<(&str, Element<'static, Msg>)> = vec![
            ("side bar, Beneath", rail(SideBarLabels::Beneath)),
            ("side bar, Beside", rail(SideBarLabels::Beside)),
            ("side bar, Tooltip", rail(SideBarLabels::Tooltip)),
            (
                "tab",
                snora::design::widget::app_tab_bar(
                    t,
                    b2_tab_with_icon(),
                    &ON_TAB,
                    LayoutDirection::Ltr,
                ),
            ),
            (
                "header menu trigger",
                snora::design::widget::app_header(
                    t,
                    "App",
                    vec![b2_menu_with_icon(true, false)],
                    &ON_MENU,
                    None,
                    None,
                    LayoutDirection::Ltr,
                ),
            ),
            (
                "menu item (the header's menu open)",
                snora::design::widget::app_header(
                    t,
                    "App",
                    vec![b2_menu_with_icon(false, true)],
                    &ON_MENU,
                    Some(&0u8),
                    None,
                    LayoutDirection::Ltr,
                ),
            ),
        ];
        for (what, element) in cases {
            let got = b2_run(&b2_runs(element, host), "Q").height;
            assert!(
                (got - want).abs() <= 0.1,
                "design {what} at host {host}px: the icon is {got:.2} tall, the label token's ({label}) is {want:.2}"
            );
        }
    }
}

/// **A2-090. A Lucide icon is 1 em of the host's text**: the same box as a lone text of its glyph in the Lucide font at the
/// host's default size, at a host of 16 and of 24 (`docs/src/guides/icons.md:111`: "An icon is 1 em of the text it sits with ...
/// 16 px at iced's default and 24 px if your application sets 24"; `an_unstyled_pictogram_is_one_em_of_the_host_text` and
/// `an_svg_icon_is_a_square_of_one_em` read the other two kinds, and `icon_variants.rs` draws a Lucide icon but asserts only a
/// non-zero size).
///
/// The font is loaded (`snora::lucide::LUCIDE_FONT_BYTES`), so the glyph is the icon and not a fallback face's: without it the
/// width of the box is the fallback's and means nothing (`common::simulator`'s note). Both the width and the height are read.
/// Premise: the icon grows with the host, so a box that ignored the host would not pass for being the same twice.
///
/// **What it would not catch:** an icon of the right box in the wrong glyph (`lucide_marks_in_the_starting_state.rs` and
/// `icon_variants.rs` hold which glyph); a host text size other than 16 and 24.
#[cfg(all(feature = "widgets", feature = "lucide-icons"))]
#[test]
fn a_lucide_icon_is_one_em_of_the_host_text() {
    let glyph = char::from(snora::lucide::Settings).to_string();
    let boxed = |element: Element<'static, Msg>, host: f32| {
        let settings = iced::Settings {
            default_text_size: host.into(),
            fonts: vec![snora::lucide::LUCIDE_FONT_BYTES.into()],
            ..iced::Settings::default()
        };
        let mut ui = iced_test::Simulator::with_settings(settings, element);
        ui.find(glyph.as_str())
            .expect("the glyph is rendered")
            .visible_bounds()
            .expect("the glyph is visible")
    };
    let mut heights = Vec::new();
    for host in [16.0_f32, 24.0] {
        let icon = snora::widget::icon_element(&snora::Icon::Lucide(snora::lucide::Settings));
        let got = boxed(icon, host);
        let want = boxed(
            iced::widget::text(glyph.clone())
                .font(Font::with_name("lucide"))
                .into(),
            host,
        );
        assert!(
            same_size(got, want),
            "host {host}px: the Lucide icon is {:.2} x {:.2}, 1 em of the host's text in the Lucide font is {:.2} x {:.2}",
            got.width,
            got.height,
            want.width,
            want.height,
        );
        heights.push(got.height);
    }
    assert!(
        heights[1] > heights[0] + 5.0,
        "the premise: the icon grows with the host ({heights:?})"
    );
}
