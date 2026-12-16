//! RFC-149 round 2 (B-1): **the warning never names a fix that cannot be made.**
//!
//! The debug warning says "give it an id that stays the same". That is a promise that every focusable control snora
//! ships can take one, or is snora's own and is never warned about. This is the guard for it, drawn and not searched:
//! it reads what the **warning itself says** about every control in the shared inventory (`common/subjects.rs`, the one
//! `every_control.rs` reads), in a child process whose standard error it captures.
//!
//! # What it asks of each subject
//!
//! Each subject is put on a page below a control, one of the subject's focus targets is given focus, and **the control above
//! it is relabelled**: the controls before the focused one read differently while it stays where it is, which is what the
//! warning is about. Then:
//!
//! 1. **Built as it is in the inventory** (no id), a subject is one of two things. It **warns**, and then it is in
//!    [`TAKES_AN_ID`] with a builder that gives every one of its focus targets an id, **which must not warn**: the fix the
//!    warning names is one an application can make. Or it **does not warn**, and is snora's own (a bar item, a header
//!    title or item, a crumb, a notice's buttons; a toast's close mark has an id of snora's own making, which counts as named).
//! 2. **A subject that warns and is in no table fails**, naming the subject: a new control that neither takes an id nor is
//!    snora's own cannot be added without this test saying so. That is the guard.
//! 3. **A subject in the table that does not warn fails** too: the table would be vouching for a fix nothing asked for,
//!    and the probe could not tell that it sees the warning at all.
//!
//! # The probe can see
//!
//! The plant is a `snora::control` made with no id, which must warn; and the same control given one must not. Without it,
//! a warning that stopped being printed would make every subject "snora's own" and pass.
//!
//! # Limits, said plainly
//!
//! - **It reads the inventory's subjects, so it is as complete as that is.** A control that no subject draws is not seen
//!   here; `every_control.rs` and `text_sweep.rs`'s tripwires are what keep the inventory whole.
//! - **A control inside an overlay** (a header menu's dropdown, a select's list) is not reached by the walk that finds focus
//!   targets, so it is not read here.
//! - **It reads the warning, not the follow:** that a followed control keeps focus is `follow_id.rs`'s and
//!   `follow_id_edges.rs`'s.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use std::process::Command;

use common::removal::Rig;
use common::subjects::{Msg, Subject, designed, msg, unstyled};
use iced::widget::{Id, column};
use iced::{Element, Size};
use snora::{AppLayout, LayoutDirection, render};

const WINDOW: Size = Size::new(1024.0, 768.0);
const CHILD: &str = "SNORA_ID_GUARD_CHILD";

fn tokens() -> &'static snora::design::Tokens {
    common::removal_scenes::tokens()
}

fn id(name: &'static str) -> Id {
    Id::new(name)
}

/// The control above the subject, **named** (so the warning is never about it), saying `words`.
fn above(words: &'static str) -> Element<'static, Msg> {
    snora::control(iced::widget::text(words), snora::LayoutDirection::Ltr)
        .id(id("above"))
        .on_press(msg("above"))
        .into()
}

/// The subject below a control that says `one` and then `two`: the controls before the subject **read differently**
/// while the subject stays where it is, which is what the warning is about (an arrival above would take the subject's
/// place in the tree, and the warning would be about the control that arrived).
fn page(subject: Element<'static, Msg>, changed: bool) -> Element<'static, Msg> {
    let words = if changed { "two" } else { "one" };
    render(AppLayout::new(column![above(words), subject].into()))
}

/// A subject built again.
type Build = Box<dyn Fn() -> Element<'static, Msg>>;

/// The subjects that take an id, each built with an id on every one of its focus targets.
/// The name is the inventory's.
fn takes_an_id() -> Vec<(&'static str, Build)> {
    use snora::design::{button, chip};
    let t = tokens();
    macro_rules! fix {
        ($name:expr, $build:expr) => {
            (
                $name,
                Box::new($build) as Box<dyn Fn() -> Element<'static, Msg>>,
            )
        };
    }
    vec![
        // The form controls, on the engine path and on the design path.
        fix!("checkbox", || snora::checkbox(false, LayoutDirection::Ltr)
            .label("Remember me")
            .on_toggle(|on| Msg(format!("check({on})")))
            .id(id("checkbox"))
            .into()),
        fix!("toggler", || snora::toggler(false, LayoutDirection::Ltr)
            .label("Dark mode")
            .on_toggle(|on| Msg(format!("toggle({on})")))
            .id(id("toggler"))
            .into()),
        fix!("radio group (one stop)", || snora::radio_group(
            ["Small", "Medium", "Large"],
            Some(&"Small"),
            |s| Msg(format!("size({s})")),
            LayoutDirection::Ltr
        )
        .id(id("radio"))
        .into()),
        fix!("slider", || snora::slider(
            0.0..=100.0,
            35.0,
            |v| Msg(format!("volume({v})")),
            LayoutDirection::Ltr
        )
        .id(id("slider"))
        .into()),
        fix!("select (trigger)", || snora::select(
            ["Apple", "Banana", "Cherry"],
            Some(&"Banana"),
            |s| Msg(format!("fruit({s})")),
            LayoutDirection::Ltr
        )
        .on_open_change(|open| Msg(format!("open({open})")))
        .id(id("select"))
        .into()),
        fix!("design checkbox", move || snora::design::checkbox(
            t,
            false,
            LayoutDirection::Ltr
        )
        .label("Remember me")
        .on_toggle(|on| Msg(format!("check({on})")))
        .id(id("checkbox"))
        .into()),
        fix!("design toggler", move || snora::design::toggler(
            t,
            false,
            LayoutDirection::Ltr
        )
        .label("Dark mode")
        .on_toggle(|on| Msg(format!("toggle({on})")))
        .id(id("toggler"))
        .into()),
        fix!("design radio group (one stop)", move || {
            snora::design::radio_group(
                t,
                ["Small", "Medium", "Large"],
                Some(&"Small"),
                |s| Msg(format!("size({s})")),
                LayoutDirection::Ltr,
            )
            .id(id("radio"))
            .into()
        }),
        fix!(
            "design radio group, a row of short labels (one stop)",
            move || {
                snora::design::radio_group(
                    t,
                    ["A", "B", "C"],
                    Some(&"A"),
                    |s| Msg(format!("size({s})")),
                    LayoutDirection::Ltr,
                )
                .horizontal(true)
                .id(id("radio"))
                .into()
            }
        ),
        fix!("design slider", move || snora::design::slider(
            t,
            0.0..=100.0,
            35.0,
            |v| Msg(format!("volume({v})")),
            LayoutDirection::Ltr
        )
        .id(id("slider"))
        .into()),
        fix!("design select (trigger)", move || snora::design::select(
            t,
            ["Apple", "Banana", "Cherry"],
            Some(&"Banana"),
            |s| Msg(format!("fruit({s})")),
            LayoutDirection::Ltr
        )
        .on_open_change(|open| Msg(format!("open({open})")))
        .id(id("select"))
        .into()),
        // The design buttons and chips.
        fix!("button::primary", move || button::primary(
            t,
            "Save",
            msg("primary")
        )
        .id(id("primary"))
        .into()),
        fix!("button::secondary", move || button::secondary(
            t,
            "Save",
            msg("secondary")
        )
        .id(id("secondary"))
        .into()),
        fix!("button::ghost", move || button::ghost(
            t,
            "Save",
            msg("ghost")
        )
        .id(id("ghost"))
        .into()),
        fix!("button::link", move || button::link(
            t,
            "Choose another folder",
            msg("link")
        )
        .id(id("link"))
        .into()),
        fix!("button::danger", move || button::danger(
            t,
            "Delete",
            msg("danger")
        )
        .id(id("danger"))
        .into()),
        fix!("chip::filter", move || chip::filter(
            t,
            "Rust",
            false,
            msg("toggle"),
            snora::LayoutDirection::Ltr,
        )
        .id(id("chip"))
        .into()),
        fix!("chip::removable", move || chip::removable(
            t,
            "Rust",
            false,
            msg("toggle"),
            msg("remove"),
            LayoutDirection::Ltr
        )
        .id(id("chip"))
        .remove_id(id("chip-remove"))
        .into()),
        // `snora::control` and `snora::design::control`, in the cases the inventory draws.
        fix!("control: glyph beside a label", || {
            common::aaai_cases::glyph_label_engine_id(msg("open"), "open")
        }),
        fix!("control: file-tree row, Fill", || {
            common::aaai_cases::tree_row_engine_id(msg("tree"), "tree")
        }),
        fix!("design control: glyph beside a label, primary", move || {
            common::aaai_cases::glyph_label_design_id(t, msg("open"), "open")
        }),
        fix!("design control: file-tree row, Fill", move || {
            common::aaai_cases::tree_row_design_id(t, msg("tree"), "tree")
        }),
        fix!("design control: a suggestion, long data text", move || {
            common::aaai_cases::suggestion_design_id(t, msg("suggestion"), "suggestion")
        }),
        fix!("design control: a result card", move || {
            common::subjects::result_card_with(t, false, msg("card"), Some("card"))
        }),
        fix!("design control: a selected result card", move || {
            common::subjects::result_card_with(t, true, msg("card"), Some("card"))
        }),
    ]
}

/// Subjects whose stops are under an open dialog or beyond the reach of the page's walk: the page above them cannot change
/// under the reader's focus the way this test changes it, so they are read by `every_control.rs` and not here.
const NOT_READ: [&str; 3] = [
    "a snora::control page control under an open dialog is not reached",
    "a page control under an open dialog is not reached",
    "a snora::design::control page control under an open dialog is not reached",
];

fn inventory() -> Vec<Subject> {
    let mut all = unstyled();
    all.extend(designed(tokens()));
    all.retain(|s| !NOT_READ.contains(&s.name));
    all
}

/// Every focus target of `element`, given focus in turn while the control above it is relabelled: one line on standard error says which,
/// and the warning (if there is one) follows it.
fn read(label: &str, build: &dyn Fn() -> Element<'static, Msg>) {
    let stops = Rig::sized(page(build(), false), WINDOW).targets().len();
    for stop in 0..stops {
        eprintln!("GUARD {label} | stop {stop}");
        let mut rig = Rig::sized(page(build(), false), WINDOW);
        rig.focus_at(stop);
        rig.redraw();
        let _ = rig.rebuilt(page(build(), true));
    }
    eprintln!("GUARD {label} | read {stops}");
}

/// Runs in the child only.
#[test]
fn child() {
    if std::env::var_os(CHILD).is_none() {
        return;
    }
    // THE PLANT, and its cure.
    let unnamed: &dyn Fn() -> Element<'static, Msg> = &|| {
        snora::control(iced::widget::text("plant"), snora::LayoutDirection::Ltr)
            .on_press(msg("plant"))
            .into()
    };
    read("PLANT unnamed", unnamed);
    let named: &dyn Fn() -> Element<'static, Msg> = &|| {
        snora::control(iced::widget::text("plant"), snora::LayoutDirection::Ltr)
            .id(id("plant"))
            .on_press(msg("plant"))
            .into()
    };
    read("PLANT named", named);
    let fixes = takes_an_id();
    for subject in inventory() {
        read(&format!("plain {}", subject.name), &*subject.build);
        if let Some((_, fixed)) = fixes.iter().find(|(name, _)| *name == subject.name) {
            read(&format!("fixed {}", subject.name), &**fixed);
        }
    }
}

/// What the child said, per label: how many targets it read, and whether the warning followed any of them.
fn reports() -> std::collections::BTreeMap<String, (usize, bool)> {
    let exe = std::env::current_exe().expect("this test's own binary");
    let out = Command::new(exe)
        .args(["--exact", "child", "--nocapture", "--test-threads", "1"])
        .env(CHILD, "1")
        .output()
        .expect("the child ran");
    assert!(
        out.status.success(),
        "the child failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let mut map = std::collections::BTreeMap::new();
    let mut current: Option<String> = None;
    for line in stderr.lines() {
        if let Some(rest) = line.strip_prefix("GUARD ") {
            let (label, what) = rest.rsplit_once(" | ").unwrap();
            if let Some(n) = what.strip_prefix("read ") {
                map.entry(label.to_owned()).or_insert((0, false)).0 = n.parse().unwrap();
                current = None;
            } else {
                current = Some(label.to_owned());
                map.entry(label.to_owned()).or_insert((0, false));
            }
        } else if line.starts_with("snora: focus is on")
            && let Some(label) = &current
        {
            map.get_mut(label).unwrap().1 = true;
        }
    }
    map
}

#[test]
fn every_focusable_control_takes_an_id_or_is_snoras_own() {
    if std::env::var_os(CHILD).is_some() {
        return;
    }
    let seen = reports();

    // The probe can see.
    // (Two targets are read in each: the named control above, which is never warned about, and the plant.)
    assert_eq!(
        seen.get("PLANT unnamed"),
        Some(&(2, true)),
        "premise: a control with no id must warn, or this test cannot see the warning"
    );
    assert_eq!(
        seen.get("PLANT named"),
        Some(&(2, false)),
        "premise: the same control given an id must not warn"
    );

    let fixes = takes_an_id();
    let mut failures = Vec::new();
    let mut read = 0;
    for subject in inventory() {
        if subject.publishes.is_empty() {
            continue;
        }
        let (stops, warned) = *seen
            .get(&format!("plain {}", subject.name))
            .unwrap_or_else(|| panic!("the child did not read {}", subject.name));
        read += stops;
        let fix = fixes.iter().any(|(name, _)| *name == subject.name);
        match (warned, fix) {
            (true, false) => failures.push(format!(
                "{}: the warning asks for an id, and this control takes none and is not snora's own: the fix it names cannot be made",
                subject.name
            )),
            (false, true) => failures.push(format!(
                "{}: it is in the table of controls that take an id, and nothing warned about it",
                subject.name
            )),
            (true, true) => {
                let (fixed_stops, still) = seen[&format!("fixed {}", subject.name)];
                if fixed_stops != stops {
                    failures.push(format!(
                        "{}: built with ids it has {fixed_stops} focus targets, not {stops}",
                        subject.name
                    ));
                }
                if still {
                    failures.push(format!(
                        "{}: given an id on every focus target, the warning still names it",
                        subject.name
                    ));
                }
            }
            (false, false) => {}
        }
    }
    assert!(read > 60, "premise: only {read} focus targets were read");
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}
