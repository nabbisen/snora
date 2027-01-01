//! **snora answers Tab and Shift+Tab** (RFC-161): `render` and `design::render` move focus when the key was pressed and nothing else
//! took it, and `snora::keyboard::answer_tab` does the same for a window that holds more than `render`.
//!
//! # How "the same as before" is read
//!
//! Each scene is built twice from one function. One interface is driven by **the operation `traverse` has always run**
//! (`snora_interaction::sequential_focus`, run over the whole interface as the window loop runs it: the root, then the overlay, which is
//! where an open menu's items and a select's list are); the other by the key press alone. After every press the focus targets that hold
//! focus are compared, in `UserInterface::operate`'s order. The oracle is the operation and not `traverse` itself, which is deprecated
//! and goes: the one test that calls `traverse` is `an_application_that_still_calls_traverse_moves_once_per_press`.
//!
//! # What each test shows
//!
//! * `tab_by_key_goes_through_menus_lists_and_covers_as_the_task_does`: the header's menu, a context menu, a select's list, a dialog, a
//!   sheet and toasts, forward and back.
//! * `a_window_that_holds_more_than_render_is_answered_once_it_is_wrapped`: the five windows of the amendment, with `answer_tab`.
//! * `without_the_wrapper_each_window_keeps_the_limit_it_had`: the same five without it, the known limit.
//! * what a press is (Ctrl, Alt, logo; a held key; the next frame), the applications that exist (`keyboard::listen()`, `listen_with`),
//!   a widget that takes Tab, a `render` inside a `render`, and two windows.
//!
//! The renderer follows `ICED_TEST_BACKEND` (default tiny-skia); wgpu needs `--test-threads=1`.
#![cfg(feature = "widgets")]
#![allow(deprecated)] // `on_close_menus` is deprecated (RFC-165); this file holds what it still does until it is removed
mod common;

use common::removal::{Rig, key_event};
use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use iced::widget::{column, container, stack, text, text_editor, text_input};
use iced::{Element, Length};
use iced_runtime::core::event::Status;
use iced_runtime::core::widget::{Id, operation::focusable};
use snora::{
    AppLayout, Dialog, LayoutDirection, Menu, MenuAction, MenuItem, Sheet, Toast, ToastIntent,
};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Menu(MenuAction<u8, u8>),
    Close,
    Page,
    Typed(String),
    Dismiss(u64),
    Open(bool),
    Pick(&'static str),
    Edited,
}
static ON_MENU: fn(MenuAction<u8, u8>) -> Msg = Msg::Menu;
const LTR: LayoutDirection = LayoutDirection::Ltr;

fn menu(items: u8) -> Menu<u8, u8> {
    Menu {
        id: 0,
        label: "File".into(),
        icon: None,
        items: (0..items)
            .map(|i| MenuItem {
                menu_id: 0,
                id: i,
                label: format!("Item {i}"),
                icon: None,
            })
            .collect(),
    }
}

fn button(words: &str) -> Element<'static, Msg> {
    snora::control(text(words.to_owned()), LTR)
        .on_press(Msg::Page)
        .into()
}

/// Three focus targets: a control, an input and a control.
fn page() -> Element<'static, Msg> {
    column![
        button("page"),
        text_input("field", "").on_input(Msg::Typed),
        button("page 2"),
    ]
    .into()
}

fn toast() -> Vec<Toast<Msg>> {
    vec![Toast::new(7, ToastIntent::Info, "T", "b", Msg::Dismiss(7))]
}

fn header() -> Element<'static, Msg> {
    snora::widget::app_header("App", vec![menu(3)], &ON_MENU, Some(&0u8), None, LTR)
}

type Scene = fn() -> Element<'static, Msg>;

fn dropdown(close: bool, toasts: bool) -> Element<'static, Msg> {
    let mut l = AppLayout::new(page()).header(header());
    if close {
        l = l.on_close_menus(Msg::Close);
    }
    if toasts {
        l = l.toasts(toast());
    }
    snora::render(l)
}

fn context(close: bool, toasts: bool) -> Element<'static, Msg> {
    // A menu in a slot always has its message (RFC-165): `close` does nothing here.
    let _ = close;
    let mut l = AppLayout::new(page()).context_menu(
        snora::widget::render_menu(menu(3), &ON_MENU, true, LTR),
        Msg::Close,
    );
    if toasts {
        l = l.toasts(toast());
    }
    snora::render(l)
}

fn select(open: bool, close: bool, toasts: bool) -> Element<'static, Msg> {
    let body = column![
        button("above"),
        snora::select(
            ["Apple", "Banana", "Cherry"],
            Some(&"Apple"),
            Msg::Pick,
            LTR
        )
        .opened(open)
        .on_open_change(Msg::Open),
        button("below"),
        text_input("field", "").on_input(Msg::Typed),
    ];
    let mut l = AppLayout::new(body.into());
    if close {
        l = l.on_close_menus(Msg::Close);
    }
    if toasts {
        l = l.toasts(toast());
    }
    snora::render(l)
}

fn dialog(toasts: bool) -> Element<'static, Msg> {
    let mut l = AppLayout::new(page()).dialog(
        Dialog::new(column![button("OK"), button("Cancel")].into()),
        snora::Closes::FromInside,
    );
    if toasts {
        l = l.toasts(toast());
    }
    snora::render(l)
}

fn sheet(toasts: bool) -> Element<'static, Msg> {
    let mut l = AppLayout::new(page()).sheet(
        Sheet::new(column![button("Sheet OK"), button("Sheet Cancel")].into()),
        snora::Closes::FromInside,
    );
    if toasts {
        l = l.toasts(toast());
    }
    snora::render(l)
}

fn scenes() -> Vec<(&'static str, Scene)> {
    vec![
        ("header dropdown, close message", || dropdown(true, false)),
        ("header dropdown, no close message", || {
            dropdown(false, false)
        }),
        ("header dropdown + toast, close message", || {
            dropdown(true, true)
        }),
        ("context menu, close message", || context(true, false)),
        ("context menu, no close message", || context(false, false)),
        ("select list open, no close message", || {
            select(true, false, false)
        }),
        ("select list open, close message", || {
            select(true, true, false)
        }),
        ("select list open + toast", || select(true, false, true)),
        ("select closed (control)", || select(false, false, false)),
        ("dialog", || dialog(false)),
        ("dialog + toast", || dialog(true)),
        ("sheet", || sheet(false)),
        ("sheet + toast", || sheet(true)),
    ]
}

const TAB: Key = Key::Named(Named::Tab);

fn mods(shift: bool) -> Modifiers {
    if shift {
        Modifiers::SHIFT
    } else {
        Modifiers::empty()
    }
}

/// **The oracle:** the move `traverse` has always made, as an operation run over the whole interface (the root, then the overlay).
fn by_operation(rig: &mut Rig<Msg>, shift: bool) {
    rig.run(Box::new(snora_interaction::sequential_focus::<()>(!shift)));
}

/// The press.
fn by_key(rig: &mut Rig<Msg>, shift: bool) -> Status {
    rig.press(TAB, mods(shift))
}

/// What one scene came to, pressed by the operation on one rig and by the key on another: `(identical at every press, the most stops
/// one press of the key moved, how many presses, what the key's presses came to)`.
struct Compared {
    targets: usize,
    presses: usize,
    first_difference: Option<String>,
    most_stops: usize,
    /// The first press that moved focus other than **one stop around the circle** in the direction pressed (RFC-163: a wrap is one
    /// stop, a press answered twice is two, and a press that moved nothing among several is none).
    miscounted: Option<String>,
    statuses: std::collections::BTreeSet<String>,
}

fn compare(
    oracle: &dyn Fn() -> Element<'static, Msg>,
    pressed: &dyn Fn() -> Element<'static, Msg>,
) -> Compared {
    let mut by_op = Rig::new(oracle());
    let mut by_k = Rig::new(pressed());
    let targets = by_op.targets().len();
    let mut out = Compared {
        targets,
        presses: 0,
        first_difference: None,
        most_stops: 0,
        miscounted: None,
        statuses: Default::default(),
    };
    for shift in [false, true] {
        for _ in 0..targets + 2 {
            let before = by_k.focused().first().copied();
            by_operation(&mut by_op, shift);
            let status = by_key(&mut by_k, shift);
            out.presses += 1;
            out.statuses.insert(format!("{status:?}"));
            let (a, b) = (by_op.focused(), by_k.focused());
            if a != b && out.first_difference.is_none() {
                out.first_difference = Some(format!(
                    "press {} (shift {shift}): operation {a:?}, key {b:?}",
                    out.presses
                ));
            }
            if let (Some(x), Some(y)) = (before, b.first().copied()) {
                // Stops moved around the circle, in the direction of the press: from the last, one stop forward is the first.
                let moved = if shift {
                    (x + targets - y) % targets
                } else {
                    (y + targets - x) % targets
                };
                out.most_stops = out.most_stops.max(moved);
                if targets > 1 && moved != 1 && out.miscounted.is_none() {
                    out.miscounted = Some(format!(
                        "press {} (shift {shift}): {x} -> {y} is {moved} stops around {targets}",
                        out.presses
                    ));
                }
            }
        }
    }
    out
}

/// **The same stops in the same order, forward and back, by key alone**, through an open header menu, a context menu and a select's
/// list (which are in iced's overlay, where a widget that walked only its content would not reach), and under a dialog and a sheet
/// (the page is covered: Tab goes through the cover, then the toasts). Each is also pressed with the probe able to see a difference:
/// see `plants` in the README.
#[test]
fn tab_by_key_goes_through_menus_lists_and_covers_as_the_task_does() {
    println!(
        "\n| scene | targets | presses | identical | first difference |\n|---|---|---|---|---|"
    );
    let mut all_same = true;
    for (name, scene) in scenes() {
        let c = compare(&scene, &scene);
        println!(
            "| {name} | {} | {} | {} | {} |",
            c.targets,
            c.presses,
            c.first_difference.is_none(),
            c.first_difference.as_deref().unwrap_or("-")
        );
        // A cover leaves its own two buttons and nothing else: two stops is the least that can show an order.
        assert!(c.targets >= 2, "{name}: too few targets to say anything");
        assert!(
            c.statuses.iter().all(|s| s == "Captured"),
            "{name}: a press was not taken: {:?}",
            c.statuses
        );
        all_same &= c.first_difference.is_none();
        assert_eq!(c.miscounted, None, "{name}");
    }
    assert!(all_same, "the key and the operation differ somewhere");
}

// ---------------------------------------------------------------------------------------------
// A window that holds more than `render`
// ---------------------------------------------------------------------------------------------

/// A layer of the application's own, over everything: two controls.
fn own_layer() -> Element<'static, Msg> {
    container(column![button("layer A"), button("layer B")])
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// The five windows of the amendment's table. Each is `(name, how many focus targets it has, the scene)`.
fn five() -> Vec<(&'static str, Scene)> {
    vec![
        ("own layer stacked over render", || {
            stack![snora::render(AppLayout::new(page())), own_layer()].into()
        }),
        ("own controls beside render", || {
            column![
                button("outside above"),
                snora::render(AppLayout::new(page())),
                text_input("outside below", "").on_input(Msg::Typed),
            ]
            .into()
        }),
        ("render with padding around it", || {
            container(snora::render(AppLayout::new(page())))
                .padding(10)
                .into()
        }),
        ("own layer, with a header menu open", || {
            stack![dropdown(true, true), own_layer()].into()
        }),
        ("no render at all", || {
            column![button("one"), button("two")].into()
        }),
    ]
}

/// **With one `answer_tab` around the window's whole view, every control is reached, in `traverse`'s order**, forward and back, and one
/// press moves one stop. (Compare the unwrapped table below.)
#[test]
fn a_window_that_holds_more_than_render_is_answered_once_it_is_wrapped() {
    println!(
        "\n| window | targets | presses | identical to the operation | most stops one press moved |\n|---|---|---|---|---|"
    );
    for (name, scene) in five() {
        let c = compare(&scene, &|| snora::keyboard::answer_tab(scene()));
        println!(
            "| {name} | {} | {} | {} | {} |",
            c.targets,
            c.presses,
            c.first_difference.is_none(),
            c.most_stops
        );
        assert_eq!(c.first_difference, None, "{name}");
        assert_eq!(c.miscounted, None, "{name}");
        assert!(
            c.most_stops <= 1,
            "{name}: a press moved {} stops",
            c.most_stops
        );
        assert!(
            c.statuses.iter().all(|s| s == "Captured"),
            "{name}: {:?}",
            c.statuses
        );
    }
}

/// How many of a scene's focus targets forward presses reach, and what the key's presses came to.
fn reached(
    scene: &dyn Fn() -> Element<'static, Msg>,
) -> (usize, usize, std::collections::BTreeSet<String>) {
    let mut rig = Rig::new(scene());
    let n = rig.targets().len();
    let (mut seen, mut statuses) = (
        std::collections::BTreeSet::new(),
        std::collections::BTreeSet::new(),
    );
    for _ in 0..2 * n {
        statuses.insert(format!("{:?}", by_key(&mut rig, false)));
        seen.extend(rig.focused());
    }
    (seen.len(), n, statuses)
}

/// **The known limit, without the wrapper.** `render` cannot see what the application put beside it or over it, and says so by what it
/// does: where it fills the window it answers for its own tree only (the stacked layer's controls are not reached: **3 of 5**), and
/// where it does not fill the window it leaves the key to the application (the press is `Ignored`, so the application's own routing
/// would run). The numbers are the amendment's table. If one changes, the migration guide's first paragraph changes with it.
#[test]
fn without_the_wrapper_each_window_keeps_the_limit_it_had() {
    let expected: [(&str, usize, usize, &str); 5] = [
        ("own layer stacked over render", 3, 5, "Captured"),
        ("own controls beside render", 0, 5, "Ignored"),
        ("render with padding around it", 0, 3, "Ignored"),
        // RFC-164 F-6: the open menu's title stays in reach, one more target and one more reached (it was 4 of 6).
        ("own layer, with a header menu open", 5, 7, "Captured"),
        ("no render at all", 0, 2, "Ignored"),
    ];
    println!("\n| window | targets | the key reaches | statuses |\n|---|---|---|---|");
    for ((name, scene), (want_name, want_reached, want_n, want_status)) in
        five().into_iter().zip(expected)
    {
        assert_eq!(name, want_name);
        let (got, n, statuses) = reached(&scene);
        println!("| {name} | {n} | {got} | {statuses:?} |");
        assert_eq!((got, n), (want_reached, want_n), "{name}");
        assert_eq!(
            statuses,
            std::collections::BTreeSet::from([want_status.to_owned()]),
            "{name}"
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Tab goes round (RFC-163)
// ---------------------------------------------------------------------------------------------

/// What the key leaves focused, press by press, counted without the operation (which goes round by the same code): from nothing, the
/// `k`th press of Tab is on target `(k - 1) % n` and of Shift+Tab on `(2 * n - k % n) % n`; and from the first, Shift+Tab is the last, and
/// from the last, Tab is the first. **After every press exactly one target has focus,** and every press is taken.
fn goes_round(name: &str, scene: &dyn Fn() -> Element<'static, Msg>) {
    let mut rig = Rig::new(scene());
    let n = rig.targets().len();
    assert!(n >= 1, "{name}: no target to go round");
    for k in 1..=2 * n + 1 {
        assert_eq!(by_key(&mut rig, false), Status::Captured, "{name}: Tab {k}");
        assert_eq!(
            rig.focused(),
            vec![(k - 1) % n],
            "{name}: Tab, press {k} of {n} targets"
        );
    }
    let mut rig = Rig::new(scene());
    for k in 1..=2 * n + 1 {
        assert_eq!(
            by_key(&mut rig, true),
            Status::Captured,
            "{name}: Shift+Tab {k}"
        );
        assert_eq!(
            rig.focused(),
            vec![(2 * n - k % n) % n],
            "{name}: Shift+Tab, press {k} of {n} targets"
        );
    }
    // From the first, Shift+Tab is the last; from the last, Tab is the first.
    let mut rig = Rig::new(scene());
    by_key(&mut rig, false);
    by_key(&mut rig, true);
    assert_eq!(
        rig.focused(),
        vec![n - 1],
        "{name}: Shift+Tab from the first"
    );
    by_key(&mut rig, false);
    assert_eq!(rig.focused(), vec![0], "{name}: Tab from the last");
}

/// **A page, a dialog, a sheet, an open menu, a select's list, and toasts: Tab goes round at both ends, with something focused after
/// every press.** The dialog and the sheet go round within what covers the page (the page is not in it), and the toasts are in the
/// circle (RFC-119). Counted by the target's place, not by the operation.
#[test]
fn tab_goes_round_in_a_page_a_dialog_a_sheet_a_menu_a_list_and_toasts() {
    for (name, scene) in scenes() {
        goes_round(name, &scene);
    }
}

/// **A window in `answer_tab`** goes round too: the five windows of the amendment, wrapped, count their circle by the place of the
/// target, with the layer of the application's own and the controls beside `render` in it.
#[test]
fn a_window_in_answer_tab_goes_round_too() {
    for (name, scene) in five() {
        goes_round(name, &|| snora::keyboard::answer_tab(scene()));
    }
}

/// **One control: Tab and Shift+Tab stay on it,** and every press is taken.
#[test]
fn with_one_control_both_keys_stay_on_it() {
    let one = || snora::render(AppLayout::new(button("only")));
    let mut rig = Rig::new(one());
    assert_eq!(rig.targets().len(), 1, "premise: one target");
    for shift in [false, true, false, true] {
        assert_eq!(by_key(&mut rig, shift), Status::Captured, "shift {shift}");
        assert_eq!(
            rig.focused(),
            vec![0],
            "shift {shift}: it stays on the only control"
        );
    }
    // From a clicked control too.
    let mut rig = Rig::new(one());
    let at = rig.targets()[0].bounds.center();
    rig.click_at(at);
    assert_eq!(by_key(&mut rig, false), Status::Captured);
    assert_eq!(rig.focused(), vec![0], "from the click");
}

/// **No control: the press is still taken and nothing happens** (and nothing panics): no focus, no message.
#[test]
fn with_no_control_the_press_is_taken_and_nothing_moves() {
    let mut rig = Rig::new(snora::render(AppLayout::new(
        text("nothing to focus").into(),
    )));
    assert_eq!(rig.targets().len(), 0, "premise: no target");
    for shift in [false, true] {
        assert_eq!(
            by_key(&mut rig, shift),
            Status::Captured,
            "shift {shift}: taken"
        );
        assert_eq!(
            rig.focused(),
            Vec::<usize>::new(),
            "shift {shift}: nothing focused"
        );
    }
    assert!(rig.messages.is_empty(), "{:?}", rig.messages);
}

/// **A window that is only `render` is not changed by the wrapper:** around it, one press still moves one stop, in the same order
/// (only the outermost answers).
#[test]
fn around_a_window_that_is_only_render_the_wrapper_changes_nothing() {
    for (name, scene) in scenes() {
        let c = compare(&scene, &|| snora::keyboard::answer_tab(scene()));
        assert_eq!(c.first_difference, None, "{name}");
        assert_eq!(c.miscounted, None, "{name}");
        assert!(c.most_stops <= 1, "{name}");
    }
}

// ---------------------------------------------------------------------------------------------
// What a press is
// ---------------------------------------------------------------------------------------------

fn tab_with(modifiers: Modifiers) -> iced_runtime::core::Event {
    key_event(Named::Tab, false, modifiers)
}

/// **Ctrl, Alt and the logo key make it not Tab** (RFC-116 R-2): the press is not taken, focus does not move, and it reaches the
/// application (`Ignored`); with no shortcut route for `Ctrl+Tab`, that is what "reaches the application" is. The premise, in the same
/// rig: the plain Tab beside them is taken and moves.
#[test]
fn tab_with_ctrl_alt_or_logo_is_not_taken() {
    let mut rig = Rig::new(dropdown(false, false));
    println!("\n| press | status | focused after |\n|---|---|---|");
    let mut rows = Vec::new();
    for (name, modifiers) in [
        ("Tab (premise)", Modifiers::empty()),
        ("Ctrl+Tab", Modifiers::CTRL),
        ("Alt+Tab", Modifiers::ALT),
        ("Logo+Tab", Modifiers::LOGO),
        ("Ctrl+Shift+Tab", Modifiers::CTRL | Modifiers::SHIFT),
        ("Alt+Shift+Tab", Modifiers::ALT | Modifiers::SHIFT),
        ("Logo+Shift+Tab", Modifiers::LOGO | Modifiers::SHIFT),
    ] {
        let before = rig.focused();
        let status = rig.batch(&[tab_with(modifiers)])[0];
        let after = rig.focused();
        println!("| {name} | {status:?} | {after:?} |");
        rows.push((name, before, status, after));
    }
    assert_eq!(rows[0].2, Status::Captured, "the plain Tab was not taken");
    assert_ne!(rows[0].1, rows[0].3, "the plain Tab did not move focus");
    for (name, before, status, after) in &rows[1..] {
        assert_eq!(*status, Status::Ignored, "{name} was taken");
        assert_eq!(before, after, "{name} moved focus");
    }
}

/// **A held Tab moves as it did**: each repeat is a press, and moves one stop; the same sequence as the operation, step by step.
#[test]
fn a_held_tab_moves_one_stop_per_repeat() {
    let mut by_op = Rig::new(dropdown(false, false));
    let mut by_k = Rig::new(dropdown(false, false));
    for step in 0..12 {
        by_operation(&mut by_op, false);
        let status = by_k.batch(&[key_event(Named::Tab, step > 0, Modifiers::empty())])[0];
        assert_eq!(status, Status::Captured);
        assert_eq!(by_op.focused(), by_k.focused(), "repeat {step}");
    }
}

/// **It is drawn at once** (RFC-147): the press itself asks for the next frame, so the ring and the scroll into view are made with no
/// other event after it. The probe sees both answers: a key nothing takes asks for none.
#[test]
fn the_press_asks_for_the_next_frame() {
    use iced_runtime::core::window::RedrawRequest;
    let mut rig = Rig::new(dropdown(false, false));
    let ignored = rig.asked(key_event(Named::F5, false, Modifiers::empty()));
    let taken = rig.asked(tab_with(Modifiers::empty()));
    assert!(
        matches!(ignored, RedrawRequest::Wait),
        "the control: a key nobody takes asks for no redraw, got {ignored:?}"
    );
    assert!(
        matches!(taken, RedrawRequest::NextFrame),
        "Tab asked for {taken:?}, not the next frame"
    );
}

/// What a scrollable shows, and where the focused control is drawn in it: an operation that writes into a place the test can read.
#[derive(Default, Clone, Copy)]
struct Where {
    view: Option<iced::Rectangle>,
    offset: f32,
    focused: Option<iced::Rectangle>,
}

struct Look(std::sync::Arc<std::sync::Mutex<Where>>);

impl iced_runtime::core::widget::Operation for Look {
    fn traverse(
        &mut self,
        operate: &mut dyn FnMut(&mut dyn iced_runtime::core::widget::Operation),
    ) {
        operate(self);
    }
    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: iced::Rectangle,
        _content: iced::Rectangle,
        translation: iced::Vector,
        _state: &mut dyn iced_runtime::core::widget::operation::Scrollable,
    ) {
        let mut at = self.0.lock().unwrap();
        at.view = Some(bounds);
        at.offset = translation.y;
    }
    fn focusable(
        &mut self,
        _id: Option<&Id>,
        bounds: iced::Rectangle,
        state: &mut dyn iced_runtime::core::widget::operation::Focusable,
    ) {
        if state.is_focused() {
            self.0.lock().unwrap().focused = Some(bounds);
        }
    }
}

fn looked(rig: &mut Rig<Msg>) -> Where {
    let at = std::sync::Arc::new(std::sync::Mutex::new(Where::default()));
    rig.run(Box::new(Look(at.clone())));
    *at.lock().unwrap()
}

/// **The focused control is scrolled into view by the press's own next frame**, and nothing else is sent in between: forty controls in
/// a scroll area, Tab pressed by the key, and after each press only the redraw the press asked for. The probe sees the other answer:
/// before the first press the last control is not in view, and without a press the offset does not move.
#[test]
fn the_press_brings_the_control_into_view_at_its_own_next_frame() {
    let long = || -> Element<'static, Msg> {
        let items = (0..40)
            .map(|i| button(&format!("item {i}")))
            .collect::<Vec<_>>();
        snora::render(AppLayout::new(
            iced::widget::scrollable(iced::widget::Column::with_children(items))
                .height(Length::Fill)
                .into(),
        ))
    };
    let mut rig = Rig::new(long());
    // The premise: untouched, nothing is scrolled and nothing has focus.
    let start = looked(&mut rig);
    assert_eq!((start.offset, start.focused.is_none()), (0.0, true));
    rig.redraw();
    assert_eq!(
        looked(&mut rig).offset,
        0.0,
        "a frame alone does not scroll"
    );

    let mut scrolled = false;
    for press in 0..40 {
        assert_eq!(by_key(&mut rig, false), Status::Captured);
        rig.redraw(); // the next frame the press asked for, and no other event
        let at = looked(&mut rig);
        let (view, focused) = (
            at.view.expect("a scroll area"),
            at.focused.expect("a focused control"),
        );
        let drawn = iced::Rectangle {
            y: focused.y - at.offset,
            ..focused
        };
        assert!(
            drawn.y >= view.y - 0.5 && drawn.y + drawn.height <= view.y + view.height + 0.5,
            "press {press}: the focused control is at {drawn:?}, outside the view {view:?}"
        );
        scrolled |= at.offset > 0.0;
    }
    assert!(
        scrolled,
        "the list never scrolled: the probe saw nothing to bring into view"
    );
}

// ---------------------------------------------------------------------------------------------
// The applications that exist
// ---------------------------------------------------------------------------------------------

use iced::advanced::subscription::{self, into_recipes};
use iced::futures::StreamExt;

/// What a subscription **really** produces from these events and their statuses: its recipe, run on a stream of `Interaction`s, as
/// iced's runtime runs it (`iced_winit` broadcasts the `status` that `UserInterface::update` returned).
fn heard<T: 'static + Send>(
    sub: iced::Subscription<T>,
    events: Vec<(iced_runtime::core::Event, Status)>,
) -> Vec<T> {
    let recipe = into_recipes(sub).pop().expect("one recipe");
    let window = iced::window::Id::unique();
    let input: subscription::EventStream =
        Box::pin(iced::futures::stream::iter(events.into_iter().map(
            move |(event, status)| subscription::Event::Interaction {
                window,
                event,
                status,
            },
        )));
    iced::futures::executor::block_on(recipe.stream(input).collect())
}

/// The press, the status the interface gave it, and what each kind of listener heard.
fn listened(rig: &mut Rig<Msg>, event: iced_runtime::core::Event) -> (Status, usize, usize) {
    let status = rig.batch(std::slice::from_ref(&event))[0];
    let events = vec![(event, status)];
    let listen = heard(iced::keyboard::listen().map(|_| ()), events.clone()).len();
    // An application that listens to every event, and ignores the status.
    let every = heard(
        iced::event::listen_with(|event, _status, _window| match event {
            iced_runtime::core::Event::Keyboard(_) => Some(()),
            _ => None,
        }),
        events,
    )
    .len();
    (status, listen, every)
}

/// **A listener hears only what nothing took.** `keyboard::listen()` never hears a Tab that was taken, so an application that routes
/// it with its own call no longer runs the call, and focus moves once. The probe sees the positive: a key nobody takes (F5) is heard,
/// and so is `Ctrl+Tab` with no route. An application that listens to every key, status ignored, hears the Tab.
#[test]
fn a_listener_hears_only_what_nothing_took() {
    let mut rig = Rig::new(dropdown(false, false));
    println!(
        "\n| press | status | `keyboard::listen()` heard | `event::listen_with` (status ignored) heard |\n|---|---|---|---|"
    );
    let mut table = Vec::new();
    for (name, event) in [
        ("F5", key_event(Named::F5, false, Modifiers::empty())),
        ("Tab", tab_with(Modifiers::empty())),
        ("Shift+Tab", tab_with(Modifiers::SHIFT)),
        ("Ctrl+Tab (no route)", tab_with(Modifiers::CTRL)),
    ] {
        let (status, listen, every) = listened(&mut rig, event);
        println!("| {name} | {status:?} | {listen} | {every} |");
        table.push((name, status, listen, every));
    }
    assert_eq!(table[0].2, 1, "the probe cannot see a key that is heard");
    assert_eq!((table[1].2, table[1].3), (0, 1), "Tab");
    assert_eq!((table[2].2, table[2].3), (0, 1), "Shift+Tab");
    assert_eq!(
        (table[3].2, table[3].3),
        (1, 1),
        "Ctrl+Tab reaches the application"
    );
}

/// **The one test of the deprecated `traverse`, kept until it goes.** An application that still routes Tab with it (`keyboard::listen()`
/// into `update`, which asks `traverse`): one press, and focus moves **once**. The same application on `listen_with` that ignores the
/// status moves **twice**, which the migration guide says. The routing is the real one: what the listener heard decides whether
/// `update` runs `traverse`, and its task is taken apart and run on the interface.
#[test]
#[allow(deprecated)]
fn an_application_that_still_calls_traverse_moves_once_per_press() {
    for (name, ignoring_status) in [
        ("keyboard::listen()", false),
        ("event::listen_with, status ignored", true),
    ] {
        let mut rig = Rig::new(select(false, false, false));
        let before = rig.focused();
        let event = tab_with(Modifiers::empty());
        let status = rig.batch(std::slice::from_ref(&event))[0];
        let events = vec![(event, status)];
        let routed = if ignoring_status {
            heard(
                iced::event::listen_with(|event, _s, _w| match event {
                    iced_runtime::core::Event::Keyboard(_) => Some(()),
                    _ => None,
                }),
                events,
            )
            .len()
        } else {
            heard(iced::keyboard::listen().map(|_| ()), events).len()
        };
        for _ in 0..routed {
            let task =
                snora::keyboard::traverse::<Msg>(TAB, Modifiers::empty()).expect("Tab is claimed");
            let _ = rig.task(task);
        }
        let after = rig.focused();
        let moved = after.first().map_or(0, |a| a + 1) - before.first().map_or(0, |b| b + 1);
        println!(
            "{name}: listener heard {routed}, focus {before:?} -> {after:?} ({moved} stop(s))"
        );
        assert_eq!(moved, if ignoring_status { 2 } else { 1 }, "{name}");
    }
}

/// **The widget that takes Tab keeps it.** A `text_editor` with its own binding for Tab inserts a tab and focus stays; one without
/// lets focus move on and types nothing. iced's `text_input` and snora's: Tab moves on and types nothing.
#[test]
fn a_widget_that_takes_tab_keeps_it() {
    fn page_with(field: Element<'static, Msg>) -> Element<'static, Msg> {
        snora::render(AppLayout::new(
            column![button("before"), field, button("after")].into(),
        ))
    }
    let editor = |bind: bool| -> Element<'static, Msg> {
        let content: &'static text_editor::Content =
            Box::leak(Box::new(text_editor::Content::new()));
        let mut e = text_editor(content).id("field").on_action(|_| Msg::Edited);
        if bind {
            e = e.key_binding(|press| {
                if press.key == TAB {
                    Some(text_editor::Binding::Insert('\t'))
                } else {
                    text_editor::Binding::from_key_press(press)
                }
            });
        }
        page_with(e.into())
    };
    let input = || -> Element<'static, Msg> {
        page_with(text_input("x", "").id("field").on_input(Msg::Typed).into())
    };
    let snora_input = || -> Element<'static, Msg> {
        page_with(
            snora::text_input("x", LTR)
                .id(Id::new("field"))
                .on_input(Msg::Typed)
                .into(),
        )
    };
    println!("\n| field | Tab status | published | focused before -> after |\n|---|---|---|---|");
    let mut rows = Vec::new();
    for (name, scene) in [
        (
            "text_editor, Tab bound",
            Box::new(move || editor(true)) as Box<dyn Fn() -> Element<'static, Msg>>,
        ),
        ("text_editor, no binding", Box::new(move || editor(false))),
        ("iced text_input", Box::new(input)),
        ("snora text_input", Box::new(snora_input)),
    ] {
        let mut rig = Rig::new(scene());
        rig.run(Box::new(focusable::focus::<()>(Id::new("field"))));
        let before = rig.focused();
        let status = by_key(&mut rig, false);
        let (published, after) = (std::mem::take(&mut rig.messages), rig.focused());
        println!("| {name} | {status:?} | {published:?} | {before:?} -> {after:?} |");
        rows.push((name, before, status, published, after));
    }
    assert_eq!(rows[0].1, vec![1], "the premise: the editor holds focus");
    assert_eq!(
        (rows[0].2, rows[0].3.as_slice(), rows[0].4.as_slice()),
        (Status::Captured, &[Msg::Edited][..], &[1][..]),
        "bound: the editor took it, inserted, and kept focus"
    );
    for (row, what) in [
        (1, "text_editor without a binding"),
        (2, "iced text_input"),
        (3, "snora text_input"),
    ] {
        assert_eq!(
            (rows[row].3.as_slice(), rows[row].4.as_slice()),
            (&[][..], &[2][..]),
            "{what}: focus moves on and nothing is typed"
        );
    }
}

/// **A `render` inside a `render`, and `responsive_render`**: focus moves once per press, in `traverse`'s order. The inner one fills the
/// window in the second scene (the outer adds only a toast, a layer of the outer stack), so only the rule "the outermost answers" keeps
/// the toast reachable.
#[test]
fn a_render_inside_a_render_and_a_responsive_render() {
    let inner = || {
        snora::render(AppLayout::new(page()).header(snora::widget::app_header(
            "Inner",
            vec![menu(2)],
            &ON_MENU,
            Some(&0u8),
            None,
            LTR,
        )))
    };
    let nested = move || -> Element<'static, Msg> {
        snora::render(AppLayout::new(inner()).footer(button("outer footer")))
    };
    let nested_filling =
        move || -> Element<'static, Msg> { snora::render(AppLayout::new(inner()).toasts(toast())) };
    let responsive = || -> Element<'static, Msg> {
        snora::responsive_render(|_width| {
            AppLayout::new(page()).header(snora::widget::app_header(
                "R",
                vec![menu(2)],
                &ON_MENU,
                Some(&0u8),
                None,
                LTR,
            ))
        })
    };
    for (name, scene) in [
        (
            "render in render (outer has a footer)",
            &nested as &dyn Fn() -> Element<'static, Msg>,
        ),
        (
            "render in render (inner fills the window, outer has a toast)",
            &nested_filling,
        ),
        ("responsive_render", &responsive),
    ] {
        let c = compare(scene, scene);
        assert_eq!(c.first_difference, None, "{name}");
        assert_eq!(c.miscounted, None, "{name}");
        assert!(
            c.most_stops <= 1,
            "{name}: one press moved {} stops",
            c.most_stops
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Two windows
// ---------------------------------------------------------------------------------------------

mod two_windows {
    use super::{AppLayout, Id, LTR, Modifiers, Msg, tab_with};
    use iced::widget::{column, text};
    use iced::{Font, Pixels, Size, Theme};
    use iced_runtime::core::clipboard;
    use iced_runtime::core::renderer::Headless;
    use iced_runtime::core::widget::Operation;
    use iced_runtime::core::widget::operation::{self, Outcome};
    use iced_runtime::user_interface::{self, UserInterface};

    /// One window's interface, as the window loop keeps it.
    struct Window {
        ui: UserInterface<'static, Msg, Theme, iced::Renderer>,
        messages: Vec<Msg>,
    }

    fn window(tag: &'static str, renderer: &mut iced::Renderer) -> Window {
        let page = column![
            snora::control(text(format!("{tag}0")), LTR).on_press(Msg::Page),
            snora::control(text(format!("{tag}1")), LTR).on_press(Msg::Page),
            snora::control(text(format!("{tag}2")), LTR).on_press(Msg::Page),
        ];
        let ui = UserInterface::build(
            snora::render(AppLayout::new(page.into())),
            Size::new(600.0, 400.0),
            user_interface::Cache::default(),
            renderer,
        );
        Window {
            ui,
            messages: Vec::new(),
        }
    }

    /// `Action::Widget` as `iced_winit` runs it: one operation, every window in turn, then its chain.
    fn run_everywhere(
        windows: &mut [&mut Window],
        renderer: &iced::Renderer,
        op: Box<dyn Operation<()>>,
    ) {
        let mut current = Some(op);
        while let Some(mut op) = current.take() {
            for w in windows.iter_mut() {
                w.ui.operate(renderer, &mut operation::black_box(op.as_mut()));
            }
            if let Outcome::Chain(next) = op.finish() {
                current = Some(next);
            }
        }
    }

    fn focused(w: &mut Window, renderer: &iced::Renderer) -> Vec<usize> {
        struct Flags(Vec<bool>);
        impl Operation for Flags {
            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
                operate(self);
            }
            fn focusable(
                &mut self,
                _id: Option<&Id>,
                _b: iced::Rectangle,
                s: &mut dyn operation::Focusable,
            ) {
                self.0.push(s.is_focused());
            }
        }
        let mut flags = Flags(Vec::new());
        w.ui.operate(renderer, &mut flags);
        flags
            .0
            .iter()
            .enumerate()
            .filter(|(_, f)| **f)
            .map(|(i, _)| i)
            .collect()
    }

    /// Focus target `at` of one window, and nothing else of it (the application's `focus(id)`, aimed at one window).
    fn focus_in(w: &mut Window, renderer: &iced::Renderer, at: usize) {
        struct At(usize, usize);
        impl Operation for At {
            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
                operate(self);
            }
            fn focusable(
                &mut self,
                _id: Option<&Id>,
                _b: iced::Rectangle,
                s: &mut dyn operation::Focusable,
            ) {
                if self.1 == self.0 {
                    s.focus()
                } else {
                    s.unfocus()
                }
                self.1 += 1;
            }
        }
        w.ui.operate(renderer, &mut At(at, 0));
    }

    /// **A press moves focus in the window it was pressed in, and in no other.** Focus is on A1 and on B0, and Tab is pressed in
    /// window B. *Before*, the application's task ran over **both** windows as one list, in the order the runtime holds them (a hash
    /// map's), and moved from the first focused control it found, in whichever window that was: the same press moved window A or
    /// window B. *Now* the key reaches B's interface only. The first two rows are the old way, to show that the probe can see the
    /// difference.
    #[test]
    fn a_press_moves_one_window() {
        let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
            Font::DEFAULT,
            Pixels(16.0),
            Some("tiny-skia"),
        ))
        .expect("a tiny-skia renderer needs no GPU");
        let mut rows = Vec::new();
        for (path, order) in [
            ("task (before)", "A then B"),
            ("task (before)", "B then A"),
            ("key (now)", "A then B"),
        ] {
            let mut a = window("a", &mut renderer);
            let mut b = window("b", &mut renderer);
            focus_in(&mut a, &renderer, 1);
            focus_in(&mut b, &renderer, 0);
            assert_eq!(
                (focused(&mut a, &renderer), focused(&mut b, &renderer)),
                (vec![1], vec![0]),
                "the premise"
            );
            if path.starts_with("task") {
                let op: Box<dyn Operation<()>> =
                    Box::new(snora_interaction::sequential_focus::<()>(true));
                if order == "A then B" {
                    run_everywhere(&mut [&mut a, &mut b], &renderer, op);
                } else {
                    run_everywhere(&mut [&mut b, &mut a], &renderer, op);
                }
            } else {
                let _ = b.ui.update(
                    &[tab_with(Modifiers::empty())],
                    iced::mouse::Cursor::Unavailable,
                    &mut renderer,
                    &mut clipboard::Null,
                    &mut b.messages,
                );
            }
            let (fa, fb) = (focused(&mut a, &renderer), focused(&mut b, &renderer));
            println!("| {path} | {order} | {fa:?} | {fb:?} |");
            rows.push((fa, fb));
        }
        assert_eq!(rows[2], (vec![1], vec![1]), "key: A untouched, B moved");
        assert_ne!(
            rows[0], rows[1],
            "before, the result depended on the order the windows are held in"
        );
    }
}
