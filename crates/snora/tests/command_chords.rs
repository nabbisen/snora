//! A command chord never types: a key press with Ctrl (Cmd on macOS) and without Alt reaches what `render` draws with no `text`.
//!
//! iced 0.14's `text_input` and `text_editor` type the character a key press carries **whatever the modifiers**, and keep the key.
//! On X11 `Ctrl+1`, `Ctrl+9`, `Ctrl+0`, `Ctrl+Minus` and `Ctrl+Equal` carry their characters, so a focused field typed them, snora's
//! `Ctrl+1` and `Ctrl+9` did nothing, and an application's own listener never heard the chord. These presses carry the `text` a real
//! window sends (`Rig::press_typing`).
//!
//! **Every "nothing was typed" below has a premise:** a plain key typed into that same field first, so the field had the focus.
#![cfg(feature = "widgets")]
mod common;

use common::removal::Rig;
use iced::keyboard::key::{Code, Named, Physical};
use iced::keyboard::{Key, Modifiers};
use iced::widget::{column, text_editor, text_input};
use iced::{Element, Size, event::Status};
use iced_runtime::core::clipboard::{self, Clipboard};
use iced_runtime::core::widget::{Id, operation::focusable};
use snora::keyboard::{Digits, Shortcuts};
use snora::{AppLayout, Dialog, Sheet, Tab, TabAction, TabBar, render};

const WINDOW: Size = Size::new(800.0, 600.0);
const CMD: Modifiers = Modifiers::COMMAND;

#[derive(Clone, Debug, PartialEq)]
enum Msg {
    Typed(String),
    Edited,
    Tab(u8),
}

fn on_tab(action: TabAction<u8>) -> Msg {
    match action {
        TabAction::Pressed(id) => Msg::Tab(id),
    }
}
const ON_TAB: fn(TabAction<u8>) -> Msg = on_tab;

fn tabs() -> TabBar<u8> {
    TabBar {
        tabs: (1..=3)
            .map(|i| Tab {
                id: i,
                label: format!("Tab {i}"),
                icon: None,
            })
            .collect(),
        active: 1,
    }
}

fn field(value: &str) -> Element<'static, Msg> {
    text_input("type here", value)
        .id("field")
        .on_input(Msg::Typed)
        .into()
}

fn page(content: Element<'static, Msg>) -> AppLayout<Element<'static, Msg>, Msg> {
    let body: Element<'static, Msg> = column![
        snora::widget::app_tab_bar(tabs(), &ON_TAB, snora::LayoutDirection::Ltr),
        content
    ]
    .spacing(8)
    .into();
    AppLayout::new(body).shortcuts(Shortcuts::new().tabs(&tabs(), &ON_TAB).digits(Digits::Tabs))
}

/// A clipboard that holds what was written to it.
#[derive(Default)]
struct Board(Option<String>);

impl Clipboard for Board {
    fn read(&self, _: clipboard::Kind) -> Option<String> {
        self.0.clone()
    }
    fn write(&mut self, _: clipboard::Kind, contents: String) {
        self.0 = Some(contents);
    }
}

fn press(rig: &mut Rig<Msg>, key: &str, code: Code, mods: Modifiers, text: &str) -> Status {
    rig.messages.clear();
    rig.press_typing(
        Key::Character(key.into()),
        Physical::Code(code),
        mods,
        Some(text),
        &mut Board::default(),
    )
}

fn focused(root: Element<'static, Msg>) -> Rig<Msg> {
    let mut rig = Rig::sized(root, WINDOW);
    rig.run(Box::new(focusable::focus::<()>(Id::new("field"))));
    rig.redraw();
    rig
}

/// The premise: a plain `a` lands in the field.
fn assert_types(rig: &mut Rig<Msg>, name: &str) {
    press(rig, "a", Code::KeyA, Modifiers::empty(), "a");
    assert!(
        matches!(rig.messages.as_slice(), [Msg::Typed(v)] if v.ends_with('a')),
        "{name}: the premise, a plain key types into the field: {:?}",
        rig.messages
    );
}

/// The keys xkb leaves as characters under Ctrl, with what a window sends for each.
const CHORDS: [(&str, Code, &str); 7] = [
    ("1", Code::Digit1, "1"),
    ("9", Code::Digit9, "9"),
    ("0", Code::Digit0, "0"),
    ("-", Code::Minus, "-"),
    ("=", Code::Equal, "="),
    ("=", Code::Equal, "+"),
    ("+", Code::NumpadAdd, "+"),
];

#[test]
fn ctrl_1_and_ctrl_9_change_tab_from_a_focused_field() {
    for (key, code, tab) in [("1", Code::Digit1, 1), ("9", Code::Digit9, 3)] {
        let mut rig = focused(render(page(field("hello"))));
        assert_types(&mut rig, key);
        press(&mut rig, key, code, CMD, key);
        assert_eq!(
            rig.messages,
            [Msg::Tab(tab)],
            "Ctrl+{key} in a focused field"
        );
    }
}

/// **The rig's own `press_on` sees it too.** `press_on` sends the `text` a keyboard sends (`common::removal::keyboard_text`), so a
/// test of a chord written with it sees what a focused field types. The premise is a plain key typed through the same `press_on`:
/// with a rig that sent no text, it fails, and nothing below it could have failed.
#[test]
fn press_on_ctrl_1_in_a_focused_field_types_nothing() {
    let mut rig = focused(render(page(field("hello"))));
    rig.messages.clear();
    rig.press_on(
        Key::Character("b".into()),
        Physical::Code(Code::KeyB),
        Modifiers::empty(),
    );
    assert!(
        matches!(rig.messages.as_slice(), [Msg::Typed(v)] if v.ends_with('b')),
        "the premise, a plain key through press_on types into the field: {:?}",
        rig.messages
    );
    rig.messages.clear();
    rig.press_on(
        Key::Character("1".into()),
        Physical::Code(Code::Digit1),
        CMD,
    );
    assert_eq!(
        rig.messages,
        [Msg::Tab(1)],
        "press_on(Ctrl+1) in a focused field: the tab, and nothing typed"
    );
}

/// With no route for it, the chord is left alone: nothing typed, and the key **Ignored**, which is what
/// `iced::keyboard::listen` delivers to an application.
#[test]
fn an_application_listener_hears_a_chord_beside_a_focused_field() {
    for (key, code, text) in &CHORDS[2..] {
        let mut rig = focused(render(page(field("hello"))));
        assert_types(&mut rig, text);
        let status = press(&mut rig, key, *code, CMD, text);
        assert_eq!(rig.messages, [], "Ctrl+{text} types nothing");
        assert_eq!(status, Status::Ignored, "Ctrl+{text} reaches the listener");
    }
}

#[test]
fn copy_cut_paste_and_select_all_still_work() {
    let mut rig = focused(render(page(field("hello"))));
    let mut board = Board::default();
    let chord = |rig: &mut Rig<Msg>, key: &str, code: Code, text: &str, board: &mut Board| {
        rig.messages.clear();
        rig.press_typing(
            Key::Character(key.into()),
            Physical::Code(code),
            CMD,
            Some(text),
            board,
        )
    };
    chord(&mut rig, "a", Code::KeyA, "\u{1}", &mut board);
    chord(&mut rig, "c", Code::KeyC, "\u{3}", &mut board);
    assert_eq!(board.0.as_deref(), Some("hello"), "Ctrl+A then Ctrl+C");
    chord(&mut rig, "x", Code::KeyX, "\u{18}", &mut board);
    assert_eq!(rig.messages, [Msg::Typed(String::new())], "Ctrl+X");
    board.0 = Some("world".into());
    chord(&mut rig, "v", Code::KeyV, "\u{16}", &mut board);
    assert_eq!(rig.messages, [Msg::Typed("world".into())], "Ctrl+V");
}

/// AltGr arrives as Ctrl and Alt on Windows, and types.
#[test]
fn alt_gr_shift_and_plain_keys_still_type() {
    for (name, mods) in [
        ("AltGr (Ctrl+Alt)", Modifiers::CTRL | Modifiers::ALT),
        ("Command+Alt", CMD | Modifiers::ALT),
        ("Alt", Modifiers::ALT),
        ("Shift", Modifiers::SHIFT),
        ("no modifier", Modifiers::empty()),
    ] {
        let mut rig = focused(render(page(field("hello"))));
        press(&mut rig, "q", Code::KeyQ, mods, "@");
        assert_eq!(rig.messages, [Msg::Typed("hello@".into())], "{name}");
    }
}

#[test]
fn a_text_editor_does_not_type_a_chord_either() {
    let content: &'static text_editor::Content = Box::leak(Box::new(text_editor::Content::new()));
    let editor: Element<'static, Msg> = text_editor(content)
        .id("field")
        .on_action(|_| Msg::Edited)
        .into();
    let mut rig = focused(render(page(editor)));
    press(&mut rig, "a", Code::KeyA, Modifiers::empty(), "a");
    assert_eq!(
        rig.messages,
        [Msg::Edited],
        "the premise: a plain key edits"
    );
    press(&mut rig, "1", Code::Digit1, CMD, "1");
    assert_eq!(rig.messages, [Msg::Tab(1)], "Ctrl+1 in a focused editor");
}

/// The other places a field can be: the header, a dialog, a sheet, the header menu's layer, and an iced overlay (a dropdown, which
/// iced updates apart from the tree it belongs to).
fn surfaces() -> Vec<(&'static str, Element<'static, Msg>)> {
    let empty = || column![].into();
    vec![
        ("header", render(page(empty()).header(field("hello")))),
        (
            "dialog",
            render(page(empty()).dialog(Dialog::new(field("hello")), snora::Closes::FromInside)),
        ),
        (
            "sheet",
            render(page(empty()).sheet(Sheet::new(field("hello")), snora::Closes::FromInside)),
        ),
        (
            "header menu",
            render(page(empty()).header_menu(field("hello"), Msg::Edited)),
        ),
        (
            "an iced overlay",
            render(page(
                snora_interaction::MenuAnchor::new(
                    iced::widget::text("anchor"),
                    Some(iced::widget::container(field("hello")).width(300).into()),
                    false,
                    0.0,
                )
                .into(),
            )),
        ),
    ]
}

#[test]
fn a_field_on_any_surface_types_no_chord() {
    for (name, root) in surfaces() {
        let mut rig = focused(root);
        assert_types(&mut rig, name);
        for (key, code, text) in CHORDS {
            press(&mut rig, key, code, CMD, text);
            assert!(
                !rig.messages.iter().any(|m| matches!(m, Msg::Typed(_))),
                "{name}: Ctrl+{text} typed: {:?}",
                rig.messages
            );
        }
        // Still the same field, with nothing but the premise's `a` added.
        press(&mut rig, "b", Code::KeyB, Modifiers::empty(), "b");
        assert_eq!(rig.messages, [Msg::Typed("helloab".into())], "{name}");
    }
}

#[cfg(feature = "design")]
#[test]
fn the_design_path_keeps_the_same_rule() {
    use snora::design::{Tokens, render::render};
    let tokens = Tokens::light();
    for (name, layout) in [
        ("design page", page(field("hello"))),
        (
            "design dialog",
            page(column![].into()).dialog(Dialog::new(field("hello")), snora::Closes::FromInside),
        ),
    ] {
        let mut rig = focused(render(layout, &tokens));
        assert_types(&mut rig, name);
        press(&mut rig, "9", Code::Digit9, CMD, "9");
        assert!(
            !rig.messages.iter().any(|m| matches!(m, Msg::Typed(_))),
            "{name}: {:?}",
            rig.messages
        );
    }
}

/// A named key keeps its meaning: Ctrl+Backspace still deletes a word.
#[test]
fn a_named_key_is_not_touched() {
    let mut rig = focused(render(page(field("hello"))));
    let status = rig.press_typing(
        Key::Named(Named::Backspace),
        Physical::Code(Code::Backspace),
        CMD,
        Some("\u{8}"),
        &mut Board::default(),
    );
    assert_eq!(status, Status::Captured, "Ctrl+Backspace is the field's");
    assert_eq!(rig.messages, [Msg::Typed(String::new())]);
}
