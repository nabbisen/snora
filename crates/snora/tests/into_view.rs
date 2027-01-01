//! **Focus that moves without the pointer is scrolled into view** (RFC-147). No test here calls or
//! chains anything for it: the page is `snora::render`'s, and focus is moved by Tab, by iced's own
//! focus operations, by a removal, by a cover closing and by a menu's arrows.
//!
//! The renderer follows `ICED_TEST_BACKEND` (default tiny-skia). A wgpu run must
//! use `--test-threads=1`.
#![cfg(all(feature = "widgets", feature = "design"))]
#![allow(deprecated)] // `on_close_menus` is deprecated (RFC-165); this file holds what it still does until it is removed
mod common;

use std::sync::{Arc, Mutex};

use common::removal::Rig;
use iced::keyboard::key::Named;
use iced::widget::scrollable::{Anchor, Direction, Scrollbar};
use iced::widget::{
    column, container, keyed_column, row, scrollable, space, text, text_editor, text_input,
};
use iced::{Element, Length, Point, Rectangle, Vector};
use iced_runtime::core::widget::operation::{Focusable, Scrollable, focusable, scrollable as ops};
use iced_runtime::core::widget::{Id, Operation};
use iced_runtime::core::window::RedrawRequest;
use snora::design::Tokens;
use snora::{AppLayout, Dialog, LayoutDirection, Menu, MenuAction, MenuItem, Sheet};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Press(u32),
    Remove(u32),
    Typed(String),
    Edit,
    Scrolled,
    Menu(MenuAction<u8, u8>),
    Close,
}
static ON_MENU: fn(MenuAction<u8, u8>) -> Msg = Msg::Menu;

/// How far snora's own ring reaches past a control, unstyled and in the light preset.
const RING: f32 = 4.0;
const WINDOW_HEIGHT: f32 = 600.0;
const MIDDLE: Point = Point::new(400.0, 300.0);

// ---- reading where things are -------------------------------------------------------------------

#[derive(Debug, Clone)]
struct Seen {
    /// Where the focused target is drawn.
    drawn: Rectangle,
    /// Where each scrollable around it is drawn, outermost first.
    views: Vec<Rectangle>,
    /// Its place among the focus targets.
    index: usize,
    /// Where its widget state is.
    address: usize,
}

impl Seen {
    /// Whether the control, grown by `reach`, is inside every viewport around it.
    fn in_view(&self, reach: f32) -> bool {
        let wanted = self.drawn.expand(reach);
        self.views.iter().all(|view| {
            let view = view.expand(0.01);
            wanted.x >= view.x
                && wanted.y >= view.y
                && wanted.x + wanted.width <= view.x + view.width
                && wanted.y + wanted.height <= view.y + view.height
        })
    }
}

#[derive(Default)]
struct Look {
    /// The scrollables around what is being walked: bounds as laid out, and translation.
    around: Vec<(Rectangle, Vector)>,
    entering: Option<(Rectangle, Vector)>,
    targets: usize,
    focused: Option<Seen>,
    /// Every scrollable's translation, in walk order.
    offsets: Vec<Vector>,
}

struct Looking(Arc<Mutex<Look>>);

impl Operation for Looking {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        let entered = self.0.lock().unwrap().entering.take();
        if let Some(area) = entered {
            self.0.lock().unwrap().around.push(area);
        }
        operate(self);
        if entered.is_some() {
            self.0.lock().unwrap().around.pop();
        }
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        _content: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        let mut look = self.0.lock().unwrap();
        look.entering = Some((bounds, translation));
        look.offsets.push(translation);
    }

    fn focusable(&mut self, _id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        let mut look = self.0.lock().unwrap();
        if state.is_focused() && look.focused.is_none() {
            let mut moved = Vector::ZERO;
            let mut views = Vec::new();
            for (view, translation) in &look.around {
                views.push(*view - moved);
                moved += *translation;
            }
            look.focused = Some(Seen {
                drawn: bounds - moved,
                views,
                index: look.targets,
                address: std::ptr::from_mut(state).cast::<u8>().addr(),
            });
        }
        look.targets += 1;
    }
}

fn look(rig: &mut Rig<Msg>) -> Look {
    let shared = Arc::new(Mutex::new(Look::default()));
    rig.run(Box::new(Looking(shared.clone())));
    std::mem::take(&mut *shared.lock().unwrap())
}

fn focused(rig: &mut Rig<Msg>) -> Option<Seen> {
    look(rig).focused
}

fn offsets(rig: &mut Rig<Msg>) -> Vec<Vector> {
    look(rig).offsets
}

/// The first scrollable's vertical translation.
fn offset(rig: &mut Rig<Msg>) -> f32 {
    offsets(rig)[0].y
}

fn shown(rig: &mut Rig<Msg>, reach: f32) -> bool {
    focused(rig).is_some_and(|f| f.in_view(reach))
}

fn focus(rig: &mut Rig<Msg>, n: u32) {
    rig.run(Box::new(focusable::focus::<()>(id(n))));
}

/// The reader scrolls down with the wheel, and the pointer leaves.
fn scroll_away(rig: &mut Rig<Msg>) {
    let _ = rig.wheel(MIDDLE, 12);
    rig.point_at(None);
    rig.redraw();
}

/// The page is scrolled down without the pointer: a wheel over a `text_editor` is the editor's.
fn scroll_page_away(rig: &mut Rig<Msg>) {
    struct Down;
    impl Operation for Down {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn scrollable(
            &mut self,
            _id: Option<&Id>,
            _bounds: Rectangle,
            _content: Rectangle,
            _translation: Vector,
            state: &mut dyn Scrollable,
        ) {
            state.scroll_to(ops::AbsoluteOffset {
                x: None,
                y: Some(720.0),
            });
        }
    }
    rig.run(Box::new(Down));
    rig.redraw();
}

// ---- the list -----------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Control,
    TextInput,
}
const KINDS: [Kind; 2] = [Kind::Control, Kind::TextInput];

impl Kind {
    fn reach(self) -> f32 {
        match self {
            Kind::Control => RING,
            Kind::TextInput => 0.0,
        }
    }
}

fn id(n: u32) -> Id {
    Id::from(format!("t{n}"))
}

fn item(kind: Kind, n: u32) -> Element<'static, Msg> {
    match kind {
        Kind::Control => snora::control(text(format!("item {n}")), snora::LayoutDirection::Ltr)
            .id(id(n))
            .on_press(Msg::Press(n))
            .into(),
        Kind::TextInput => text_input("type", "").id(id(n)).on_input(Msg::Typed).into(),
    }
}

/// A banner (a column of its own, `banner` controls) above forty items.
fn list(kind: Kind, banner: u32) -> Element<'static, Msg> {
    scrollable(
        column![
            column((0..banner).map(|n| item(Kind::Control, 100 + n))).spacing(8),
            column((0..40).map(|n| item(kind, n))).spacing(8),
        ]
        .spacing(8)
        .padding(8),
    )
    .id(Id::new("page"))
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn page(kind: Kind, banner: u32) -> Element<'static, Msg> {
    snora::render(AppLayout::new(list(kind, banner)))
}

fn with_dialog(kind: Kind, open: bool) -> Element<'static, Msg> {
    let mut layout = AppLayout::new(list(kind, 0));
    if open {
        layout = layout.dialog(
            Dialog::new(item(Kind::Control, 200)),
            snora::Closes::OutsideOrEscape(Msg::Close),
        );
    }
    snora::render(layout)
}

// ---- focus moved without the pointer ------------------------------------------------------------

#[test]
fn focus_moved_without_the_pointer_is_scrolled_into_view() {
    let mut failures = Vec::new();
    for kind in KINDS {
        let mut check = |case: &str, ok: bool| {
            if !ok {
                failures.push(format!("{kind:?}: {case}"));
            }
        };
        let reach = kind.reach();

        let mut rig = Rig::new(page(kind, 0));
        focus(&mut rig, 30);
        rig.redraw();
        check("iced focus(id)", shown(&mut rig, reach));

        let mut rig = Rig::new(page(kind, 0));
        focus(&mut rig, 10);
        rig.redraw();
        for _ in 0..12 {
            rig.run(Box::new(focusable::focus_next::<()>()));
            rig.redraw();
        }
        check("iced focus_next", shown(&mut rig, reach));
        for _ in 0..18 {
            rig.run(Box::new(focusable::focus_previous::<()>()));
            rig.redraw();
        }
        check("iced focus_previous", shown(&mut rig, reach));

        let mut rig = Rig::new(page(kind, 0));
        for _ in 0..25 {
            rig.tab(false);
            rig.redraw();
        }
        check("snora traverse", shown(&mut rig, reach));
        for _ in 0..20 {
            rig.tab(true);
            rig.redraw();
        }
        check("snora traverse, backwards", shown(&mut rig, reach));

        let mut rig = Rig::new(page(kind, 0));
        rig.click_at(Point::new(30.0, 20.0));
        rig.redraw();
        focus(&mut rig, 33);
        rig.redraw();
        check(
            "a click, then the application's focus(id)",
            shown(&mut rig, reach),
        );

        // Two moves before one frame: where focus ended is shown.
        let mut rig = Rig::new(page(kind, 0));
        focus(&mut rig, 35);
        focus(&mut rig, 2);
        rig.redraw();
        check("two moves before one frame", shown(&mut rig, reach));

        let inside: Element<'static, Msg> =
            scrollable(column((0..40).map(|n| item(kind, n))).spacing(8).padding(8))
                .height(200)
                .width(300)
                .into();
        let mut rig = Rig::new(snora::render(AppLayout::new(text("page").into()).dialog(
            Dialog::new(inside),
            snora::Closes::OutsideOrEscape(Msg::Close),
        )));
        focus(&mut rig, 30);
        rig.redraw();
        check("inside a dialog's scrollable", shown(&mut rig, reach));

        // The reader scrolls away from the focused item, then a dialog opens and closes: what is
        // restored is shown.
        let mut rig = Rig::new(with_dialog(kind, false));
        focus(&mut rig, 2);
        rig.redraw();
        scroll_away(&mut rig);
        assert!(!shown(&mut rig, reach), "premise: the reader scrolled away");
        let rig = rig.rebuilt(with_dialog(kind, true));
        let mut rig = rig.rebuilt(with_dialog(kind, false));
        check(
            "a cover closing, after the reader scrolled away",
            shown(&mut rig, reach),
        );
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// **Nothing moves where the reader did not ask:** a pointer press, a key that leaves focus where
/// it was, rows arriving, a focus call on what has focus, and the application's own scroll.
#[test]
fn nothing_moves_where_focus_did_not() {
    let mut failures = Vec::new();
    for kind in KINDS {
        let mut check = |case: &str, before: f32, after: f32| {
            if before != after {
                failures.push(format!("{kind:?}: {case}: {before} -> {after}"));
            }
        };

        // A press on a control half out of view.
        let mut rig = Rig::new(page(kind, 0));
        let straddling = (0..40)
            .find_map(|n| {
                focus(&mut rig, n);
                let d = focused(&mut rig).expect("focused").drawn;
                (d.y < WINDOW_HEIGHT && d.y + d.height > WINDOW_HEIGHT).then_some(d)
            })
            .expect("premise: an item straddles the bottom edge");
        let mut rig = Rig::new(page(kind, 0));
        let before = offset(&mut rig);
        rig.click_at(Point::new(
            straddling.x + 20.0,
            (straddling.y + WINDOW_HEIGHT) / 2.0,
        ));
        rig.redraw();
        rig.redraw();
        check("a press on a half-visible item", before, offset(&mut rig));

        // A press on the focused item, which the reader has half scrolled away.
        let mut rig = Rig::new(page(kind, 0));
        focus(&mut rig, 3);
        rig.redraw();
        let d = focused(&mut rig).expect("focused").drawn;
        rig.run(Box::new(ops::scroll_to::<()>(
            Id::new("page"),
            ops::AbsoluteOffset {
                x: None,
                y: Some(d.y + d.height / 2.0),
            },
        )));
        rig.redraw();
        let before = offset(&mut rig);
        rig.click_at(Point::new(d.x + 20.0, d.height / 4.0));
        rig.redraw();
        check(
            "a press on the focused item, half scrolled away",
            before,
            offset(&mut rig),
        );

        // Enter on a focused item the reader has scrolled away from.
        let mut rig = Rig::new(page(kind, 0));
        focus(&mut rig, 1);
        rig.redraw();
        scroll_away(&mut rig);
        let before = offset(&mut rig);
        rig.enter();
        if kind == Kind::Control {
            assert!(rig.messages.contains(&Msg::Press(1)), "premise: pressed");
        }
        let mut rig = rig.rebuilt(page(kind, 0));
        check(
            "Enter on a focused item scrolled away",
            before,
            offset(&mut rig),
        );

        // The reader scrolls away; a rebuild adds two controls above the list.
        let mut rig = Rig::new(page(kind, 0));
        focus(&mut rig, 2);
        rig.redraw();
        scroll_away(&mut rig);
        let before = offset(&mut rig);
        let mut rig = rig.rebuilt(page(kind, 2));
        rig.redraw();
        check("controls added above", before, offset(&mut rig));

        // focus(id) on what already has focus.
        focus(&mut rig, 2);
        rig.redraw();
        check("focus(id) on what has focus", before, offset(&mut rig));

        // The application scrolls elsewhere by operation while focus stays.
        let mut rig = Rig::new(page(kind, 0));
        focus(&mut rig, 2);
        rig.redraw();
        rig.run(Box::new(ops::scroll_to::<()>(
            Id::new("page"),
            ops::AbsoluteOffset {
                x: None,
                y: Some(500.0),
            },
        )));
        rig.redraw();
        rig.redraw();
        check("the application's scroll_to", 500.0, offset(&mut rig));
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// A Tab onto a control that is in view changes no offset, and asks for no further frame.
#[test]
fn a_tab_onto_a_control_in_view_changes_nothing() {
    let mut rig = Rig::new(page(Kind::Control, 0));
    rig.tab(false);
    rig.redraw();
    let before = offsets(&mut rig);
    rig.tab(false);
    assert_eq!(
        rig.redraw_asking(),
        RedrawRequest::Wait,
        "a further frame was asked for"
    );
    assert_eq!(offsets(&mut rig), before);
    assert_eq!(focused(&mut rig).map(|f| f.index), Some(1), "premise");
}

/// **Tab goes round, and the control it comes round to is in view** (RFC-163), at both ends of a page that scrolls: past the last of forty
/// items the first is focused and the page is back at the top; Shift+Tab from the first lands on the last, at the bottom.
#[test]
fn the_control_tab_comes_round_to_is_in_view_at_both_ends() {
    for kind in KINDS {
        let reach = kind.reach();
        let mut rig = Rig::new(page(kind, 0));
        for _ in 0..40 {
            rig.tab(false);
            rig.redraw();
        }
        let last = focused(&mut rig).expect("premise: Tab walked to the last item");
        assert_eq!(last.index, 39, "{kind:?}: premise: the last item");
        assert!(
            last.in_view(reach),
            "{kind:?}: premise: the last item is in view"
        );
        let bottom = offset(&mut rig);
        assert!(
            bottom > 100.0,
            "{kind:?}: premise: the page scrolled down, to {bottom}"
        );

        rig.tab(false);
        rig.redraw();
        let first = focused(&mut rig).expect("something is focused past the last");
        assert_eq!(first.index, 0, "{kind:?}: round to the first");
        assert!(
            first.in_view(reach),
            "{kind:?}: the first item is in view after the round"
        );
        let top = offset(&mut rig);
        assert!(
            top < bottom / 2.0,
            "{kind:?}: the page is back at the top: {top} against {bottom} at the bottom"
        );

        rig.tab(true);
        rig.redraw();
        let back = focused(&mut rig).expect("something is focused before the first");
        assert_eq!(
            back.index, 39,
            "{kind:?}: Shift+Tab from the first: the last"
        );
        assert!(
            back.in_view(reach),
            "{kind:?}: the last item is in view after the round back"
        );
        let again = offset(&mut rig);
        assert!(
            again > bottom - 20.0,
            "{kind:?}: the page is at the bottom again: {again} against {bottom}"
        );
    }
}

/// F6 is one of the movers: it lands on the body's first control, which the reader had scrolled past.
#[test]
fn f6_lands_in_view() {
    let mut rig = Rig::new(page(Kind::Control, 0));
    scroll_away(&mut rig);
    let _ = rig.task(snora::keyboard::focus_zone::<()>(
        snora::focus::Cycle::Forward,
    ));
    rig.redraw();
    assert_eq!(focused(&mut rig).map(|f| f.index), Some(0), "premise");
    assert!(shown(&mut rig, RING));
}

/// **Closed by the pointer, a dialog is still a move:** the reader clicks its backdrop, and the page
/// shows the control focus returns to.
#[test]
fn a_dialog_closed_by_the_pointer_shows_the_restored_control() {
    for kind in KINDS {
        let mut rig = Rig::new(with_dialog(kind, false));
        focus(&mut rig, 2);
        rig.redraw();
        scroll_away(&mut rig);
        assert!(!shown(&mut rig, kind.reach()), "premise: scrolled away");
        let mut rig = rig.rebuilt(with_dialog(kind, true));
        rig.click_at(Point::new(5.0, 5.0));
        assert!(
            rig.messages.contains(&Msg::Close),
            "premise, {kind:?}: the click closed it: {:?}",
            rig.messages
        );
        let mut rig = rig.rebuilt(with_dialog(kind, false));
        assert!(shown(&mut rig, kind.reach()), "{kind:?}");
    }
}

/// An application's `on_scroll` hears snora's scroll as it hears any other.
#[test]
fn an_on_scroll_handler_hears_the_scroll() {
    let body = scrollable(column((0..40).map(|n| item(Kind::Control, n))).spacing(8))
        .on_scroll(|_| Msg::Scrolled)
        .width(Length::Fill)
        .height(Length::Fill);
    let mut rig = Rig::new(snora::render(AppLayout::new(body.into())));
    rig.redraw();
    rig.messages.clear();
    focus(&mut rig, 30);
    rig.redraw();
    rig.redraw();
    assert!(rig.messages.contains(&Msg::Scrolled), "{:?}", rig.messages);
}

// ---- a new state where the old one was ----------------------------------------------------------

/// A control at the top, or one at the bottom of a long list, each in a column of its own, so that
/// iced frees the first one's state before it makes the second's.
fn swapped(bottom: bool) -> Element<'static, Msg> {
    let end = |on: bool, n: u32| column(on.then(|| item(Kind::Control, n)));
    snora::render(AppLayout::new(
        scrollable(
            column![
                end(!bottom, 1),
                column((10..50).map(|n| item(Kind::Control, n))).spacing(8),
                end(bottom, 2),
            ]
            .spacing(8)
            .padding(8),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .into(),
    ))
}

/// One `update` takes the focused control away, brings another and focuses it. The allocator may
/// give the new state the old one's address, and that is still another focus target. How often it
/// does is the allocator's affair, so the count is printed and not asserted.
#[test]
fn a_new_control_focused_where_the_old_state_was_is_shown() {
    const TRIES: u32 = 200;
    let (mut same_address, mut missed) = (0, 0);
    let mut rig = Rig::new(swapped(false));
    for _ in 0..TRIES {
        let mut top = rig.rebuilt_quiet(swapped(false));
        focus(&mut top, 1);
        top.redraw();
        let old = focused(&mut top).expect("premise: the top one").address;

        let mut bottom = top.rebuilt_quiet(swapped(true));
        focus(&mut bottom, 2);
        bottom.redraw();
        let new = focused(&mut bottom).expect("premise: the bottom one");
        same_address += u32::from(new.address == old);
        missed += u32::from(!new.in_view(RING));
        rig = bottom;
    }
    println!("same address {same_address} of {TRIES}; not shown {missed}");
    assert_eq!(missed, 0, "same address {same_address} of {TRIES}");
}

/// An input of iced's with this id.
fn input(editor: bool, id: Id) -> Element<'static, Msg> {
    if editor {
        let content: &'static text_editor::Content<iced::Renderer> =
            Box::leak(Box::new(text_editor::Content::new()));
        text_editor(content)
            .id(id)
            .on_action(|_| Msg::Edit)
            .height(40)
            .into()
    } else {
        text_input("type", "").id(id).on_input(Msg::Typed).into()
    }
}

/// An input the application gave no id.
fn unnamed_input(editor: bool) -> Element<'static, Msg> {
    if editor {
        let content: &'static text_editor::Content<iced::Renderer> =
            Box::leak(Box::new(text_editor::Content::new()));
        text_editor(content)
            .on_action(|_| Msg::Edit)
            .height(40)
            .into()
    } else {
        text_input("type", "").on_input(Msg::Typed).into()
    }
}

/// An input at the top, or another far below it, each in a column of its own.
fn swapped_inputs(editor: bool, bottom: bool) -> Element<'static, Msg> {
    let end = |on: bool, n: u32| column(on.then(|| input(editor, id(n))));
    snora::render(AppLayout::new(
        scrollable(column![
            end(!bottom, 1),
            column![space().height(900), end(bottom, 2)]
        ])
        .width(Length::Fill)
        .height(Length::Fill)
        .into(),
    ))
}

/// The same with iced's own inputs, which carry no serial: here the allocator does give the new
/// state the old address, nearly every time, and the id is what tells the two apart.
#[test]
fn a_new_input_focused_where_the_old_state_was_is_shown() {
    const TRIES: u32 = 200;
    let mut failures = Vec::new();
    for editor in [false, true] {
        let (mut same_address, mut missed) = (0, 0);
        let mut rig = Rig::new(swapped_inputs(editor, false));
        for _ in 0..TRIES {
            let mut top = rig.rebuilt_quiet(swapped_inputs(editor, false));
            focus(&mut top, 1);
            top.redraw();
            let old = focused(&mut top).expect("premise: the top one").address;

            let mut bottom = top.rebuilt_quiet(swapped_inputs(editor, true));
            focus(&mut bottom, 2);
            bottom.redraw();
            let new = focused(&mut bottom).expect("premise: the bottom one");
            same_address += u32::from(new.address == old);
            missed += u32::from(!new.in_view(0.0));
            rig = bottom;
        }
        let line =
            format!("editor {editor}: same address {same_address} of {TRIES}; not shown {missed}");
        println!("{line}");
        if missed > 0 {
            failures.push(line);
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// One focus target above a long space, with **an id made here, in `view`**.
fn renamed_each_time(what: &str) -> Element<'static, Msg> {
    let target: Element<'static, Msg> = match what {
        "control" => snora::control(text("a control"), snora::LayoutDirection::Ltr)
            .id(Id::unique())
            .on_press(Msg::Press(0))
            .into(),
        "text_editor" => input(true, Id::unique()),
        _ => input(false, Id::unique()),
    };
    snora::render(AppLayout::new(
        scrollable(column![target, space().height(900)].padding(8))
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
    ))
}

/// **The documented cost:** an id made in `view` is another id each time, so an input is another one
/// each time and is scrolled back to though the reader had scrolled away. A `Control` is not: it is
/// known by its serial, whatever id it is given.
#[test]
fn an_id_made_in_view_pulls_a_focused_input_back_and_not_a_control() {
    let mut failures = Vec::new();
    for what in ["text_input", "text_editor", "control"] {
        let mut rig = Rig::new(renamed_each_time(what));
        rig.tab(false);
        rig.redraw();
        scroll_away(&mut rig);
        assert!(!shown(&mut rig, 0.0), "premise, {what}: scrolled away");
        let before = offset(&mut rig);
        let mut rig = rig.rebuilt(renamed_each_time(what));
        let pulled_back = offset(&mut rig) != before;
        if pulled_back != (what != "control") {
            failures.push(format!("{what}: pulled back = {pulled_back}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

// ---- rows added around the focused control ------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
enum Layout {
    Unkeyed,
    UnkeyedMiddle,
    Keyed,
    KeyedMiddle,
    OwnColumn,
    NewSibling,
}
const LAYOUTS: [Layout; 6] = [
    Layout::Unkeyed,
    Layout::UnkeyedMiddle,
    Layout::Keyed,
    Layout::KeyedMiddle,
    Layout::OwnColumn,
    Layout::NewSibling,
];
const TARGET: u32 = 6;

fn rows(layout: Layout, added: u32, keeps: bool) -> Element<'static, Msg> {
    let base: Vec<u32> = (0..40).collect();
    let new: Vec<u32> = (100..100 + added).collect();
    let spliced = |at: usize| {
        let mut all = base.clone();
        all.splice(at..at, new.iter().copied());
        all
    };
    let one = |n: u32| -> Element<'static, Msg> {
        let control = snora::control(text(format!("item {n}")), snora::LayoutDirection::Ltr)
            .on_press(Msg::Press(n));
        if keeps && n == TARGET {
            control.keeps_focus("target").into()
        } else {
            control.id(id(n)).into()
        }
    };
    let plain = |ids: Vec<u32>| column(ids.into_iter().map(one)).spacing(8);
    let keyed = |ids: Vec<u32>| -> Element<'static, Msg> {
        keyed_column(ids.into_iter().map(|n| (n, one(n))))
            .spacing(8)
            .into()
    };
    let body: Element<'static, Msg> = match layout {
        Layout::Unkeyed => plain(spliced(0)).into(),
        Layout::UnkeyedMiddle => plain(spliced(1)).into(),
        Layout::Keyed => keyed(spliced(0)),
        Layout::KeyedMiddle => keyed(spliced(1)),
        Layout::OwnColumn => column![plain(new.clone()), plain(base.clone())]
            .spacing(8)
            .into(),
        Layout::NewSibling => {
            let mut all = iced::widget::Column::new().spacing(8);
            if added > 0 {
                all = all.push(plain(new.clone()));
            }
            all.push(plain(base.clone())).into()
        }
    };
    snora::render(AppLayout::new(
        scrollable(column![body].padding(8))
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
    ))
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Press {
    None,
    EnterKeeping,
    ClickKeeping,
    EnterPlain,
}

/// **"Rows added around the focused control never move the page. The one exception: a
/// `keeps_focus` control you press from the keyboard is in view afterwards."** Twenty rows, in six
/// layouts, after no press and after three.
#[test]
fn rows_added_around_the_focused_control_never_move_the_page() {
    let mut failures = Vec::new();
    for press in [
        Press::None,
        Press::EnterKeeping,
        Press::ClickKeeping,
        Press::EnterPlain,
    ] {
        let keeps = matches!(press, Press::EnterKeeping | Press::ClickKeeping);
        for layout in LAYOUTS {
            let mut rig = Rig::new(rows(layout, 0, keeps));
            for _ in 0..=TARGET {
                rig.tab(false);
                rig.redraw();
            }
            let before = offset(&mut rig);
            let drawn = focused(&mut rig).expect("premise: focused").drawn;
            match press {
                Press::None => {}
                Press::EnterKeeping | Press::EnterPlain => rig.enter(),
                Press::ClickKeeping => rig.click_at(drawn.center()),
            }
            if press != Press::None {
                assert!(
                    rig.messages.contains(&Msg::Press(TARGET)),
                    "premise: pressed {:?}",
                    rig.messages
                );
            }
            let mut rig = rig.rebuilt(rows(layout, 20, keeps));
            rig.redraw();
            let after = offset(&mut rig);
            let ok = match press {
                Press::EnterKeeping => shown(&mut rig, RING),
                Press::None | Press::ClickKeeping => after == before,
                Press::EnterPlain => after == before && focused(&mut rig).is_none(),
            };
            if !ok {
                failures.push(format!("{press:?} {layout:?}: {before} -> {after}"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// How [`input_rows`] names its inputs.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Names {
    ByItem,
    /// The id is built from the row's place, so it names another item after rows are added.
    ByPlace,
    /// Even items have one, odd items none.
    EveryOther,
    None,
}

/// Forty inputs, `added` more above them.
fn input_rows(editor: bool, added: u32, keyed: bool, names: Names) -> Element<'static, Msg> {
    let rows = (100..100 + added).chain(0..40).enumerate();
    let one = |place: usize, item: u32| match names {
        Names::ByItem => input(editor, id(item)),
        Names::ByPlace => input(editor, id(place as u32)),
        Names::EveryOther if item & 1 == 0 => input(editor, id(item)),
        Names::EveryOther | Names::None => unnamed_input(editor),
    };
    let body: Element<'static, Msg> = if keyed {
        keyed_column(rows.map(|(place, item)| (item, one(place, item))))
            .spacing(8)
            .into()
    } else {
        column(rows.map(|(place, item)| one(place, item)))
            .spacing(8)
            .into()
    };
    snora::render(AppLayout::new(
        scrollable(body)
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
    ))
}

/// Rows added above a focused input never move the page: another id at its place is not another
/// input while the old one is still on the page, and no id counts like any other.
#[test]
fn rows_added_above_a_focused_input_never_move_the_page() {
    let mut failures = Vec::new();
    for editor in [false, true] {
        for keyed in [false, true] {
            for names in [
                Names::ByItem,
                Names::ByPlace,
                Names::EveryOther,
                Names::None,
            ] {
                for (tabs, added) in [(3, 1), (4, 1), (3, 3), (4, 3)] {
                    let mut rig = Rig::new(input_rows(editor, 0, keyed, names));
                    for _ in 0..tabs {
                        rig.tab(false);
                        rig.redraw();
                    }
                    scroll_page_away(&mut rig);
                    let before = offset(&mut rig);
                    assert!(before > 0.0, "premise: scrolled");
                    assert!(!shown(&mut rig, 0.0), "premise: scrolled away");
                    let mut rig = rig.rebuilt(input_rows(editor, added, keyed, names));
                    rig.redraw();
                    assert!(focused(&mut rig).is_some(), "premise: still focused");
                    let after = offset(&mut rig);
                    if after != before {
                        failures.push(format!(
                            "editor {editor}, keyed {keyed}, {names:?}, {tabs} tabs, {added} added: {before} -> {after}"
                        ));
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// Two inputs far apart, in one column, in either order. `names` are their ids.
fn two_inputs(
    editor: bool,
    keyed: bool,
    names: [Option<u32>; 3],
    after: bool,
) -> Element<'static, Msg> {
    // Which of the three is at the top, in the middle of the page, and far below.
    let one = |n: usize| match names[n] {
        Some(name) => input(editor, id(name)),
        None => unnamed_input(editor),
    };
    let order: [usize; 2] = if after { [1, 0] } else { [0, 2] };
    let [top, bottom] = order;
    let body: Element<'static, Msg> = if keyed {
        keyed_column([
            (top, one(top)),
            (9, space().height(900).into()),
            (bottom, one(bottom)),
        ])
        .into()
    } else {
        column![one(top), space().height(900), one(bottom)].into()
    };
    snora::render(AppLayout::new(
        scrollable(body)
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
    ))
}

/// The focused input moves elsewhere on the page, another takes its place, and `focus(id)` names
/// the new one. Where `names` are the cells' ids, and what the test reads is whether the new focus
/// is shown. In a `keyed_column` too: iced's keys follow rows put in or taken out, not rows
/// swapped. Returns the cells where it is.
fn shown_after_a_focus_by_id_on_the_old_ones_place(names: [Option<u32>; 3]) -> Vec<String> {
    let mut shown_in = Vec::new();
    for editor in [false, true] {
        for keyed in [false, true] {
            for task_first in [false, true] {
                let mut rig = Rig::new(two_inputs(editor, keyed, names, false));
                rig.tab(false);
                rig.redraw();
                let old = focused(&mut rig).expect("premise: the first").address;
                scroll_away(&mut rig);
                assert!(
                    !focused(&mut rig).expect("premise").in_view(0.0),
                    "premise: away"
                );

                let mut rig = rig.rebuilt_quiet(two_inputs(editor, keyed, names, true));
                if !task_first {
                    rig.redraw();
                }
                focus(&mut rig, 2);
                rig.redraw();
                let new = focused(&mut rig).expect("premise: the new one");
                assert_eq!(new.address, old, "premise: the same state");
                if new.in_view(0.0) {
                    shown_in.push(format!(
                        "editor {editor}, keyed {keyed}, task first {task_first}"
                    ));
                }
            }
        }
    }
    shown_in
}

/// **With ids that stay the same, `focus(id)` on the input that took the old one's place is shown**
/// (RFC-149). Before it, the old id was still on the page, and the state that was already focused
/// was the state named: nothing scrolled. Now the old input is followed to where it went first, so
/// the new focus is a move, and RFC-147 shows it.
#[test]
fn a_focus_by_id_on_an_input_that_took_the_old_ones_place_is_shown_when_the_ids_stay_the_same() {
    let shown = shown_after_a_focus_by_id_on_the_old_ones_place([Some(1), Some(2), Some(3)]);
    assert_eq!(shown.len(), 8, "every cell: {shown:#?}");
}

/// **A pinned limit.** The same where neither the old input nor a third one has an id: focus is on
/// the state that was already focused, the old id (none) says nothing, so nothing scrolls. The keyed
/// list of RFC-149 part 2 is the answer, and this is looked at again with it.
#[test]
fn a_focus_by_id_on_an_input_that_took_the_old_ones_place_scrolls_nothing_without_an_id() {
    let shown = shown_after_a_focus_by_id_on_the_old_ones_place([None, Some(2), None]);
    assert!(shown.is_empty(), "{shown:#?}");
}

/// The exception in full: Enter on a `keeps_focus` control the reader has scrolled away from brings
/// it into view, though nothing else changed.
#[test]
fn a_keeps_focus_control_pressed_from_the_keyboard_is_in_view_afterwards() {
    let mut rig = Rig::new(rows(Layout::Unkeyed, 0, true));
    for _ in 0..=TARGET {
        rig.tab(false);
        rig.redraw();
    }
    scroll_away(&mut rig);
    assert!(!shown(&mut rig, RING), "premise: scrolled away");
    rig.enter();
    let mut rig = rig.rebuilt(rows(Layout::Unkeyed, 0, true));
    assert!(shown(&mut rig, RING), "not brought into view");
}

// ---- as many put back as taken ------------------------------------------------------------------

/// **A pinned limit.** A press from the keyboard that takes the focused control away and puts as
/// many back (its own replacement; a removal with a row appended) leaves focus on the same widget
/// state, and from the tree that cannot be told from a press that changed nothing, which must move
/// nothing. So nothing scrolls.
#[test]
fn a_press_that_puts_as_many_back_as_it_took_scrolls_nothing() {
    let all: Vec<u32> = (0..40).collect();
    let mut replaced = all.clone();
    replaced[2] = 99;
    let mut appended: Vec<u32> = all.iter().copied().filter(|&n| n != 2).collect();
    appended.push(99);
    for (name, after) in [
        ("replaced in place", replaced),
        ("one out, one at the end", appended),
    ] {
        let mut rig = Rig::new(removable(&all));
        for _ in 0..3 {
            rig.tab(false);
        }
        rig.redraw();
        scroll_away(&mut rig);
        let before = offset(&mut rig);
        rig.enter();
        assert!(rig.messages.contains(&Msg::Remove(2)), "premise: pressed");
        let mut rig = rig.rebuilt(removable(&after));
        rig.redraw();
        assert_eq!(
            focused(&mut rig).map(|f| f.index),
            Some(2),
            "premise, {name}"
        );
        assert_eq!(offset(&mut rig), before, "{name}");
        assert!(!shown(&mut rig, RING), "premise, {name}: still out of view");
    }
}

// ---- a removal that hands the same state to the neighbour ---------------------------------------

/// One flat column; each item removes itself.
fn removable(ids: &[u32]) -> Element<'static, Msg> {
    let items = ids.iter().map(|&n| {
        snora::control(text(format!("item {n}")), snora::LayoutDirection::Ltr)
            .on_press(Msg::Remove(n))
            .into()
    });
    snora::render(AppLayout::new(
        scrollable(column(items).spacing(8).padding(8))
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
    ))
}

/// iced hands a removed row's widget state to the row that moves up, so the neighbour that gets
/// focus can have the very state that had it. From the keyboard it is still shown; by the pointer
/// nothing moves.
#[test]
fn a_removal_shows_the_neighbour_that_took_its_place() {
    let all: Vec<u32> = (0..40).collect();
    let left: Vec<u32> = all.iter().copied().filter(|&n| n != 2).collect();

    let mut rig = Rig::new(removable(&all));
    for _ in 0..3 {
        rig.tab(false);
    }
    rig.redraw();
    scroll_away(&mut rig);
    assert!(!shown(&mut rig, RING), "premise: scrolled away");
    rig.enter();
    assert!(rig.messages.contains(&Msg::Remove(2)), "premise: pressed");
    let mut rig = rig.rebuilt(removable(&left));
    assert_eq!(focused(&mut rig).map(|f| f.index), Some(2), "premise");
    assert!(
        shown(&mut rig, RING),
        "by key: the neighbour is not in view"
    );

    // By the pointer, on the focused item half scrolled away.
    let mut rig = Rig::new(removable(&all));
    for _ in 0..3 {
        rig.tab(false);
    }
    rig.redraw();
    let d = focused(&mut rig).expect("focused").drawn;
    let _ = rig.wheel(MIDDLE, 1);
    rig.redraw();
    let now = focused(&mut rig).expect("focused").drawn;
    assert!(now.y < d.y && now.y + now.height > 0.0, "premise: {now:?}");
    let before = offset(&mut rig);
    rig.click_at(Point::new(
        now.x + 10.0,
        (now.y + now.height - 2.0).max(1.0),
    ));
    assert!(
        rig.messages.contains(&Msg::Remove(2)),
        "premise: the click pressed it: {:?}",
        rig.messages
    );
    let mut rig = rig.rebuilt(removable(&left));
    assert_eq!(offset(&mut rig), before, "by pointer: the page moved");
}

/// A key press resolved by an operation that arrives before the redraw (RFC-147, item 5's side
/// path) is shown at that redraw.
#[test]
fn a_removal_resolved_by_an_operation_is_shown_at_the_redraw() {
    let all: Vec<u32> = (0..40).collect();
    let left: Vec<u32> = all.iter().copied().filter(|&n| n != 2).collect();
    let mut rig = Rig::new(removable(&all));
    for _ in 0..3 {
        rig.tab(false);
    }
    rig.redraw();
    scroll_away(&mut rig);
    rig.enter();
    let mut rig = rig.rebuilt_quiet(removable(&left));
    let _ = look(&mut rig); // the first operation after the rebuild resolves it
    rig.redraw();
    assert!(shown(&mut rig, RING));
}

// ---- the ring, read from pixels: item 5's three movers ------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
enum Shape {
    Plain,
    Nested,
    EndAnchored,
}
const SHAPES: [Shape; 3] = [Shape::Plain, Shape::Nested, Shape::EndAnchored];

fn chip(n: u32) -> Element<'static, Msg> {
    let tokens = Tokens::light();
    snora::design::chip::removable(
        &tokens,
        format!("chip {n}"),
        false,
        Msg::Press(n),
        Msg::Remove(n),
        LayoutDirection::Ltr,
    )
    .into()
}

fn column_of(ids: &[u32], chips: bool) -> iced::widget::Column<'static, Msg> {
    column(ids.iter().map(|&n| {
        if chips {
            chip(n)
        } else {
            item(Kind::Control, n)
        }
    }))
    .spacing(8)
    .padding(8)
}

fn shaped(shape: Shape, ids: &[u32], chips: bool, dialog: bool) -> Element<'static, Msg> {
    let body: Element<'static, Msg> = match shape {
        Shape::Plain => scrollable(column_of(ids, chips))
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
        Shape::EndAnchored => scrollable(column_of(ids, chips))
            .anchor_y(Anchor::End)
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
        Shape::Nested => {
            // By id, so that a removal never moves an item from one list into another.
            let part = |lo: u32, hi: u32| -> Vec<u32> {
                ids.iter()
                    .copied()
                    .filter(|n| (lo..hi).contains(n))
                    .collect()
            };
            scrollable(column![
                column_of(&part(0, 3), chips),
                container(scrollable(column_of(&part(3, 23), chips)).width(Length::Fill))
                    .height(200),
                column_of(&part(23, 40), chips),
            ])
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        }
    };
    let mut layout = AppLayout::new(body);
    if dialog {
        layout = layout.dialog(
            Dialog::new(item(Kind::Control, 200)),
            snora::Closes::OutsideOrEscape(Msg::Close),
        );
    }
    snora::render(layout)
}

/// The box of what differs between two frames.
fn changed(a: &[u8], b: &[u8]) -> Option<Rectangle> {
    let width = 800;
    let (mut left, mut top, mut right, mut bottom) = (usize::MAX, usize::MAX, 0, 0);
    for (i, (p, q)) in a.chunks(4).zip(b.chunks(4)).enumerate() {
        if p.iter().zip(q).any(|(x, y)| x.abs_diff(*y) > 24) {
            let (x, y) = (i % width, i / width);
            (left, top) = (left.min(x), top.min(y));
            (right, bottom) = (right.max(x), bottom.max(y));
        }
    }
    (left != usize::MAX).then(|| Rectangle {
        x: left as f32,
        y: top as f32,
        width: (right + 1 - left) as f32,
        height: (bottom + 1 - top) as f32,
    })
}

/// The ring as drawn **in the frame as left** (taken before anything else is done): there, whole,
/// and where the focused control says it is.
fn ring_is_whole(rig: &mut Rig<Msg>) -> Result<(), String> {
    let shown = rig.frame();
    let Some(focused) = focused(rig) else {
        return Err("nothing focused".into());
    };
    rig.focus_at(usize::MAX);
    let plain = rig.frame();
    let want = focused.drawn.expand(RING);
    let got = changed(&shown, &plain);
    let whole = got.is_some_and(|got| {
        (got.x - want.x).abs() <= 1.5
            && (got.y - want.y).abs() <= 1.5
            && (got.width - want.width).abs() <= 2.0
            && (got.height - want.height).abs() <= 2.0
    });
    whole
        .then_some(())
        .ok_or_else(|| format!("ring {got:?}, wanted {want:?}"))
}

/// The reader wheels on to the end of everything. That leaves the control out of view whether or not
/// anything had scrolled to it, so this test's set-up is the same without the fix.
fn scroll_to_the_end(rig: &mut Rig<Msg>) {
    let _ = rig.wheel(MIDDLE, 60);
    rig.point_at(None);
    rig.redraw();
}

#[test]
fn the_ring_is_whole_in_the_frame_after_a_cover_a_removal_and_a_menus_arrows() {
    let mut failures = Vec::new();
    let all: Vec<u32> = (0..40).collect();
    for shape in SHAPES {
        // A cover closing, after Tab far enough that the control is out of view without a scroll.
        let tabs = match shape {
            Shape::EndAnchored => 3,
            Shape::Nested => 14,
            Shape::Plain => 22,
        };
        let mut rig = Rig::new(shaped(shape, &all, false, false));
        for _ in 0..tabs {
            rig.tab(false);
        }
        rig.redraw();
        scroll_to_the_end(&mut rig);
        assert!(!shown(&mut rig, RING), "premise, {shape:?}: scrolled away");
        let rig = rig.rebuilt(shaped(shape, &all, false, true));
        let mut rig = rig.rebuilt(shaped(shape, &all, false, false));
        if let Err(why) = ring_is_whole(&mut rig) {
            failures.push(format!("cover closing, {shape:?}: {why}"));
        }

        // A removal, from a chip's own remove control (every second target), scrolled away from.
        let mut rig = Rig::new(shaped(shape, &all, true, false));
        for _ in 0..tabs * 2 {
            rig.tab(false);
        }
        rig.redraw();
        scroll_to_the_end(&mut rig);
        assert!(!shown(&mut rig, RING), "premise, {shape:?}: scrolled away");
        rig.enter();
        let Some(Msg::Remove(gone)) = rig
            .messages
            .iter()
            .find(|m| matches!(m, Msg::Remove(_)))
            .cloned()
        else {
            panic!(
                "premise: Enter pressed a remove control: {:?}",
                rig.messages
            );
        };
        let left: Vec<u32> = all.iter().copied().filter(|&n| n != gone).collect();
        let mut rig = rig.rebuilt(shaped(shape, &left, true, false));
        if let Err(why) = ring_is_whole(&mut rig) {
            failures.push(format!("removal, {shape:?}: {why}"));
        }
    }

    // A menu placed in the page: its arrows, Home and End.
    let menu = || Menu {
        id: 0u8,
        label: "File".into(),
        icon: None,
        items: (0..40u8)
            .map(|i| MenuItem {
                menu_id: 0,
                id: i,
                label: format!("Item {i}"),
                icon: None,
            })
            .collect(),
    };
    let in_page = || -> Element<'static, Msg> {
        snora::render(AppLayout::new(
            scrollable(
                container(snora::widget::render_menu(
                    menu(),
                    &ON_MENU,
                    true,
                    LayoutDirection::Ltr,
                ))
                .padding(8),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
        ))
    };
    for (name, keys) in [
        ("30 arrows down", vec![Named::ArrowDown; 30]),
        ("End", vec![Named::End]),
        ("End, then Home", vec![Named::End, Named::Home]),
        (
            "End, then 20 arrows up",
            [vec![Named::End], vec![Named::ArrowUp; 20]].concat(),
        ),
    ] {
        let mut rig = Rig::new(in_page());
        rig.tab(false);
        for key in keys {
            rig.key(key);
            rig.redraw();
        }
        if let Err(why) = ring_is_whole(&mut rig) {
            failures.push(format!("menu in the page, {name}: {why}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

// ---- shapes of scrollable ------------------------------------------------------------------------

/// A control deep in a scrollable that is itself out of view: both move, innermost first, and no
/// further than it takes.
#[test]
fn nested_scrollables_both_move() {
    let inner = scrollable(
        column((0..40).map(|n| item(Kind::Control, n)))
            .spacing(8)
            .padding(8),
    )
    .width(Length::Fill)
    .height(200);
    let view = snora::render(AppLayout::new(
        scrollable(column![
            container(text("above")).height(900),
            inner,
            container(text("below")).height(900),
        ])
        .width(Length::Fill)
        .height(Length::Fill)
        .into(),
    ));
    let mut rig = Rig::new(view);
    focus(&mut rig, 30);
    rig.redraw();
    let seen = focused(&mut rig).expect("focused");
    assert_eq!(seen.views.len(), 2, "premise: two scrollables hold it");
    assert!(seen.in_view(RING), "{seen:?}");
    // The least scroll: the ring's end is at the outer viewport's end, to the pixel.
    let outer = seen.views[0];
    let gap = (outer.y + outer.height) - (seen.drawn.y + seen.drawn.height + RING);
    assert!(gap.abs() <= 1.0, "scrolled {gap} further than it takes");
}

/// A row of controls wider than its scrollable, and one control wider than it.
fn sideways(direction: LayoutDirection) -> Element<'static, Msg> {
    let mut items = row![].spacing(8).padding(8);
    for n in 0..12 {
        items = items.push(item(Kind::Control, n));
    }
    items = items.push(
        snora::control(
            container(text("wide")).width(500),
            snora::LayoutDirection::Ltr,
        )
        .id(id(50))
        .on_press(Msg::Press(50)),
    );
    for n in 13..24 {
        items = items.push(item(Kind::Control, n));
    }
    let body = scrollable(items)
        .direction(Direction::Horizontal(Scrollbar::default()))
        .width(300);
    snora::render(AppLayout::new(body.into()).direction(direction))
}

#[test]
fn a_horizontal_scrollable_moves_and_a_control_too_wide_shows_its_start() {
    for direction in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
        let mut rig = Rig::new(sideways(direction));
        focus(&mut rig, 9);
        rig.redraw();
        assert!(shown(&mut rig, RING), "{direction:?}: item 9");
        focus(&mut rig, 1);
        rig.redraw();
        assert!(shown(&mut rig, RING), "{direction:?}: back to item 1");

        focus(&mut rig, 50);
        rig.redraw();
        let seen = focused(&mut rig).expect("focused");
        let view = seen.views[0];
        assert!(
            seen.drawn.width > view.width,
            "premise: wider than the view"
        );
        let ring = seen.drawn.expand(RING);
        let off = match direction {
            LayoutDirection::Ltr => ring.x - view.x,
            LayoutDirection::Rtl => (ring.x + ring.width) - (view.x + view.width),
        };
        assert!(off.abs() <= 1.0, "{direction:?}: its start is {off} off");
    }
}

/// **A stated limit:** the direction is the page's. A part laid out the other way takes the page's
/// start side for a control too wide for its scrollable.
#[test]
fn a_part_laid_out_the_other_way_takes_the_pages_start_side() {
    let wide = snora::control(
        container(text("wide")).width(500),
        snora::LayoutDirection::Ltr,
    )
    .id(id(50))
    .on_press(Msg::Press(50));
    let part = snora::direction::row_dir(
        LayoutDirection::Rtl,
        wide,
        container(text("end")).width(100),
    );
    let body = scrollable(row![container(text("before")).width(400), part])
        .direction(Direction::Horizontal(Scrollbar::default()))
        .width(300);
    let mut rig = Rig::new(snora::render(AppLayout::new(body.into())));
    focus(&mut rig, 50);
    rig.redraw();
    let seen = focused(&mut rig).expect("focused");
    let off = seen.drawn.expand(RING).x - seen.views[0].x;
    assert!(off.abs() <= 1.0, "not the page's start side: {off} off");
}

#[test]
fn a_control_taller_than_its_viewport_shows_its_top() {
    let body = scrollable(
        column![
            container(text("above")).height(900),
            snora::control(
                container(text("tall")).height(500),
                snora::LayoutDirection::Ltr
            )
            .id(id(1))
            .on_press(Msg::Press(1)),
            container(text("below")).height(900),
        ]
        .padding(8),
    )
    .height(200);
    let mut rig = Rig::new(snora::render(AppLayout::new(body.into())));
    focus(&mut rig, 1);
    rig.redraw();
    let seen = focused(&mut rig).expect("focused");
    let off = (seen.drawn.y - RING) - seen.views[0].y;
    assert!(off.abs() <= 1.0, "its top is {off} off: {seen:?}");
}

#[test]
fn a_text_editor_is_shown() {
    let editors = (0..20).map(|_| {
        let content: &'static text_editor::Content<iced::Renderer> =
            Box::leak(Box::new(text_editor::Content::new()));
        text_editor(content)
            .on_action(|_| Msg::Edit)
            .height(60)
            .into()
    });
    let body = scrollable(column(editors).spacing(8).padding(8))
        .width(Length::Fill)
        .height(Length::Fill);
    let mut rig = Rig::new(snora::render(AppLayout::new(body.into())));
    for _ in 0..16 {
        rig.tab(false);
        rig.redraw();
    }
    assert_eq!(focused(&mut rig).map(|f| f.index), Some(15), "premise");
    assert!(shown(&mut rig, 0.0));
}

#[test]
fn a_control_in_a_sheets_scrollable_is_shown() {
    let inside: Element<'static, Msg> = scrollable(
        column((0..40).map(|n| item(Kind::Control, n)))
            .spacing(8)
            .padding(8),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .into();
    let mut rig = Rig::new(snora::render(AppLayout::new(text("page").into()).sheet(
        Sheet::new(inside),
        snora::Closes::OutsideOrEscape(Msg::Close),
    )));
    focus(&mut rig, 30);
    rig.redraw();
    let seen = focused(&mut rig).expect("focused");
    assert_eq!(
        seen.views.len(),
        2,
        "premise: the sheet's own scroll area, and the content's inside it"
    );
    assert!(seen.in_view(RING), "{seen:?}");
}

/// **A menu is a cover too** (R-1: a cover closing counts as a move). A reader who scrolls away
/// from the focused control, opens a header menu and closes it, is taken back to the control.
#[test]
fn closing_a_menu_that_covers_the_page_shows_the_restored_control() {
    let view = |open: bool| {
        let mut layout = AppLayout::new(list(Kind::Control, 0)).on_close_menus(Msg::Close);
        if open {
            layout = layout.header_menu(text("menu").into(), Msg::Close);
        }
        snora::render(layout)
    };
    let mut rig = Rig::new(view(false));
    focus(&mut rig, 2);
    rig.redraw();
    scroll_away(&mut rig);
    assert!(!shown(&mut rig, RING), "premise: scrolled away");
    let rig = rig.rebuilt(view(true));
    let mut rig = rig.rebuilt(view(false));
    assert!(shown(&mut rig, RING));
}
