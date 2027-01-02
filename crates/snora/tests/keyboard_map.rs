//! The Keyboard map lists every key the code binds, and binds every key it lists (0.68, H14; the 0.62 audit's A-074).
//!
//! `docs/src/guides/keyboard.md`'s first table ("The keys") is read as text, into a set of chords per platform. The other
//! set is **what the code answers**, read by asking it, never by reading its source:
//!
//! | what | asked how |
//! |---|---|
//! | the shortcuts router (`Shortcuts::routes()` and its keys), both platforms | the engine's own router, through the runtime's interface: **every key in a wide candidate grid, with every one of the 16 modifier combinations**, is pressed; a key is bound if it publishes a route |
//! | `↓ ↑ Home End` in an open menu (`MenuKeys`) | the same grid, on an open `app_header` dropdown: a key is bound if the menu captures it |
//! | `Tab`, `Shift+Tab` (`render`'s own answer, RFC-161) | the same grid with every modifier combination, on a rendered page with two controls: a key is bound if it is taken and focus moves |
//! | `PgUp`, `PgDn`, `Home`, `End` (`render`'s own answer, RFC-169) | the same grid with every modifier combination, on a page that is one text which scrolls: a key is bound if it is taken |
//! | `F6`, `Shift+F6` (`snora::keyboard::cycle_zones`) | the public function, over the grid, with no modifier and with Shift |
//! | `Enter`, `Space` (a press) | the same grid with a `snora::control` focused: a key is bound if the control publishes its message |
//! | `Escape` | the same grid with a dialog open and an escape message: a key is bound if it publishes it |
//!
//! **No place needs source text**: every binding is reachable through the API or the rendered tree. (The register
//! asked for source text only where nothing exposes a binding; there is no such place, so none is read.) What the grid
//! cannot see is a key outside it: the grid is every named key a keyboard has that iced reports by name, F1 to F12, the
//! ten digits, the 26 letters and the punctuation keys, which is where a binding would go.
//!
//! Two normalisations, each stated in the book's own table:
//! - **Shift does not count for a press** (`Enter` and `Space`, row 2): `Shift+Enter` presses, and the table lists `Enter`.
//! - **`cycle_zones` is asked with no modifier and with Shift only.** `Ctrl+F6` is also "next zone"
//!   (`other_modifiers_alongside_f6_do_not_change_direction`) and the table lists the key, so the other modifiers are not
//!   claimed.
//!
//! **Escape is asked with all sixteen combinations**, like the router: the Escape field closes an overlay whatever is held
//! (measured), and the table says so in the phrase "(with or without modifiers)", which the parser reads as the key under every
//! combination. Until the row says it, the test fails with the fifteen modified chords named.
//! The router, the menu, the press and Escape are asked with all sixteen.
//!
//! A key in the book and not in the code, or in the code and not in the book, fails with its name and platform.

#![cfg(all(feature = "widgets", feature = "design"))]

mod common;
use common::removal::Rig;

use std::collections::BTreeSet;

use iced::Element;
use iced::keyboard::key::{Code, Named, Physical};
use iced::keyboard::{Key, Modifiers};
use iced::widget::{column, text};
use iced_runtime::core::event::Status;

use snora::keyboard::{Digits, Platform, Shortcuts};
use snora::{
    AppLayout, BreadcrumbAction, Crumb, Dialog, Menu, MenuAction, MenuItem, Tab, TabAction, TabBar,
};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Tab(u8),
    Crumb(u8),
    Pressed,
    EscapeModal,
    Menu(MenuAction<u8, u8>),
}

static ON_TAB: fn(TabAction<u8>) -> Msg = |a| {
    let TabAction::Pressed(i) = a;
    Msg::Tab(i)
};
static ON_CRUMB: fn(BreadcrumbAction<u8>) -> Msg = |a| {
    let BreadcrumbAction::Pressed(i) = a;
    Msg::Crumb(i)
};
static ON_MENU: fn(MenuAction<u8, u8>) -> Msg = Msg::Menu;

// ---- the candidate grid ----------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
enum Cand {
    Named(Named),
    /// A key by its physical position, with the logical character a QWERTY layout makes of it.
    Code(Code, &'static str),
}

fn grid() -> Vec<Cand> {
    use Named::*;
    let mut v: Vec<Cand> = [
        Tab, PageUp, PageDown, Home, End, ArrowUp, ArrowDown, ArrowLeft, ArrowRight, Enter, Space,
        Escape, Backspace, Delete, Insert, F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12,
    ]
    .into_iter()
    .map(Cand::Named)
    .collect();
    let digits = [
        (Code::Digit0, "0"),
        (Code::Digit1, "1"),
        (Code::Digit2, "2"),
        (Code::Digit3, "3"),
        (Code::Digit4, "4"),
        (Code::Digit5, "5"),
        (Code::Digit6, "6"),
        (Code::Digit7, "7"),
        (Code::Digit8, "8"),
        (Code::Digit9, "9"),
    ];
    v.extend(digits.map(|(c, s)| Cand::Code(c, s)));
    let letters = [
        (Code::KeyA, "a"),
        (Code::KeyB, "b"),
        (Code::KeyC, "c"),
        (Code::KeyD, "d"),
        (Code::KeyE, "e"),
        (Code::KeyF, "f"),
        (Code::KeyG, "g"),
        (Code::KeyH, "h"),
        (Code::KeyI, "i"),
        (Code::KeyJ, "j"),
        (Code::KeyK, "k"),
        (Code::KeyL, "l"),
        (Code::KeyM, "m"),
        (Code::KeyN, "n"),
        (Code::KeyO, "o"),
        (Code::KeyP, "p"),
        (Code::KeyQ, "q"),
        (Code::KeyR, "r"),
        (Code::KeyS, "s"),
        (Code::KeyT, "t"),
        (Code::KeyU, "u"),
        (Code::KeyV, "v"),
        (Code::KeyW, "w"),
        (Code::KeyX, "x"),
        (Code::KeyY, "y"),
        (Code::KeyZ, "z"),
    ];
    v.extend(letters.map(|(c, s)| Cand::Code(c, s)));
    let punctuation = [
        (Code::BracketLeft, "["),
        (Code::BracketRight, "]"),
        (Code::Minus, "-"),
        (Code::Equal, "="),
        (Code::Comma, ","),
        (Code::Period, "."),
        (Code::Slash, "/"),
        (Code::Backslash, "\\"),
        (Code::Semicolon, ";"),
        (Code::Quote, "'"),
        (Code::Backquote, "`"),
    ];
    v.extend(punctuation.map(|(c, s)| Cand::Code(c, s)));
    v
}

/// All sixteen combinations of Shift, Ctrl, Alt and Logo.
fn combos() -> Vec<Modifiers> {
    (0..16u8)
        .map(|bits| {
            let mut m = Modifiers::empty();
            if bits & 1 != 0 {
                m |= Modifiers::SHIFT;
            }
            if bits & 2 != 0 {
                m |= Modifiers::CTRL;
            }
            if bits & 4 != 0 {
                m |= Modifiers::ALT;
            }
            if bits & 8 != 0 {
                m |= Modifiers::LOGO;
            }
            m
        })
        .collect()
}

/// The book's name for a key, so the two sets are written the same way.
fn key_name(cand: Cand) -> String {
    match cand {
        Cand::Named(Named::ArrowDown) => "↓".into(),
        Cand::Named(Named::ArrowUp) => "↑".into(),
        Cand::Named(Named::ArrowLeft) => "←".into(),
        Cand::Named(Named::ArrowRight) => "→".into(),
        Cand::Named(Named::PageDown) => "PgDn".into(),
        Cand::Named(Named::PageUp) => "PgUp".into(),
        Cand::Named(n) => format!("{n:?}"),
        Cand::Code(_, s) => s.to_uppercase(),
    }
}

/// `Ctrl+Alt+Shift+Cmd+Key`, in that order, so a chord has one spelling.
fn chord(modifiers: Modifiers, key: &str) -> String {
    let mut parts = Vec::new();
    if modifiers.control() {
        parts.push("Ctrl");
    }
    if modifiers.alt() {
        parts.push("Alt");
    }
    if modifiers.shift() {
        parts.push("Shift");
    }
    if modifiers.logo() {
        parts.push("Cmd");
    }
    parts.push(key);
    parts.join("+")
}

fn press(rig: &mut Rig<Msg>, cand: Cand, modifiers: Modifiers) -> Status {
    rig.messages.clear();
    match cand {
        Cand::Named(n) => rig.press(Key::Named(n), modifiers),
        Cand::Code(code, logical) => rig.press_on(
            Key::Character(logical.into()),
            Physical::Code(code),
            modifiers,
        ),
    }
}

// ---- the code's side -------------------------------------------------------------------------

fn tab_bar(count: u8) -> TabBar<u8> {
    TabBar {
        tabs: (0..count)
            .map(|i| Tab {
                id: i,
                label: format!("T{i}"),
                icon: None,
            })
            .collect(),
        active: 1,
    }
}

fn crumbs() -> Vec<Crumb<u8>> {
    vec![
        Crumb::ancestor(0, "Root"),
        Crumb::ancestor(1, "Mid"),
        Crumb::leaf(2, "Here"),
    ]
}

/// The router's keys on `platform`. Nine tabs, so each digit reaches its own tab; the crumbs give the parent route.
fn router_keys(platform: Platform) -> BTreeSet<String> {
    let build = || {
        let body: Element<'static, Msg> = column![
            snora::widget::app_tab_bar(tab_bar(9), &ON_TAB, snora::LayoutDirection::Ltr),
            snora::widget::app_breadcrumb(crumbs(), &ON_CRUMB, snora::LayoutDirection::Ltr),
            text("page"),
        ]
        .into();
        let shortcuts = Shortcuts::new()
            .platform(platform)
            .tabs(&tab_bar(9), &ON_TAB)
            .crumbs(&crumbs(), &ON_CRUMB)
            .digits(Digits::Tabs);
        Rig::new(snora::render(AppLayout::new(body).shortcuts(shortcuts)))
    };
    let mut rig = build();
    let mut found = BTreeSet::new();
    for cand in grid() {
        for modifiers in combos() {
            let status = press(&mut rig, cand, modifiers);
            if !rig.messages.is_empty() {
                found.insert(chord(modifiers, &key_name(cand)));
            }
            if status == Status::Captured {
                // A captured key may have moved focus (Tab does), and a focused control answers Enter and Space with a message that is
                // not a route: start again from the same state.
                rig = build();
            }
        }
    }
    found
}

/// What an open snora menu captures, on any platform.
fn menu_keys() -> BTreeSet<String> {
    let menu = || Menu {
        id: 0,
        label: "File".into(),
        icon: None,
        items: (0..3)
            .map(|i| MenuItem {
                menu_id: 0,
                id: i,
                label: format!("Item {i}"),
                icon: None,
            })
            .collect(),
    };
    let view = move || {
        let header = snora::widget::app_header(
            "App",
            vec![menu()],
            &ON_MENU,
            Some(&0u8),
            None,
            snora::LayoutDirection::Ltr,
        );
        snora::render(AppLayout::new(Element::from(text("page"))).header(header))
    };
    let mut rig = Rig::new(view());
    let mut found = BTreeSet::new();
    for cand in grid() {
        // Tab is the page's and not the menu's (RFC-161): `tab_keys` asks about it.
        if matches!(cand, Cand::Named(Named::Tab)) {
            continue;
        }
        for modifiers in combos() {
            let status = press(&mut rig, cand, modifiers);
            if status == Status::Captured {
                found.insert(chord(modifiers, &key_name(cand)));
                // A captured key moved focus; start again from the same state.
                rig = Rig::new(view());
            }
        }
    }
    found
}

/// What `cycle_zones` answers, asked directly, with no modifier and with Shift.
fn function_keys() -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for cand in grid() {
        let Cand::Named(named) = cand else { continue };
        for modifiers in [Modifiers::empty(), Modifiers::SHIFT] {
            if snora::keyboard::cycle_zones(Key::Named(named), modifiers).is_some() {
                found.insert(chord(modifiers, &key_name(cand)));
            }
        }
    }
    found
}

/// What moves focus on a rendered page (RFC-161: **`render` answers Tab**, asked through the interface like the others, and not the
/// function that was once the application's route for it): the key is taken, and the focus targets that hold focus change. The probe
/// sees both answers: a key nothing takes is `Ignored` and moves nothing, and `Ctrl+Tab` is the router's, not Tab.
fn tab_keys() -> BTreeSet<String> {
    let view = || {
        let body: Element<'static, Msg> = column![
            snora::control(text("One"), snora::LayoutDirection::Ltr).on_press(Msg::Pressed),
            snora::control(text("Two"), snora::LayoutDirection::Ltr).on_press(Msg::Pressed),
        ]
        .into();
        snora::render(AppLayout::new(body))
    };
    let mut rig = Rig::new(view());
    let mut found = BTreeSet::new();
    for cand in grid() {
        for modifiers in combos() {
            let before = rig.focused();
            let status = press(&mut rig, cand, modifiers);
            if status == Status::Captured && rig.focused() != before {
                found.insert(chord(modifiers, &key_name(cand)));
                // Start again from the same state: focus moved.
                rig = Rig::new(view());
            }
        }
    }
    found
}

/// What is taken on a page that is one text which scrolls (RFC-169). Tab is taken there too: the text is a stop.
fn page_keys() -> BTreeSet<String> {
    let view = || {
        let long = text("a line of a long text\n".repeat(200));
        snora::render(AppLayout::new(Element::<'static, Msg>::from(
            iced::widget::scrollable(long).height(300),
        )))
    };
    let mut rig = Rig::new(view());
    let mut found = BTreeSet::new();
    for cand in grid() {
        for modifiers in combos() {
            if press(&mut rig, cand, modifiers) == Status::Captured {
                found.insert(chord(modifiers, &key_name(cand)));
            }
        }
    }
    found
}

/// What presses a focused `snora::control`, with Shift left out (it does not count).
fn press_keys() -> BTreeSet<String> {
    let body: Element<'static, Msg> = snora::control(text("Go"), snora::LayoutDirection::Ltr)
        .on_press(Msg::Pressed)
        .into();
    let mut rig = Rig::new(snora::render(AppLayout::new(body)));
    let mut found = BTreeSet::new();
    for cand in grid() {
        for modifiers in combos() {
            // The control has focus for each key: a key that moves it (Tab) must not hide the keys after it.
            rig.focus_at(0);
            press(&mut rig, cand, modifiers);
            if rig.messages == vec![Msg::Pressed] {
                found.insert(chord(modifiers - Modifiers::SHIFT, &key_name(cand)));
            }
        }
    }
    found
}

/// What publishes an escape message with a dialog open.
fn escape_keys() -> BTreeSet<String> {
    let layout = AppLayout::new(Element::from(text("page"))).dialog(
        Dialog::new(text("dialog").into()),
        snora::Closes::EscapeOnly(Msg::EscapeModal),
    );
    let mut rig = Rig::new(snora::render(layout));
    let mut found = BTreeSet::new();
    for cand in grid() {
        for modifiers in combos() {
            press(&mut rig, cand, modifiers);
            if rig.messages == vec![Msg::EscapeModal] {
                found.insert(chord(modifiers, &key_name(cand)));
            }
        }
    }
    found
}

fn the_code_binds(platform: Platform) -> BTreeSet<String> {
    let mut all = router_keys(platform);
    all.extend(menu_keys());
    all.extend(function_keys());
    all.extend(tab_keys());
    all.extend(page_keys());
    all.extend(press_keys());
    all.extend(escape_keys());
    all
}

// ---- the book's side -------------------------------------------------------------------------

/// The chords of one cell of the table: each backticked span, with `` `Ctrl+1`…`Ctrl+9` `` expanded.
fn chords_in(cell: &str) -> Vec<String> {
    let parts: Vec<&str> = cell.split('`').collect();
    let mut spans = Vec::new();
    let mut chords = Vec::new();
    let mut i = 1;
    while i < parts.len() {
        let span = parts[i];
        if parts.get(i + 1).is_some_and(|s| s.trim() == "…") && i + 2 < parts.len() {
            let end = parts[i + 2];
            let (prefix, from) = span.rsplit_once('+').expect("a range of chords");
            let (_, to) = end.rsplit_once('+').expect("a range of chords");
            let (from, to): (u8, u8) = (from.parse().unwrap(), to.parse().unwrap());
            for n in from..=to {
                spans.push(format!("{prefix}+{n}"));
            }
            i += 4;
        } else {
            if parts
                .get(i + 1)
                .is_some_and(|s| s.contains("with or without modifiers"))
            {
                // `Escape` (with or without modifiers): the key, under every one of the sixteen combinations.
                let key = normalise(span);
                for modifiers in combos() {
                    chords.push(chord(modifiers, &key));
                }
            } else {
                spans.push(span.to_owned());
            }
            i += 2;
        }
    }
    chords.extend(spans.iter().map(|s| normalise(s)));
    chords
}

/// A chord as the book writes it, in the one spelling `chord` uses.
fn normalise(written: &str) -> String {
    let mut modifiers = Modifiers::empty();
    let mut rest = written;
    // The key is whatever follows the last `+`; it is never `+` itself in the table.
    let mut key = written;
    while let Some((head, tail)) = rest.split_once('+') {
        match head {
            "Ctrl" | "Control" => modifiers |= Modifiers::CTRL,
            "Alt" => modifiers |= Modifiers::ALT,
            "Shift" => modifiers |= Modifiers::SHIFT,
            "Cmd" => modifiers |= Modifiers::LOGO,
            other => {
                panic!("the table has a modifier this test does not know: {other:?} in {written:?}")
            }
        }
        key = tail;
        rest = tail;
    }
    // A one-character key is the uppercase of itself (`]`, `1`); a named key is written as the code names it.
    let key = if key.chars().count() == 1 {
        key.to_uppercase()
    } else {
        key.to_owned()
    };
    chord(modifiers, &key)
}

/// The table "The keys": per platform, the chords it lists.
fn the_book_lists(platform: Platform) -> BTreeSet<String> {
    let book = include_str!("../../../docs/src/guides/keyboard.md");
    let start = book
        .find("| Keys (Windows, Linux) |")
        .expect("the key table's header");
    let mut found = BTreeSet::new();
    for line in book[start..].lines().skip(2) {
        if !line.starts_with('|') {
            break;
        }
        let cells: Vec<&str> = line.split('|').collect();
        let (other, mac) = (cells[1], cells[2]);
        let cell = match platform {
            Platform::MacOs if !mac.trim().starts_with("the same") => mac,
            _ => other,
        };
        found.extend(chords_in(cell));
    }
    found
}

#[test]
fn the_keyboard_map_lists_every_key_the_code_binds_and_binds_every_key_it_lists() {
    let mut off = Vec::new();
    for platform in [Platform::Other, Platform::MacOs] {
        let code = the_code_binds(platform);
        let book = the_book_lists(platform);
        println!("\n{platform:?}\n  code: {code:?}\n  book: {book:?}");
        for key in code.difference(&book) {
            off.push(format!(
                "{platform:?}: the code binds {key}, and the table does not list it"
            ));
        }
        for key in book.difference(&code) {
            off.push(format!(
                "{platform:?}: the table lists {key}, and the code does not bind it"
            ));
        }
    }
    assert!(
        off.is_empty(),
        "the Keyboard map and the code disagree:\n  {}",
        off.join("\n  ")
    );
}
