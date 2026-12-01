//! **A labelled rail's active highlight does not press against its longest name** (arama's 0.57 report, 2026-11-16; ruled for 0.68).
//!
//! The highlight is the item's box, and the item was `padding(0)`, so its box ended at the name's own box: 1.5 to 2.5 px from the ink of the
//! longest name, on both paths, in both forms, at x1.0 and x1.5. A name pressed against its edge reads as clipped. **A name is now never closer than
//! the rail's own `label_gap`** (half the gap between two items, a distance the rail already uses) **to its highlight's edge**, and an item is never
//! narrower than its 48 px icon box: beneath, the item is `max(48, name + 2 x label_gap)` wide; beside, the inset is after the name, at the end only.
//!
//! **Read from layout**, in the simulator's own tree: the active item's box (the first focus target) and the name's bounds (a text selector). The
//! expected inset is **measured**, not read from the code: it is half the distance between the first two items' boxes. For each form (beneath,
//! beside), both directions, and the host text size and the design typography at x1.0 and x1.5, with the CJK name that is the widest, a Latin
//! name, a name narrower than the 48 px icon box, and a long name that wraps at the rail's cap:
//! - the name sits at least the inset inside the item's box **on both sides beneath, and at its end beside** (the start is the icon's own
//!   48 px box, which holds the glyph well away from the edge); the item is never narrower than that 48 px box;
//! - **the rail's cap still bounds the whole rail**: no item reaches past 240 px (the cap, written out here as the contract: it is in
//!   `sidebar.rs` as `LABELLED_RAIL_MAX_WIDTH`);
//! - **the icon has not moved** (a literal from before this change: the glyph's centre is 24 px from the item's start edge), and its glyph is
//!   the same width in both directions, whatever the name (under RTL the name is laid out first, so a row narrower than its children would
//!   give the icon's box: `sidebar.rs`'s `name_max_width` documents the squeeze, 7.63 px against 2.26).
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use iced::Rectangle;
use iced_test::Simulator;
use iced_test::selector::Candidate;
use snora::LayoutDirection::{self, Ltr, Rtl};
use snora::design::Tokens;
use snora::design::widget::SideBarLabels;
use snora::{Icon, SideBar, SideBarItem};

#[derive(Clone, Debug, PartialEq)]
struct Msg;

const EPS: f32 = 0.5;
/// The rail's cap, in logical pixels: the contract (`sidebar.rs`'s `LABELLED_RAIL_MAX_WIDTH`).
const CAP: f32 = 240.0;

const NAMES: [(&str, [&str; 3]); 4] = [
    ("CJK, the widest", ["エクスプローラー", "検索", "設定"]),
    ("Latin", ["Explorer", "Search", "Settings"]),
    ("narrower than the icon box", ["Go", "Up", "Run"]),
    (
        "one wide-lettered word, broken at the name's room",
        ["WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW", "Search", "Settings"],
    ),
];

fn rail(names: &[&str; 3]) -> SideBar<Msg, u8> {
    SideBar {
        items: names
            .iter()
            .enumerate()
            .map(|(i, n)| SideBarItem {
                view_id: i as u8,
                icon: Icon::Text(format!("{}", i + 1)),
                tooltip: (*n).to_owned(),
                on_press: Msg,
            })
            .collect(),
        active: 0,
    }
}

fn typography_scaled(by: f32) -> &'static Tokens {
    let mut t = Tokens::light();
    for r in [
        &mut t.typography.body,
        &mut t.typography.body_small,
        &mut t.typography.label,
        &mut t.typography.title,
        &mut t.typography.heading,
        &mut t.typography.display,
    ] {
        r.size *= by;
    }
    Box::leak(Box::new(t))
}

/// (name, host text size, the tokens the design path uses, if it is the design path)
fn setups() -> Vec<(&'static str, f32, Option<&'static Tokens>)> {
    vec![
        ("unstyled x1.0", 16.0, None),
        ("unstyled x1.5", 24.0, None),
        ("design x1.0", 16.0, Some(typography_scaled(1.0))),
        ("design x1.5", 16.0, Some(typography_scaled(1.5))),
    ]
}

fn simulator(
    tokens: Option<&'static Tokens>,
    host: f32,
    names: &[&str; 3],
    labels: SideBarLabels,
    dir: LayoutDirection,
) -> Simulator<'static, Msg> {
    let el: iced::Element<'static, Msg> = match tokens {
        None => snora::widget::app_side_bar_with(rail(names), dir, labels),
        Some(t) => snora::design::widget::app_side_bar_with(t, rail(names), dir, labels),
    };
    let settings = iced::Settings {
        default_text_size: host.into(),
        ..iced::Settings::default()
    };
    Simulator::with_settings(settings, el)
}

fn item_boxes(ui: &mut Simulator<'static, Msg>) -> Vec<Rectangle> {
    let mut found = Vec::new();
    let _ = ui.find(|c: Candidate<'_>| {
        if let Candidate::Focusable { bounds, .. } = c {
            found.push(bounds);
        }
        None::<()>
    });
    found
}

#[test]
fn the_active_highlight_keeps_the_rails_inset_from_its_name_on_both_sides_and_the_cap_still_holds()
{
    let mut failures = Vec::new();
    let mut checked = 0;
    let mut icon_widths = std::collections::BTreeMap::new();
    for (setup, host, tokens) in setups() {
        for (form, labels) in [
            ("beneath", SideBarLabels::Beneath),
            ("beside", SideBarLabels::Beside),
        ] {
            for dir in [Ltr, Rtl] {
                for (kind, names) in &NAMES {
                    let context = format!("{setup} / {form} / {dir:?} / {kind}");
                    let mut ui = simulator(tokens, host, names, labels, dir);
                    let items = item_boxes(&mut ui);
                    assert!(
                        items.len() >= 2,
                        "{context}: the rail has {} focus targets",
                        items.len()
                    );
                    let (active, next) = (items[0], items[1]);
                    // The inset the rail uses between an icon and its name is half the gap between two items.
                    let inset = (next.y - (active.y + active.height)) / 2.0;
                    assert!(
                        inset > 1.0,
                        "{context}: premise: the gap between two items is {} px",
                        inset * 2.0
                    );
                    let name = ui
                        .find(names[0])
                        .unwrap_or_else(|_| panic!("{context}: the name is drawn"))
                        .visible_bounds()
                        .expect("the name is visible");
                    let left = name.x - active.x;
                    let right = (active.x + active.width) - (name.x + name.width);
                    checked += 1;
                    // Beneath: the name is inside its highlight by the inset on both sides. Beside: at the end (the right under LTR, the left
                    // under RTL); the start is the icon's own 48 px box.
                    let (checked_sides, bad) = if form == "beneath" {
                        ("both sides", left < inset - EPS || right < inset - EPS)
                    } else if dir == Ltr {
                        ("its end (the right)", right < inset - EPS)
                    } else {
                        ("its end (the left)", left < inset - EPS)
                    };
                    if bad {
                        failures.push(format!(
                            "{context}: the name sits {left:.1} px from the item's left edge and {right:.1} from its right; the inset is {inset:.1} on {checked_sides}"
                        ));
                    }
                    if active.width < 48.0 - EPS {
                        failures.push(format!(
                            "{context}: the item is {:.1} px wide, under its 48 px icon box",
                            active.width
                        ));
                    }
                    let icon = ui
                        .find("1")
                        .unwrap_or_else(|_| panic!("{context}: the first icon is drawn"))
                        .visible_bounds()
                        .expect("the icon is visible");
                    match dir {
                        Ltr => {
                            icon_widths.insert((setup, form, *kind), icon.width);
                        }
                        Rtl => {
                            let ltr = icon_widths[&(setup, form, *kind)];
                            if (icon.width - ltr).abs() > EPS {
                                failures.push(format!(
                                    "{context}: the icon is {:.2} px wide under RTL and {ltr:.2} under LTR",
                                    icon.width
                                ));
                            }
                        }
                    }
                    if form == "beside" {
                        // The icon has not moved: its 48 px box starts at the item's start edge, so the glyph's centre is 24 px in. A literal
                        // from the run before this change (the rail was `padding(0)`), not read from the code.
                        let centre = icon.x + icon.width / 2.0;
                        let from_start = match dir {
                            Ltr => centre - active.x,
                            Rtl => (active.x + active.width) - centre,
                        };
                        if (from_start - 24.0).abs() > EPS {
                            failures.push(format!(
                                "{context}: the icon's centre is {from_start:.1} px from the item's start edge, and was 24.0"
                            ));
                        }
                    }
                    for (k, it) in items.iter().enumerate() {
                        if it.x + it.width > CAP + EPS {
                            failures.push(format!(
                                "{context}: item {k} reaches x {:.1}, past the {CAP} px cap",
                                it.x + it.width
                            ));
                        }
                    }
                }
            }
        }
    }
    assert_eq!(checked, 4 * 2 * 2 * 4, "the cases shrank");
    assert!(
        failures.is_empty(),
        "{} cases:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
