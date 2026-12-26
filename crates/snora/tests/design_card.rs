//! **P40: a card is a plain, token-styled container, and nothing more** (B1-002, B1-008, B1-011, B1-012).
//!
//! The claims, from `snora-widgets/src/design/card.rs`'s module doc and `docs/src/design/cards.md`:
//! - each card "wraps `iced::widget::container`" with Snora Design's token styling (B1-002);
//! - "Cards do not own selection state" (B1-008);
//! - "Cards are non-interactive visual grouping surfaces. They do not emit events" (B1-011; B1-012 is the same sentence
//!   as it once read, "Cards in v0.20 are non-interactive").
//!
//! Two halves: the source, which says what a card is built from, and the drawn card, which says what a reader gets
//! (no Tab stop, nothing published by a click or a key).
//!
//! The renderer follows `ICED_TEST_BACKEND` (default tiny-skia); nothing here depends on it.
#![cfg(all(feature = "widgets", feature = "design"))]
// Only the two harness modules this file uses, not `common` (whose scenes build cards for message types of their own): a
// plant that changes what a card asks of its message type must compile here, and be caught by what the card does.
#[allow(dead_code)]
#[path = "common/par.rs"]
mod par;
#[path = "common/removal.rs"]
mod removal;

use iced::Element;
use iced::keyboard::key::Named;
use iced::widget::text;
use removal::{Rig, answered};
use snora::design::{Tokens, card};

/// `Default` only so that a plant giving a card a message of its own (`Message::default()`) compiles, and is then
/// caught by what the card publishes rather than by the build.
#[derive(Debug, Clone, PartialEq, Default)]
struct Msg;

/// `card.rs`, read as text.
const CARD_RS: &str = include_str!("../../snora-widgets/src/design/card.rs");

/// The file's code: every line with its `//` comment (doc comments included) cut off.
fn code() -> String {
    CARD_RS
        .lines()
        .map(|l| l.find("//").map_or(l, |at| &l[..at]))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Whether `word` occurs in `code` as the start of an identifier (not preceded by a letter, digit or `_`).
fn has_identifier_starting(code: &str, word: &str) -> bool {
    code.match_indices(word).any(|(at, _)| {
        code[..at]
            .chars()
            .next_back()
            .is_none_or(|c| !(c.is_alphanumeric() || c == '_'))
    })
}

/// **P40, the source (B1-002, B1-008, B1-011).** `card.rs`'s public functions are exactly `surface`, `raised` and
/// `selected`, each `pub fn NAME<'a, Message: 'a>(tokens: &Tokens, content: impl Into<Element<'a, Message>>) ->
/// Element<'a, Message>`, whose body is `make_card(tokens, content, style::container::card_NAME)`; `make_card` builds
/// `container(content)` with `.padding(..)` and `.style(..)`. The code has no `struct`, `enum`, `static` or
/// `thread_local` (no state of its own), and no identifier starting `on_`, no `mouse_area` and no `button` (nothing that
/// publishes).
///
/// **What it would not catch:** behaviour added in another file and reached through a card (the drawn half below holds
/// what a card does, whatever it is built from), and a style function that reads another token than its name says
/// (`style::container`'s own tests hold those).
#[test]
fn a_card_is_built_from_a_container_and_nothing_else() {
    let code = code();
    let mut public: Vec<&str> = code
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix("pub fn "))
        .map(|rest| &rest[..rest.find('<').unwrap_or(rest.len())])
        .collect();
    public.sort_unstable();
    assert_eq!(
        public,
        ["raised", "selected", "surface"],
        "`card.rs`'s public functions are not the three cards"
    );
    let flat = code.split_whitespace().collect::<Vec<_>>().join(" ");
    for name in ["surface", "raised", "selected"] {
        let signature = format!(
            "pub fn {name}<'a, Message: 'a>( tokens: &Tokens, content: impl Into<Element<'a, Message>>, ) -> Element<'a, Message> {{ make_card(tokens, content, style::container::card_{name}) }}"
        );
        assert!(
            flat.contains(&signature),
            "`card::{name}` is no longer `(tokens, content) -> Element` built by `make_card` with `card_{name}`: \
             a card that takes a state or a handler, or is built another way, is not the plain container the page \
             describes"
        );
    }
    let make_card = &flat[flat
        .find("fn make_card")
        .expect("`card.rs` has `make_card`")..];
    let make_card = &make_card[..make_card.find(" pub fn ").unwrap_or(make_card.len())];
    for part in ["container(content)", ".padding(", ".style("] {
        assert!(
            make_card.contains(part),
            "`make_card` no longer builds `container(content).padding(..).style(..)`: no {part:?}"
        );
    }
    for word in [
        "struct",
        "enum",
        "static",
        "thread_local",
        "on_",
        "mouse_area",
        "button",
    ] {
        assert!(
            !has_identifier_starting(&code, word),
            "`card.rs` has {word:?} in its code: a card owns no state and publishes nothing"
        );
    }
}

/// **P40, drawn (B1-011, B1-012). A card around text is no Tab stop and publishes nothing**: each of the three cards
/// around `text("Card")`, every preset: no focus target, Tab focuses nothing, and a click on the card's middle, Enter
/// and Space publish no message.
///
/// **What it would not catch:** a card that publishes only on something else (a hover, a right click), and one that is
/// made interactive by the content an application puts in it, which is the application's.
#[test]
fn a_card_is_no_tab_stop_and_publishes_nothing() {
    type Make = fn(&Tokens, Element<'static, Msg>) -> Element<'static, Msg>;
    let cards: [(&str, Make); 3] = [
        ("surface", |t, c| card::surface(t, c)),
        ("raised", |t, c| card::raised(t, c)),
        ("selected", |t, c| card::selected(t, c)),
    ];
    for (preset, tokens) in par::presets() {
        for (name, make) in cards {
            let mut rig = Rig::new(answered(make(&tokens, text("Card").into())));
            assert!(
                rig.targets().is_empty(),
                "{preset} {name}: the card is a focus target"
            );
            rig.tab(false);
            assert!(
                rig.focused().is_empty(),
                "{preset} {name}: Tab focused something"
            );
            let middle = rig
                .text_runs()
                .into_iter()
                .find(|(t, _)| t == "Card")
                .expect("the card draws its content")
                .1
                .center();
            rig.click_at(middle);
            rig.enter();
            rig.key(Named::Space);
            assert!(
                rig.messages.is_empty(),
                "{preset} {name}: a click, Enter or Space on a card published {:?}: cards do not emit events",
                rig.messages
            );
        }
    }
}
