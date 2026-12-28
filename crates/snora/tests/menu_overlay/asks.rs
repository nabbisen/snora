//! RFC-164: **an open list asks its application to be closed**, with nothing to wire. A press outside it and Escape publish the
//! list's own message (a select's `on_open_change(false)`) where the application set none; where it set one, that is published and
//! nothing else changes.
//!
//! The scenes are run as the runtime runs them: the events go in, every message goes to the application's `update`, and the view is
//! built again (`Run::settle`). Each table row is one input on a fresh scene.

use iced::keyboard::Modifiers;
use iced::keyboard::key::Named;
use iced::widget::{column, text};
use iced::{Element, Point};
use iced_runtime::core::event::Status;
use iced_runtime::core::{Event, mouse, touch};
use snora::{AppLayout, Dialog, Sheet, Toast, ToastIntent};

use crate::common::removal::{Rig, key_event};

const LTR: snora::LayoutDirection = snora::LayoutDirection::Ltr;

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Page,
    Toast,
    ListOpen(bool),
    /// The second select's.
    List2Open(bool),
    Fruit(&'static str),
    CloseMenus,
    Modal,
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
        }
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
        match msg {
            Msg::ListOpen(false) if self.ignores_ask => {}
            Msg::ListOpen(open) => self.list_open = *open,
            Msg::List2Open(false) if self.ignores_ask2 => {}
            Msg::List2Open(open) => self.list2_open = *open,
            Msg::Fruit(_) => self.list_open = false,
            Msg::CloseMenus => self.list_open = false,
            Msg::Modal => self.modal_up = false,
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
        let mut page = column![snora::control(text("page"), LTR).on_press(Msg::Page)];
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
        if self.wired {
            layout = layout.on_close_menus(Msg::CloseMenus);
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
