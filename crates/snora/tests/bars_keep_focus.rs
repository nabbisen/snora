//! **A tab or side bar item keeps focus after it switches the view**, however many controls the new view has. Found by
//! driving the examples with the keyboard: with any change of count, Enter on a tab left nothing focused and the next Tab
//! started again at the header.
//!
//! Four bars (engine and design, tab bar and side bar) and six changes of the page's control count. Beside them: where
//! Tab goes after a pointer press, what a view switch with no press does, and the two cases where the item is **not**
//! there to keep focus.
//!
//! Every focused control is named by the text drawn inside it, so a test says *which* control holds focus and not only
//! its place in Tab order.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::removal::Rig;
use iced::Element;
use iced::keyboard::key::{Code, Named, Physical};
use iced::keyboard::{Key, Modifiers};
use iced::widget::{column, row, text};
use snora::keyboard::{Digits, Shortcuts};
use snora::{
    AppLayout, Dialog, LayoutDirection::Ltr, Menu, MenuAction, MenuItem, Sheet, SideBar,
    SideBarItem, Tab, TabAction, TabBar,
};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Tab(TabAction<u8>),
    Side(u8),
    Menu(MenuAction<u8, u8>),
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Which {
    EngineTabs,
    DesignTabs,
    EngineSide,
    DesignSide,
}
const ALL: [Which; 4] = [
    Which::EngineTabs,
    Which::DesignTabs,
    Which::EngineSide,
    Which::DesignSide,
];

/// How many controls the page has before the press, and after it.
const COUNTS: [(usize, usize); 6] = [(0, 0), (2, 2), (0, 2), (2, 0), (2, 3), (3, 2)];

#[derive(Clone, Copy)]
struct Scene {
    which: Which,
    /// The bar's items, by id, in the order they are drawn.
    items: &'static [u8],
    /// Item 1's label carries a count, as "Inbox (0)" would.
    renamed: bool,
    active: u8,
    controls: usize,
    bar: bool,
    /// A header with this many controls, which come **before** the bar in Tab order.
    header: Option<usize>,
    /// A header with a "File" menu, open or closed.
    menu: Option<bool>,
    /// The "File" menu's label carries a count.
    menu_renamed: bool,
    /// A second menu, "New", before "File".
    menu_before: bool,
    /// A second menu after "File", by this name.
    menu_after: Option<&'static str>,
    dialog: bool,
    /// The modal is a sheet and not a dialog.
    sheet: bool,
    /// The open menu has no `on_close_menus`.
    no_close: bool,
}

impl Scene {
    fn new(which: Which, controls: usize) -> Self {
        Self {
            which,
            items: &[0, 1, 2],
            renamed: false,
            active: 0,
            controls,
            bar: true,
            header: None,
            menu: None,
            menu_renamed: false,
            menu_before: false,
            menu_after: None,
            dialog: false,
            sheet: false,
            no_close: false,
        }
    }

    /// The name drawn on the bar's item with id `i`.
    fn item(&self, i: u8) -> String {
        let name = match self.which {
            Which::EngineTabs | Which::DesignTabs => format!("tab {i}"),
            Which::EngineSide | Which::DesignSide => format!("side {i}"),
        };
        if self.renamed && i == 1 {
            format!("{name} (0)")
        } else {
            name
        }
    }

    fn view(&self) -> Element<'static, Msg> {
        let tokens = snora::design::Tokens::light();
        let page: Element<'static, Msg> = column((0..self.controls).map(|i| {
            snora::control(text(format!("page {i}")), snora::LayoutDirection::Ltr)
                .on_press(Msg::Other)
                .into()
        }))
        .into();
        let tabs = || TabBar {
            tabs: self
                .items
                .iter()
                .map(|&i| Tab {
                    id: i,
                    label: self.item(i),
                    icon: None,
                })
                .collect(),
            active: self.active,
        };
        let side = || SideBar {
            items: self
                .items
                .iter()
                .map(|&i| SideBarItem {
                    view_id: i,
                    icon: "*".into(),
                    tooltip: self.item(i),
                    on_press: Msg::Side(i),
                })
                .collect(),
            active: self.active,
        };
        let shortcuts = match self.which {
            Which::EngineTabs | Which::DesignTabs => Shortcuts::new()
                .tabs(&tabs(), &Msg::Tab)
                .digits(Digits::Tabs),
            Which::EngineSide | Which::DesignSide => {
                Shortcuts::new().side_bar(&side()).digits(Digits::SideBar)
            }
        };
        let mut layout = match self.which {
            Which::EngineTabs | Which::DesignTabs if self.bar => {
                let bar: Element<'static, Msg> = if self.which == Which::EngineTabs {
                    snora::widget::app_tab_bar(tabs(), &Msg::Tab, Ltr)
                } else {
                    snora::design::widget::app_tab_bar(&tokens, tabs(), &Msg::Tab, Ltr)
                };
                AppLayout::new(column![bar, page].into())
            }
            Which::EngineSide if self.bar => {
                AppLayout::new(page).side_bar(snora::widget::app_side_bar(side(), Ltr))
            }
            Which::DesignSide if self.bar => AppLayout::new(page)
                .side_bar(snora::design::widget::app_side_bar(&tokens, side(), Ltr)),
            Which::EngineTabs | Which::DesignTabs => AppLayout::new(column![page].into()),
            Which::EngineSide | Which::DesignSide => AppLayout::new(page),
        };
        if let Some(count) = self.header {
            let end: Element<'static, Msg> = row((0..count).map(|i| {
                snora::control(text(format!("head {i}")), snora::LayoutDirection::Ltr)
                    .on_press(Msg::Other)
                    .into()
            }))
            .into();
            layout = layout.header(snora::widget::app_header(
                "App",
                Vec::<Menu<u8, u8>>::new(),
                &Msg::Menu,
                None,
                Some(end),
                Ltr,
            ));
        }
        if let Some(open) = self.menu {
            let menu = |id: u8, label: &str| Menu {
                id,
                label: label.into(),
                icon: None,
                items: vec![MenuItem {
                    menu_id: id,
                    id: 0,
                    label: "Item".into(),
                    icon: None,
                }],
            };
            let mut menus = vec![menu(
                0,
                if self.menu_renamed {
                    "File (1)"
                } else {
                    "File"
                },
            )];
            if self.menu_before {
                menus.insert(0, menu(1, "New"));
            }
            if let Some(name) = self.menu_after {
                menus.push(menu(2, name));
            }
            let open_id = open.then_some(0u8);
            let header = if self.which == Which::DesignSide || self.which == Which::DesignTabs {
                snora::design::widget::app_header(
                    &tokens,
                    "App",
                    menus,
                    &Msg::Menu,
                    open_id.as_ref(),
                    None,
                    Ltr,
                )
            } else {
                snora::widget::app_header("App", menus, &Msg::Menu, open_id.as_ref(), None, Ltr)
            };
            layout = layout.header(header);
            if open && !self.no_close {
                layout = layout.on_close_menus(Msg::Menu(MenuAction::MenuPressed(0)));
            }
        }
        if self.dialog {
            let ok: Element<'static, Msg> = snora::control(text("OK"), snora::LayoutDirection::Ltr)
                .on_press(Msg::Other)
                .into();
            layout = if self.sheet {
                layout.sheet(Sheet::new(ok))
            } else {
                layout.dialog(Dialog::new(ok))
            }
            .on_close_modals(Msg::Other);
        }
        snora::render(layout.shortcuts(shortcuts))
    }
}

/// The name of the focused control, or "nothing".
fn focused(rig: &mut Rig<Msg>) -> String {
    let targets = rig.targets();
    let runs = rig.text_runs();
    let names: Vec<String> = targets
        .iter()
        .filter(|t| t.focused)
        .map(|t| {
            runs.iter()
                .filter(|(s, b)| s != "*" && t.bounds.contains(b.center()))
                .map(|(s, _)| s.clone())
                .collect::<Vec<_>>()
                .join("+")
        })
        .collect();
    if names.is_empty() {
        "nothing".into()
    } else {
        names.join(" and ")
    }
}

fn tab_to(rig: &mut Rig<Msg>, name: &str) {
    for _ in 0..20 {
        rig.tab(false);
        rig.redraw();
        if focused(rig) == name {
            return;
        }
    }
    panic!("Tab never reached {name:?}");
}

fn tab_once(rig: &mut Rig<Msg>) -> String {
    rig.tab(false);
    rig.redraw();
    focused(rig)
}

fn pressed_item_1(rig: &Rig<Msg>) {
    let last = rig.messages.last();
    assert!(
        matches!(last, Some(Msg::Side(1) | Msg::Tab(TabAction::Pressed(1)))),
        "premise: item 1 was pressed, got {last:?}"
    );
}

/// Where the middle of the control named `name` is.
fn middle_of(rig: &mut Rig<Msg>, name: &str) -> iced::Point {
    let runs = rig.text_runs();
    let (_, text) = runs.iter().find(|(s, _)| s == name).expect("drawn");
    text.center()
}

#[test]
fn an_item_pressed_from_the_keyboard_keeps_focus_whatever_the_page_gains_or_loses() {
    let mut off = Vec::new();
    for which in ALL {
        for (before, after) in COUNTS {
            let mut s = Scene::new(which, before);
            let mut rig = Rig::new(s.view());
            let name = s.item(1);
            tab_to(&mut rig, &name);
            rig.enter();
            pressed_item_1(&rig);
            s.active = 1;
            s.controls = after;
            let mut rig = rig.rebuilt(s.view());
            let (now, next) = (focused(&mut rig), tab_once(&mut rig));
            if now != name || next != s.item(2) {
                off.push(format!(
                    "{which:?}, {before} -> {after} page controls: focus {now}, then Tab {next}"
                ));
            }
        }
    }
    assert!(
        off.is_empty(),
        "{} of 24:\n  {}",
        off.len(),
        off.join("\n  ")
    );
}

/// **A pointer press focuses nothing, and Tab then starts from the pressed item** (RFC-121), wherever focus was before
/// and whatever the new view has: the reader's eye and hand are on the item they clicked.
#[test]
fn after_a_pointer_press_nothing_is_focused_and_tab_goes_on_from_the_item() {
    for which in ALL {
        for (before, after) in COUNTS {
            for from_the_bar in [None, Some(false), Some(true)] {
                let mut s = Scene::new(which, before);
                let mut rig = Rig::new(s.view());
                match from_the_bar {
                    Some(true) => tab_to(&mut rig, &s.item(0)),
                    Some(false) if before > 1 => tab_to(&mut rig, "page 1"),
                    _ => {}
                }
                let at = middle_of(&mut rig, &s.item(1));
                rig.click_at(at);
                pressed_item_1(&rig);
                s.active = 1;
                s.controls = after;
                let mut rig = rig.rebuilt(s.view());
                let label =
                    format!("{which:?}, {before} -> {after}, focus before {from_the_bar:?}");
                assert_eq!(focused(&mut rig), "nothing", "{label}");
                assert_eq!(tab_once(&mut rig), s.item(2), "{label}");
            }
        }
    }
}

/// **A view switched with no press** (a shortcut) leaves focus on the bar item the reader left it on.
#[test]
fn a_view_switched_without_a_press_leaves_focus_on_the_bar_item_it_was_on() {
    for which in ALL {
        for (before, after) in COUNTS {
            for item in [0, 2] {
                let mut s = Scene::new(which, before);
                let mut rig = Rig::new(s.view());
                tab_to(&mut rig, &s.item(item));
                s.active = 1;
                s.controls = after;
                let mut rig = rig.rebuilt(s.view());
                assert_eq!(
                    focused(&mut rig),
                    s.item(item),
                    "{which:?}, {before} -> {after}"
                );
            }
        }
    }
}

/// **The press takes the bar itself away** (a detail view with no side bar). The item is not there to keep focus, so
/// nothing is focused: never a control of the page that now sits where the item was.
#[test]
fn a_press_that_removes_the_bar_leaves_nothing_focused() {
    let mut off = Vec::new();
    for which in ALL {
        for (before, after) in [(2, 2), (2, 5), (0, 3), (3, 3)] {
            let mut s = Scene::new(which, before);
            let mut rig = Rig::new(s.view());
            tab_to(&mut rig, &s.item(1));
            rig.enter();
            pressed_item_1(&rig);
            s.active = 1;
            s.controls = after;
            s.bar = false;
            let mut rig = rig.rebuilt(s.view());
            let now = focused(&mut rig);
            if now != "nothing" {
                off.push(format!("{which:?}, {before} -> {after}: focus {now}"));
            }
        }
    }
    assert!(off.is_empty(), "{}:\n  {}", off.len(), off.join("\n  "));
}

/// **The item is found by its own state, not by its place in Tab order:** a press that also changes how many controls come
/// before the bar (here, in the header) leaves focus on the pressed item.
#[test]
fn controls_coming_and_going_before_the_bar_do_not_move_focus_off_the_item() {
    let mut off = Vec::new();
    for which in ALL {
        for (before, after) in [(0, 2), (2, 0), (1, 3), (3, 1), (2, 2)] {
            let mut s = Scene::new(which, 2);
            s.header = Some(before);
            let mut rig = Rig::new(s.view());
            let name = s.item(1);
            tab_to(&mut rig, &name);
            rig.enter();
            pressed_item_1(&rig);
            s.active = 1;
            s.header = Some(after);
            let mut rig = rig.rebuilt(s.view());
            let now = focused(&mut rig);
            if now != name {
                off.push(format!(
                    "{which:?}, {before} -> {after} header controls: {now}"
                ));
            }
        }
    }
    assert!(off.is_empty(), "{}:\n  {}", off.len(), off.join("\n  "));
}

/// **The press changes the bar's own items** (one inserted or removed before the pressed one, or the items reordered).
/// The pressed item's place now holds another item: nothing is focused, never an item the reader did not choose.
#[test]
fn a_press_that_changes_the_bars_own_items_leaves_nothing_focused_rather_than_another_item() {
    const CHANGES: [(&str, &[u8]); 3] = [
        ("one inserted before", &[9, 0, 1, 2]),
        ("one removed before", &[1, 2]),
        ("reordered", &[1, 2, 0]),
    ];
    let mut off = Vec::new();
    for which in ALL {
        for (what, items) in CHANGES {
            for after in [2, 3] {
                let mut s = Scene::new(which, 2);
                let mut rig = Rig::new(s.view());
                tab_to(&mut rig, &s.item(1));
                rig.enter();
                pressed_item_1(&rig);
                s.active = 1;
                s.controls = after;
                s.items = items;
                let mut rig = rig.rebuilt(s.view());
                let now = focused(&mut rig);
                if now != "nothing" {
                    off.push(format!("{which:?}, {what}, page 2 -> {after}: focus {now}"));
                }
            }
        }
    }
    assert!(
        off.is_empty(),
        "{} of 24:\n  {}",
        off.len(),
        off.join("\n  ")
    );
}

/// **An item renamed by its own press keeps focus** (a count in its label): it is at the same place and every other
/// item is named as before.
#[test]
fn an_item_renamed_by_its_own_press_keeps_focus() {
    let mut off = Vec::new();
    for which in ALL {
        for after in [2, 3] {
            let mut s = Scene::new(which, 2);
            let mut rig = Rig::new(s.view());
            tab_to(&mut rig, &s.item(1));
            rig.enter();
            pressed_item_1(&rig);
            s.active = 1;
            s.controls = after;
            s.renamed = true;
            let mut rig = rig.rebuilt(s.view());
            let (now, next) = (focused(&mut rig), tab_once(&mut rig));
            if now != s.item(1) || next != s.item(2) {
                off.push(format!(
                    "{which:?}, page 2 -> {after}: focus {now}, then Tab {next}"
                ));
            }
        }
    }
    assert!(off.is_empty(), "{}:\n  {}", off.len(), off.join("\n  "));
}

/// **A rename together with any other change of the bar** cannot be told from another item: nothing is focused.
#[test]
fn an_item_renamed_while_the_bar_changes_too_is_left_with_nothing_focused() {
    const CHANGES: [(&str, &[u8]); 4] = [
        ("another item renamed", &[0, 1, 7]),
        ("the other two swapped", &[2, 1, 0]),
        ("one inserted before", &[9, 0, 1, 2]),
        ("one removed after", &[0, 1]),
    ];
    let mut off = Vec::new();
    for which in ALL {
        for (what, items) in CHANGES {
            let mut s = Scene::new(which, 2);
            let mut rig = Rig::new(s.view());
            tab_to(&mut rig, &s.item(1));
            rig.enter();
            pressed_item_1(&rig);
            s.active = 1;
            s.renamed = true;
            s.items = items;
            let mut rig = rig.rebuilt(s.view());
            let now = focused(&mut rig);
            if now != "nothing" {
                off.push(format!("{which:?}, {what}: focus {now}"));
            }
        }
    }
    assert!(off.is_empty(), "{}:\n  {}", off.len(), off.join("\n  "));
}

/// **A press that changes the other items, and neither moves nor renames the pressed one,** leaves focus on it.
#[test]
fn an_item_keeps_focus_when_the_press_changes_only_the_other_items() {
    const CHANGES: [(&str, &[u8]); 4] = [
        ("another replaced", &[0, 1, 7]),
        ("the other two swapped", &[2, 1, 0]),
        ("one added after", &[0, 1, 2, 7]),
        ("one removed after", &[0, 1]),
    ];
    let mut off = Vec::new();
    for which in ALL {
        for (what, items) in CHANGES {
            let mut s = Scene::new(which, 2);
            let mut rig = Rig::new(s.view());
            tab_to(&mut rig, &s.item(1));
            rig.enter();
            pressed_item_1(&rig);
            s.active = 1;
            s.items = items;
            let mut rig = rig.rebuilt(s.view());
            let now = focused(&mut rig);
            if now != s.item(1) {
                off.push(format!("{which:?}, {what}: focus {now}"));
            }
        }
    }
    assert!(off.is_empty(), "{}:\n  {}", off.len(), off.join("\n  "));
}

/// **An item the press replaces with another, in its place, with nothing else changed, cannot be told from a rename,**
/// so the one that took the place has focus. The book says so.
#[test]
fn an_item_replaced_in_its_place_counts_as_renamed() {
    for which in ALL {
        let mut s = Scene::new(which, 2);
        let mut rig = Rig::new(s.view());
        tab_to(&mut rig, &s.item(1));
        rig.enter();
        pressed_item_1(&rig);
        s.active = 7;
        s.items = &[0, 7, 2];
        let mut rig = rig.rebuilt(s.view());
        assert_eq!(focused(&mut rig), s.item(7), "{which:?}");
    }
}

/// Opens the "File" menu from the keyboard.
fn open_title(s: &mut Scene) -> Rig<Msg> {
    s.menu = Some(false);
    let mut rig = Rig::new(s.view());
    tab_to(&mut rig, "File");
    rig.enter();
    s.menu = Some(true);
    rig.rebuilt(s.view())
}

/// The same, over the menu's cover: the title's focus is set aside.
fn open_file_menu(s: &mut Scene) -> Rig<Msg> {
    let mut rig = open_title(s);
    assert_eq!(focused(&mut rig), "nothing", "premise: the menu is open");
    rig
}

fn choose_the_item(rig: &mut Rig<Msg>) {
    rig.key(Named::ArrowDown);
    rig.redraw();
    // The dropdown lies over the page, so the page text under the item is named with it.
    assert!(focused(rig).ends_with("Item"), "premise: {}", focused(rig));
    rig.enter();
    assert!(
        matches!(
            rig.messages.last(),
            Some(Msg::Menu(MenuAction::MenuItemPressed { .. }))
        ),
        "premise: {:?}",
        rig.messages.last()
    );
}

/// **A header menu title gets focus back when its menu closes,** by Escape or by choosing an item, whatever the page
/// gained or lost meanwhile: the title is in the header, and a page change cannot take it away.
#[test]
fn a_menu_title_gets_focus_back_when_its_menu_closes_whatever_the_page_gains_or_loses() {
    let mut off = Vec::new();
    for which in [Which::EngineSide, Which::DesignSide] {
        for choose in [false, true] {
            for (before, after) in COUNTS {
                let mut s = Scene::new(which, before);
                let mut rig = open_file_menu(&mut s);
                if choose {
                    choose_the_item(&mut rig);
                } else {
                    rig.key(Named::Escape);
                }
                s.menu = Some(false);
                s.controls = after;
                let mut rig = rig.rebuilt(s.view());
                let now = focused(&mut rig);
                if now != "File" {
                    off.push(format!(
                        "{which:?}, chosen {choose}, page {before} -> {after}: focus {now}"
                    ));
                }
            }
        }
    }
    assert!(
        off.is_empty(),
        "{} of 24:\n  {}",
        off.len(),
        off.join("\n  ")
    );
}

/// **The title is not there as it was:** moved along by a menu added before it, or gone with the header. Nothing is
/// focused, with the page's count unchanged or not.
#[test]
fn a_menu_title_that_changed_is_left_with_nothing_focused() {
    let mut off = Vec::new();
    for which in [Which::EngineSide, Which::DesignSide] {
        for what in ["a menu added before", "no header"] {
            for after in [2, 3] {
                let mut s = Scene::new(which, 2);
                let mut rig = open_file_menu(&mut s);
                choose_the_item(&mut rig);
                s.menu = Some(false);
                s.controls = after;
                match what {
                    "a menu added before" => s.menu_before = true,
                    _ => s.menu = None,
                }
                let mut rig = rig.rebuilt(s.view());
                let now = focused(&mut rig);
                if now != "nothing" {
                    off.push(format!("{which:?}, {what}, page 2 -> {after}: focus {now}"));
                }
            }
        }
    }
    assert!(off.is_empty(), "{}:\n  {}", off.len(), off.join("\n  "));
}

/// **A menu title renamed while its menu was open** (a count the chosen item changed) gets focus back, as long as every
/// other title is as it was.
#[test]
fn a_menu_title_renamed_alone_gets_focus_back() {
    let mut off = Vec::new();
    for which in [Which::EngineSide, Which::DesignSide] {
        for choose in [false, true] {
            for (after, second) in [(2, None), (3, None), (2, Some("New")), (3, Some("New"))] {
                let mut s = Scene::new(which, 2);
                s.menu_after = second;
                let mut rig = open_file_menu(&mut s);
                if choose {
                    choose_the_item(&mut rig);
                } else {
                    rig.key(Named::Escape);
                }
                s.menu = Some(false);
                s.controls = after;
                s.menu_renamed = true;
                let mut rig = rig.rebuilt(s.view());
                let now = focused(&mut rig);
                if now != "File (1)" {
                    off.push(format!(
                        "{which:?}, chosen {choose}, page 2 -> {after}, second {second:?}: focus {now}"
                    ));
                }
            }
        }
    }
    assert!(
        off.is_empty(),
        "{} of 16:\n  {}",
        off.len(),
        off.join("\n  ")
    );
}

/// The same with no `on_close_menus`. **RFC-164: that is no longer a menu with no cover.** An open header menu asks for itself to be
/// closed and covers the page (its own title with it) until the application has been asked and has not answered, wired or not; so a
/// title renamed by the press that opened its menu is set aside while the menu is open (nothing focused, as under `on_close_menus`)
/// and has focus back, renamed, when the menu closes. (This test said "keeps focus" before: `a_menu_title_renamed_by_its_own_press_keeps_focus`.)
#[test]
fn a_menu_title_renamed_by_its_own_press_is_set_aside_and_given_back_with_no_on_close_menus() {
    for which in [Which::EngineSide, Which::DesignSide] {
        let mut s = Scene::new(which, 2);
        s.no_close = true;
        s.menu = Some(false);
        let mut rig = Rig::new(s.view());
        tab_to(&mut rig, "File");
        rig.enter();
        s.menu = Some(true);
        s.menu_renamed = true;
        let mut rig = rig.rebuilt(s.view());
        assert_eq!(
            focused(&mut rig),
            "nothing",
            "{which:?}: set aside while the menu is open"
        );
        s.menu = Some(false);
        let mut rig = rig.rebuilt(s.view());
        assert_eq!(
            focused(&mut rig),
            "File (1)",
            "{which:?}: given back, renamed, when it closes"
        );
    }
}

/// **Other titles changing** (renamed, or one added) leaves the unchanged title to get focus back.
#[test]
fn a_menu_title_gets_focus_back_when_only_the_other_titles_changed() {
    let mut off = Vec::new();
    for which in [Which::EngineSide, Which::DesignSide] {
        for (before, after) in [(Some("New"), Some("New (1)")), (None, Some("New"))] {
            let mut s = Scene::new(which, 2);
            s.menu_after = before;
            let mut rig = open_file_menu(&mut s);
            choose_the_item(&mut rig);
            s.menu = Some(false);
            s.menu_after = after;
            let mut rig = rig.rebuilt(s.view());
            let now = focused(&mut rig);
            if now != "File" {
                off.push(format!("{which:?}, {before:?} -> {after:?}: focus {now}"));
            }
        }
    }
    assert!(off.is_empty(), "{}:\n  {}", off.len(), off.join("\n  "));
}

/// **A title renamed together with any other change of the header's titles:** nothing is focused.
#[test]
fn a_menu_title_renamed_while_the_titles_change_too_is_left_with_nothing_focused() {
    let mut off = Vec::new();
    for which in [Which::EngineSide, Which::DesignSide] {
        for what in [
            "another title renamed",
            "a menu added before",
            "a menu added after",
        ] {
            let mut s = Scene::new(which, 2);
            if what == "another title renamed" {
                s.menu_after = Some("New");
            }
            let mut rig = open_file_menu(&mut s);
            choose_the_item(&mut rig);
            s.menu = Some(false);
            s.menu_renamed = true;
            match what {
                "another title renamed" => s.menu_after = Some("New (1)"),
                "a menu added before" => s.menu_before = true,
                _ => s.menu_after = Some("New"),
            }
            let mut rig = rig.rebuilt(s.view());
            let now = focused(&mut rig);
            if now != "nothing" {
                off.push(format!("{which:?}, {what}: focus {now}"));
            }
        }
    }
    assert!(off.is_empty(), "{}:\n  {}", off.len(), off.join("\n  "));
}

/// **A menu with no `on_close_menus` covers the page as one with it does** (RFC-164: it asks for itself to be closed with
/// `MenuCloseRequested`): the title is set aside while it is open, and choosing an item gives focus back to the title, whatever
/// the page then has. (This test said the cover was absent and nothing was set aside: `without_a_close_message_choosing_a_menu_item_leaves_nothing_focused`.)
#[test]
fn without_a_close_message_choosing_a_menu_item_gives_focus_back_to_the_title() {
    for which in [Which::EngineSide, Which::DesignSide] {
        for after in [2, 3] {
            let mut s = Scene::new(which, 2);
            s.no_close = true;
            let mut rig = open_title(&mut s);
            choose_the_item(&mut rig);
            s.menu = Some(false);
            s.controls = after;
            let mut rig = rig.rebuilt(s.view());
            assert_eq!(focused(&mut rig), "File", "{which:?}, page 2 -> {after}");
        }
    }
}

/// **Through a dialog or a sheet.** A menu item or a bar item that opens one: when it closes, focus is back on the
/// title or the item, though the page has a different number of controls by then.
#[test]
fn a_menu_title_or_bar_item_that_led_to_a_modal_gets_focus_back_when_it_closes() {
    let mut off = Vec::new();
    for which in ALL {
        for (sheet, after) in [(false, 2), (false, 3), (true, 2), (true, 3)] {
            // Through the menu.
            if matches!(which, Which::EngineSide | Which::DesignSide) {
                let mut s = Scene::new(which, 2);
                let mut rig = open_file_menu(&mut s);
                choose_the_item(&mut rig);
                s.menu = Some(false);
                s.dialog = true;
                s.sheet = sheet;
                s.controls = after;
                let mut rig = rig.rebuilt(s.view());
                assert_eq!(focused(&mut rig), "nothing", "premise: the dialog is open");
                rig.key(Named::Escape);
                s.dialog = false;
                let mut rig = rig.rebuilt(s.view());
                let now = focused(&mut rig);
                if now != "File" {
                    off.push(format!(
                        "{which:?}, menu, sheet {sheet}, page 2 -> {after}: focus {now}"
                    ));
                }
            }
            // From the bar.
            let mut s = Scene::new(which, 2);
            let name = s.item(1);
            let mut rig = Rig::new(s.view());
            tab_to(&mut rig, &name);
            rig.enter();
            pressed_item_1(&rig);
            s.dialog = true;
            s.sheet = sheet;
            let mut rig = rig.rebuilt(s.view());
            assert_eq!(focused(&mut rig), "nothing", "premise: the dialog is open");
            rig.key(Named::Escape);
            s.dialog = false;
            s.controls = after;
            let mut rig = rig.rebuilt(s.view());
            let now = focused(&mut rig);
            if now != name {
                off.push(format!(
                    "{which:?}, bar, sheet {sheet}, page 2 -> {after}: focus {now}"
                ));
            }
        }
    }
    assert!(off.is_empty(), "{}:\n  {}", off.len(), off.join("\n  "));
}

/// **snora's own digit shortcut** takes focus away and Tab carries on from its target, as `shortcuts.rs` pins for one
/// page; here with every change of the page's control count.
#[test]
fn after_snoras_digit_shortcut_tab_goes_on_from_the_target_whatever_the_page_gains_or_loses() {
    for which in ALL {
        for (before, after) in COUNTS {
            let mut s = Scene::new(which, before);
            let mut rig = Rig::new(s.view());
            tab_to(&mut rig, &s.item(0));
            rig.press_on(
                Key::Character("2".into()),
                Physical::Code(Code::Digit2),
                Modifiers::COMMAND,
            );
            pressed_item_1(&rig);
            s.active = 1;
            s.controls = after;
            let mut rig = rig.rebuilt(s.view());
            let label = format!("{which:?}, {before} -> {after}");
            assert_eq!(focused(&mut rig), "nothing", "{label}");
            assert_eq!(tab_once(&mut rig), s.item(2), "{label}");
        }
    }
}
