//! Rows that arrive while the reader has focus (RFC-149): the page after a change, read by what
//! Enter presses, and a chat that gains a message with every key.
//!
//! The inventory is Unit 0's (`.git-exclude/reviewed/rfc149-unit0`) with Unit 0b's layout of padded
//! rows: ten kinds of control in six layouts under twelve changes. Item 6 is the one the reader
//! chose. **A control is read by what Enter publishes, never by where it is drawn, so "where focus
//! is" and "what it presses" cannot disagree.**

#![allow(dead_code)]

use super::removal::Rig;
use iced::Element;
use iced::keyboard::key::Named;
use iced::widget::Id;
use iced::widget::{
    Column, column, container, keyed_column, row, scrollable, text, text_editor, text_input,
};
use snora::{AppLayout, Dialog, LayoutDirection::Ltr, Tab, TabAction, TabBar};

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Press(u32),
    Typed(String),
    Tab(TabAction<u32>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    ControlId,
    Control,
    InputId,
    Input,
    EditorId,
    Editor,
    DesignButton,
    /// "Delete" on every row, the row's name beside it.
    Twin,
    TwinId,
    /// snora's tab bar, for comparison.
    Chrome,
}
pub const KINDS: [Kind; 10] = [
    Kind::ControlId,
    Kind::Control,
    Kind::InputId,
    Kind::Input,
    Kind::EditorId,
    Kind::Editor,
    Kind::DesignButton,
    Kind::Twin,
    Kind::TwinId,
    Kind::Chrome,
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Layout {
    Column,
    Keyed,
    /// Two groups of rows, each a column, in a column.
    Nested,
    /// New rows go into a column of their own that is there before them.
    OwnThere,
    /// New rows come with a column of their own.
    OwnNew,
    /// One column, each item in a container of its own, as an application pads its rows.
    Wrapped,
    /// (Part 2) The keyed list: every item a row, named by its number.
    List,
    /// (Part 2) The keyed list, each row in a container of its own.
    ListWrapped,
    /// (Part 2) The keyed list, two of them, the first three items and the rest, in a column.
    ListNested,
}
pub const LAYOUTS: [Layout; 6] = [
    Layout::Column,
    Layout::Keyed,
    Layout::Nested,
    Layout::OwnThere,
    Layout::OwnNew,
    Layout::Wrapped,
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    InAbove,
    InBelow,
    InBetween,
    OutAbove,
    Resort,
    Swap,
    Filter,
    Replaced,
    Gone,
    Relabel,
    CoveredInAbove,
    CoveredSwap,
}
pub const CHANGES: [Change; 12] = [
    Change::InAbove,
    Change::InBelow,
    Change::InBetween,
    Change::OutAbove,
    Change::Resort,
    Change::Swap,
    Change::Filter,
    Change::Replaced,
    Change::Gone,
    Change::Relabel,
    Change::CoveredInAbove,
    Change::CoveredSwap,
];

/// The item the reader chose.
pub const CHOSEN: u32 = 6;

/// The items on the page: (items of their own column above, the list, items of their own column below).
fn items(change: Option<Change>) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
    let mut list: Vec<u32> = (0..10).collect();
    let (mut above, mut below) = (Vec::new(), Vec::new());
    match change {
        None | Some(Change::Relabel) => {}
        Some(Change::InAbove | Change::CoveredInAbove) => above = added(),
        Some(Change::InBelow) => below = added(),
        Some(Change::InBetween) => {
            list.splice(4..4, added());
        }
        Some(Change::OutAbove) => {
            list.retain(|&n| n != 1 && n != 2);
        }
        Some(Change::Resort) => list.reverse(),
        Some(Change::Swap | Change::CoveredSwap) => list.swap(2, CHOSEN as usize),
        Some(Change::Filter) => list.retain(|&n| n != 0 && n != 2 && n != 4),
        Some(Change::Replaced) => list[CHOSEN as usize] = 106,
        Some(Change::Gone) => list.retain(|&n| n != CHOSEN),
    }
    (above, list, below)
}

/// The rows that arrive.
fn added() -> Vec<u32> {
    (100..102).collect()
}

fn label(kind: Kind, n: u32, change: Option<Change>) -> String {
    let base = if kind == Kind::Chrome {
        format!("tab {n}")
    } else {
        format!("item {n}")
    };
    if change == Some(Change::Relabel) && n == CHOSEN {
        format!("{base} (1)")
    } else {
        base
    }
}

fn one(kind: Kind, n: u32, change: Option<Change>) -> Element<'static, Msg> {
    let name = label(kind, n, change);
    let id = Id::from(format!("c{n}"));
    let control = |words: String| {
        snora::control(text(words), snora::LayoutDirection::Ltr).on_press(Msg::Press(n))
    };
    let input = |id: Option<Id>| {
        let mut input = text_input(&name, "")
            .on_input(Msg::Typed)
            .on_submit(Msg::Press(n));
        if let Some(id) = id {
            input = input.id(id);
        }
        Element::from(input)
    };
    let editor = |id: Option<Id>| {
        let content: &'static text_editor::Content<iced::Renderer> =
            Box::leak(Box::new(text_editor::Content::with_text(&name)));
        let mut editor = text_editor(content)
            .on_action(move |_| Msg::Press(n))
            .height(30);
        if let Some(id) = id {
            editor = editor.id(id);
        }
        Element::from(editor)
    };
    match kind {
        Kind::ControlId => control(name).id(id).into(),
        Kind::Control | Kind::Chrome => control(name).into(),
        Kind::InputId => input(Some(id)),
        Kind::Input => input(None),
        Kind::EditorId => editor(Some(id)),
        Kind::Editor => editor(None),
        Kind::DesignButton => {
            snora::design::button::primary(&snora::design::Tokens::light(), name, Msg::Press(n))
                .into()
        }
        Kind::Twin => row![text(name), control("Delete".to_owned())].into(),
        Kind::TwinId => row![text(name), control("Delete".to_owned()).id(id)].into(),
    }
}

fn plain(kind: Kind, ns: &[u32], change: Option<Change>) -> Column<'static, Msg> {
    column(ns.iter().map(|&n| one(kind, n, change)))
}

fn page(kind: Kind, layout: Layout, change: Option<Change>, dialog: bool) -> Element<'static, Msg> {
    let (above, list, below) = items(change);
    let flat: Vec<u32> = above.iter().chain(&list).chain(&below).copied().collect();
    if kind == Kind::Chrome {
        let tabs = TabBar {
            tabs: flat
                .iter()
                .map(|&n| Tab {
                    id: n,
                    label: label(kind, n, change),
                    icon: None,
                })
                .collect(),
            active: 0,
        };
        let bar: Element<'static, Msg> = snora::widget::app_tab_bar(tabs, &Msg::Tab, Ltr);
        return with_dialog(AppLayout::new(column![bar, text("page")].into()), dialog);
    }
    let body: Element<'static, Msg> = match layout {
        Layout::Column => plain(kind, &flat, change).into(),
        Layout::Wrapped => column(
            flat.iter()
                .map(|&n| Element::from(iced::widget::container(one(kind, n, change)).padding(2))),
        )
        .into(),
        Layout::Keyed => keyed_column(flat.iter().map(|&n| (n, one(kind, n, change)))).into(),
        Layout::List => snora::list(flat.iter().copied(), |&n| n, |n| one(kind, n, change)).into(),
        Layout::ListWrapped => snora::list(
            flat.iter().copied(),
            |&n| n,
            |n| {
                iced::widget::container(one(kind, n, change))
                    .padding(2)
                    .into()
            },
        )
        .into(),
        Layout::ListNested => {
            let split = flat.iter().position(|&n| n == 3).map_or(0, |at| at + 1);
            column![
                snora::list(
                    flat[..split].iter().copied(),
                    |&n| n,
                    |n| one(kind, n, change)
                ),
                snora::list(
                    flat[split..].iter().copied(),
                    |&n| n,
                    |n| one(kind, n, change)
                ),
            ]
            .into()
        }
        Layout::Nested => {
            // The first group is the items before the fourth; what is put in "above" joins it.
            let split = list.iter().position(|&n| n == 3).unwrap_or(0);
            let first: Vec<u32> = above.iter().chain(&list[..split]).copied().collect();
            let second: Vec<u32> = list[split..].iter().chain(&below).copied().collect();
            column![plain(kind, &first, change), plain(kind, &second, change)].into()
        }
        Layout::OwnThere => column![
            plain(kind, &above, change),
            plain(kind, &list, change),
            plain(kind, &below, change)
        ]
        .into(),
        Layout::OwnNew => {
            let mut all = Column::new();
            if !above.is_empty() {
                all = all.push(plain(kind, &above, change));
            }
            all = all.push(plain(kind, &list, change));
            if !below.is_empty() {
                all = all.push(plain(kind, &below, change));
            }
            all.into()
        }
    };
    with_dialog(AppLayout::new(scrollable(body).into()), dialog)
}

fn with_dialog(
    layout: AppLayout<Element<'static, Msg>, Msg>,
    dialog: bool,
) -> Element<'static, Msg> {
    if !dialog {
        return snora::render(layout);
    }
    let ok: Element<'static, Msg> = snora::control(text("OK"), snora::LayoutDirection::Ltr)
        .on_press(Msg::Press(999))
        .into();
    snora::render(layout.dialog(Dialog::new(ok), snora::Closes::FromInside))
}

/// What Enter presses now: the item, or nothing.
pub fn enter(rig: &mut Rig<Msg>) -> Option<u32> {
    rig.messages.clear();
    rig.key(Named::Enter);
    rig.messages.iter().find_map(|m| match m {
        Msg::Press(n) => Some(*n),
        Msg::Tab(TabAction::Pressed(n)) => Some(*n),
        _ => None,
    })
}

/// The page with the chosen item focused: every item is one focus target, in Tab order. **Enter is
/// pressed on a rig of its own to check the premise**: a press is a change in itself (RFC-120).
fn chosen_rig(kind: Kind, layout: Layout) -> Rig<Msg> {
    let tabbed = || {
        let mut rig = Rig::new(page(kind, layout, None, false));
        for _ in 0..=CHOSEN {
            rig.tab(false);
            rig.redraw();
        }
        rig
    };
    assert_eq!(
        enter(&mut tabbed()),
        Some(CHOSEN),
        "premise: {kind:?} {layout:?}: Tab reaches the chosen item"
    );
    tabbed()
}

fn applies(kind: Kind, layout: Layout, change: Change) -> bool {
    if kind == Kind::Chrome {
        return layout == Layout::Column;
    }
    match layout {
        // These two are about where rows are put.
        Layout::OwnThere | Layout::OwnNew => matches!(
            change,
            Change::InAbove | Change::InBelow | Change::CoveredInAbove
        ),
        _ => true,
    }
}

/// The layouts of the 498-cell inventory (Unit 0b), then the keyed list's three.
pub const LIST_LAYOUTS: [Layout; 3] = [Layout::List, Layout::ListWrapped, Layout::ListNested];

/// Where focus is after `change`, read by what Enter presses: `Some(n)` pressed item `n`; `None`
/// nothing. The chosen item is focused first, by Tab. `None` for a cell that does not apply.
pub fn cell(kind: Kind, layout: Layout, change: Change) -> Option<Option<u32>> {
    if !applies(kind, layout, change) {
        return None;
    }
    let rig = chosen_rig(kind, layout);
    let mut rig = match change {
        Change::CoveredInAbove | Change::CoveredSwap => rig
            .rebuilt(page(kind, layout, None, true))
            .rebuilt(page(kind, layout, Some(change), true))
            .rebuilt(page(kind, layout, Some(change), false)),
        _ => rig.rebuilt(page(kind, layout, Some(change), false)),
    };
    rig.redraw();
    Some(enter(&mut rig))
}

/// The application gave the controls an id that stays the same.
pub fn has_id(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::ControlId | Kind::InputId | Kind::EditorId | Kind::TwinId
    )
}

fn wrap(body: Element<'static, Msg>) -> Element<'static, Msg> {
    snora::render(AppLayout::new(
        scrollable(body)
            .width(iced::Length::Fill)
            .height(iced::Length::Fill)
            .into(),
    ))
}

/// One key typed into whatever has focus: did it arrive?
pub fn type_key(rig: &mut Rig<Msg>) -> bool {
    rig.messages.clear();
    let _ = rig.batch(&[iced_test::simulator::press_key(
        iced::keyboard::Key::Character("x".into()),
        Some("x".into()),
    )]);
    rig.messages.iter().any(|m| matches!(m, Msg::Typed(_)))
}

fn tabs(rig: &mut Rig<Msg>, n: usize) {
    for _ in 0..n {
        rig.tab(false);
        rig.redraw();
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Feed {
    /// A column of their own that is there before the first row (empty is fine).
    OwnThere,
    /// A column of their own that appears with the first row.
    OwnNew,
    /// The rows are siblings of the input, in one column.
    Flat,
    /// A `keyed_column` of rows above the input.
    Keyed,
    /// The rows in a scrollable of their own, above the input.
    Scrolled,
    /// The input is first and the rows come below it, as siblings.
    InputFirstFlat,
    /// Each row is in a container of its own, in a column of their own beside the input in one column.
    WrappedFlat,
    /// (Part 2) The list, then the input, in a column: the list is always there.
    ListThere,
    /// (Part 2) The list appears with the first message.
    ListNew,
    /// (Part 2) The input is a row of the list, after the messages (siblings, as `Flat`).
    ListFlat,
    /// (Part 2) The list in a scrollable of its own, above the input.
    ListScrolled,
    /// (Part 2) The input is the first row of the list, the messages below it.
    ListInputFirst,
    /// (Part 2) Each row padded, the input a padded row of the list (as `WrappedFlat`).
    ListWrapped,
    /// (Part 2) The list inside a column inside a container, the input beside it.
    ListNested,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rows {
    /// Plain text: not a focus target.
    Text,
    /// A `Control` each (a message to react to).
    Controls,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Field {
    InputId,
    Input,
    Editor,
}

fn the_input(field: Field) -> Element<'static, Msg> {
    match field {
        Field::InputId => text_input("message", "")
            .id(Id::new("chat"))
            .on_input(Msg::Typed)
            .into(),
        Field::Input => text_input("message", "").on_input(Msg::Typed).into(),
        Field::Editor => {
            let content: &'static text_editor::Content<iced::Renderer> =
                Box::leak(Box::new(text_editor::Content::with_text("")));
            text_editor(content)
                .on_action(|_| Msg::Typed(String::new()))
                .height(40)
                .into()
        }
    }
}

fn message(rows: Rows, n: u32) -> Element<'static, Msg> {
    match rows {
        Rows::Text => text(format!("message {n}")).into(),
        Rows::Controls => snora::control(text(format!("message {n}")), snora::LayoutDirection::Ltr)
            .on_press(Msg::Press(n))
            .into(),
    }
}

fn msgs_keyed(rows: Rows, arrived: u32) -> Vec<(u32, Element<'static, Msg>)> {
    (0..arrived).map(|n| (n, message(rows, n))).collect()
}

fn list_of(rows: Vec<(u32, Element<'static, Msg>)>) -> snora::List<'static, u32, Msg> {
    snora::list(rows, |(k, _)| *k, |(_, e)| e)
}

fn chat(feed: Feed, rows: Rows, field: Field, arrived: u32) -> Element<'static, Msg> {
    let msgs = || (0..arrived).map(|n| message(rows, n));
    let input = the_input(field);
    wrap(match feed {
        Feed::OwnThere => column![column(msgs()), input].into(),
        Feed::OwnNew => {
            let mut all = iced::widget::Column::new();
            if arrived > 0 {
                all = all.push(column(msgs()));
            }
            all.push(input).into()
        }
        Feed::Flat => {
            let mut all = iced::widget::Column::new();
            for m in msgs() {
                all = all.push(m);
            }
            all.push(input).into()
        }
        Feed::Keyed => column![
            keyed_column((0..arrived).map(|n| (n, message(rows, n)))),
            input
        ]
        .into(),
        Feed::Scrolled => column![scrollable(column(msgs())).height(120), input].into(),
        Feed::InputFirstFlat => {
            let mut all = iced::widget::Column::new().push(input);
            for m in msgs() {
                all = all.push(m);
            }
            all.into()
        }
        Feed::WrappedFlat => {
            let mut all = iced::widget::Column::new();
            for m in msgs() {
                all = all.push(container(m).padding(2));
            }
            all.push(container(input).padding(2)).into()
        }
        Feed::ListThere => column![list_of(msgs_keyed(rows, arrived)), input].into(),
        Feed::ListNew => {
            let mut all = iced::widget::Column::new();
            if arrived > 0 {
                all = all.push(list_of(msgs_keyed(rows, arrived)));
            }
            all.push(input).into()
        }
        Feed::ListFlat => {
            let mut rowsv = msgs_keyed(rows, arrived);
            rowsv.push((u32::MAX, input));
            list_of(rowsv).into()
        }
        Feed::ListScrolled => column![
            scrollable(list_of(msgs_keyed(rows, arrived))).height(120),
            input
        ]
        .into(),
        Feed::ListInputFirst => {
            let mut rowsv = vec![(u32::MAX, input)];
            rowsv.extend(msgs_keyed(rows, arrived));
            list_of(rowsv).into()
        }
        Feed::ListWrapped => {
            let mut rowsv: Vec<(u32, Element<'static, Msg>)> = msgs_keyed(rows, arrived)
                .into_iter()
                .map(|(k, e)| (k, container(e).padding(2).into()))
                .collect();
            rowsv.push((u32::MAX, container(input).padding(2).into()));
            list_of(rowsv).into()
        }
        Feed::ListNested => column![
            container(column![list_of(msgs_keyed(rows, arrived))]).padding(4),
            input
        ]
        .into(),
    })
}

/// How many of five keys arrive while one more message arrives with each, in `feed`, with `rows` as
/// the messages and `field` as the input. The page starts with `start` messages.
pub fn typing(feed: Feed, rows: Rows, field: Field, start: u32) -> u32 {
    const KEYS: u32 = 5;
    let mut arrived = start;
    let mut rig = Rig::new(chat(feed, rows, field, arrived));
    // The input comes after the messages, except where it is first.
    let before =
        if matches!(feed, Feed::InputFirstFlat | Feed::ListInputFirst) || rows == Rows::Text {
            0
        } else {
            arrived as usize
        };
    for _ in 0..=before {
        rig.tab(false);
        rig.redraw();
    }
    let mut got = 0;
    for _ in 0..KEYS {
        got += u32::from(type_key(&mut rig));
        arrived += 1;
        rig = rig.rebuilt(chat(feed, rows, field, arrived));
    }
    got
}
