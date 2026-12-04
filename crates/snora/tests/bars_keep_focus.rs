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
    AppLayout, LayoutDirection::Ltr, Menu, MenuAction, MenuItem, SideBar, SideBarItem, Tab,
    TabAction, TabBar,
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
    active: u8,
    controls: usize,
    bar: bool,
    /// A header with this many controls, which come **before** the bar in Tab order.
    header: Option<usize>,
    /// A header with one menu, open or closed.
    menu: Option<bool>,
}

impl Scene {
    fn new(which: Which, controls: usize) -> Self {
        Self {
            which,
            active: 0,
            controls,
            bar: true,
            header: None,
            menu: None,
        }
    }

    /// The name drawn on the bar's item `i`.
    fn item(&self, i: u8) -> String {
        match self.which {
            Which::EngineTabs | Which::DesignTabs => format!("tab {i}"),
            Which::EngineSide | Which::DesignSide => format!("side {i}"),
        }
    }

    fn view(&self) -> Element<'static, Msg> {
        let tokens = snora::design::Tokens::light();
        let page: Element<'static, Msg> = column((0..self.controls).map(|i| {
            snora::control(text(format!("page {i}")))
                .on_press(Msg::Other)
                .into()
        }))
        .into();
        let tabs = || TabBar {
            tabs: (0..3)
                .map(|i| Tab {
                    id: i,
                    label: format!("tab {i}"),
                    icon: None,
                })
                .collect(),
            active: self.active,
        };
        let side = || SideBar {
            items: (0..3)
                .map(|i| SideBarItem {
                    view_id: i,
                    icon: "*".into(),
                    tooltip: format!("side {i}"),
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
                snora::control(text(format!("head {i}")))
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
            let menu = Menu {
                id: 0,
                label: "File".into(),
                icon: None,
                items: vec![MenuItem {
                    menu_id: 0,
                    id: 0,
                    label: "Item".into(),
                    icon: None,
                }],
            };
            let open_id = open.then_some(0u8);
            layout = layout.header(snora::widget::app_header(
                "App",
                vec![menu],
                &Msg::Menu,
                open_id.as_ref(),
                None,
                Ltr,
            ));
            if open {
                layout = layout.on_close_menus(Msg::Menu(MenuAction::MenuPressed(0)));
            }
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

/// A header menu trigger covers the page while its menu is open, so closing it follows the rule for closing any cover
/// (RFC-119): focus returns to the trigger, **unless the page now has a different number of controls**. The last row is
/// that rule, not a choice made here.
#[test]
fn a_menu_trigger_gets_focus_back_when_its_menu_closes() {
    for which in [Which::EngineSide, Which::DesignSide] {
        for (choose, after, want) in [(false, 2, "File"), (true, 2, "File"), (true, 3, "nothing")] {
            let mut s = Scene::new(which, 2);
            s.menu = Some(false);
            let mut rig = Rig::new(s.view());
            tab_to(&mut rig, "File");
            rig.enter();
            s.menu = Some(true);
            let mut rig = rig.rebuilt(s.view());
            assert_eq!(focused(&mut rig), "nothing", "{which:?}: the menu is open");
            if choose {
                rig.key(Named::ArrowDown);
                rig.redraw();
                // The dropdown lies over the page, so the page text under the item is named with it.
                assert!(focused(&mut rig).ends_with("Item"), "{which:?}: premise");
                rig.enter();
                assert!(
                    matches!(
                        rig.messages.last(),
                        Some(Msg::Menu(MenuAction::MenuItemPressed { .. }))
                    ),
                    "{which:?}: premise: {:?}",
                    rig.messages.last()
                );
            } else {
                rig.key(Named::Escape);
            }
            s.menu = Some(false);
            s.controls = after;
            let mut rig = rig.rebuilt(s.view());
            assert_eq!(
                focused(&mut rig),
                want,
                "{which:?}, an item chosen: {choose}, page 2 -> {after}"
            );
        }
    }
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
