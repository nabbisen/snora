//! An open menu is distinguished by its dropdown (RFC-103 R-1).
//!
//! "Open" is one of the states `snora-widgets`' state register covers,
//! and its cue is a shape: the dropdown's items exist in the rendered
//! tree when the menu is active and not when it is not. Nothing asserted
//! that. The menu tests in `render_semantics.rs` look like they do, but
//! they cover the **engine's** menu layers — the `context_menu` slot, the
//! backdrop, the close sink — which is a different code path from
//! `snora_widgets::menu::render_menu` and its `if !is_active` early
//! return.
//!
//! Rendered rather than structural, because the cue is the item's
//! presence, and a user's evidence that the menu is open is that the
//! items are there and can be pressed.

#![cfg(feature = "widgets")]

use iced_test::simulator;

use snora::{Menu, MenuAction, MenuItem};

const TRIGGER: &str = "File";
const ITEM: &str = "Open";

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Menu(MenuAction<u8, u8>),
}

static ON_MENU: fn(MenuAction<u8, u8>) -> Msg = Msg::Menu;

fn menu() -> Menu<u8, u8> {
    Menu {
        id: 0,
        label: TRIGGER.to_owned(),
        icon: None,
        items: vec![MenuItem {
            menu_id: 0,
            id: 7,
            label: ITEM.to_owned(),
            icon: None,
        }],
    }
}

/// Closed: the trigger is there, the dropdown is not.
#[test]
fn a_closed_menu_draws_no_dropdown() {
    let mut ui = simulator(snora::widget::render_menu(
        menu(),
        &ON_MENU,
        false,
        snora::LayoutDirection::Ltr,
    ));
    ui.find(TRIGGER)
        .expect("a closed menu still draws its trigger");
    assert!(
        ui.find(ITEM).is_err(),
        "a closed menu drew its dropdown item {ITEM:?} — the open state's only cue is that the \
         dropdown exists, so drawing it while closed leaves nothing to distinguish the two",
    );
}

/// Open: the dropdown is there, and its items are pressable.
#[test]
fn an_open_menu_draws_its_dropdown() {
    let mut ui = simulator(snora::widget::render_menu(
        menu(),
        &ON_MENU,
        true,
        snora::LayoutDirection::Ltr,
    ));
    ui.find(ITEM)
        .expect("an open menu draws its dropdown items — the cue for the open state");

    ui.click(ITEM).expect("a dropdown item is pressable");
    let messages: Vec<Msg> = ui.into_messages().collect();
    assert!(
        messages.contains(&Msg::Menu(MenuAction::MenuItemPressed {
            menu_id: 0,
            menu_item_id: 7,
        })),
        "pressing a dropdown item must emit its action; got {messages:?}",
    );
}

// ---- P31 (M-006): the published `menu_id` is the item's ------------------------------------------------------------

mod common;
use common::removal::Rig;
use iced::keyboard::key::Named::ArrowDown;
use snora::{AppLayout, LayoutDirection};

/// The menu's own id and its item's `menu_id`, **set apart** (every other test sets the two equal).
const MENU_ID: u8 = 3;
const ITEMS_MENU_ID: u8 = 4;
const ITEM_ID: u8 = 7;

fn menu_with_apart_ids() -> Menu<u8, u8> {
    Menu {
        id: MENU_ID,
        label: TRIGGER.to_owned(),
        icon: None,
        items: vec![MenuItem {
            menu_id: ITEMS_MENU_ID,
            id: ITEM_ID,
            label: ITEM.to_owned(),
            icon: None,
        }],
    }
}

/// The header with its one menu open.
fn header_open() -> iced::Element<'static, Msg> {
    snora::widget::app_header(
        "App",
        vec![menu_with_apart_ids()],
        &ON_MENU,
        Some(&MENU_ID),
        None,
        LayoutDirection::Ltr,
    )
}

/// **P31 (M-006). Pressing an item publishes the item's `menu_id`, not its menu's `id`**: `MenuItem::menu_id` is what
/// `MenuAction::MenuItemPressed` carries (the rustdoc of `MenuItem`). A menu whose `id` is 3 holds an item whose
/// `menu_id` is 4; a click on the item and Enter on it, both through `app_header` (Enter through `snora::render`, whose
/// layer stack answers the dropdown's keys), must each publish `MenuItemPressed { menu_id: 4, menu_item_id: 7 }` and
/// nothing else.
///
/// **What it would not catch:** a menu whose items' `menu_id` differ from one another (one item here), and the context
/// menu slot, which is the application's own element and not built from a `Menu`.
#[test]
fn pressing_an_item_publishes_the_items_menu_id_not_its_menus_id() {
    let want = Msg::Menu(MenuAction::MenuItemPressed {
        menu_id: 4,
        menu_item_id: 7,
    });

    // A click.
    let mut ui = simulator(header_open());
    ui.click(ITEM)
        .expect("the open header menu draws its item, and the item can be clicked");
    let clicked: Vec<Msg> = ui.into_messages().collect();
    assert_eq!(
        clicked,
        vec![want.clone()],
        "a click on the item published {clicked:?}: `MenuItemPressed` must carry the item's `menu_id` (4), \
         not the menu's `id` (3)"
    );

    // Enter.
    let mut rig = Rig::new(snora::render(
        AppLayout::new(iced::widget::text("Page").into()).header(header_open()),
    ));
    rig.named(ArrowDown, false);
    let n = rig.targets().len();
    assert_eq!(
        rig.focused(),
        vec![n - 1],
        "the premise: ↓ focuses the dropdown's one item, the last target (targets: {n})"
    );
    rig.messages.clear();
    rig.enter();
    assert_eq!(
        rig.messages,
        vec![want],
        "Enter on the item: `MenuItemPressed` must carry the item's `menu_id` (4), not the menu's `id` (3)"
    );
}
