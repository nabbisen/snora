//! Coverage tranche 4, P78 (C1-W01): **the Built-in widgets page names every function and type that `snora::widget` exports, and
//! every function it has a heading for is exported.**
//!
//! `docs/src/reference/widgets.md` begins: "snora ships a small set of prefab `iced::Element` builders for the common chrome … They
//! are all plain functions, available under `snora::widget`". Its **Inventory** has a heading for each. Nothing said so when
//! `snora::widget` gains an export that the page does not know (a function nobody can find in the book), or the page keeps a heading
//! for a function that was renamed.
//!
//! # How it is built
//!
//! The exports are read from `crates/snora/src/widget.rs` (every `pub use` leaf, comments out), and compared with **the eleven written
//! out below**. The page is read as mdBook shows it (its `{{#include}}` lines expanded, as `vocabulary_guard.rs` does), and each
//! export must occur on it as a whole word. The headings under "Inventory" are the other direction: each backticked name there is an
//! export.
//!
//! # What this does not hold, and why
//!
//! **C1-W22, the design path's half** ("the page is the inventory of built-in widgets", extended to `snora::design`'s widgets and
//! `snora::lucide`), is **not** held here, because it is not true of the book today: the page names `snora::widget` and one design
//! function (`app_side_bar_with`), and the design path's names are on the design pages, where six of them (`primary_maybe`,
//! `secondary_maybe`, `ghost_maybe`, `danger_maybe`, `removable_with_tooltip`, `Removable`) are named, by that spelling, on no page
//! outside the migration guides, the changelog and the API freeze review (the book says "`*_maybe` variants"). See the request for
//! commit 9 (finding F-1). A test that fails on today's tree is a finding, and the rule it would hold is the architect's.
//!
//! It proves a name is **on the page**, not that the page says anything true about it.

use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The source with `//` comments blanked (newlines kept).
fn code(src: &str) -> String {
    src.lines()
        .map(|l| l.find("//").map_or(l, |i| &l[..i]))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The leaf names of every `pub use` in `src`: `pub use a::{b, c};` gives `b` and `c`, `pub use a::b;` gives `b` (an `as` rename gives the
/// new name).
fn pub_use_leaves(src: &str) -> Vec<String> {
    let src = code(src);
    let mut out = Vec::new();
    for (i, _) in src.match_indices("pub use ") {
        let rest = &src[i + "pub use ".len()..];
        let Some(end) = rest.find(';') else { continue };
        let stmt = &rest[..end];
        let names: Vec<&str> = match (stmt.find('{'), stmt.rfind('}')) {
            (Some(open), Some(close)) => stmt[open + 1..close].split(',').collect(),
            _ => vec![stmt.rsplit("::").next().unwrap_or(stmt)],
        };
        out.extend(
            names
                .into_iter()
                .map(|n| n.rsplit(" as ").next().unwrap_or(n).trim().to_owned())
                .filter(|n| !n.is_empty()),
        );
    }
    out
}

/// The lines of `text` between `ANCHOR: name` and `ANCHOR_END: name`, as mdBook includes them.
fn anchored(text: &str, name: &str) -> String {
    let (start, end) = (format!("ANCHOR: {name}"), format!("ANCHOR_END: {name}"));
    let mut on = false;
    let mut out = Vec::new();
    for l in text.lines() {
        if l.contains(&end) {
            on = false;
        } else if l.contains(&start) {
            on = true;
        } else if on {
            out.push(l);
        }
    }
    assert!(!out.is_empty(), "no lines between `{start}` and `{end}`");
    out.join("\n")
}

/// `page` with each `{{#include path[:anchor]}}` replaced by the lines it names. Any other `{{#` directive is refused.
fn expand_includes(page: &str, base: &Path) -> String {
    let mut out = String::new();
    let mut rest = page;
    while let Some(i) = rest.find("{{#") {
        out.push_str(&rest[..i]);
        let after = &rest[i + 3..];
        let end = after.find("}}").expect("an unclosed {{# directive");
        let directive = &after[..end];
        let Some(arg) = directive.strip_prefix("include ") else {
            panic!("the page uses `{{{{#{directive}}}}}`, which this guard does not expand");
        };
        let (path, anchor) = match arg.trim().split_once(':') {
            Some((p, a)) => (p, Some(a)),
            None => (arg.trim(), None),
        };
        let file = std::fs::read_to_string(base.join(path))
            .unwrap_or_else(|e| panic!("cannot read the included file {path}: {e}"));
        match anchor {
            Some(a) => out.push_str(&anchored(&file, a)),
            None => out.push_str(&file),
        }
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    out
}

fn has_word(hay: &str, word: &str) -> bool {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    hay.match_indices(word).any(|(i, _)| {
        !hay[..i].chars().next_back().is_some_and(is_word)
            && !hay[i + word.len()..].chars().next().is_some_and(is_word)
    })
}

/// The backticked names on the `### ` heading lines between `## Inventory` and the next `## ` heading.
fn inventory_headings(page: &str) -> Vec<String> {
    let from = page
        .find("\n## Inventory")
        .expect("an `## Inventory` section")
        + 1;
    let section = &page[from..];
    let to = section[3..].find("\n## ").map_or(section.len(), |i| i + 3);
    section[..to]
        .lines()
        .filter(|l| l.starts_with("### "))
        .flat_map(|l| {
            l.split('`')
                .skip(1)
                .step_by(2)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The readers, on literal text.
#[test]
fn the_readers_read_use_leaves_includes_and_headings() {
    let src = "// pub use hidden::Nope;\npub use a::{B, c, d as e};\npub mod m {\n    pub use x::{y, z};\n}\npub use q::w;\n";
    assert_eq!(pub_use_leaves(src), vec!["B", "c", "e", "y", "z", "w"]);

    let page = "# T\n\n## Inventory\n\n### `app_one`\n\ntext\n\n### `a` / `b`\n\n## Direction helpers\n\n### `not_here`\n";
    assert_eq!(inventory_headings(page), vec!["app_one", "a", "b"]);

    assert!(has_word("an `Edge` here", "Edge"));
    assert!(!has_word("SideBarLabels2", "SideBarLabels"));
    assert_eq!(
        anchored("x\n// ANCHOR: a\nfn f() {}\n// ANCHOR_END: a\n", "a"),
        "fn f() {}"
    );
}

/// **C1-W01: the prefab builders are "plain functions, available under `snora::widget`"**, and the page's Inventory is their list.
/// The eleven names `snora::widget` exports, **written out here** (the module also has `icon`, whose two names are among them), each
/// occur on the page as mdBook shows it; and each backticked name on an Inventory heading is one of them.
///
/// **What it would not catch:** that the page says anything right about a name (a name in a passing sentence satisfies it), and an
/// export reached by another path than `snora::widget` (the form controls at the crate root, which the page says it leaves out).
#[test]
fn the_widgets_page_names_every_export_of_snora_widget_and_only_exports_have_headings() {
    let root = root();
    let widget =
        std::fs::read_to_string(root.join("crates/snora/src/widget.rs")).expect("widget.rs");
    let mut exports = pub_use_leaves(&widget);
    exports.sort();
    exports.dedup();
    let eleven = [
        "SideBarLabels",
        "app_breadcrumb",
        "app_footer",
        "app_header",
        "app_side_bar",
        "app_side_bar_with",
        "app_tab_bar",
        "context_menu",
        "icon_element",
        "icon_element_sized",
        "render_menu",
    ];
    assert_eq!(
        exports, eleven,
        "`snora::widget` exports something other than the eleven this guard names: the page and this list are what to update"
    );

    let page_path = root.join("docs/src/reference/widgets.md");
    let page = std::fs::read_to_string(&page_path).expect("widgets.md");
    let shown = expand_includes(&page, page_path.parent().unwrap());
    let unnamed: Vec<&str> = eleven
        .iter()
        .copied()
        .filter(|n| !has_word(&shown, n))
        .collect();
    assert!(
        unnamed.is_empty(),
        "docs/src/reference/widgets.md does not name these exports of `snora::widget`: {unnamed:?}"
    );

    let headings = inventory_headings(&shown);
    assert!(
        headings.len() >= 7,
        "premise: the Inventory has headings for the functions ({} backticked names read)",
        headings.len()
    );
    let stale: Vec<&String> = headings
        .iter()
        .filter(|h| !eleven.contains(&h.as_str()))
        .collect();
    assert!(
        stale.is_empty(),
        "the page has Inventory headings for names `snora::widget` does not export: {stale:?}"
    );
}
