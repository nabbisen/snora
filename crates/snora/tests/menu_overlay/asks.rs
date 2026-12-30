//! RFC-164: **an open list asks its application to be closed**, with nothing to wire. A press outside it and Escape publish the
//! list's own message (a select's `on_open_change(false)`) where the application set none; where it set one, that is published and
//! nothing else changes.
//!
//! The scenes are run as the runtime runs them: the events go in, every message goes to the application's `update`, and the view is
//! built again (`Run::settle`). Each table row is one input on a fresh scene.
#![allow(deprecated)] // `on_close_menus` is deprecated (RFC-165); this file holds what it still does until it is removed

use iced::keyboard::Modifiers;
use iced::keyboard::key::Named;
use iced::widget::{column, text};
use iced::{Element, Point};
use iced_runtime::core::event::Status;
use iced_runtime::core::{Event, mouse, touch};
use snora::{AppLayout, Dialog, Menu, MenuAction, MenuItem, Sheet, Toast, ToastIntent};

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use iced::{Length, Rectangle, Size, Theme};
use iced_runtime::core::layout::{self, Layout};
use iced_runtime::core::widget::{Tree, tree};
use iced_runtime::core::{Clipboard, Shell, Widget, keyboard, renderer};

use crate::common::removal::{Rig, key_event};

/// A widget on the page that counts the key events it is **offered** (not what it does with them): what reaches beneath a cover.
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

const LTR: snora::LayoutDirection = snora::LayoutDirection::Ltr;

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Menu(MenuAction<u8, u8>),
    /// A shortcut of the application's that opens the File menu (what an application that ignores `MenuPressed` opens it with).
    OpenFile,
    /// What the application set for Escape on a menu (`AppLayout::escape`).
    EscapeMenu,
    Page,
    Toast,
    ListOpen(bool),
    /// The second select's.
    List2Open(bool),
    Fruit(&'static str),
    CloseMenus,
    Modal,
}

static ON_MENU: fn(MenuAction<u8, u8>) -> Msg = Msg::Menu;

/// The four applications of Unit 0, by what they do with the header's messages (`MenuPressed`, `MenuCloseRequested`).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    /// The title toggles; the new message closes.
    Toggle,
    /// The title only opens (`open = Some(id)`); the new message closes.
    OpenOnly,
    /// A wildcard `_ => {}`: ignores both. Opens by a shortcut of its own.
    Ignore,
    /// Toggles, and closes on the new message, but refuses both while a dialog is up (as `starter` does for what it does not take then).
    Refuses,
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
                label: format!("Item {i}"),
                icon: None,
            })
            .collect(),
    }
}

/// Where the select is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    Page,
    Dialog,
    Sheet,
}

#[derive(Clone, Debug)]
struct App {
    place: Place,
    /// `AppLayout::on_close_menus` is set.
    wired: bool,
    toast: bool,
    list_open: bool,
    modal_up: bool,
    pages: u32,
    toasts_pressed: u32,
    /// The application hears the select's ask and does nothing (`ListOpen(false)` is ignored).
    ignores_ask: bool,
    /// A second select beside the first, on the page, and whether it is open.
    second: bool,
    list2_open: bool,
    /// The second select's asks are ignored too.
    ignores_ask2: bool,
    /// A header with a File menu (and an Edit one if `two_menus`), and how the application answers it.
    header: Option<Kind>,
    two_menus: bool,
    /// Which header menu is open.
    menu_open: Option<u8>,
    /// A dialog the application opened over the page (not the select's modal).
    dialog_up: bool,
    /// Key events offered to the page's `Tap`.
    keys: Arc<AtomicUsize>,
    /// `AppLayout::escape.menu` is set.
    escape_menu: bool,
}

impl App {
    fn new(place: Place, wired: bool) -> Self {
        Self {
            place,
            wired,
            toast: false,
            list_open: false,
            modal_up: place != Place::Page,
            pages: 0,
            toasts_pressed: 0,
            ignores_ask: false,
            second: false,
            list2_open: false,
            ignores_ask2: false,
            header: None,
            two_menus: false,
            menu_open: None,
            dialog_up: false,
            keys: Arc::default(),
            escape_menu: false,
        }
    }

    fn with_header(mut self, kind: Kind) -> Self {
        self.header = Some(kind);
        self
    }

    fn menu_open(mut self, id: u8) -> Self {
        self.menu_open = Some(id);
        self
    }

    fn toggle(&mut self, id: u8) {
        self.menu_open = if self.menu_open == Some(id) {
            None
        } else {
            Some(id)
        };
    }

    fn ignoring(mut self) -> Self {
        self.ignores_ask = true;
        self
    }

    fn with_toast(mut self) -> Self {
        self.toast = true;
        self
    }

    fn open(mut self) -> Self {
        self.list_open = true;
        self
    }

    fn update(&mut self, msg: &Msg) {
        let kind = self.header.unwrap_or(Kind::Toggle);
        match msg {
            Msg::Menu(MenuAction::MenuPressed(id)) => match kind {
                Kind::Toggle => self.toggle(*id),
                Kind::OpenOnly => self.menu_open = Some(*id),
                Kind::Ignore => {}
                Kind::Refuses => {
                    if !self.dialog_up {
                        self.toggle(*id);
                    }
                }
            },
            Msg::Menu(MenuAction::MenuCloseRequested(id)) => match kind {
                Kind::Ignore => {}
                Kind::Refuses if self.dialog_up => {}
                _ => {
                    if self.menu_open == Some(*id) {
                        self.menu_open = None;
                    }
                }
            },
            Msg::Menu(MenuAction::MenuItemPressed { .. }) => self.menu_open = None,
            Msg::OpenFile => self.menu_open = Some(0),
            Msg::EscapeMenu => {}
            Msg::ListOpen(false) if self.ignores_ask => {}
            Msg::ListOpen(open) => self.list_open = *open,
            Msg::List2Open(false) if self.ignores_ask2 => {}
            Msg::List2Open(open) => self.list2_open = *open,
            Msg::Fruit(_) => self.list_open = false,
            Msg::CloseMenus => {
                self.list_open = false;
                self.menu_open = None;
            }
            Msg::Modal => {
                self.modal_up = false;
                self.dialog_up = false;
            }
            Msg::Page => self.pages += 1,
            Msg::Toast => {
                self.toasts_pressed += 1;
                self.toast = false;
            }
        }
    }

    fn view(&self) -> Element<'static, Msg> {
        let select = || -> Element<'static, Msg> {
            snora::select(
                ["Apple", "Banana", "Cherry"],
                Some(&"Apple"),
                Msg::Fruit,
                LTR,
            )
            .opened(self.list_open)
            .on_open_change(Msg::ListOpen)
            .into()
        };
        let mut page = column![
            snora::control(text("page"), LTR).on_press(Msg::Page),
            Element::new(Tap(self.keys.clone()))
        ];
        if self.place == Place::Page {
            page = page.push(select());
        }
        if self.second {
            page = page.push(
                snora::select(["Plum", "Pear"], Some(&"Plum"), Msg::Fruit, LTR)
                    .opened(self.list2_open)
                    .on_open_change(Msg::List2Open),
            );
        }
        let mut layout = AppLayout::new(page.into());
        if self.header.is_some() {
            let mut menus = vec![menu(0, "File")];
            if self.two_menus {
                menus.push(menu(1, "Edit"));
            }
            layout = layout.header(snora::widget::app_header(
                "App",
                menus,
                &ON_MENU,
                self.menu_open.as_ref(),
                None,
                LTR,
            ));
        }
        if self.dialog_up {
            layout = layout
                .dialog(Dialog::new(text("dialog").into()))
                .on_close_modals(Msg::Modal);
        }
        if self.wired {
            layout = layout.on_close_menus(Msg::CloseMenus);
        }
        if self.escape_menu {
            layout.escape.menu = Some(Msg::EscapeMenu);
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
        if self.modal_up {
            match self.place {
                Place::Dialog => layout = layout.dialog(Dialog::new(select())),
                Place::Sheet => layout = layout.sheet(Sheet::new(select())),
                Place::Page => {}
            }
            layout = layout.on_close_modals(Msg::Modal);
        }
        snora::render(layout)
    }
}

/// The application and its window, as the runtime runs them.
struct Run {
    rig: Option<Rig<Msg>>,
    app: App,
    /// Every message the application was given, in order.
    log: Vec<Msg>,
}

impl Run {
    fn new(app: App) -> Self {
        Self {
            rig: Some(Rig::new(app.view())),
            app,
            log: Vec::new(),
        }
    }

    fn rig(&mut self) -> &mut Rig<Msg> {
        self.rig.as_mut().expect("rig")
    }

    /// What the runtime does after one pass of events: every message to `update`, then the view again.
    fn settle(&mut self) -> Vec<Msg> {
        let messages = std::mem::take(&mut self.rig().messages);
        for m in &messages {
            self.app.update(m);
        }
        self.log.extend(messages.iter().cloned());
        let rig = self.rig.take().expect("rig");
        self.rig = Some(rig.rebuilt(self.app.view()));
        messages
    }

    fn click(&mut self, at: Point) -> Vec<Msg> {
        self.rig().click_at(at);
        self.settle()
    }

    fn touch(&mut self, at: Point) -> Vec<Msg> {
        let id = touch::Finger(1);
        // iced_winit puts the cursor where the finger goes down.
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

    /// The view built again with no event (the application changed its state on its own).
    fn settle_view(&mut self) {
        let rig = self.rig.take().expect("rig");
        self.rig = Some(rig.rebuilt(self.app.view()));
    }

    fn escape(&mut self) -> (Status, Vec<Msg>) {
        let status = self.rig().named(Named::Escape, false);
        (status, self.settle())
    }

    fn two_escapes(&mut self) -> Vec<Msg> {
        let e = key_event(Named::Escape, false, Modifiers::empty());
        self.rig().batch(&[e.clone(), e]);
        self.settle()
    }

    fn escape_and_press(&mut self, at: Point) -> Vec<Msg> {
        self.rig().set_cursor(at);
        let e = key_event(Named::Escape, false, Modifiers::empty());
        let p = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        self.rig().batch(&[e, p]);
        self.settle()
    }
}

/// Where things are, read from the closed scene (an open list moves nothing). Targets in Tab order: the page's control, the select's
/// trigger (on the page, or in the card), and the toast's × last.
struct Places {
    page_control: Point,
    trigger: Point,
    toast_x: Point,
}

fn places(place: Place, wired: bool) -> Places {
    let mut closed = Run::new(App::new(place, wired).with_toast());
    let t = closed.rig().targets();
    Places {
        page_control: t[0].bounds.center(),
        trigger: t[if place == Place::Page { 1 } else { 0 }].bounds.center(),
        toast_x: t.last().expect("a toast").bounds.center(),
    }
}

/// On the dim of a modal, away from the card (centred or at an edge) and from the toast (top end).
const DIM: Point = Point::new(20.0, 20.0);

// ---------------------------------------------------------------------------
// Premises: the scenes can see what they report.
// ---------------------------------------------------------------------------

/// The probe sees a press on the page control (`Page`), a press on the toast's × (`Toast`), and the select open.
#[test]
fn premises_a_press_reaches_the_page_and_the_toast_with_nothing_open() {
    let at = places(Place::Page, false);
    let mut run = Run::new(App::new(Place::Page, false).with_toast());
    assert_eq!(run.click(at.page_control), vec![Msg::Page], "page control");
    let mut run = Run::new(App::new(Place::Page, false).with_toast());
    assert_eq!(run.click(at.toast_x), vec![Msg::Toast], "toast ×");
    let mut run = Run::new(App::new(Place::Page, false));
    run.click(at.trigger);
    assert!(run.app.list_open, "the trigger opens the list");
    // A list left open with nothing to close it but a message of the application's own: a press there is `CloseMenus` and nothing else.
    let mut run = Run::new(App::new(Place::Page, true).open());
    assert_eq!(run.click(at.page_control), vec![Msg::CloseMenus]);
    assert_eq!(
        run.app.pages, 0,
        "premise: a covered page is pressed by nothing"
    );
}

// ---------------------------------------------------------------------------
// F-1, F-3: a select asks with `on_open_change(false)`.
// ---------------------------------------------------------------------------

/// **A press outside an open select, a touch and Escape ask with `on_open_change(false)`, and nothing is pressed.** On the page, with
/// no `on_close_menus`.
#[test]
fn an_open_select_asks_with_its_own_message_for_a_press_a_touch_and_escape() {
    let at = places(Place::Page, false);
    let ask = vec![Msg::ListOpen(false)];

    let mut run = Run::new(App::new(Place::Page, false).open());
    assert_eq!(run.click(at.page_control), ask, "press on the page");
    assert!(!run.app.list_open, "the application closed it");
    assert_eq!(run.app.pages, 0, "the press went no further");

    let mut run = Run::new(App::new(Place::Page, false).open());
    assert_eq!(run.touch(at.page_control), ask, "touch on the page");
    assert_eq!(run.app.pages, 0);

    let mut run = Run::new(App::new(Place::Page, false).open());
    let (status, heard) = run.escape();
    assert_eq!((status, heard), (Status::Captured, ask.clone()), "Escape");
}

/// Two Escapes in one pass, and an Escape and a press in one pass: the list is asked twice, and ends closed (`on_open_change(false)`
/// can be said twice).
#[test]
fn two_asks_in_one_pass_leave_the_select_closed() {
    let at = places(Place::Page, false);
    let mut run = Run::new(App::new(Place::Page, false).open());
    let heard = run.two_escapes();
    assert_eq!(heard, vec![Msg::ListOpen(false), Msg::ListOpen(false)]);
    assert!(!run.app.list_open);
    let mut run = Run::new(App::new(Place::Page, false).open());
    let heard = run.escape_and_press(at.page_control);
    assert_eq!(heard, vec![Msg::ListOpen(false), Msg::ListOpen(false)]);
    assert!(!run.app.list_open);
    assert_eq!(run.app.pages, 0);
}

// ---------------------------------------------------------------------------
// F-5: where the application set a message, nothing changes.
// ---------------------------------------------------------------------------

/// With `on_close_menus` the application's message is published, once, and the select's own is not: a press, a touch, Escape, two
/// Escapes (two messages, as today).
#[test]
fn where_on_close_menus_is_set_it_is_published_and_the_select_says_nothing() {
    let at = places(Place::Page, true);
    let one = vec![Msg::CloseMenus];
    let mut run = Run::new(App::new(Place::Page, true).open());
    assert_eq!(run.click(at.page_control), one, "press");
    let mut run = Run::new(App::new(Place::Page, true).open());
    assert_eq!(run.touch(at.page_control), one, "touch");
    let mut run = Run::new(App::new(Place::Page, true).open());
    assert_eq!(run.escape().1, one, "Escape");
    let mut run = Run::new(App::new(Place::Page, true).open());
    assert_eq!(
        run.two_escapes(),
        vec![Msg::CloseMenus, Msg::CloseMenus],
        "two Escapes in one pass"
    );
}

// ---------------------------------------------------------------------------
// F-1: what stands above the page is not "outside".
// ---------------------------------------------------------------------------

/// **A toast over an open list keeps its press:** its × is pressed, the list stays open, with and without `on_close_menus`, and for a
/// select on the page, in a dialog and in a sheet.
#[test]
fn a_press_on_a_toast_over_an_open_select_is_the_toasts() {
    for place in [Place::Page, Place::Dialog, Place::Sheet] {
        for wired in [false, true] {
            let at = places(place, wired);
            let mut run = Run::new(App::new(place, wired).with_toast().open());
            let heard = run.click(at.toast_x);
            assert_eq!(
                heard,
                vec![Msg::Toast],
                "{place:?}, wired {wired}: press on ×"
            );
            assert!(
                run.app.list_open,
                "{place:?}, wired {wired}: the list stays open"
            );
        }
    }
}

/// The same by the keyboard: the toast's × is focused and Enter presses it. The list stays open.
#[test]
fn a_key_on_a_toast_over_an_open_select_is_the_toasts() {
    for place in [Place::Page, Place::Dialog, Place::Sheet] {
        for wired in [false, true] {
            let at = places(place, wired);
            let mut run = Run::new(App::new(place, wired).with_toast().open());
            // The × is where it was with nothing open; an open list adds its items to the targets after it.
            let x = run
                .rig()
                .targets()
                .iter()
                .position(|t| t.bounds.center() == at.toast_x)
                .expect("the toast's ×");
            run.rig().focus_at(x);
            run.rig().enter();
            let heard = run.settle();
            assert_eq!(
                heard,
                vec![Msg::Toast],
                "{place:?}, wired {wired}: Enter on ×"
            );
            assert!(run.app.list_open, "{place:?}, wired {wired}: still open");
        }
    }
}

// ---------------------------------------------------------------------------
// In a dialog and a sheet: the list is the dim's first.
// ---------------------------------------------------------------------------

/// **A press on the dim closes the list; the next press closes the modal.** With and without `on_close_menus` (that message does not
/// reach under a modal, so the two are the same).
#[test]
fn a_press_on_the_dim_closes_the_list_and_the_next_closes_the_modal() {
    for place in [Place::Dialog, Place::Sheet] {
        for wired in [false, true] {
            let mut run = Run::new(App::new(place, wired).open());
            assert_eq!(
                run.click(DIM),
                vec![Msg::ListOpen(false)],
                "{place:?}, wired {wired}: first press"
            );
            assert!(run.app.modal_up, "{place:?}: the modal stays");
            assert_eq!(
                run.click(DIM),
                vec![Msg::Modal],
                "{place:?}, wired {wired}: second press"
            );
            assert!(!run.app.modal_up, "{place:?}: the modal closed");
        }
    }
}

/// Escape in a dialog closes the list, not the dialog, and the next one the dialog's own way (`escape.modal` is not set here, so the
/// dim's answer).
#[test]
fn escape_closes_the_list_in_a_dialog_and_the_modal_stays() {
    for place in [Place::Dialog, Place::Sheet] {
        let mut run = Run::new(App::new(place, false).open());
        assert_eq!(run.escape().1, vec![Msg::ListOpen(false)], "{place:?}");
        assert!(run.app.modal_up, "{place:?}");
    }
}

// ---------------------------------------------------------------------------
// F-2: an ask that is not answered lets the page go.
// ---------------------------------------------------------------------------

/// **After an ask the application does not answer, the page is as live as today,** for the pointer: a press on its control reaches it,
/// and the next press too; and **Escape goes on asking**, every time.
#[test]
fn after_an_unanswered_ask_the_page_is_live_and_escape_goes_on_asking() {
    let at = places(Place::Page, false);
    let mut run = Run::new(App::new(Place::Page, false).ignoring().open());
    assert_eq!(
        run.click(at.page_control),
        vec![Msg::ListOpen(false)],
        "the first press asks"
    );
    assert!(
        run.app.list_open,
        "premise: the application did not close it"
    );
    assert_eq!(run.app.pages, 0, "the asking press pressed nothing");
    assert_eq!(
        run.click(at.page_control),
        vec![Msg::Page],
        "the next press is the page's, as today"
    );
    assert_eq!(run.click(at.page_control), vec![Msg::Page], "and the next");
    for round in 0..3 {
        let (status, heard) = run.escape();
        assert_eq!(
            (status, heard),
            (Status::Captured, vec![Msg::ListOpen(false)]),
            "Escape asks again, round {round}"
        );
    }
    assert!(run.app.list_open);
}

/// **The reader who has only the keyboard:** the application ignores the ask. Before it, Tab never reaches the page; after one Escape, it
/// does.
#[test]
fn after_one_unanswered_escape_tab_reaches_the_page() {
    let at = places(Place::Page, false);
    let mut run = Run::new(App::new(Place::Page, false).ignoring().open());
    let page_at = |run: &mut Run| -> Option<usize> {
        run.rig()
            .targets()
            .iter()
            .position(|t| t.bounds.center() == at.page_control)
    };
    assert_eq!(
        page_at(&mut run),
        None,
        "premise: the page's control is out of reach while the list is open"
    );
    run.rig().tab(false);
    let first = run.rig().focused();
    assert_eq!(
        first.len(),
        1,
        "premise: Tab reaches something (the list's rows)"
    );
    assert_eq!(run.escape().1, vec![Msg::ListOpen(false)]);
    assert!(run.app.list_open, "premise: ignored");
    let reached = page_at(&mut run);
    assert!(reached.is_some(), "the page's control is a target again");
    // Tab from the start of a fresh press of Tab: the page's control is among what Tab visits.
    let mut visited = Vec::new();
    for _ in 0..6 {
        run.rig().tab(false);
        visited.extend(run.rig().focused());
    }
    assert!(
        visited.contains(&reached.unwrap()),
        "Tab visits the page's control after the ignored Escape: {visited:?}"
    );
}

/// **It ends when that list closes.** After the application closes it, opening it again covers the page again, and the first press asks.
#[test]
fn the_release_ends_when_the_list_closes() {
    let at = places(Place::Page, false);
    let mut run = Run::new(App::new(Place::Page, false).ignoring().open());
    run.click(at.page_control);
    assert_eq!(run.click(at.page_control), vec![Msg::Page], "released");
    // The application answers later (a `Task`'s message arrives): the list closes.
    run.rig().messages.push(Msg::ListOpen(false));
    run.app.ignores_ask = false;
    run.settle();
    assert!(!run.app.list_open, "premise: closed");
    run.app.list_open = true;
    let mut run2 = run;
    run2.settle_view();
    assert_eq!(
        run2.click(at.page_control),
        vec![Msg::ListOpen(false)],
        "opened again, the page is covered again and the first press asks"
    );
}

/// **An application that answers later, by a `Task`:** between the ask and the answer the list is open and the page is live (the reader
/// sees the list, and can press the page, and a press there is the page's); when the answer comes the list closes. Nothing is asked
/// again by itself.
#[test]
fn an_answer_that_comes_later_closes_the_list_and_the_page_is_live_between() {
    let at = places(Place::Page, false);
    let mut run = Run::new(App::new(Place::Page, false).ignoring().open());
    assert_eq!(run.escape().1, vec![Msg::ListOpen(false)]);
    assert!(run.app.list_open);
    assert_eq!(run.click(at.page_control), vec![Msg::Page], "live between");
    run.app.ignores_ask = false;
    run.rig().messages.push(Msg::ListOpen(false));
    assert_eq!(run.settle(), vec![Msg::ListOpen(false)]);
    assert!(!run.app.list_open, "the answer closed it");
    assert_eq!(
        run.log
            .iter()
            .filter(|m| **m == Msg::ListOpen(false))
            .count(),
        2
    );
}

/// **Two lists open at once:** each asks; when only one answers, the page is live.
#[test]
fn two_open_lists_each_ask_and_the_page_is_live_when_only_one_answers() {
    let mut app = App::new(Place::Page, false).open();
    app.second = true;
    app.list2_open = true;
    app.ignores_ask2 = true;
    let mut closed = Run::new({
        let mut a = App::new(Place::Page, false);
        a.second = true;
        a
    });
    let t = closed.rig().targets();
    let page_control = t[0].bounds.center();
    let mut run = Run::new(app);
    let heard = run.click(page_control);
    assert_eq!(
        heard,
        vec![Msg::ListOpen(false), Msg::List2Open(false)],
        "each list asks, once"
    );
    assert!(!run.app.list_open && run.app.list2_open, "one answered");
    assert_eq!(run.app.pages, 0, "the asking press pressed nothing");
    assert_eq!(
        run.click(page_control),
        vec![Msg::Page],
        "the page is live while the unanswered list is open"
    );
}

// ---------------------------------------------------------------------------
// F-4: a header menu asks with `MenuAction::MenuCloseRequested`.
// ---------------------------------------------------------------------------

/// Where things are in a scene with a header: the titles first, then the page's control, then the select's trigger.
struct HeaderPlaces {
    file: Point,
    edit: Point,
    page_control: Point,
    toast_x: Point,
}

fn header_places(two_menus: bool) -> HeaderPlaces {
    let mut app = App::new(Place::Page, false)
        .with_header(Kind::Toggle)
        .with_toast();
    app.two_menus = two_menus;
    let mut closed = Run::new(app);
    let t = closed.rig().targets();
    let titles = if two_menus { 2 } else { 1 };
    HeaderPlaces {
        file: t[0].bounds.center(),
        edit: t[titles - 1].bounds.center(),
        page_control: t[titles].bounds.center(),
        toast_x: t.last().expect("a toast").bounds.center(),
    }
}

/// A header menu opened as its application opens it: by the title, or by its own shortcut.
fn opened(kind: Kind, wired: bool) -> Run {
    let mut run = Run::new(App::new(Place::Page, wired).with_header(kind).with_toast());
    if kind == Kind::Ignore {
        run.rig().messages.push(Msg::OpenFile);
        run.settle();
    } else {
        let at = header_places(false);
        assert_eq!(
            run.click(at.file),
            vec![Msg::Menu(MenuAction::MenuPressed(0))],
            "premise: the title opens the menu"
        );
    }
    assert_eq!(run.app.menu_open, Some(0), "premise: open");
    run
}

const CLOSE: Msg = Msg::Menu(MenuAction::MenuCloseRequested(0));

/// **The four applications of Unit 0, by a press outside, a touch, Escape and the title,** with nothing wired: the application hears
/// `MenuCloseRequested` (and never `MenuPressed`), nothing is pressed, and the menu is closed by the applications that answer it.
#[test]
fn a_header_menu_asks_with_menu_close_requested_for_each_application_and_input() {
    let at = header_places(false);
    for kind in [Kind::Toggle, Kind::OpenOnly, Kind::Ignore] {
        type Input = Box<dyn Fn(&mut Run) -> Vec<Msg>>;
        let inputs: Vec<(&str, Input)> = vec![
            ("press outside", Box::new(move |r| r.click(at.page_control))),
            ("touch outside", Box::new(move |r| r.touch(at.page_control))),
            ("Escape", Box::new(|r| r.escape().1)),
            ("the title", Box::new(move |r| r.click(at.file))),
        ];
        for (name, input) in inputs {
            let mut run = opened(kind, false);
            let heard = input(&mut run);
            assert_eq!(heard, vec![CLOSE], "{kind:?}, {name}");
            assert_eq!(run.app.pages, 0, "{kind:?}, {name}: nothing was pressed");
            assert_eq!(
                run.app.menu_open.is_none(),
                kind != Kind::Ignore,
                "{kind:?}, {name}: closed by the applications that answer"
            );
        }
    }
}

/// A key held down asks once: the repeats are not asks.
#[test]
fn a_held_escape_asks_once_and_two_asks_in_one_pass_leave_a_toggling_menu_closed() {
    let at = header_places(false);
    let mut run = opened(Kind::Toggle, false);
    let first = run.escape().1;
    assert_eq!(first, vec![CLOSE]);
    let mut run = opened(Kind::Ignore, false);
    let mut heard = run.escape().1;
    for _ in 0..4 {
        run.rig().named(Named::Escape, true);
        heard.extend(run.settle());
    }
    assert_eq!(heard, vec![CLOSE], "a held key: the first Escape only");
    // Two in one pass: the menu is not opened again by the second (a `MenuPressed` toggled twice would).
    let mut run = opened(Kind::Toggle, false);
    assert_eq!(run.two_escapes(), vec![CLOSE, CLOSE]);
    assert_eq!(run.app.menu_open, None, "two Escapes");
    let mut run = opened(Kind::Toggle, false);
    assert_eq!(run.escape_and_press(at.page_control), vec![CLOSE, CLOSE]);
    assert_eq!(run.app.menu_open, None, "an Escape and a press");
}

/// **An application that ignores the ask** (a wildcard arm): the page is live after one ask, for the pointer and for the keyboard, and
/// Escape goes on asking, every time.
#[test]
fn a_wildcard_application_is_not_locked_in() {
    let at = header_places(false);
    let mut run = opened(Kind::Ignore, false);
    // Before the ask the page is covered: its control is not among the targets.
    let page_at = |run: &mut Run| {
        run.rig()
            .targets()
            .iter()
            .position(|t| t.bounds.center() == at.page_control)
    };
    assert_eq!(page_at(&mut run), None, "premise: covered");
    assert_eq!(run.escape().1, vec![CLOSE]);
    assert!(run.app.menu_open.is_some(), "premise: ignored");
    assert!(
        page_at(&mut run).is_some(),
        "Tab reaches the page's control"
    );
    assert_eq!(
        run.click(at.page_control),
        vec![Msg::Page],
        "and a press is the page's"
    );
    for round in 0..3 {
        assert_eq!(
            run.escape().1,
            vec![CLOSE],
            "Escape asks again, round {round}"
        );
    }
}

/// **A toast over an open header menu keeps its press and its key,** wired or not.
#[test]
fn a_toast_over_an_open_header_menu_is_the_toasts() {
    let at = header_places(false);
    for wired in [false, true] {
        let mut run = opened(Kind::Toggle, wired);
        assert_eq!(
            run.click(at.toast_x),
            vec![Msg::Toast],
            "wired {wired}: press"
        );
        assert_eq!(run.app.menu_open, Some(0), "wired {wired}: stays open");
        let mut run = opened(Kind::Toggle, wired);
        let x = run
            .rig()
            .targets()
            .iter()
            .position(|t| t.bounds.center() == at.toast_x)
            .expect("the toast's ×");
        run.rig().focus_at(x);
        run.rig().enter();
        assert_eq!(run.settle(), vec![Msg::Toast], "wired {wired}: Enter");
        assert_eq!(run.app.menu_open, Some(0), "wired {wired}: stays open");
    }
}

/// **The title of another menu, pressed while one is open, closes the open one and does not switch** (a loss the RFC names: today, with no
/// `on_close_menus`, one press switches). Where `on_close_menus` is set it is the same, and says `CloseMenus`.
#[test]
fn another_title_pressed_while_a_menu_is_open_asks_to_close_and_does_not_switch() {
    let at = header_places(true);
    for wired in [false, true] {
        let mut app = App::new(Place::Page, wired)
            .with_header(Kind::Toggle)
            .menu_open(0);
        app.two_menus = true;
        let mut run = Run::new(app);
        let heard = run.click(at.edit);
        assert_eq!(
            heard,
            vec![if wired { Msg::CloseMenus } else { CLOSE }],
            "wired {wired}"
        );
        assert_eq!(
            run.app.menu_open, None,
            "wired {wired}: closed, not switched"
        );
    }
}

/// **Where the application set `on_close_menus` nothing changes:** its message, once, and never the new one.
#[test]
fn where_on_close_menus_is_set_a_header_menu_publishes_it_and_never_the_new_message() {
    let at = header_places(false);
    let one = vec![Msg::CloseMenus];
    let mut run = opened(Kind::Toggle, true);
    assert_eq!(run.click(at.page_control), one, "press");
    let mut run = opened(Kind::Toggle, true);
    assert_eq!(run.touch(at.page_control), one, "touch");
    let mut run = opened(Kind::Toggle, true);
    assert_eq!(run.escape().1, one, "Escape");
    let mut run = opened(Kind::Toggle, true);
    assert_eq!(
        run.two_escapes(),
        vec![Msg::CloseMenus, Msg::CloseMenus],
        "two Escapes"
    );
    let mut run = opened(Kind::Toggle, true);
    assert_eq!(run.click(at.file), one, "the title");
}

/// **Tab under the new cover is Tab under `on_close_menus`:** the same controls are out of reach and the same are in.
#[test]
fn tab_under_the_new_cover_reaches_what_it_reaches_under_on_close_menus() {
    let bounds = |wired| {
        let mut run = opened(Kind::Toggle, wired);
        run.rig()
            .targets()
            .iter()
            .map(|t| t.bounds)
            .collect::<Vec<_>>()
    };
    let (bare, wired) = (bounds(false), bounds(true));
    assert_eq!(bare, wired, "the same targets");
    assert_eq!(
        bare.len(),
        5,
        "the menu's title (F-6: the trigger of an open list stays in reach), its three items and the toast's ×, and not the page"
    );
}

/// **A menu open under a dialog:** Escape is the dialog's first, as today, and the menu's after. The application refuses the ask while a
/// dialog is up; it is not asked then.
#[test]
fn escape_under_a_dialog_is_the_dialogs_and_the_menu_is_asked_after() {
    let mut app = App::new(Place::Page, false)
        .with_header(Kind::Refuses)
        .menu_open(0);
    app.dialog_up = true;
    let mut run = Run::new(app);
    assert_eq!(
        run.escape().1,
        vec![Msg::Modal],
        "the first Escape closes the dialog"
    );
    assert_eq!(run.escape().1, vec![CLOSE], "the second asks for the menu");
    assert_eq!(run.app.menu_open, None);
}

/// **Two lists open at once, a header menu and a select:** each asks.
#[test]
fn a_header_menu_and_a_select_open_together_each_ask() {
    let at = header_places(false);
    let mut app = App::new(Place::Page, false)
        .with_header(Kind::Ignore)
        .menu_open(0)
        .open();
    app.ignores_ask = true;
    let mut run = Run::new(app);
    let mut heard = run.click(at.page_control);
    heard.sort_by_key(|m| format!("{m:?}"));
    let mut want = vec![CLOSE, Msg::ListOpen(false)];
    want.sort_by_key(|m| format!("{m:?}"));
    assert_eq!(heard, want, "each list asks once");
    assert_eq!(
        run.click(at.page_control),
        vec![Msg::Page],
        "both unanswered: the page is live"
    );
}

/// **`escape.menu` alone does not silence a list** (F-5, corrected after the first review): an application that sets it for its context
/// menu still hears the list's own ask for Escape, for a header menu and for a select, round after round, and a reader with only the
/// keyboard is not locked in: after **one unanswered Escape, Tab reaches the page** (the architect's `zz_kb.rs`).
#[test]
fn escape_menu_alone_does_not_silence_a_list_and_the_keyboard_reader_is_not_locked_in() {
    let at = header_places(false);
    // A header menu whose application ignores the ask.
    let mut app = App::new(Place::Page, false)
        .with_header(Kind::Ignore)
        .menu_open(0);
    app.escape_menu = true;
    let mut run = Run::new(app);
    for round in 0..3 {
        assert_eq!(
            run.escape().1,
            vec![CLOSE],
            "header: Escape asks with the menu's own message, round {round}"
        );
    }
    assert!(
        run.rig()
            .targets()
            .iter()
            .any(|t| t.bounds.center() == at.page_control),
        "header: after one unanswered Escape the page's control is a target"
    );
    // The same for a select, in a scene where the page's control is found before and after.
    let page = places(Place::Page, false).page_control;
    let mut app = App::new(Place::Page, false).ignoring().open();
    app.escape_menu = true;
    let mut run = Run::new(app);
    let reaches = |run: &mut Run| {
        run.rig()
            .targets()
            .iter()
            .any(|t| t.bounds.center() == page)
    };
    assert!(!reaches(&mut run), "select: premise, the page is covered");
    assert_eq!(run.escape().1, vec![Msg::ListOpen(false)], "select asks");
    assert!(run.app.list_open, "premise: ignored");
    assert!(
        reaches(&mut run),
        "select: Tab reaches the page after one Escape"
    );
    assert_eq!(run.escape().1, vec![Msg::ListOpen(false)], "and asks again");
}

/// **Together with `on_close_menus`, `escape.menu` goes first, as today** (F-5): Escape publishes it, and the list says nothing.
#[test]
fn with_on_close_menus_escape_menu_is_what_escape_publishes() {
    let mut app = App::new(Place::Page, true)
        .with_header(Kind::Ignore)
        .menu_open(0);
    app.escape_menu = true;
    let mut run = Run::new(app);
    assert_eq!(run.escape().1, vec![Msg::EscapeMenu], "header");
    let mut app = App::new(Place::Page, true).open();
    app.escape_menu = true;
    let mut run = Run::new(app);
    assert_eq!(run.escape().1, vec![Msg::EscapeMenu], "select");
}

// ---------------------------------------------------------------------------
// F-6 (RFC-164 Unit 2): the trigger of an open list stays in the keyboard's reach.
// ---------------------------------------------------------------------------

/// Which list: a header menu, a select on the page, a select in a dialog, a select in a sheet.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Which {
    Header,
    Select(Place),
}

impl Which {
    fn app(self, wired: bool) -> App {
        match self {
            Which::Header => App::new(Place::Page, wired).with_header(Kind::Toggle),
            Which::Select(place) => App::new(place, wired),
        }
        .with_toast()
    }

    /// The trigger's place among the targets of the **closed** scene.
    fn trigger_index(self) -> usize {
        match self {
            Which::Header | Which::Select(Place::Dialog | Place::Sheet) => 0,
            Which::Select(Place::Page) => 1,
        }
    }

    /// What Enter on the trigger of the open list publishes (what a press on it publishes today).
    fn enter_publishes(self) -> Msg {
        match self {
            Which::Header => Msg::Menu(MenuAction::MenuPressed(0)),
            Which::Select(_) => Msg::ListOpen(false),
        }
    }

    fn is_open(self, app: &App) -> bool {
        match self {
            Which::Header => app.menu_open.is_some(),
            Which::Select(_) => app.list_open,
        }
    }

    /// What a click on the closed trigger publishes.
    fn open_message_for_click(self) -> Msg {
        match self {
            Which::Header => Msg::Menu(MenuAction::MenuPressed(0)),
            Which::Select(_) => Msg::ListOpen(true),
        }
    }

    /// What the application publishes to open the list itself (a shortcut, a task).
    fn open_message(self) -> Msg {
        match self {
            Which::Header => Msg::OpenFile,
            Which::Select(_) => Msg::ListOpen(true),
        }
    }
}

const ALL: [Which; 4] = [
    Which::Header,
    Which::Select(Place::Page),
    Which::Select(Place::Dialog),
    Which::Select(Place::Sheet),
];

/// The list opened **by Enter on its trigger**, as a reader with the keyboard opens it.
fn opened_by_enter(which: Which, wired: bool) -> Run {
    let mut run = Run::new(which.app(wired));
    let at = which.trigger_index();
    run.rig().focus_at(at);
    assert_eq!(
        run.rig().focused(),
        vec![at],
        "premise: the trigger is focused"
    );
    run.rig().enter();
    run.settle();
    assert!(
        which.is_open(&run.app),
        "{which:?}: premise, Enter opened the list"
    );
    run
}

/// Does focus draw anything: the pixels that differ between the frame as it is and the frame with every focus taken away.
fn ring_pixels(run: &mut Run) -> usize {
    run.rig().redraw();
    let with = run.rig().frame();
    run.rig().focus_at(usize::MAX);
    run.rig().redraw();
    let without = run.rig().frame();
    with.chunks(4)
        .zip(without.chunks(4))
        .filter(|(a, b)| a != b)
        .count()
}

/// **The walk:** for each kind and wiring, opened by Enter: focus and the ring are on the trigger; Enter closes it; ↓ goes to the first
/// item; after an item, and after Escape, focus is on the trigger.
#[test]
fn opened_by_enter_the_trigger_keeps_focus_and_its_ring_and_gets_it_back() {
    for which in ALL {
        for wired in [false, true] {
            let name = format!("{which:?}, wired {wired}");
            let at = which.trigger_index();

            let mut run = opened_by_enter(which, wired);
            // Open, the page is covered: the trigger is the first target. Closed, it is at `at`.
            assert_eq!(
                run.rig().focused(),
                vec![0],
                "{name}: focus stays on the trigger"
            );
            assert!(
                ring_pixels(&mut opened_by_enter(which, wired)) > 0,
                "{name}: the ring is drawn"
            );

            // Enter on it publishes what it publishes today, and the list closes.
            run.rig().enter();
            assert_eq!(run.settle(), vec![which.enter_publishes()], "{name}: Enter");
            assert!(!which.is_open(&run.app), "{name}: Enter closed it");

            // ↓ goes to the first item.
            let mut run = opened_by_enter(which, wired);
            run.rig().named(Named::ArrowDown, false);
            let now = run.rig().focused();
            assert_eq!(now.len(), 1, "{name}: one focus");
            assert_ne!(now[0], 0, "{name}: ↓ left the trigger for an item");

            // After an item is chosen: back on the trigger.
            run.rig().enter();
            run.settle();
            assert!(!which.is_open(&run.app), "{name}: the item closed the list");
            assert_eq!(
                run.rig().focused(),
                vec![at],
                "{name}: after an item, focus is on the trigger"
            );

            // After Escape.
            let mut run = opened_by_enter(which, wired);
            run.escape();
            assert!(!which.is_open(&run.app), "{name}: Escape closed it");
            assert_eq!(
                run.rig().focused(),
                vec![at],
                "{name}: after Escape, focus is on the trigger"
            );
        }
    }
}

/// **Tab goes round:** trigger, the items, the toast's ×, and the trigger again.
#[test]
fn tab_goes_trigger_items_toast_trigger() {
    for which in ALL {
        for wired in [false, true] {
            let mut run = opened_by_enter(which, wired);
            let n = run.rig().targets().len();
            assert_eq!(
                n, 5,
                "{which:?} wired {wired}: the trigger, three items and the toast's ×"
            );
            let mut seen = Vec::new();
            for _ in 0..n {
                run.rig().tab(false);
                seen.extend(run.rig().focused());
            }
            assert_eq!(
                seen,
                vec![1, 2, 3, 4, 0],
                "{which:?} wired {wired}: Tab from the trigger"
            );
        }
    }
}

/// **A press on the trigger is a press outside the list** (the pointer's rules do not change): it asks, and presses nothing. And after
/// it, where the application left the list open, Tab goes on from the page's start and reaches the trigger and the items.
#[test]
fn a_click_on_the_trigger_is_a_press_outside_the_list() {
    for which in [Which::Header, Which::Select(Place::Page)] {
        let name = format!("{which:?}");
        let mut app = which.app(false);
        app = match which {
            Which::Header => app.with_header(Kind::Ignore),
            Which::Select(_) => app.ignoring(),
        };
        let mut run = Run::new(app);
        run.rig().messages.push(which.open_message());
        run.settle();
        assert!(which.is_open(&run.app), "{name}: premise, open");
        let trigger = run.rig().targets()[0].bounds.center();
        let heard = run.click(trigger);
        let ask = match which {
            Which::Header => CLOSE,
            Which::Select(_) => Msg::ListOpen(false),
        };
        assert_eq!(
            heard,
            vec![ask],
            "{name}: the press is the ask, not the trigger's own message"
        );
        assert_eq!(run.app.pages, 0, "{name}: nothing pressed");
    }
}

/// **Nothing else reaches beneath** while the trigger is focused: a character, Ctrl+Enter and Alt+↑ are ignored and publish nothing; Tab
/// (with Ctrl) too.
#[test]
fn a_character_a_chord_and_a_shortcut_with_the_trigger_focused_reach_nothing_beneath() {
    use iced::keyboard::Key;
    for which in ALL {
        for wired in [false, true] {
            let name = format!("{which:?}, wired {wired}");
            let mut run = opened_by_enter(which, wired);
            run.app.keys.store(0, Ordering::SeqCst);
            for (key, mods) in [
                (Key::Character("a".into()), Modifiers::empty()),
                (Key::Named(Named::Enter), Modifiers::CTRL),
                (Key::Named(Named::Space), Modifiers::ALT),
                (Key::Named(Named::ArrowUp), Modifiers::ALT),
                (Key::Named(Named::F5), Modifiers::empty()),
            ] {
                let status = run.rig().press(key.clone(), mods);
                assert_eq!(status, Status::Ignored, "{name}: {key:?} {mods:?}");
                assert!(
                    run.rig().messages.is_empty(),
                    "{name}: {key:?} {mods:?} published {:?}",
                    run.rig().messages
                );
            }
            assert_eq!(run.app.pages, 0, "{name}");
            // The page's `Tap` was offered none of them: only plain Enter and Space (and their release) go through, and only while the
            // trigger is focused.
            assert_eq!(
                run.app.keys.load(Ordering::SeqCst),
                0,
                "{name}: nothing beneath was offered a key"
            );
        }
    }
}

/// **Only Enter and Space, and only while the trigger is focused, are let through a cover.** With the trigger focused, Enter and its
/// release are offered (the trigger takes them); with nothing focused (a page control had focus when the application opened the list),
/// not even Enter is.
#[test]
fn enter_is_let_through_only_while_the_trigger_is_focused() {
    // (The page's `Tap` is under the modal for a select in a dialog or a sheet, so those say nothing here.)
    for which in [Which::Header, Which::Select(Place::Page)] {
        let mut run = opened_by_enter(which, false);
        run.app.keys.store(0, Ordering::SeqCst);
        run.rig().enter();
        assert!(
            run.app.keys.load(Ordering::SeqCst) > 0,
            "{which:?}: premise, Enter is offered to the content while the trigger is focused"
        );
    }
    for which in [Which::Header, Which::Select(Place::Page)] {
        let mut run = Run::new(which.app(false));
        run.rig().messages.push(which.open_message());
        run.settle();
        assert_eq!(
            run.rig().focused(),
            Vec::<usize>::new(),
            "{which:?}: premise, nothing is focused"
        );
        run.app.keys.store(0, Ordering::SeqCst);
        run.rig().enter();
        run.rig().key(Named::Space);
        assert_eq!(
            run.app.keys.load(Ordering::SeqCst),
            0,
            "{which:?}: with no trigger focused, Enter and Space are offered to nothing beneath"
        );
    }
}

/// **A page control that had focus when the application opened the list:** nothing beneath is focused, Enter presses nothing, and focus
/// comes back to it when the list closes.
#[test]
fn a_page_control_that_had_focus_is_set_aside_and_given_back() {
    for which in [Which::Header, Which::Select(Place::Page)] {
        for wired in [false, true] {
            let name = format!("{which:?}, wired {wired}");
            let mut run = Run::new(which.app(wired));
            let page_control =
                which.trigger_index() - usize::from(which == Which::Select(Place::Page));
            let page_control = match which {
                Which::Header => 1,
                Which::Select(_) => page_control,
            };
            run.rig().focus_at(page_control);
            assert_eq!(run.rig().focused(), vec![page_control], "{name}: premise");
            run.rig().messages.push(which.open_message());
            run.settle();
            assert!(which.is_open(&run.app), "{name}: premise, open");
            assert_eq!(
                run.rig().focused(),
                Vec::<usize>::new(),
                "{name}: nothing is focused beneath"
            );
            // `focused()` does not see through the cover, so read the frame: no ring is drawn on the page control that had focus, as in
            // a scene where nothing had it.
            let mut bare = Run::new(which.app(wired));
            bare.rig().messages.push(which.open_message());
            bare.settle();
            run.rig().redraw();
            bare.rig().redraw();
            assert!(
                run.rig().frame() == bare.rig().frame(),
                "{name}: the page control that had focus draws no ring under the open list"
            );
            run.rig().enter();
            assert_eq!(
                run.settle(),
                Vec::<Msg>::new(),
                "{name}: Enter presses nothing"
            );
            assert_eq!(run.app.pages, 0, "{name}");
            // The application closes it.
            let close = match which {
                Which::Header => Msg::Menu(MenuAction::MenuPressed(0)),
                Which::Select(_) => Msg::ListOpen(false),
            };
            run.rig().messages.push(close);
            run.settle();
            assert!(!which.is_open(&run.app), "{name}: closed");
            assert_eq!(
                run.rig().focused(),
                vec![page_control],
                "{name}: focus came back"
            );
        }
    }
}

/// **F6 does nothing under an open list,** from nothing and from the trigger (the book says so; the cover's other rule is
/// `f6_zones::rule_5_under_a_cover_f6_does_nothing`).
#[test]
fn f6_does_nothing_under_an_open_list() {
    let cycle = |shift: bool| {
        snora::keyboard::cycle_zones(
            iced::keyboard::Key::Named(Named::F6),
            if shift {
                Modifiers::SHIFT
            } else {
                Modifiers::empty()
            },
        )
        .expect("F6 is a zone key")
    };
    for which in ALL {
        for wired in [false, true] {
            for shift in [false, true] {
                let name = format!("{which:?}, wired {wired}, shift {shift}");
                // From the trigger (opened by Enter).
                let mut run = opened_by_enter(which, wired);
                let before = run.rig().focused();
                let _ = run
                    .rig()
                    .task::<Msg>(snora::keyboard::focus_zone(cycle(shift)));
                assert_eq!(run.rig().focused(), before, "{name}: from the trigger");
                // From nothing: the application opened the list while nothing was focused.
                let mut run = Run::new(which.app(wired));
                run.rig().messages.push(which.open_message());
                run.settle();
                assert_eq!(run.rig().focused(), Vec::<usize>::new(), "{name}: premise");
                let _ = run
                    .rig()
                    .task::<Msg>(snora::keyboard::focus_zone(cycle(shift)));
                assert_eq!(
                    run.rig().focused(),
                    Vec::<usize>::new(),
                    "{name}: from nothing"
                );
            }
        }
    }
}

/// **Two lists open at once** (a header menu and a select): both triggers stay in reach, and the page does not.
#[test]
fn two_open_lists_keep_both_triggers_and_nothing_else_beneath() {
    let mut app = App::new(Place::Page, false)
        .with_header(Kind::Ignore)
        .menu_open(0)
        .open();
    app.ignores_ask = true;
    let mut run = Run::new(app);
    let page = places(Place::Page, false).page_control;
    let t = run.rig().targets();
    assert!(
        !t.iter().any(|x| x.bounds.center() == page),
        "the page's control is out of reach"
    );
    // The two triggers (the header's title at the top, the select's below), then the items.
    assert!(
        t.len() >= 2 + 3 + 3,
        "both triggers and both lists' items: {}",
        t.len()
    );
}

/// **A list left open in the page when a dialog opens:** its trigger is out of reach, as today: the dialog has no control here, so
/// nothing is a target. **This reads the targets, which are read through a cover, so it cannot see a ring left beneath the dim** (it
/// passed on the tip with that defect); `a_modal_over_an_open_list_leaves_no_ring_beneath_the_dim` reads the frame and is the test of
/// that. This one stays for the reach of the keys and Tab: it says what a reader cannot get to.
#[test]
fn a_page_list_left_open_under_a_dialog_is_out_of_reach() {
    let mut app = App::new(Place::Page, false)
        .with_header(Kind::Ignore)
        .menu_open(0);
    app.dialog_up = true;
    let mut run = Run::new(app);
    assert_eq!(run.rig().targets().len(), 0, "header menu under a dialog");
    let mut app = App::new(Place::Page, false).open();
    app.dialog_up = true;
    let mut run = Run::new(app);
    assert_eq!(run.rig().targets().len(), 0, "select under a dialog");
}

/// **Only the trigger of a list that is open stays in reach:** a select that is closed, beside an open header menu, is covered with the
/// page.
#[test]
fn a_closed_lists_trigger_is_covered_with_the_page() {
    let mut run = Run::new(
        App::new(Place::Page, false)
            .with_header(Kind::Ignore)
            .menu_open(0),
    );
    // The header's title, the menu's three items: not the page's control, not the closed select's trigger.
    assert_eq!(run.rig().targets().len(), 4);
}

/// **After a click on the trigger that opened the list, Tab goes to the first item** (the handoff's line: the press leaves the Tab start on
/// the trigger, which is a stop again, so the first Tab is the first item and the second the next). Nothing is focused after the click.
#[test]
fn after_a_click_on_the_trigger_that_opened_the_list_tab_goes_to_the_first_item() {
    for which in ALL {
        for wired in [false, true] {
            let name = format!("{which:?}, wired {wired}");
            let mut run = Run::new(which.app(wired));
            let at = run.rig().targets()[which.trigger_index()].bounds.center();
            assert_eq!(
                run.click(at),
                vec![which.open_message_for_click()],
                "{name}"
            );
            assert!(which.is_open(&run.app), "{name}: premise, open");
            assert_eq!(
                run.rig().focused(),
                Vec::<usize>::new(),
                "{name}: a click focuses nothing"
            );
            run.rig().tab(false);
            assert_eq!(
                run.rig().focused(),
                vec![1],
                "{name}: first Tab, the first item"
            );
            run.rig().tab(false);
            assert_eq!(
                run.rig().focused(),
                vec![2],
                "{name}: second Tab, the second item"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Round 3: a modal that opens over an open list lets go of the trigger's focus (RFC-164 F-6, the architect's defect).
//
// `focused()` and `targets()` are read **through** a cover, so they cannot see the ring of a control the cover left focused. These
// read the frame: the pixels beneath the dim, against a scene where nothing ever had focus.
// ---------------------------------------------------------------------------

mod dim {
    use super::*;
    use iced_runtime::core::Event;

    #[derive(Clone, Copy, Debug, PartialEq)]
    pub enum Over {
        Dialog,
        Sheet,
    }

    /// A header (with a File menu, or none) and a page (with a select, or none); the trigger is target 0 either way. `over` is the
    /// modal the application has put over it.
    pub fn view(
        header: bool,
        open: bool,
        wired: bool,
        over: Option<Over>,
    ) -> Element<'static, Msg> {
        let menus = if header {
            vec![menu(0, "File")]
        } else {
            vec![]
        };
        let header_bar = snora::widget::app_header(
            "App",
            menus,
            &ON_MENU,
            (open && header).then_some(&0u8),
            None,
            LTR,
        );
        let mut page = iced::widget::column![];
        if !header {
            page = page.push(
                snora::select(["Apple", "Banana"], Some(&"Apple"), Msg::Fruit, LTR)
                    .opened(open)
                    .on_open_change(Msg::ListOpen),
            );
        }
        page = page.push(snora::control(text("page"), LTR).on_press(Msg::Page));
        let mut layout = AppLayout::new(page.into()).header(header_bar);
        if wired {
            layout = layout.on_close_menus(Msg::CloseMenus);
        }
        let card = || -> Element<'static, Msg> {
            snora::control(text("OK"), LTR).on_press(Msg::Modal).into()
        };
        match over {
            Some(Over::Dialog) => {
                layout = layout
                    .dialog(Dialog::new(card()))
                    .on_close_modals(Msg::Modal)
            }
            Some(Over::Sheet) => {
                layout = layout.sheet(Sheet::new(card())).on_close_modals(Msg::Modal)
            }
            None => {}
        }
        snora::render(layout)
    }

    fn enter_up() -> Event {
        Event::Keyboard(keyboard::Event::KeyReleased {
            key: keyboard::Key::Named(Named::Enter),
            modified_key: keyboard::Key::Named(Named::Enter),
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Enter),
            location: keyboard::Location::Standard,
            modifiers: Modifiers::empty(),
        })
    }

    /// The list opened by Enter on its trigger, and Enter released: the state of a reader with the keyboard.
    pub fn opened(header: bool, wired: bool) -> Rig<Msg> {
        let mut rig = Rig::new(view(header, false, wired, None));
        rig.focus_at(0);
        rig.enter();
        let mut rig = rig.rebuilt(view(header, true, wired, None));
        rig.batch(&[enter_up()]);
        rig.redraw();
        rig.messages.clear();
        rig
    }

    /// Pixels that differ between two frames.
    pub fn differ(a: &[u8], b: &[u8]) -> usize {
        assert_eq!(a.len(), b.len(), "the frames are the same size");
        a.chunks(4).zip(b.chunks(4)).filter(|(x, y)| x != y).count()
    }

    /// The scene the pixels are measured against: the same view, built from nothing, where no control ever had focus.
    pub fn clean(header: bool, list_open: bool, wired: bool, over: Option<Over>) -> Rig<Msg> {
        Rig::new(view(header, list_open, wired, over))
    }
}

/// **A modal that opens over an open list leaves nothing of the trigger's focus drawn beneath the dim,** and the pointer's and the keys'
/// rules are the modal's: for a header menu and a select, with and without `on_close_menus`, with the list closed by the application as
/// the modal opens and with it left open, under a dialog and under a sheet, before and after Tab in the modal. Premise first: before the
/// modal the ring *is* drawn on the trigger (F-6), so the measure can see a ring.
#[test]
fn a_modal_over_an_open_list_leaves_no_ring_beneath_the_dim() {
    for header in [true, false] {
        for wired in [false, true] {
            for over in [dim::Over::Dialog, dim::Over::Sheet] {
                for list_stays in [false, true] {
                    let name = format!(
                        "{} wired {wired} {over:?}, list {}",
                        if header { "header menu" } else { "select" },
                        if list_stays {
                            "left open"
                        } else {
                            "closed with it"
                        }
                    );
                    // The premise: the open list, trigger focused, draws a ring that a never-focused scene does not.
                    let mut rig = dim::opened(header, wired);
                    let mut never = dim::clean(header, true, wired, None);
                    assert!(
                        dim::differ(&rig.frame(), &never.frame()) > 0,
                        "{name}: premise, the trigger's ring is drawn under its open list"
                    );
                    // The modal comes.
                    let mut rig = rig.rebuilt(dim::view(header, list_stays, wired, Some(over)));
                    let mut never = dim::clean(header, list_stays, wired, Some(over));
                    assert_eq!(
                        dim::differ(&rig.frame(), &never.frame()),
                        0,
                        "{name}: pixels beneath the dim differ from a page where nothing had focus"
                    );
                    // Tab goes into the modal: still one focus ring in the window, the modal's.
                    rig.tab(false);
                    never.tab(false);
                    assert_eq!(
                        dim::differ(&rig.frame(), &never.frame()),
                        0,
                        "{name}: after Tab in the modal, a second ring is drawn beneath the dim"
                    );
                    // Enter is the modal's: nothing of the page or the list is pressed.
                    rig.messages.clear();
                    rig.enter();
                    assert_eq!(rig.messages, vec![Msg::Modal], "{name}: Enter after Tab");
                }
            }
        }
    }
}

/// **The modal closes and the list is still open: the trigger has its focus and its ring back.** The trigger lets go when the modal
/// comes (above) and takes focus again when the modal goes, since the list's cover is back: the frame is the one from before the modal
/// came, pixel for pixel, and Tab from there goes on to the list's first item. Premise first: that frame has a ring that a scene where
/// nothing was ever focused has not, so the comparison can see one. Where focus was **not** on the trigger when the modal came, nothing
/// is given back.
#[test]
fn when_the_modal_closes_with_the_list_still_open_the_trigger_has_its_focus_and_ring_back() {
    for header in [true, false] {
        for wired in [false, true] {
            for over in [dim::Over::Dialog, dim::Over::Sheet] {
                let name = format!(
                    "{} wired {wired} {over:?}",
                    if header { "header menu" } else { "select" }
                );
                let up = |header, wired, over| {
                    dim::opened(header, wired).rebuilt(dim::view(header, true, wired, Some(over)))
                };
                // The frame before the modal came, and the premise that it shows a ring.
                let mut before = dim::opened(header, wired);
                let shown = before.frame();
                let mut never = dim::clean(header, true, wired, None);
                assert!(
                    dim::differ(&shown, &never.frame()) > 0,
                    "{name}: premise, the trigger's ring is drawn under its open list"
                );
                // The modal closes; the list is still open.
                let mut rig = up(header, wired, over).rebuilt(dim::view(header, true, wired, None));
                rig.redraw();
                assert_eq!(
                    rig.focused(),
                    vec![0],
                    "{name}: the trigger has its focus back when the modal closes"
                );
                assert_eq!(
                    dim::differ(&rig.frame(), &shown),
                    0,
                    "{name}: the frame is not the one from before the modal came"
                );
                // Tab goes on to the list's first item (the trigger is where it starts).
                rig.tab(false);
                assert_ne!(rig.focused(), vec![0], "{name}: Tab leaves the trigger");
                // The list closes after the modal: focus is on the trigger.
                let mut rig = up(header, wired, over)
                    .rebuilt(dim::view(header, true, wired, None))
                    .rebuilt(dim::view(header, false, wired, None));
                assert_eq!(
                    rig.focused(),
                    vec![0],
                    "{name}: focus is on the trigger when the list closes"
                );
            }
        }
    }
}

/// **A modal that comes while focus is not on the trigger gives nothing back:** a page control that had focus when the list opened is
/// parked, and the modal's closing does not hand focus to the trigger.
#[test]
fn when_the_modal_closes_focus_is_not_given_to_a_trigger_that_did_not_hold_it() {
    for wired in [false, true] {
        let mut rig = Rig::new(dim::view(true, false, wired, None));
        // Focus is on the page control (target 1), and the list opens beneath it.
        rig.focus_at(1);
        let rig = rig.rebuilt(dim::view(true, true, wired, None));
        let mut rig = rig
            .rebuilt(dim::view(true, true, wired, Some(dim::Over::Dialog)))
            .rebuilt(dim::view(true, true, wired, None));
        rig.redraw();
        assert_eq!(
            rig.focused(),
            Vec::<usize>::new(),
            "wired {wired}: the trigger took focus it never had"
        );
    }
}

/// **After Enter is released, the open list's trigger looks as it does with focus alone:** 0 px against a fresh focus on the same target (the
/// second ring in Unit 2's pictures was Enter not yet released). The release is offered through the cover.
#[test]
fn after_enter_is_released_the_open_triggers_look_is_the_focused_look() {
    for header in [true, false] {
        for wired in [false, true] {
            let name = format!(
                "{} wired {wired}",
                if header { "header menu" } else { "select" }
            );
            let mut rig = dim::opened(header, wired);
            let released = rig.frame();
            rig.focus_at(usize::MAX);
            rig.focus_at(0);
            rig.redraw();
            assert_eq!(
                dim::differ(&released, &rig.frame()),
                0,
                "{name}: the pressed look stayed after Enter was released"
            );
        }
    }
}
