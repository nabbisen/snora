//! **"snora imposes no budget and has no timeout"** (RFC-155 B4, row C3-T-16).
//!
//! `docs/src/reference/threat-model.md`, under what the threat model does not claim: "**Rendering cost from pathological input.** A deeply
//! nested SVG or an enormous string can make rendering slow. snora imposes no budget and has no timeout." The sentence is a promise as
//! much as a disclaimer: a cap added later (a string cut at 4,096 characters, a render that gives up after a second) would turn the
//! application's text into something other than what it handed over, and an application that relies on "we draw it" would be
//! surprised.
//!
//! # What is held, and what is not
//!
//! 1. **An enormous string reaches the drawn text whole.** A text icon (`Icon::Text`, both through `icon_element` and through
//!    `icon_element_sized`) and a toast's message, at lengths across the sizes a cap is usually put at (300, 5,000, 70,000 characters,
//!    the last above 65,535), are found in the laid-out tree *equal to what was given*. The control: the same read with one character
//!    fewer finds nothing, so the read is exact and a cut by a single character would be seen.
//! 2. **The code that hands the text on does not cut it or time it out.** The three files that build these elements
//!    (`snora-widgets/src/icon.rs`, `snora/src/toast.rs`, `snora-interaction/src/em.rs`) hold, outside comments, none of `truncate`,
//!    `.take(` or `timeout`. The control: the scan finds each word in a text that has it (planted), and ignores one in a comment.
//!
//! **Not held, and why:** a deeply nested SVG. Its cost is the SVG renderer's (resvg, through iced); snora passes the path on
//! (`Handle::from_path`) and the scan above is what says nothing in between caps it. A test that built a nested SVG would hold resvg's
//! behaviour, which snora does not choose.
#![cfg(feature = "widgets")]
mod common;

use common::removal::Rig;
use iced::Element;
use snora::{AppLayout, Icon, Toast, ToastIntent};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Go,
}

/// `n` characters of prose (words and spaces, so a text widget can wrap it as it would a real message).
fn prose(n: usize) -> String {
    "snora ".repeat(n / 6 + 1)[..n].to_owned()
}

/// Lengths a cap is usually put at, and one above 65,535.
const LENGTHS: [usize; 3] = [300, 5_000, 70_000];

fn text_runs(element: Element<'static, Msg>) -> Vec<String> {
    Rig::new(element)
        .text_runs()
        .into_iter()
        .map(|(text, _)| text)
        .collect()
}

#[test]
fn an_enormous_icon_text_reaches_the_drawn_text_whole() {
    for n in LENGTHS {
        let s = prose(n);
        for (how, element) in [
            (
                "icon_element",
                snora::widget::icon_element::<Msg>(&Icon::Text(s.clone())),
            ),
            (
                "icon_element_sized",
                snora::widget::icon_element_sized::<Msg>(&Icon::Text(s.clone()), 14.0),
            ),
        ] {
            let runs = text_runs(element);
            assert!(
                runs.contains(&s),
                "{how}: a {n}-character Icon::Text did not reach the drawn text whole (runs of lengths {:?})",
                runs.iter().map(String::len).collect::<Vec<_>>()
            );
            assert!(
                !runs.iter().any(|run| *run == s[..n - 1]),
                "{how}: the control: the read is exact, so a text one character shorter must not be found"
            );
        }
    }
}

#[test]
fn an_enormous_toast_message_reaches_the_drawn_text_whole() {
    for n in LENGTHS {
        let message = prose(n);
        let toast = Toast::new(1, ToastIntent::Info, "Title", message.clone(), Msg::Go);
        let runs = text_runs(snora::render(
            AppLayout::new(iced::widget::text("page").into()).toasts(vec![toast]),
        ));
        assert!(
            runs.contains(&message),
            "a {n}-character toast message did not reach the drawn text whole (runs of lengths {:?})",
            runs.iter().map(String::len).collect::<Vec<_>>()
        );
        assert!(
            !runs.iter().any(|run| *run == message[..n - 1]),
            "the control: the read is exact, so a message one character shorter must not be found"
        );
    }
}

/// What would make a path cut its text or give up: the three words below, in code. (`.take(` is `Iterator::take` and `Option::take`
/// alike; neither is in these files today.)
const CAPS: [&str; 3] = ["truncate", ".take(", "timeout"];

fn code_without_comments(source: &str) -> String {
    source
        .lines()
        .map(|l| l.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

fn caps_in(code: &str) -> Vec<&'static str> {
    CAPS.into_iter().filter(|c| code.contains(c)).collect()
}

#[test]
fn the_code_that_hands_the_text_on_neither_cuts_it_nor_times_out() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let files = [
        "snora-widgets/src/icon.rs",
        "snora/src/toast.rs",
        "snora-interaction/src/em.rs",
    ];
    for file in files {
        let source =
            std::fs::read_to_string(root.join(file)).unwrap_or_else(|e| panic!("read {file}: {e}"));
        assert!(
            source.lines().count() > 50,
            "{file}: the premise: the file read is the file, not an empty stand-in"
        );
        let found = caps_in(&code_without_comments(&source));
        assert!(
            found.is_empty(),
            "{file}: its code holds {found:?}: a cap or a timeout on what an application hands to be drawn; the threat model says there is none"
        );
    }
    // The control: the scan sees each word in code that has it, and not in a comment.
    let planted = "let s = s.chars().take(10); fn truncate() {} let timeout = 1; // a comment about timeout and truncate";
    assert_eq!(
        caps_in(&code_without_comments(planted)),
        vec!["truncate", ".take(", "timeout"]
    );
    assert_eq!(
        caps_in(&code_without_comments("// timeout, truncate, .take(")),
        Vec::<&str>::new()
    );
}
