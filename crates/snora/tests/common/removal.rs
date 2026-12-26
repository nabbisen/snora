//! The runtime's own interface, for tests of where focus goes when something
//! is removed (RFC-120).
//!
//! A `UserInterface` built and updated the way the window loop does it, with
//! a headless renderer named by `ICED_TEST_BACKEND` (default tiny-skia, and
//! the renderer that drew is asserted). What it adds to the simulator is what
//! these tests need and the simulator has not got: **running an operation**
//! (Tab, a focus task), **rebuilding around a different view while keeping the
//! widget state** (what `view` does after `update`), and **the redraw request
//! the runtime sends before every draw**.

#![allow(dead_code)]

use iced::keyboard::key::Named;
use iced::{Element, Font, Pixels, Point, Rectangle, Size, Theme, mouse};
use iced_runtime::core::clipboard;
use iced_runtime::core::renderer::Headless;
use iced_runtime::core::time::Instant;
use iced_runtime::core::widget::operation::{self, Outcome, focusable};
use iced_runtime::core::widget::{Id, Operation};
use iced_runtime::core::{Event, window};
use iced_runtime::user_interface::{self, UserInterface};

/// The window the scenes are laid out in.
pub const WINDOW: Size = Size::new(800.0, 600.0);

/// The renderer the run asked for.
pub fn backend() -> String {
    std::env::var("ICED_TEST_BACKEND").unwrap_or_else(|_| "tiny-skia".to_owned())
}

/// One focus target, in Tab order.
#[derive(Debug, Clone, Copy)]
pub struct Target {
    pub bounds: Rectangle,
    pub focused: bool,
}

/// Headless renderers a finished rig gave back, for the next to take. A `static`, not a thread-local:
/// a renderer dropped as a thread is torn down reaches thread-locals of the GPU stack that are gone by
/// then, which aborts the process; a static is never dropped, and the process ends with it.
static POOL: std::sync::Mutex<Vec<(u32, iced::Renderer)>> = std::sync::Mutex::new(Vec::new());

fn pool() -> std::sync::MutexGuard<'static, Vec<(u32, iced::Renderer)>> {
    POOL.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// A headless renderer **lent by the process's pool**, and given back when the rig that holds it is
/// dropped.
///
/// Starting a headless renderer is the dearest thing a rig does: on a GPU about 70 ms, against 15 ms
/// to draw a 2x frame, and the drawn sweeps start one for nearly every frame (5,484 for the non-text
/// sweep, 3,450 for the text sweep: 550 s of the 790 s they took on wgpu, 0.64 housekeeping B-1). A
/// renderer carries no state a rig reads: its layers are reset as it is taken (and
/// `UserInterface::draw` resets them again), its fonts are the process's, and the default font and
/// size are the ones every rig asks for. (B-1's comparison: every cell of both sweeps, on both
/// renderers, reads exactly as it did with a renderer of its own.)
/// The renderer, and the host's default text size it was made with (the engine path's size: RFC-144 step 2, the size sweep). Renderers are
/// pooled **per size**, so a size is never lent to a rig that asked for another.
/// iced's own default text size, and the one every rig has unless it asks for another.
pub const STANDARD_HOST_TEXT: f32 = 16.0;

struct Lent(Option<iced::Renderer>, u32, bool);

impl Lent {
    fn take(wanted: &str, host_text: f32) -> Self {
        let bits = host_text.to_bits();
        let taken = {
            let mut pool = pool();
            pool.iter()
                .position(|(b, _)| *b == bits)
                .map(|at| pool.remove(at).1)
        };
        let mut renderer = taken.unwrap_or_else(|| {
            iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
                Font::DEFAULT,
                Pixels(host_text),
                Some(wanted),
            ))
            .expect("the requested renderer starts")
        });
        assert_eq!(
            Headless::name(&renderer),
            wanted,
            "another renderer drew: not the pixels under test"
        );
        iced_runtime::core::Renderer::reset(&mut renderer, Rectangle::with_size(WINDOW));
        Self(Some(renderer), bits, true)
    }

    /// A renderer whose **default font** is `font`: made for this rig and **not pooled**, so no other rig is lent a font it did not
    /// ask for.
    fn with_font(wanted: &str, host_text: f32, font: Font) -> Self {
        let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
            font,
            Pixels(host_text),
            Some(wanted),
        ))
        .expect("the requested renderer starts");
        assert_eq!(
            Headless::name(&renderer),
            wanted,
            "another renderer drew: not the pixels under test"
        );
        iced_runtime::core::Renderer::reset(&mut renderer, Rectangle::with_size(WINDOW));
        Self(Some(renderer), 0, false)
    }
}

impl std::ops::Deref for Lent {
    type Target = iced::Renderer;
    fn deref(&self) -> &iced::Renderer {
        self.0
            .as_ref()
            .expect("a lent renderer is there until it is dropped")
    }
}

impl std::ops::DerefMut for Lent {
    fn deref_mut(&mut self) -> &mut iced::Renderer {
        self.0
            .as_mut()
            .expect("a lent renderer is there until it is dropped")
    }
}

impl Drop for Lent {
    fn drop(&mut self) {
        if let Some(renderer) = self.0.take()
            && self.2
        {
            pool().push((self.1, renderer));
        }
    }
}

/// Fills the pool with `n` renderers, **created one at a time, here**: a sweep that draws on several threads warms it first, so
/// that no two threads start a renderer at once (the GPU stack does not take that: see `par.rs`).
pub fn warm(n: usize) {
    let wanted = backend();
    let held: Vec<Lent> = (0..n)
        .map(|_| Lent::take(&wanted, STANDARD_HOST_TEXT))
        .collect();
    drop(held);
}

/// A scene that `snora::render` does not draw (a bare control, a bar, a menu, a notice), wrapped as an application wraps the whole view of
/// such a window: with `snora::keyboard::answer_tab`, so that the key has something to answer it (RFC-161). The wrapper takes the
/// size of what it holds, so the frame is the one the bare scene had.
pub fn answered<M: Clone + 'static>(root: Element<'static, M>) -> Element<'static, M> {
    snora::keyboard::answer_tab(root)
}

pub struct Rig<M: 'static> {
    ui: UserInterface<'static, M, Theme, iced::Renderer>,
    renderer: Lent,
    /// What the interface published, as the runtime would collect it.
    pub messages: Vec<M>,
    cursor: mouse::Cursor,
    /// The window the interface is laid out in ([`WINDOW`] unless built with [`Rig::sized`]).
    size: Size,
}

impl<M: Clone + 'static> Rig<M> {
    /// A first build, and the redraw request the runtime sends before the
    /// first draw.
    pub fn new(root: Element<'static, M>) -> Self {
        Self::sized(root, WINDOW)
    }

    /// The same, in a window of another size.
    pub fn sized(root: Element<'static, M>, size: Size) -> Self {
        let mut rig = Self::built(root, size);
        rig.redraw();
        rig
    }

    /// A first build whose redraw is at a time the test chooses. A widget that keeps time reads it
    /// from that event, so a test decides what time it is.
    pub fn at(root: Element<'static, M>, size: Size, at: Instant) -> Self {
        let mut rig = Self::built(root, size);
        rig.redraw_at(at);
        rig
    }

    /// A rig whose renderer's **default text size** is `host_text`: the engine path's size (the host's `default_text_size`), which a
    /// text with no size of its own takes, and which `target_floor`'s `1.5 x text` reads. `Rig::sized` is 16.
    pub fn sized_hosted(root: Element<'static, M>, size: Size, host_text: f32) -> Self {
        let mut rig = Self::built_with(root, size, host_text);
        rig.redraw();
        rig
    }

    /// A rig whose renderer's **default font** is `font` (and default text size `host_text`): what `renderer.default_font()` is
    /// for a widget that derives its own font from the host's (the text input's italic hint).
    pub fn sized_with_font(
        root: Element<'static, M>,
        size: Size,
        host_text: f32,
        font: Font,
    ) -> Self {
        let mut renderer = Lent::with_font(&backend(), host_text, font);
        let ui = UserInterface::build(root, size, user_interface::Cache::default(), &mut renderer);
        let mut rig = Self {
            ui,
            renderer,
            messages: Vec::new(),
            cursor: mouse::Cursor::Unavailable,
            size,
        };
        rig.redraw();
        rig
    }

    /// The interface laid out again **without rebuilding the view**, as a window resize or a widget's `invalidate_layout` does: the
    /// same widgets, the same state, and what a widget keeps in itself (as opposed to in the tree) is what a relayout must not lose.
    pub fn relaid_out(self) -> Self {
        let mut renderer = self.renderer;
        let ui = self.ui.relayout(self.size, &mut renderer);
        Self {
            ui,
            renderer,
            messages: self.messages,
            cursor: self.cursor,
            size: self.size,
        }
    }

    fn built(root: Element<'static, M>, size: Size) -> Self {
        Self::built_with(root, size, STANDARD_HOST_TEXT)
    }

    fn built_with(root: Element<'static, M>, size: Size, host_text: f32) -> Self {
        let wanted = backend();
        let mut renderer = Lent::take(&wanted, host_text);
        let ui = UserInterface::build(root, size, user_interface::Cache::default(), &mut renderer);
        Self {
            ui,
            renderer,
            messages: Vec::new(),
            cursor: mouse::Cursor::Unavailable,
            size,
        }
    }

    /// What an application's `view` does after `update`, **keeping the widget
    /// state**, and then the redraw request the runtime sends before a draw.
    pub fn rebuilt(self, root: Element<'static, M>) -> Self {
        let mut rig = self.rebuilt_quiet(root);
        rig.redraw();
        rig
    }

    /// [`rebuilt`](Self::rebuilt), with the redraw at a time the test chooses.
    pub fn rebuilt_at(self, root: Element<'static, M>, at: Instant) -> Self {
        let mut rig = self.rebuilt_quiet(root);
        rig.redraw_at(at);
        rig
    }

    /// The same, **without** the redraw request: the gap between the rebuild and
    /// the redraw, in which a task (a focus operation) may run.
    pub fn rebuilt_quiet(self, root: Element<'static, M>) -> Self {
        let mut renderer = self.renderer;
        let ui = UserInterface::build(root, self.size, self.ui.into_cache(), &mut renderer);
        Self {
            ui,
            renderer,
            messages: self.messages,
            cursor: self.cursor,
            size: self.size,
        }
    }

    /// The redraw request the runtime sends before every draw.
    pub fn redraw(&mut self) {
        self.redraw_at(Instant::now());
    }

    /// The same at `at`, and when the interface asked to be drawn next.
    pub fn redraw_at(&mut self, at: Instant) -> window::RedrawRequest {
        self.asked(Event::Window(window::Event::RedrawRequested(at)))
    }

    /// Delivers one event, and says when the interface asked to be drawn next.
    pub fn asked(&mut self, event: Event) -> window::RedrawRequest {
        let (state, _) = self.ui.update(
            &[event],
            self.cursor,
            &mut *self.renderer,
            &mut clipboard::Null,
            &mut self.messages,
        );
        match state {
            user_interface::State::Updated { redraw_request, .. } => redraw_request,
            user_interface::State::Outdated => panic!("the interface is outdated"),
        }
    }

    /// The redraw, and when the interface asked for the next one.
    pub fn redraw_asking(&mut self) -> window::RedrawRequest {
        let (state, _) = self.ui.update(
            &[Event::Window(window::Event::RedrawRequested(
                iced_runtime::core::time::Instant::now(),
            ))],
            self.cursor,
            &mut *self.renderer,
            &mut clipboard::Null,
            &mut self.messages,
        );
        match state {
            user_interface::State::Updated { redraw_request, .. } => redraw_request,
            user_interface::State::Outdated => panic!("the interface is outdated"),
        }
    }

    fn deliver(&mut self, events: &[Event]) {
        let _ = self.ui.update(
            events,
            self.cursor,
            &mut *self.renderer,
            &mut clipboard::Null,
            &mut self.messages,
        );
    }

    /// The pointer moves onto `at`, or off the window if `None`.
    pub fn point_at(&mut self, at: Option<Point>) {
        self.cursor = at.map_or(mouse::Cursor::Unavailable, mouse::Cursor::Available);
        if let Some(position) = at {
            self.deliver(&[Event::Mouse(mouse::Event::CursorMoved { position })]);
        } else {
            self.deliver(&[Event::Mouse(mouse::Event::CursorLeft)]);
        }
    }

    /// `times` wheel events with the pointer at `at` (one line each, scrolling down):
    /// what `UserInterface::update` returned for each.
    pub fn wheel(&mut self, at: Point, times: usize) -> Vec<iced_runtime::core::event::Status> {
        self.point_at(Some(at));
        (0..times)
            .map(|_| {
                let (_, statuses) = self.ui.update(
                    &[Event::Mouse(mouse::Event::WheelScrolled {
                        delta: mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 },
                    })],
                    self.cursor,
                    &mut *self.renderer,
                    &mut clipboard::Null,
                    &mut self.messages,
                );
                statuses[0]
            })
            .collect()
    }

    /// The pointer shape the interface reports with the pointer at `at`.
    pub fn interaction_at(&mut self, at: Point) -> mouse::Interaction {
        self.cursor = mouse::Cursor::Available(at);
        let (state, _) = self.ui.update(
            &[Event::Mouse(mouse::Event::CursorMoved { position: at })],
            self.cursor,
            &mut *self.renderer,
            &mut clipboard::Null,
            &mut self.messages,
        );
        match state {
            user_interface::State::Updated {
                mouse_interaction, ..
            } => mouse_interaction,
            user_interface::State::Outdated => panic!("the interface is outdated"),
        }
    }

    /// The left button goes down, or up, where the pointer is.
    pub fn left_button(&mut self, down: bool) {
        let button = mouse::Button::Left;
        self.deliver(&[Event::Mouse(if down {
            mouse::Event::ButtonPressed(button)
        } else {
            mouse::Event::ButtonReleased(button)
        })]);
    }

    /// A left click at `at`: the pointer moves there, presses and releases.
    pub fn click_at(&mut self, at: Point) {
        self.point_at(Some(at));
        self.deliver(&[Event::Mouse(mouse::Event::ButtonPressed(
            mouse::Button::Left,
        ))]);
        self.deliver(&[Event::Mouse(mouse::Event::ButtonReleased(
            mouse::Button::Left,
        ))]);
    }

    /// A key press with `modifiers`, and what the interface did with it: the
    /// event's `Status`, the testable stand-in for "an application's
    /// `keyboard::listen()` never receives it" (`listen()` passes only `Ignored`).
    pub fn press(
        &mut self,
        key: iced::keyboard::Key,
        modifiers: iced::keyboard::Modifiers,
    ) -> iced_runtime::core::event::Status {
        self.press_on(
            key,
            iced::keyboard::key::Physical::Unidentified(
                iced::keyboard::key::NativeCode::Unidentified,
            ),
            modifiers,
        )
    }

    /// The same, with the **physical** key a keyboard layout reports beside the
    /// logical one (on AZERTY the key marked `1` has the logical key `&`).
    ///
    /// **For when a keyboard chooses the text:** the press carries the `text` a window sends
    /// beside the key ([`keyboard_text`]), **whatever the modifiers**, so a focused text field
    /// sees what it would see in a real window (X11 sends `"1"` with `Ctrl+1`). Use
    /// [`press_typing`](Self::press_typing) when the test chooses the text, or needs a clipboard.
    pub fn press_on(
        &mut self,
        key: iced::keyboard::Key,
        physical: iced::keyboard::key::Physical,
        modifiers: iced::keyboard::Modifiers,
    ) -> iced_runtime::core::event::Status {
        let text = keyboard_text(&key);
        let event = Event::Keyboard(iced::keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: physical,
            location: iced::keyboard::Location::Standard,
            modifiers,
            repeat: false,
            text,
        });
        let (_, statuses) = self.ui.update(
            &[event],
            self.cursor,
            &mut *self.renderer,
            &mut clipboard::Null,
            &mut self.messages,
        );
        statuses[0]
    }

    /// A key press **with the `text` the test chooses**, and a clipboard: for when the text is not the one
    /// [`press_on`](Self::press_on) would send (a character a layout or an input method gives, or none), or a field must copy
    /// and paste. The modifiers are announced first, as a window does (iced's fields take copy and paste from them).
    pub fn press_typing(
        &mut self,
        key: iced::keyboard::Key,
        physical: iced::keyboard::key::Physical,
        modifiers: iced::keyboard::Modifiers,
        text: Option<&str>,
        clipboard: &mut dyn clipboard::Clipboard,
    ) -> iced_runtime::core::event::Status {
        let events = [
            Event::Keyboard(iced::keyboard::Event::ModifiersChanged(modifiers)),
            Event::Keyboard(iced::keyboard::Event::KeyPressed {
                key: key.clone(),
                modified_key: key,
                physical_key: physical,
                location: iced::keyboard::Location::Standard,
                modifiers,
                repeat: false,
                text: text.map(Into::into),
            }),
        ];
        let (_, statuses) = self.ui.update(
            &events,
            self.cursor,
            &mut *self.renderer,
            clipboard,
            &mut self.messages,
        );
        statuses[1]
    }

    /// A plain named key, with `repeat` (a held key), and the `Status` the interface gave it.
    pub fn named(&mut self, key: Named, repeat: bool) -> iced_runtime::core::event::Status {
        self.batch(&[key_event(key, repeat, iced::keyboard::Modifiers::empty())])[0]
    }

    /// Several events in **one** `UserInterface::update`, as the window loop hands them
    /// over between two redraws: the statuses, one per event.
    pub fn batch(&mut self, events: &[Event]) -> Vec<iced_runtime::core::event::Status> {
        let (_, statuses) = self.ui.update(
            events,
            self.cursor,
            &mut *self.renderer,
            &mut clipboard::Null,
            &mut self.messages,
        );
        statuses
    }

    /// The pointer position the rig holds.
    pub fn set_cursor(&mut self, at: Point) {
        self.cursor = mouse::Cursor::Available(at);
    }

    pub fn key(&mut self, key: Named) {
        self.deliver(&[iced_test::simulator::press_key(key, None)]);
    }

    pub fn enter(&mut self) {
        self.key(Named::Enter);
    }

    /// The laid-out bounds of the container with this id (`Operation::container`), if the tree has one.
    pub fn container_bounds(&mut self, wanted: &'static str) -> Option<Rectangle> {
        struct Find(
            &'static str,
            std::sync::Arc<std::sync::Mutex<Option<Rectangle>>>,
        );
        impl Operation for Find {
            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
                operate(self);
            }
            fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
                if id.is_some_and(|i| *i == Id::new(self.0)) {
                    *self.1.lock().unwrap() = Some(bounds);
                }
            }
        }
        let out = std::sync::Arc::new(std::sync::Mutex::new(None));
        self.run(Box::new(Find(wanted, out.clone())));
        *out.lock().unwrap()
    }

    /// The viewport of every scrollable in the tree (`Operation::scrollable`): what a reader can see of a list that is taller than
    /// its room. A control inside it can have bounds beyond the window and still be scrolled out of sight, so "inside the window"
    /// is read on the viewport.
    pub fn scrollable_viewports(&mut self) -> Vec<Rectangle> {
        struct Collect(std::sync::Arc<std::sync::Mutex<Vec<Rectangle>>>);
        impl Operation for Collect {
            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
                operate(self);
            }
            fn scrollable(
                &mut self,
                _id: Option<&Id>,
                bounds: Rectangle,
                _content_bounds: Rectangle,
                _translation: iced::Vector,
                _state: &mut dyn operation::Scrollable,
            ) {
                self.0.lock().unwrap().push(bounds);
            }
        }
        let out = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        self.run(Box::new(Collect(out.clone())));
        std::mem::take(&mut *out.lock().unwrap())
    }

    /// Every text run in the tree with its laid-out bounds (`Operation::text`): where a word **is**, for a test that must
    /// hover on it or read around it without a literal position (the 0.68 overlay audit; see `common/mod.rs`).
    pub fn text_runs(&mut self) -> Vec<(String, Rectangle)> {
        struct Collect(std::sync::Arc<std::sync::Mutex<Vec<(String, Rectangle)>>>);
        impl Operation for Collect {
            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
                operate(self);
            }
            fn text(&mut self, _id: Option<&Id>, bounds: Rectangle, text: &str) {
                self.0.lock().unwrap().push((text.to_owned(), bounds));
            }
        }
        let out = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        self.run(Box::new(Collect(out.clone())));
        std::mem::take(&mut *out.lock().unwrap())
    }

    /// Runs an operation to completion, as the window loop does.
    pub fn run(&mut self, operation: Box<dyn Operation<()>>) {
        let mut current = operation;
        loop {
            self.ui
                .operate(&*self.renderer, &mut operation::black_box(current.as_mut()));
            match current.finish() {
                Outcome::None | Outcome::Some(()) => return,
                Outcome::Chain(next) => current = next,
            }
        }
    }

    /// Tab, or Shift+Tab, **as the key** (RFC-161): the press, delivered to the interface as the window loop delivers it, which is what
    /// `render` answers. A scene that `render` does not draw (a bare control, a bar, a menu) has no one to answer it: build it with
    /// [`answered`], which is what an application does with `snora::keyboard::answer_tab`.
    ///
    /// **Panics if nothing took the press:** a Tab that no one answers moves nothing, and a test that then asserts "focus did not land
    /// here" would pass for that reason and not for the one it names.
    pub fn tab(&mut self, shift: bool) {
        let status = self.press(
            iced::keyboard::Key::Named(Named::Tab),
            if shift {
                iced::keyboard::Modifiers::SHIFT
            } else {
                iced::keyboard::Modifiers::empty()
            },
        );
        assert_eq!(
            status,
            iced_runtime::core::event::Status::Captured,
            "nothing answered the Tab key: this scene has no `render` and no `answered(..)` around it (RFC-161)"
        );
    }

    /// The application focusing a control itself, as a focus task does: every
    /// other target is unfocused and target `at` is focused.
    pub fn focus_at(&mut self, at: usize) {
        self.run(Box::new(FocusAt { at, seen: 0 }));
    }

    /// Every focus target, in Tab order.
    pub fn targets(&mut self) -> Vec<Target> {
        let mut found = Collect::default();
        self.ui.operate(&*self.renderer, &mut found);
        found.0
    }

    pub fn focused(&mut self) -> Vec<usize> {
        self.targets()
            .iter()
            .enumerate()
            .filter(|(_, t)| t.focused)
            .map(|(i, _)| i)
            .collect()
    }

    /// The frame as the renderer draws it now, at scale 1.
    ///
    /// **After a key that a widget at the root captured, call [`redraw`](Self::redraw)
    /// first.** iced drops its cached overlay when the root captures an event
    /// (`UserInterface::update`), and `draw` returns before drawing overlays, so a frame drawn
    /// straight after shows no dropdown, tooltip or other overlay until the next `update` sets
    /// it again. The window loop always sends that redraw request before a draw; the rig does
    /// not, so a test that reads pixels must (`shot()` in `menu_arrows_unit0b.rs`).
    pub fn frame(&mut self) -> Vec<u8> {
        self.frame_scaled(&Theme::Light, 1.0)
    }

    /// The frame drawn in `theme` at `scale` physical pixels per logical one (`800 * scale` wide, RGBA,
    /// rows top to bottom). The design path's widgets are styled by the theme `design::theme` builds, so
    /// a test of their colors draws in that; and a thin stroke reaches its own color only when it is
    /// drawn at 2x or more (`sweep.rs` explains).
    pub fn frame_scaled(&mut self, theme: &Theme, scale: f32) -> Vec<u8> {
        use iced::theme::Base;
        let base = theme.base();
        self.ui.draw(
            &mut *self.renderer,
            theme,
            &iced_runtime::core::renderer::Style {
                text_color: base.text_color,
            },
            self.cursor,
        );
        Headless::screenshot(
            &mut *self.renderer,
            Size::new(
                (self.size.width * scale) as u32,
                (self.size.height * scale) as u32,
            ),
            scale,
            base.background_color,
        )
    }
}

/// Which focus target a ring is drawn around, **read from pixels**: this frame
/// against `clean`, the same view never focused, with the changed region's
/// centre matched to the nearest target. `None` if nothing changed (no ring).
///
/// Where the question is "is a ring drawn there", only pixels can answer: a
/// test that asks `find_focused` sees only what `operate` reports (RFC-119).
pub fn ring_on<M: Clone + 'static>(rig: &mut Rig<M>, clean: &mut Rig<M>) -> Option<usize> {
    let targets = rig.targets();
    let (shown, plain) = (rig.frame(), clean.frame());
    let width = WINDOW.width as usize;
    let (mut n, mut sx, mut sy) = (0usize, 0usize, 0usize);
    for (i, (a, b)) in shown
        .as_chunks::<4>()
        .0
        .iter()
        .zip(plain.as_chunks::<4>().0)
        .enumerate()
    {
        if a != b {
            n += 1;
            sx += i % width;
            sy += i / width;
        }
    }
    if n == 0 {
        return None;
    }
    let at = Point::new((sx / n) as f32, (sy / n) as f32);
    (0..targets.len()).min_by(|a, b| {
        let (da, db) = (
            targets[*a].bounds.center().distance(at),
            targets[*b].bounds.center().distance(at),
        );
        da.total_cmp(&db)
    })
}

#[derive(Default)]
struct Collect(Vec<Target>);

impl Operation for Collect {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        state: &mut dyn operation::Focusable,
    ) {
        self.0.push(Target {
            bounds,
            focused: state.is_focused(),
        });
    }
}

struct FocusAt {
    at: usize,
    seen: usize,
}

impl Operation for FocusAt {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(
        &mut self,
        _id: Option<&Id>,
        _bounds: Rectangle,
        state: &mut dyn operation::Focusable,
    ) {
        // Focusing one takes focus from the others, as a focus-by-id does.
        if self.seen == self.at {
            state.focus();
        } else {
            state.unfocus();
        }
        self.seen += 1;
    }
}

/// A key press event.
pub fn key_event(key: Named, repeat: bool, modifiers: iced::keyboard::Modifiers) -> Event {
    let key = iced::keyboard::Key::Named(key);
    Event::Keyboard(iced::keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: iced::keyboard::key::Physical::Unidentified(
            iced::keyboard::key::NativeCode::Unidentified,
        ),
        location: iced::keyboard::Location::Standard,
        modifiers,
        repeat,
        text: None,
    })
}

/// `focus_next`, for tests that want the runtime's own operation.
pub fn focus_next() -> Box<dyn Operation<()>> {
    Box::new(focusable::focus_next::<()>())
}

impl<M: Clone + 'static> Rig<M> {
    /// Runs a `Task` the way the window loop does: its widget operation on this interface, and
    /// whatever it outputs (an `is_focused` answers with a `bool`) collected. A task with other
    /// kinds of action is a test mistake. **A task with no work in it** (`Task::none()`, what an `update` returns for most
    /// messages) **panics**, and says so: ask `task.units()` first.
    pub fn task<T: Send + 'static>(&mut self, task: iced::Task<T>) -> Vec<T> {
        use iced::futures::StreamExt;
        let mut stream = iced_runtime::task::into_stream(task)
            .expect("this task has no work in it; check `task.units()` first");
        let mut out = Vec::new();
        while let Some(action) = iced::futures::executor::block_on(stream.next()) {
            match action {
                iced_runtime::Action::Widget(operation) => self.run(operation),
                iced_runtime::Action::Output(value) => out.push(value),
                // The redraw a focus task asks for after its operation (RFC-147).
                iced_runtime::Action::Window(iced_runtime::window::Action::RedrawAll) => {}
                _ => panic!("a task with an action the rig does not run"),
            }
        }
        out
    }
}

/// The `text` a window sends beside a key press, **whatever the modifiers** (the worst case: X11 sends the character with
/// `Ctrl+0`, `1`, `9`, `-` and `=`, which is how a focused field came to type a command chord). A character key sends its
/// character; Space, Enter, Tab, Escape and Backspace send theirs; any other named key sends none. A text field types none of
/// the control characters, so they change nothing it does; they are here because a window sends them.
pub fn keyboard_text(key: &iced::keyboard::Key) -> Option<iced_runtime::core::SmolStr> {
    use iced::keyboard::Key;
    match key {
        Key::Character(c) => Some(c.clone()),
        Key::Named(Named::Space) => Some(" ".into()),
        Key::Named(Named::Enter) => Some("\r".into()),
        Key::Named(Named::Tab) => Some("\t".into()),
        Key::Named(Named::Escape) => Some("\u{1b}".into()),
        Key::Named(Named::Backspace) => Some("\u{8}".into()),
        _ => None,
    }
}
