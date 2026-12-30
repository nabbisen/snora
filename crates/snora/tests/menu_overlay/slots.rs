//! RFC-165: **the two menu slots take the message that closes them**, and a filled slot covers the page as a dialog does.
//! `AppLayout::context_menu(menu, on_close)` and `header_menu(menu, on_close)`: a press outside the menu publishes `on_close`, and so
//! does Escape (or `escape.menu` where that is set). A list that is open beneath a slot is not drawn and asks nothing; a list inside a
//! slot closes first.
//!
//! The scenes are run as the runtime runs them: the events go in, every message goes to the application's `update`, and the view is
//! built again (`Run::settle`). A cover is read on **frames**, not only on `targets()` and `focused()`, which read through it.
#![allow(deprecated)] // `on_close_menus` is deprecated (RFC-165); this file holds what it still does until it is removed

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use iced::keyboard::key::Named;
use iced::widget::{column, container, scrollable, text};
use iced::{Element, Length, Padding, Point, Rectangle, Size, Theme};
use iced_runtime::core::event::Status;
use iced_runtime::core::layout::{self, Layout};
use iced_runtime::core::widget::{Tree, tree};
use iced_runtime::core::{Clipboard, Event, Shell, Widget, keyboard, mouse, renderer, touch};
use snora::{AppLayout, Dialog, Menu, MenuAction, MenuItem, Toast, ToastIntent};

use crate::common::removal::Rig;

const LTR: snora::LayoutDirection = snora::LayoutDirection::Ltr;

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Menu(MenuAction<u8, u8>),
    Page,
    Own,
    Toast,
    /// What the context menu's slot was given.
    CloseCtx,
    /// What the header's slot was given.
    CloseHdr,
    /// `escape.menu`.
    EscapeMenu,
    /// `on_close_menus`, which the slots do not use.
    CloseMenus,
    Modal,
    Fruit(&'static str),
    /// The page's select asks (or is told) to open or close.
    ListOpen(bool),
    /// The select inside a slot.
    SlotList(bool),
}
static ON_MENU: fn(MenuAction<u8, u8>) -> Msg = Msg::Menu;

/// A widget on the page that counts the key events it is offered.
struct Tap(Arc<AtomicUsize>);

impl Widget<Msg, Theme, iced::Renderer> for Tap {
    fn tag(&self) -> tree::Tag {
        tree::Tag::stateless()
    }
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(10.0), Length::Fixed(10.0))
    }
    fn layout(&mut self, _t: &mut Tree, _r: &iced::Renderer, _l: &layout::Limits) -> layout::Node {
        layout::Node::new(Size::new(10.0, 10.0))
    }
    fn update(
        &mut self,
        _t: &mut Tree,
        event: &Event,
        _l: Layout<'_>,
        _c: mouse::Cursor,
        _r: &iced::Renderer,
        _cb: &mut dyn Clipboard,
        _s: &mut Shell<'_, Msg>,
        _v: &Rectangle,
    ) {
        if matches!(
            event,
            Event::Keyboard(
                keyboard::Event::KeyPressed { .. } | keyboard::Event::KeyReleased { .. }
            )
        ) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }
    fn draw(
        &self,
        _t: &Tree,
        _r: &mut iced::Renderer,
        _th: &Theme,
        _s: &renderer::Style,
        _l: Layout<'_>,
        _c: mouse::Cursor,
        _v: &Rectangle,
    ) {
    }
}

fn menu(id: u8, label: &str) -> Menu<u8, u8> {
    Menu {
        id,
        label: label.into(),
        icon: None,
        items: (0..3)
            .map(|i| MenuItem {
                menu_id: id,
                id: i,
                label: format!("{label} item {i}"),
                icon: None,
            })
            .collect(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Slot {
    Ctx,
    Hdr,
}

/// What a slot holds.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Own {
    /// Only `render_menu`.
    Menu,
    /// The application's own control and **no** `render_menu`.
    Only,
    /// The application's own control and a select, whose list is `App::slot_list`.
    Select,
}

#[derive(Clone)]
#[allow(dead_code)]
struct App {
    ctx: Option<Own>,
    hdr: Option<Own>,
    /// `app_header`'s dropdown (menu 2): present, open.
    dropdown: Option<bool>,
    /// A select in the page: present, open.
    page_select: Option<bool>,
    /// The select inside a slot is open.
    slot_list: bool,
    /// `escape.menu` is set.
    escape_menu: bool,
    /// `on_close_menus` is set (the deprecated way, for a list in the page).
    on_close_menus: bool,
    toast: bool,
    dialog: bool,
    pages: u32,
    owns: u32,
    keys: Arc<AtomicUsize>,
}

impl App {
    fn new() -> Self {
        Self {
            ctx: None,
            hdr: None,
            dropdown: None,
            page_select: None,
            slot_list: true,
            escape_menu: false,
            on_close_menus: false,
            toast: false,
            dialog: false,
            pages: 0,
            owns: 0,
            keys: Arc::default(),
        }
    }
    fn ctx(mut self, own: Own) -> Self {
        self.ctx = Some(own);
        self
    }
    fn hdr(mut self, own: Own) -> Self {
        self.hdr = Some(own);
        self
    }
    fn escape_menu(mut self) -> Self {
        self.escape_menu = true;
        self
    }
    fn toast(mut self) -> Self {
        self.toast = true;
        self
    }
    fn dialog(mut self) -> Self {
        self.dialog = true;
        self
    }

    fn update(&mut self, msg: &Msg) {
        match msg {
            Msg::Menu(MenuAction::MenuPressed(2)) => self.dropdown = self.dropdown.map(|o| !o),
            Msg::Menu(MenuAction::MenuCloseRequested(2)) => {
                self.dropdown = self.dropdown.map(|_| false)
            }
            Msg::Menu(MenuAction::MenuItemPressed { menu_id: 0, .. }) => self.ctx = None,
            Msg::Menu(MenuAction::MenuItemPressed { menu_id: 1, .. }) => self.hdr = None,
            Msg::Menu(MenuAction::MenuItemPressed { .. }) => {
                self.dropdown = self.dropdown.map(|_| false)
            }
            Msg::Menu(_) => {}
            Msg::CloseCtx => self.ctx = None,
            Msg::CloseHdr => self.hdr = None,
            Msg::EscapeMenu => {
                if self.ctx.is_some() {
                    self.ctx = None;
                } else {
                    self.hdr = None;
                }
            }
            Msg::CloseMenus => {
                self.dropdown = self.dropdown.map(|_| false);
                self.page_select = self.page_select.map(|_| false);
            }
            Msg::Page => self.pages += 1,
            Msg::Own => self.owns += 1,
            Msg::Toast => self.toast = false,
            Msg::Modal => self.dialog = false,
            Msg::Fruit(_) => self.page_select = self.page_select.map(|_| false),
            Msg::SlotList(o) => self.slot_list = *o,
            Msg::ListOpen(o) => self.page_select = self.page_select.map(|_| *o),
        }
    }

    fn slot(&self, which: Slot, own: Own, at: Padding) -> Element<'static, Msg> {
        let (id, label) = match which {
            Slot::Ctx => (0, "Ctx"),
            Slot::Hdr => (1, "Hdr"),
        };
        let control = || -> Element<'static, Msg> {
            snora::control(text(format!("{label} own")), LTR)
                .on_press(Msg::Own)
                .into()
        };
        let inner: Element<'static, Msg> = match own {
            Own::Menu => snora::widget::render_menu(menu(id, label), &ON_MENU, true, LTR),
            Own::Only => control(),
            Own::Select => column![
                control(),
                snora::select(
                    ["Apple", "Banana", "Cherry"],
                    Some(&"Apple"),
                    Msg::Fruit,
                    LTR
                )
                .opened(self.slot_list)
                .on_open_change(Msg::SlotList),
            ]
            .into(),
        };
        container(inner).padding(at).into()
    }

    fn view(&self) -> Element<'static, Msg> {
        let rows = column((0..30).map(|i| text(format!("row {i}")).into()));
        let mut col = column![
            snora::control(text("page"), LTR).on_press(Msg::Page),
            Element::new(Tap(self.keys.clone())),
        ];
        if let Some(open) = self.page_select {
            col = col.push(
                snora::select(["Pear", "Plum", "Fig"], Some(&"Pear"), Msg::Fruit, LTR)
                    .opened(open)
                    .on_open_change(Msg::ListOpen),
            );
        }
        let page =
            container(col.push(scrollable(rows).height(Length::Fixed(100.0)))).padding(Padding {
                top: 320.0,
                left: 80.0,
                ..Padding::ZERO
            });
        let mut layout = AppLayout::new(page.into());
        if let Some(open) = self.dropdown {
            layout = layout.header(snora::widget::app_header(
                "App",
                vec![menu(2, "Drop")],
                &ON_MENU,
                open.then_some(&2u8),
                None,
                LTR,
            ));
        }
        if let Some(own) = self.hdr {
            let at = Padding {
                top: 80.0,
                left: 250.0,
                ..Padding::ZERO
            };
            layout = layout.header_menu(self.slot(Slot::Hdr, own, at), Msg::CloseHdr);
        }
        if let Some(own) = self.ctx {
            let at = Padding {
                top: 80.0,
                left: 450.0,
                ..Padding::ZERO
            };
            layout = layout.context_menu(self.slot(Slot::Ctx, own, at), Msg::CloseCtx);
        }
        if self.escape_menu {
            layout.escape.menu = Some(Msg::EscapeMenu);
        }
        if self.on_close_menus {
            layout = layout.on_close_menus(Msg::CloseMenus);
        }
        if self.dialog {
            layout = layout
                .dialog(Dialog::new(
                    snora::control(text("dialog ok"), LTR)
                        .on_press(Msg::Modal)
                        .into(),
                ))
                .on_close_modals(Msg::Modal);
        }
        if self.toast {
            layout = layout.toasts(vec![Toast::new(
                1,
                ToastIntent::Info,
                "T",
                "body",
                Msg::Toast,
            )]);
        }
        snora::render(layout)
    }
}

/// The application and its window, as the runtime runs them.
struct Run {
    rig: Option<Rig<Msg>>,
    app: App,
}

impl Run {
    fn new(app: App) -> Self {
        Self {
            rig: Some(Rig::new(app.view())),
            app,
        }
    }
    fn rig(&mut self) -> &mut Rig<Msg> {
        self.rig.as_mut().expect("rig")
    }
    fn settle(&mut self) -> Vec<Msg> {
        let messages = std::mem::take(&mut self.rig().messages);
        for m in &messages {
            self.app.update(m);
        }
        let rig = self.rig.take().expect("rig");
        self.rig = Some(rig.rebuilt(self.app.view()));
        messages
    }
    /// The application changes its state, and the view is built again over the same widget state.
    fn evolve(&mut self, f: impl FnOnce(&mut App)) {
        f(&mut self.app);
        let rig = self.rig.take().expect("rig");
        self.rig = Some(rig.rebuilt(self.app.view()));
    }
    fn click(&mut self, at: Point) -> Vec<Msg> {
        self.rig().click_at(at);
        self.settle()
    }
    fn touch(&mut self, at: Point) -> Vec<Msg> {
        let id = touch::Finger(1);
        self.rig().set_cursor(at);
        self.rig().asked(Event::Touch(touch::Event::FingerPressed {
            id,
            position: at,
        }));
        self.rig().asked(Event::Touch(touch::Event::FingerLifted {
            id,
            position: at,
        }));
        self.settle()
    }
    fn escape(&mut self) -> (Status, Vec<Msg>) {
        self.rig().redraw();
        let status = self.rig().named(Named::Escape, false);
        (status, self.settle())
    }
    fn arrow(&mut self, key: Named) -> Status {
        self.rig().redraw();
        let s = self.rig().named(key, false);
        self.settle();
        s
    }
    fn runs(&mut self) -> Vec<(String, Rectangle)> {
        self.rig().text_runs()
    }
    fn at(&mut self, label: &str) -> Point {
        self.runs()
            .iter()
            .find(|(t, _)| t == label)
            .unwrap_or_else(|| panic!("no text {label:?} in {:?}", self.runs()))
            .1
            .center()
    }
    fn toast_x(&mut self) -> Point {
        self.rig()
            .targets()
            .last()
            .expect("a toast")
            .bounds
            .center()
    }
    /// The frame as the runtime draws it: the redraw request first.
    fn frame(&mut self) -> Vec<u8> {
        self.rig().redraw();
        self.rig().frame()
    }
    /// What each target is called: the first text run whose center is inside it, or `?`.
    fn names(&mut self) -> Vec<String> {
        let runs = self.runs();
        self.rig()
            .targets()
            .iter()
            .map(|t| {
                runs.iter()
                    .find(|(_, b)| t.bounds.contains(b.center()))
                    .map_or_else(|| "?".to_owned(), |(s, _)| s.clone())
            })
            .collect()
    }
    fn focused(&mut self) -> Vec<String> {
        let names = self.names();
        self.rig()
            .focused()
            .into_iter()
            .map(|i| names[i].clone())
            .collect()
    }
    /// `n` presses of Tab from where focus is: the name of the focused target after each (`-` if none).
    fn tabs(&mut self, n: usize) -> Vec<String> {
        (0..n)
            .map(|_| {
                self.rig().tab(false);
                self.focused()
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "-".to_owned())
            })
            .collect()
    }
    /// `n` presses of ArrowDown: what is focused after each.
    fn downs(&mut self, n: usize) -> Vec<Vec<String>> {
        (0..n)
            .map(|_| {
                self.arrow(Named::ArrowDown);
                self.focused()
            })
            .collect()
    }
}

fn close_of(slot: Slot) -> Msg {
    match slot {
        Slot::Ctx => Msg::CloseCtx,
        Slot::Hdr => Msg::CloseHdr,
    }
}

fn with(slot: Slot, own: Own) -> App {
    match slot {
        Slot::Ctx => App::new().ctx(own),
        Slot::Hdr => App::new().hdr(own),
    }
}

fn label_of(slot: Slot) -> &'static str {
    match slot {
        Slot::Ctx => "Ctx",
        Slot::Hdr => "Hdr",
    }
}

const SLOTS: [Slot; 2] = [Slot::Ctx, Slot::Hdr];
const CONTENT: [Own; 2] = [Own::Menu, Own::Only];

/// Pixels that differ between two frames.
fn differ(a: &[u8], b: &[u8]) -> usize {
    assert_eq!(a.len(), b.len(), "the frames are the same size");
    a.chunks(4).zip(b.chunks(4)).filter(|(x, y)| x != y).count()
}

/// The page's region of the window, below both slots' content: what the cover must keep from changing.
const PAGE_REGION: Rectangle = Rectangle {
    x: 0.0,
    y: 300.0,
    width: 800.0,
    height: 300.0,
};

/// Pixels that differ inside `region` (frames are 800 wide, RGBA).
fn differ_in(a: &[u8], b: &[u8], region: Rectangle) -> usize {
    assert_eq!(a.len(), b.len(), "the frames are the same size");
    let width = 800;
    assert_eq!(a.len() % (width * 4), 0, "frames are 800 wide");
    a.chunks(4)
        .zip(b.chunks(4))
        .enumerate()
        .filter(|(i, (x, y))| {
            let p = Point::new((i % width) as f32, (i / width) as f32);
            region.contains(p) && x != y
        })
        .count()
}

// ---------------------------------------------------------------------------------------------------------------------------------
// G-1: the message the slot was given.
// ---------------------------------------------------------------------------------------------------------------------------------

/// **A press outside a slot publishes the slot's own message and reaches nothing else** — for each slot, for `render_menu` and for
/// the application's own content, by pointer and by touch. The premise is that the same press with no slot is the page's.
#[test]
fn a_press_outside_a_slot_publishes_its_message_and_nothing_reaches_the_page() {
    let mut open_page = Run::new(App::new());
    let at = open_page.at("page");
    assert_eq!(
        open_page.click(at),
        vec![Msg::Page],
        "premise: with no slot the press is the page's"
    );

    for slot in SLOTS {
        for own in CONTENT {
            for by_touch in [false, true] {
                let what = format!("{slot:?} slot, {own:?}, touch {by_touch}");
                let mut run = Run::new(with(slot, own));
                let at = run.at("page");
                let got = if by_touch {
                    run.touch(at)
                } else {
                    run.click(at)
                };
                assert_eq!(got, vec![close_of(slot)], "{what}");
                assert_eq!(run.app.pages, 0, "{what}: the page was reached");
            }
        }
    }
}

/// **The slot's own content still answers**: a press on the application's own control in the slot is that control's, not the close.
#[test]
fn a_press_on_the_slots_own_content_is_its_own() {
    for slot in SLOTS {
        let mut run = Run::new(with(slot, Own::Only));
        let at = run.at(&format!("{} own", label_of(slot)));
        assert_eq!(run.click(at), vec![Msg::Own], "{slot:?}");
        assert!(run.app.owns == 1, "{slot:?}: the control was pressed once");
        let open = match slot {
            Slot::Ctx => run.app.ctx.is_some(),
            Slot::Hdr => run.app.hdr.is_some(),
        };
        assert!(
            open,
            "{slot:?}: the slot is still open: only the application closes it"
        );
    }
}

/// **Escape publishes the slot's message**, or `escape.menu` where that is set; and nothing else asks. A page control that watches
/// keys is offered none while the slot is open.
#[test]
fn escape_publishes_the_slots_message_or_escape_menu() {
    for slot in SLOTS {
        for own in CONTENT {
            for escape_menu in [false, true] {
                let what = format!("{slot:?} slot, {own:?}, escape.menu {escape_menu}");
                let app = if escape_menu {
                    with(slot, own).escape_menu()
                } else {
                    with(slot, own)
                };
                let mut run = Run::new(app);
                let (status, got) = run.escape();
                let want = if escape_menu {
                    Msg::EscapeMenu
                } else {
                    close_of(slot)
                };
                assert_eq!(status, Status::Captured, "{what}");
                assert_eq!(got, vec![want], "{what}");
                assert_eq!(
                    run.app.keys.load(Ordering::SeqCst),
                    0,
                    "{what}: the page was offered the key"
                );
            }
        }
    }
}

/// **A press outside publishes `on_close` even where `escape.menu` is set**; the two are different ways out.
#[test]
fn a_press_outside_publishes_on_close_where_escape_menu_is_set() {
    for slot in SLOTS {
        let mut run = Run::new(with(slot, Own::Menu).escape_menu());
        let at = run.at("page");
        assert_eq!(run.click(at), vec![close_of(slot)], "{slot:?}");
    }
}

/// **The keyboard-only reader**: Tab and the arrows stay in the slot, and the page's region does not change by a pixel while they do
/// (a ring drawn on a page control would change it). `targets()` and `focused()` read through a cover, so this is read on frames.
#[test]
fn tab_and_the_arrows_stay_in_the_slot_and_the_page_is_not_drawn_on() {
    for slot in SLOTS {
        for own in CONTENT {
            let what = format!("{slot:?} slot, {own:?}");
            let mut run = Run::new(with(slot, own));
            let before = run.frame();
            let names = run.tabs(8);
            let label = label_of(slot);
            assert!(
                names.iter().all(|n| n.starts_with(label)),
                "{what}: Tab left the slot: {names:?}"
            );
            let downs = run.downs(4);
            assert!(
                downs.iter().flatten().all(|n| n.starts_with(label)),
                "{what}: an arrow left the slot: {downs:?}"
            );
            let after = run.frame();
            assert_eq!(
                differ_in(&before, &after, PAGE_REGION),
                0,
                "{what}: the page was drawn on"
            );
            assert_eq!(
                run.app.keys.load(Ordering::SeqCst),
                0,
                "{what}: the page was offered a key"
            );
        }
    }
}

/// **Hover and the wheel**: the pointer over a page control is not the hand, and the wheel over the page's scrollable moves nothing.
/// The premise is the same two readings with no slot.
#[test]
fn the_pointer_and_the_wheel_do_not_reach_the_covered_page() {
    let mut bare = Run::new(App::new());
    let (control, rows) = (bare.at("page"), bare.at("row 0"));
    assert_eq!(
        bare.rig().interaction_at(control),
        mouse::Interaction::Pointer,
        "premise: the page control asks for the hand"
    );
    let before = bare.frame();
    bare.rig().wheel(rows, 4);
    let after = bare.frame();
    assert!(
        differ_in(&before, &after, PAGE_REGION) > 0,
        "premise: the wheel scrolls the page's list"
    );

    for slot in SLOTS {
        let mut run = Run::new(with(slot, Own::Menu));
        assert_eq!(
            run.rig().interaction_at(control),
            mouse::Interaction::None,
            "{slot:?}: hover over the page control"
        );
        let before = run.frame();
        run.rig().wheel(rows, 4);
        let after = run.frame();
        assert_eq!(
            differ_in(&before, &after, PAGE_REGION),
            0,
            "{slot:?}: the wheel moved the covered page"
        );
    }
}

/// **A toast stays above the slot**: its × is still reached by Tab (last) and by a press, and a press elsewhere is the slot's close.
#[test]
fn a_toast_above_a_slot_stays_live() {
    for slot in SLOTS {
        let mut run = Run::new(with(slot, Own::Menu).toast());
        let names = run.tabs(10);
        assert!(
            names.iter().any(|n| n.starts_with(label_of(slot))),
            "{slot:?}: Tab reaches the slot: {names:?}"
        );
        assert!(
            names.iter().all(|n| n != "page"),
            "{slot:?}: Tab reached the page: {names:?}"
        );
        let toast_x = run.toast_x();
        let at = run.at("page");
        assert_eq!(
            run.click(at),
            vec![close_of(slot)],
            "{slot:?}: a press outside"
        );
        let mut run = Run::new(with(slot, Own::Menu).toast());
        assert_eq!(
            run.click(toast_x),
            vec![Msg::Toast],
            "{slot:?}: the toast's ×"
        );
        assert!(!run.app.toast, "{slot:?}: the toast went");
        let open = match slot {
            Slot::Ctx => run.app.ctx.is_some(),
            Slot::Hdr => run.app.hdr.is_some(),
        };
        assert!(open, "{slot:?}: and the slot stays");
    }
}

/// **A dialog over a slot is the upper layer**: a press on its control is the dialog's, a press outside it is the dialog's close, and
/// the slot is still open for the application. Escape is the dialog's too.
#[test]
fn a_dialog_over_a_slot_is_answered_first_and_the_slot_stays() {
    for slot in SLOTS {
        let open = |run: &Run| match slot {
            Slot::Ctx => run.app.ctx.is_some(),
            Slot::Hdr => run.app.hdr.is_some(),
        };
        let mut run = Run::new(with(slot, Own::Menu).dialog());
        let at = run.at("dialog ok");
        assert_eq!(
            run.click(at),
            vec![Msg::Modal],
            "{slot:?}: the dialog's control"
        );
        assert!(open(&run), "{slot:?}: the slot stays");

        let mut run = Run::new(with(slot, Own::Menu).dialog());
        let names = run.tabs(6);
        assert!(
            names.iter().all(|n| n == "dialog ok"),
            "{slot:?}: Tab left the dialog: {names:?}"
        );

        let mut run = Run::new(with(slot, Own::Menu).dialog());
        let (_, got) = run.escape();
        assert_eq!(got, vec![Msg::Modal], "{slot:?}: Escape is the dialog's");
        assert!(open(&run), "{slot:?}: the slot stays after Escape");

        let mut run = Run::new(with(slot, Own::Menu).dialog());
        assert_eq!(
            run.click(Point::new(5.0, 590.0)),
            vec![Msg::Modal],
            "{slot:?}: a press outside the dialog"
        );
        assert!(open(&run), "{slot:?}: the slot stays after a press outside");

        // The dialog gone, the slot is the upper layer again.
        let at = run.at("page");
        assert_eq!(
            run.click(at),
            vec![close_of(slot)],
            "{slot:?}: after the dialog"
        );
    }
}

/// **Both slots filled: the context menu is the upper one.** One message per press and per Escape, the upper first; a press on the
/// header slot's own content is the context menu's close; Tab never reaches the lower one.
#[test]
fn with_both_slots_filled_the_context_menu_is_the_upper_one() {
    let both = || App::new().ctx(Own::Menu).hdr(Own::Menu);

    let mut run = Run::new(both());
    let at = run.at("page");
    assert_eq!(run.click(at), vec![Msg::CloseCtx], "a press outside, first");
    let at = run.at("page");
    assert_eq!(
        run.click(at),
        vec![Msg::CloseHdr],
        "a press outside, second"
    );

    let mut run = Run::new(both());
    let at = run.at("Hdr item 0");
    assert_eq!(
        run.click(at),
        vec![Msg::CloseCtx],
        "a press on the lower slot's content is the upper one's close"
    );
    assert_eq!(
        run.app.hdr,
        Some(Own::Menu),
        "and the lower slot is still open"
    );

    let mut run = Run::new(both());
    assert_eq!(run.escape().1, vec![Msg::CloseCtx], "Escape, first");
    assert_eq!(run.escape().1, vec![Msg::CloseHdr], "Escape, second");

    let mut run = Run::new(both());
    let names = run.tabs(8);
    assert!(
        names.iter().all(|n| n.starts_with("Ctx")),
        "Tab reached the lower slot: {names:?}"
    );
    let downs = run.downs(4);
    assert!(
        downs.iter().flatten().all(|n| n.starts_with("Ctx")),
        "an arrow reached the lower slot: {downs:?}"
    );

    let mut run = Run::new(both().escape_menu());
    assert_eq!(run.escape().1, vec![Msg::EscapeMenu], "escape.menu, first");
    assert_eq!(run.escape().1, vec![Msg::EscapeMenu], "escape.menu, second");
}

/// **The page keeps its state while a slot opens and closes**: the list's scroll position, and the control that had focus has it back.
#[test]
fn the_page_keeps_its_state_while_a_slot_opens_and_closes() {
    for slot in SLOTS {
        let what = format!("{slot:?}");
        let mut run = Run::new(App::new());
        let rows = run.at("row 0");
        run.rig().wheel(rows, 4);
        run.rig().focus_at(0);
        assert_eq!(
            run.focused(),
            vec!["page".to_owned()],
            "{what}: premise: the page control has focus"
        );
        let before = run.frame();
        assert!(
            differ_in(&before, &Run::new(App::new()).frame(), PAGE_REGION) > 0,
            "{what}: premise: the page's list is scrolled, so a reset would show"
        );

        run.evolve(|a| match slot {
            Slot::Ctx => a.ctx = Some(Own::Menu),
            Slot::Hdr => a.hdr = Some(Own::Menu),
        });
        let at = run.at("page");
        assert_eq!(
            run.click(at),
            vec![close_of(slot)],
            "{what}: the slot closes"
        );
        assert_eq!(
            run.focused(),
            vec!["page".to_owned()],
            "{what}: the control that had focus has it back"
        );
        // The pointer is where the press was, over the page control: take it away, as it is in `before`.
        run.rig().point_at(None);
        let after = run.frame();
        assert_eq!(
            differ_in(&before, &after, PAGE_REGION),
            0,
            "{what}: the page is not as it was (its list, its ring)"
        );
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------
// G-3: a filled slot covers the page's open lists as a dialog does.
// ---------------------------------------------------------------------------------------------------------------------------------

/// A list the page (or the header) has open, and what closes it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum PageList {
    /// `app_header`'s dropdown, open.
    Dropdown,
    /// A select in the page, open.
    Select,
}

const PAGE_LISTS: [PageList; 2] = [PageList::Dropdown, PageList::Select];

fn list_app(list: PageList, open: bool) -> App {
    let mut app = App::new();
    match list {
        PageList::Dropdown => app.dropdown = Some(open),
        PageList::Select => app.page_select = Some(open),
    }
    app
}

fn slot_of(mut app: App, slot: Slot) -> App {
    match slot {
        Slot::Ctx => app.ctx = Some(Own::Menu),
        Slot::Hdr => app.hdr = Some(Own::Menu),
    }
    app
}

/// **A list open in the page is not drawn under a slot**: the frame is the list-closed frame, pixel for pixel. The premise is the same
/// frame with no slot, where the list is drawn.
#[test]
fn a_list_open_in_the_page_is_not_drawn_beneath_a_slot() {
    for list in PAGE_LISTS {
        let mut open = Run::new(list_app(list, true));
        let mut closed = Run::new(list_app(list, false));
        assert!(
            differ(&open.frame(), &closed.frame()) > 0,
            "{list:?}: premise: with no slot the open list is drawn"
        );
        for slot in SLOTS {
            let mut open = Run::new(slot_of(list_app(list, true), slot));
            let mut closed = Run::new(slot_of(list_app(list, false), slot));
            assert_eq!(
                differ(&open.frame(), &closed.frame()),
                0,
                "{list:?} beneath the {slot:?} slot: the list is drawn"
            );
        }
    }
}

/// **A covered list takes no key and asks nothing**: Tab and the arrows stay in the slot, a press outside and Escape publish the slot's
/// message alone (no `MenuCloseRequested`, no `on_open_change(false)`), and the list is still open for the application.
#[test]
fn a_list_open_in_the_page_beneath_a_slot_takes_no_key_and_asks_nothing() {
    for list in PAGE_LISTS {
        for slot in SLOTS {
            let what = format!("{list:?} beneath the {slot:?} slot");
            let label = label_of(slot);
            let mut run = Run::new(slot_of(list_app(list, true), slot));
            let names = run.tabs(8);
            assert!(
                names.iter().all(|n| n.starts_with(label)),
                "{what}: Tab: {names:?}"
            );
            let downs = run.downs(4);
            assert!(
                downs.iter().flatten().all(|n| n.starts_with(label)),
                "{what}: an arrow: {downs:?}"
            );

            let mut run = Run::new(slot_of(list_app(list, true), slot));
            let at = run.at("page");
            assert_eq!(
                run.click(at),
                vec![close_of(slot)],
                "{what}: a press outside"
            );
            let mut run = Run::new(slot_of(list_app(list, true), slot));
            assert_eq!(run.escape().1, vec![close_of(slot)], "{what}: Escape");
            let still_open = match list {
                PageList::Dropdown => run.app.dropdown == Some(true),
                PageList::Select => run.app.page_select == Some(true),
            };
            assert!(
                still_open,
                "{what}: the list is still open for the application"
            );
        }
    }
}

/// **When the slot is emptied the list is drawn again and focus is where it was**: on an item of the list, and on its trigger.
#[test]
fn when_the_slot_is_emptied_the_list_is_drawn_and_focus_is_where_it_was() {
    for list in PAGE_LISTS {
        for slot in SLOTS {
            for on_item in [true, false] {
                let what = format!(
                    "{list:?}, {slot:?} slot, focus on the {}",
                    if on_item { "item" } else { "trigger" }
                );
                let mut run = Run::new(list_app(list, true));
                if on_item {
                    run.arrow(Named::ArrowDown);
                } else {
                    let trigger = match list {
                        PageList::Dropdown => "Drop",
                        PageList::Select => "Pear",
                    };
                    let at = run
                        .names()
                        .iter()
                        .position(|n| n == trigger)
                        .expect("the trigger");
                    run.rig().focus_at(at);
                }
                let focus = run.focused();
                assert_eq!(
                    focus.len(),
                    1,
                    "{what}: premise: one control has focus: {focus:?}"
                );
                let before = run.frame();

                run.evolve(|a| match slot {
                    Slot::Ctx => a.ctx = Some(Own::Menu),
                    Slot::Hdr => a.hdr = Some(Own::Menu),
                });
                let at = run.at("page");
                assert_eq!(
                    run.click(at),
                    vec![close_of(slot)],
                    "{what}: the slot closes"
                );
                run.rig().redraw();
                assert_eq!(run.focused(), focus, "{what}: focus is where it was");
                assert_eq!(
                    differ(&before, &run.frame()),
                    0,
                    "{what}: the list is drawn as it was"
                );
            }
        }
    }
}

/// **A list open in the header's slot is covered by the context menu**, and drawn again when the context menu goes.
#[test]
fn a_list_open_in_the_header_slot_is_covered_by_the_context_menu() {
    let mut app = App::new().hdr(Own::Select).ctx(Own::Menu);
    app.slot_list = true;
    let mut covered = Run::new(app.clone());
    let mut closed = Run::new({
        let mut a = app.clone();
        a.slot_list = false;
        a
    });
    let (fc, fk) = (covered.frame(), closed.frame());
    // The context menu's own content is in both frames; the select's list is the difference.
    assert_eq!(
        differ(&fc, &fk),
        0,
        "the header slot's list is drawn under the context menu"
    );
    let at = covered.at("page");
    assert_eq!(
        covered.click(at),
        vec![Msg::CloseCtx],
        "a press outside is the context menu's"
    );
    // The context menu gone, the list in the header slot is the upper one again: it asks first.
    let at = covered.at("page");
    assert_eq!(
        covered.click(at),
        vec![Msg::SlotList(false)],
        "then the list's"
    );
    let at = covered.at("page");
    assert_eq!(
        covered.click(at),
        vec![Msg::CloseHdr],
        "then the header slot's"
    );
}

// ---------------------------------------------------------------------------------------------------------------------------------
// G-4: a list of the application's own inside a slot closes first.
// ---------------------------------------------------------------------------------------------------------------------------------

/// How the reader presses outside the list.
#[derive(Clone, Copy, Debug)]
enum Way {
    PressPage,
    PressOwnControl,
    TouchPage,
    Escape,
}

const WAYS: [Way; 4] = [
    Way::PressPage,
    Way::PressOwnControl,
    Way::TouchPage,
    Way::Escape,
];

fn act(run: &mut Run, slot: Slot, way: Way) -> Vec<Msg> {
    match way {
        Way::PressPage => {
            let at = run.at("page");
            run.click(at)
        }
        Way::PressOwnControl => {
            let at = run.at(&format!("{} own", label_of(slot)));
            run.click(at)
        }
        Way::TouchPage => {
            let at = run.at("page");
            run.touch(at)
        }
        Way::Escape => run.escape().1,
    }
}

/// **A select open in a slot closes first**: a press on the page, on the slot's own control, a touch, and Escape each close the list
/// only; the next press or Escape is the slot's `on_close`.
#[test]
fn a_list_open_in_a_slot_closes_before_the_slot_does() {
    for slot in SLOTS {
        for way in WAYS {
            for toast in [false, true] {
                let what = format!("{slot:?} slot, {way:?}, toast {toast}");
                let app = with(slot, Own::Select);
                let mut run = Run::new(if toast { app.toast() } else { app });
                assert_eq!(
                    act(&mut run, slot, way),
                    vec![Msg::SlotList(false)],
                    "{what}: the first"
                );
                assert!(!run.app.slot_list, "{what}: the list is closed");
                let open = match slot {
                    Slot::Ctx => run.app.ctx.is_some(),
                    Slot::Hdr => run.app.hdr.is_some(),
                };
                assert!(open, "{what}: the slot is open");
                assert_eq!(
                    run.app.owns, 0,
                    "{what}: the control under the press was not pressed"
                );
                // The next one is the slot's (a press on the slot's own control is that control's, so the page is pressed).
                let second = match way {
                    Way::PressOwnControl => Way::PressPage,
                    other => other,
                };
                assert_eq!(
                    act(&mut run, slot, second),
                    vec![close_of(slot)],
                    "{what}: the second"
                );
            }
        }
    }
}

/// **With `escape.menu` set**, Escape closes the list first, and the next Escape is `escape.menu`; a press is `on_close`.
#[test]
fn a_list_open_in_a_slot_closes_first_where_escape_menu_is_set() {
    for slot in SLOTS {
        let mut run = Run::new(with(slot, Own::Select).escape_menu());
        assert_eq!(
            run.escape().1,
            vec![Msg::SlotList(false)],
            "{slot:?}: the list first"
        );
        assert_eq!(
            run.escape().1,
            vec![Msg::EscapeMenu],
            "{slot:?}: then escape.menu"
        );

        let mut run = Run::new(with(slot, Own::Select).escape_menu());
        let at = run.at("page");
        assert_eq!(
            run.click(at),
            vec![Msg::SlotList(false)],
            "{slot:?}: a press, the list first"
        );
        let at = run.at("page");
        assert_eq!(
            run.click(at),
            vec![close_of(slot)],
            "{slot:?}: then on_close"
        );
    }
}

/// **A slot with no list in it is the slot's own**: the same press is `on_close` at once.
#[test]
fn a_slot_with_its_list_closed_closes_at_once() {
    for slot in SLOTS {
        let mut app = with(slot, Own::Select);
        app.slot_list = false;
        let mut run = Run::new(app);
        let at = run.at("page");
        assert_eq!(run.click(at), vec![close_of(slot)], "{slot:?}");
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------
// G-2: `on_close_menus` (deprecated) does nothing for a slot.
// ---------------------------------------------------------------------------------------------------------------------------------

/// **`on_close_menus` set beside a slot changes nothing for the slot**: a press outside and Escape publish the slot's own message, not
/// that one. (For a list in the page it does what it did: `asks.rs` holds that.)
#[test]
fn on_close_menus_does_nothing_for_a_slot() {
    for slot in SLOTS {
        let mut app = with(slot, Own::Menu);
        app.on_close_menus = true;
        let mut run = Run::new(app.clone());
        let at = run.at("page");
        assert_eq!(run.click(at), vec![close_of(slot)], "{slot:?}: a press");
        let mut run = Run::new(app);
        assert_eq!(run.escape().1, vec![close_of(slot)], "{slot:?}: Escape");
    }
}
