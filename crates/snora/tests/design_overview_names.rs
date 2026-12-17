//! Coverage tranche 4, P79 (B2-031, B2-035, B2-036, B2-037, B2-038): **the design overview's "What it provides" list and `snora::design`
//! name the same things.**
//!
//! `docs/src/design/overview.md` lists what the design system provides: the vocabulary of `snora-design`, the style bridge, "pilot"
//! button helpers and card helpers. `crates/snora/src/design.rs` is what an application can reach. Before this, nothing compared them:
//! a helper added to `snora::design::button`, or a type added to `snora-design`'s root, was in no book page and no test said so (the
//! audit found `link` exported and unnamed there, and the vocabulary list a subset of what the crate exports).
//!
//! # What is held, one claim to one test
//!
//! | test | claim |
//! |---|---|
//! | `the_vocabulary_bullet_names_only_what_snora_design_exports` | each name in the `snora-design` bullet is re-exported at `snora-design`'s root, in `snora::design`, and reachable by `use` (B2-031) |
//! | `every_exported_type_is_on_the_bullet_or_named_elsewhere_by_a_listed_reason` | every type `snora-design` re-exports is on the bullet or in [`NOT_ON_THE_BULLET`], each entry live (B2-031) |
//! | `the_style_bridge_bullet_names_the_facade_and_its_two_modules` | the bullet names `snora::design::style`, `button::Style` and `container::Style`, and the facade has the two modules (B2-035) |
//! | `the_button_helpers_are_the_pages_set_and_link` | `snora::design::button`'s functions are the bullet's four and their `*_maybe`, and `link`, which `buttons.md` names (B2-036) |
//! | `the_card_helpers_are_the_pages_three` | `snora::design::card` exports exactly `surface`, `raised`, `selected` (B2-037) |
//! | `every_group_of_snora_design_is_named_on_the_overview_or_a_page_it_links` | every `pub mod`, `pub use` and `pub fn` group of `design.rs` is named on the overview, or on a design page it links, or in [`NOT_ON_THE_LINKED_PAGES`] (B2-038) |
//!
//! **A name is "named" when it occurs inside backticks** (`Tokens`, `snora::design::style`: its identifiers); the bullet's own names are
//! the ones in backticks on the bullet's lines. The one exception is the list of types the bullet leaves out
//! ([`NOT_ON_THE_BULLET`]), whose pages are found by the name as a whole word, because `overview.md` names `Elevation` in prose.
//!
//! # What these cannot see
//!
//! That a page says anything true about a name. And **two exclusion lists record gaps that are not closed by this test**: the
//! four parts of the palette checker's report (`PaletteFailure`, `PaletteProblem`, `RoleUsage`, `ThresholdClass`; `PaletteReport`
//! itself is on `tokens.md` since `761e920`) are named on no design page, and rustdoc is their place (the architect's ruling on F-2).
//! The `surfaces` module is named on `stability.md` and not on the overview or the pages it links. Each entry says so, and is checked
//! live: the day a page names one, its entry fails and is removed.
#![cfg(feature = "design")]

use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The source with `//` comments blanked (newlines kept).
fn code(src: &str) -> String {
    src.lines()
        .map(|l| l.find("//").map_or(l, |i| &l[..i]))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The leaf names of every `pub use` statement in `src` (an `as` rename gives the new name).
fn pub_use_leaves(src: &str) -> Vec<String> {
    let src = code(src);
    let mut out = Vec::new();
    for (i, _) in src.match_indices("pub use ") {
        let rest = &src[i + "pub use ".len()..];
        let Some(end) = rest.find(';') else { continue };
        out.extend(leaves_of(&rest[..end]));
    }
    out
}

fn leaves_of(stmt: &str) -> Vec<String> {
    let names: Vec<&str> = match (stmt.find('{'), stmt.rfind('}')) {
        (Some(open), Some(close)) => stmt[open + 1..close].split(',').collect(),
        _ => vec![stmt.rsplit("::").next().unwrap_or(stmt)],
    };
    names
        .into_iter()
        .map(|n| n.rsplit(" as ").next().unwrap_or(n).trim().to_owned())
        .filter(|n| !n.is_empty())
        .collect()
}

/// Whether `word` occurs in `hay` as a whole word.
fn has_word(hay: &str, word: &str) -> bool {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    hay.match_indices(word).any(|(i, _)| {
        !hay[..i].chars().next_back().is_some_and(is_word)
            && !hay[i + word.len()..].chars().next().is_some_and(is_word)
    })
}

/// The identifiers of every backticked span in `text`: `` `snora::design::style` `` gives `snora`, `design`, `style`.
fn backticked_identifiers(text: &str) -> Vec<String> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .flat_map(|span| {
            span.split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The lines of the list item that starts with `start`, up to (not including) the next line that starts with `- `.
fn bullet(page: &str, start: &str) -> String {
    let lines: Vec<&str> = page.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.starts_with(start))
        .unwrap_or_else(|| panic!("no list item starts with `{start}`"));
    let mut out = vec![lines[at]];
    for l in &lines[at + 1..] {
        if l.starts_with("- ") || l.starts_with('#') || l.trim().is_empty() {
            break;
        }
        out.push(l);
    }
    out.join("\n")
}

/// The statements at column 0 of `design.rs`: `pub mod NAME`, `pub fn NAME`, and the leaves of every `pub use`, **not** the token types
/// of its first `pub use snora_design::{..}` group (those are the vocabulary, the first test's and the second's).
fn design_groups(src: &str) -> Vec<String> {
    let src = code(src);
    let mut out = Vec::new();
    for line in src.lines() {
        if let Some(rest) = line.strip_prefix("pub mod ") {
            out.push(
                rest.chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect(),
            );
        } else if let Some(rest) = line.strip_prefix("pub fn ") {
            out.push(
                rest.chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect(),
            );
        }
    }
    // Top-level `pub use` statements other than the token types'.
    let mut at = 0;
    while let Some(i) = src[at..].find("\npub use ") {
        let start = at + i + "\npub use ".len();
        let end = start + src[start..].find(';').expect("a `pub use` ends");
        let stmt = &src[start..end];
        if !stmt.trim_start().starts_with("snora_design::{") {
            out.extend(leaves_of(stmt));
        }
        at = end;
    }
    out.sort();
    out.dedup();
    out
}

/// The page-local links of `page` (`](x.md)`, no directory part), sorted.
fn sibling_links(page: &str) -> Vec<String> {
    let mut out: Vec<String> = page
        .match_indices("](")
        .filter_map(|(i, _)| {
            let rest = &page[i + 2..];
            let target = &rest[..rest.find(')')?];
            let file = target.split('#').next()?;
            (file.ends_with(".md") && !file.contains('/')).then(|| file.to_owned())
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

/// The readers, on literal text.
#[test]
fn the_readers_read_what_they_say() {
    assert_eq!(
        backticked_identifiers("a `snora::design::style` and `Tone::Info` but not Plain"),
        vec!["snora", "design", "style", "Tone", "Info"]
    );
    let page = "- **One** (`a`) — x,\n  `b`.\n- **Two** `c`\n\n## H\n";
    assert_eq!(bullet(page, "- **One**"), "- **One** (`a`) — x,\n  `b`.");
    let src = "// pub use hidden::Nope;\npub use snora_design::{A, B};\npub mod m {\n    pub use x::y;\n}\npub mod contrast {\n}\npub fn control() {}\npub use snora_style::theme::theme;\npub use render::{render, responsive_render};\n#[cfg(x)]\npub use w::lucide;\n";
    assert_eq!(
        design_groups(src),
        vec![
            "contrast",
            "control",
            "lucide",
            "m",
            "render",
            "responsive_render",
            "theme"
        ],
        "inner `pub use` statements and the token group are not groups"
    );
    assert_eq!(
        sibling_links(
            "see [a](a.md), [b](b.md#x), [c](../c.md), [d](https://x/y.md) and [a](a.md)"
        ),
        vec!["a.md", "b.md"]
    );
}

/// What `snora-design`'s root re-exports as a type or a module name, read from `lib.rs`: the leaves of its `pub use` statements.
fn snora_design_root_types() -> Vec<String> {
    let mut v = pub_use_leaves(&read("crates/snora-design/src/lib.rs"));
    v.sort();
    v
}

/// The names `snora::design` re-exports from `snora-design` in its first group, read from `design.rs`.
fn design_token_group() -> Vec<String> {
    let src = code(&read("crates/snora/src/design.rs"));
    let at = src
        .find("pub use snora_design::{")
        .expect("the token group");
    let end = at + src[at..].find(';').unwrap();
    let mut v = leaves_of(&src[at + "pub use ".len()..end]);
    v.sort();
    v
}

const BULLET_START: &str = "- **`snora-design` crate**";

/// **B2-031 (forward): "Vocabulary: `Tokens`, `Palette`, `Color`, `Spacing`, `Typography`, `Radius`, `FocusTokens`, `Tone` / `Density`"**
/// (the `snora-design` bullet of "What it provides"). Each is re-exported at `snora-design`'s root, in `snora::design`'s token group,
/// and reachable by a `use` below. The nine names are **written out here**; the bullet's own names are read and compared with them.
///
/// **What it would not catch:** a type the bullet names that is a different type under that name (a re-export of another crate's),
/// and the bullet's words about each.
#[test]
fn the_vocabulary_bullet_names_only_what_snora_design_exports() {
    let page = read("docs/src/design/overview.md");
    let mut named: Vec<String> = backticked_identifiers(&bullet(&page, BULLET_START))
        .into_iter()
        .filter(|n| n != "snora" && n != "design")
        .collect();
    named.sort();
    named.dedup();
    // `snora-design` itself is backticked in the bullet's first words (an identifier `snora` and `design`, removed above).
    let nine = [
        "Color",
        "Density",
        "FocusTokens",
        "Palette",
        "Radius",
        "Spacing",
        "Tokens",
        "Tone",
        "Typography",
    ];
    assert_eq!(
        named, nine,
        "the `snora-design` bullet names something other than the nine this guard names"
    );
    let root_exports = snora_design_root_types();
    let facade = design_token_group();
    for n in nine {
        assert!(
            root_exports.iter().any(|e| e == n),
            "`{n}` is on the bullet and is not re-exported at snora-design's root"
        );
        assert!(
            facade.iter().any(|e| e == n),
            "`{n}` is on the bullet and is not in snora::design's token group"
        );
    }
    // And reachable by name, which the compiler holds.
    #[allow(unused_imports)]
    use snora::design::{
        Color, Density, FocusTokens, Palette, Radius, Spacing, Tokens, Tone, Typography,
    };
}

/// A type or module `snora-design` re-exports that the bullet does not name, with **where the book does name it** (`Some(page)`, a file
/// under `docs/src/design/`) or `None` where it names it on no design page. **Each entry is live**: the name is exported, is not on
/// the bullet, and is named on that page (or on none, for `None`); the day it changes, the entry is removed.
///
/// | name | page |
/// |---|---|
/// | `Appearance`, `ContrastLevel`, `Scheme` | `soft-presets.md` (the soft presets' vocabulary) |
/// | `TextContrast`, `TargetTokens`, `TextRole` | `stability.md` (the frozen surface) |
/// | `TextScale` | `text-and-target-size.md` |
/// | `Elevation` | `overview.md` (named elsewhere on the page, not on the bullet) |
/// | `PaletteReport` | `tokens.md` (since `761e920`, which shows `Palette::check()`) |
/// | `PaletteFailure`, `PaletteProblem`, `RoleUsage`, `ThresholdClass` | **none**: the report's parts, in rustdoc only (finding F-2, ruled: rustdoc is their place) |
const NOT_ON_THE_BULLET: [(&str, Option<&str>); 13] = [
    ("Appearance", Some("soft-presets.md")),
    ("ContrastLevel", Some("soft-presets.md")),
    ("Scheme", Some("soft-presets.md")),
    ("TextContrast", Some("stability.md")),
    ("TargetTokens", Some("stability.md")),
    ("TextRole", Some("stability.md")),
    ("TextScale", Some("text-and-target-size.md")),
    ("Elevation", Some("overview.md")),
    ("PaletteFailure", None),
    ("PaletteProblem", None),
    ("PaletteReport", Some("tokens.md")),
    ("RoleUsage", None),
    ("ThresholdClass", None),
];

/// **B2-031 (the other direction): "so the audit's 'incomplete as an inventory' cannot return silently".** Every name `snora-design`
/// re-exports at its root is on the bullet (the nine) or in [`NOT_ON_THE_BULLET`], and the two together are **exactly** the exports: a
/// type added with no word anywhere fails, and an entry for a type that is gone, or that a page now names (or no longer names), fails.
///
/// **What it would not catch:** a module re-exported at the root (`pub mod` of `snora-design`, which are modules, not types); and that
/// the page named in an entry says anything true about the type.
#[test]
fn every_exported_type_is_on_the_bullet_or_named_elsewhere_by_a_listed_reason() {
    let page = read("docs/src/design/overview.md");
    let on_bullet = backticked_identifiers(&bullet(&page, BULLET_START));
    let exports = snora_design_root_types();
    assert!(
        exports.len() >= 20,
        "premise: {} types read at snora-design's root (22 when written)",
        exports.len()
    );

    let mut covered: Vec<String> = on_bullet
        .iter()
        .filter(|n| exports.contains(n))
        .cloned()
        .collect();
    covered.extend(NOT_ON_THE_BULLET.iter().map(|(n, _)| (*n).to_owned()));
    covered.sort();
    covered.dedup();
    assert_eq!(
        covered, exports,
        "snora-design's root exports and (the bullet + NOT_ON_THE_BULLET) differ: a new type needs a word on the bullet or an entry"
    );

    for (name, at) in NOT_ON_THE_BULLET {
        assert!(
            !on_bullet.iter().any(|n| n == name),
            "`{name}` is on the bullet now: remove its entry"
        );
        let pages: Vec<String> = std::fs::read_dir(root().join("docs/src/design"))
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "md"))
            .filter(|p| has_word(&std::fs::read_to_string(p).unwrap(), name))
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        match at {
            Some(page) => assert!(
                pages.iter().any(|p| p == page),
                "`{name}` is not named on docs/src/design/{page} any more: update its entry (it is on {pages:?})"
            ),
            None => assert!(
                pages.is_empty(),
                "`{name}` is named on {pages:?} now: give it that page in `NOT_ON_THE_BULLET` (the gap is closed)"
            ),
        }
    }
}

/// **B2-035: "Style bridge `snora::design::style` maps tokens to `iced::widget::button::Style` and `iced::widget::container::Style`"**
/// (the bullet). It names the facade path, and the two style types by the modules they belong to; the facade has the two modules
/// (`pub use snora_style::button;` and `container;`). The rest of the facade's module list is `style_surface.rs`'s (P80).
///
/// **What it would not catch:** that the functions of those modules return those types (their own tests).
#[test]
fn the_style_bridge_bullet_names_the_facade_and_its_two_modules() {
    let page = read("docs/src/design/overview.md");
    let b = bullet(&page, "- **iced style bridge**");
    for must in [
        "`snora::design::style`",
        "`iced::widget::button::Style`",
        "`iced::widget::container::Style`",
    ] {
        assert!(
            b.contains(must),
            "the style-bridge bullet does not name {must}: {b}"
        );
    }
    let design = code(&read("crates/snora/src/design.rs"));
    let at = design.find("pub mod style {").expect("`pub mod style`");
    let body = &design[at..at + design[at..].find("\n}").unwrap()];
    for m in [
        "pub use snora_style::button;",
        "pub use snora_style::container;",
    ] {
        assert!(body.contains(m), "snora::design::style has no `{m}`");
    }
}

/// **B2-036: "Pilot button helpers (`snora::design::button`) — `primary`, `secondary`, `ghost`, `danger`, and their `*_maybe`
/// disabled-state variants"** (the bullet). The functions `snora::design::button` exports are those eight, **written out**, and `link`
/// (RFC-117), which `design/buttons.md` names (in its table and its prose), and the `Button` type, which the same page names. A helper
/// added to the module with no word on either page fails; a name the bullet keeps for a helper that is gone fails.
///
/// Every `pub use` statement in the module is read (a second one, or a rename, is an export too).
///
/// **What it would not catch:** the bullet's words about each helper, and a helper reached at a different path.
#[test]
fn the_button_helpers_are_the_pages_set_and_link() {
    let design = code(&read("crates/snora/src/design.rs"));
    let at = design.find("pub mod button {").expect("`pub mod button`");
    let body = &design[at..at + design[at..].find("\n}").unwrap()];
    let mut exports = pub_use_leaves(body);
    exports.sort();
    assert_eq!(
        exports,
        [
            "Button",
            "danger",
            "danger_maybe",
            "ghost",
            "ghost_maybe",
            "link",
            "primary",
            "primary_maybe",
            "secondary",
            "secondary_maybe",
        ],
        "snora::design::button exports something other than the ten this guard names"
    );

    let page = read("docs/src/design/overview.md");
    let b = bullet(&page, "- **Pilot button helpers**");
    let spans = backticked_identifiers(&b);
    let mut functions: Vec<String> = spans
        .iter()
        .filter(|n| !["snora", "design", "button", "maybe", "_maybe"].contains(&n.as_str()))
        .cloned()
        .collect();
    assert!(
        b.contains("`*_maybe`"),
        "the bullet no longer says `*_maybe`: {b}"
    );
    let maybes: Vec<String> = functions.iter().map(|f| format!("{f}_maybe")).collect();
    functions.extend(maybes);
    functions.sort();
    let mut expected_from_bullet = [
        "danger",
        "danger_maybe",
        "ghost",
        "ghost_maybe",
        "primary",
        "primary_maybe",
        "secondary",
        "secondary_maybe",
    ]
    .map(str::to_owned)
    .to_vec();
    expected_from_bullet.sort();
    assert_eq!(
        functions, expected_from_bullet,
        "the bullet names other helpers than the eight"
    );

    // What the bullet does not name, `buttons.md` does.
    let buttons = backticked_identifiers(&read("docs/src/design/buttons.md"));
    for n in ["link", "Button"] {
        assert!(exports.iter().any(|e| e == n), "`{n}` is not exported");
        assert!(
            buttons.iter().any(|b| b == n),
            "docs/src/design/buttons.md does not name `{n}`"
        );
    }
    // Every export is the bullet's or one of those two.
    let rest: Vec<&String> = exports
        .iter()
        .filter(|e| !functions.contains(e) && *e != "link" && *e != "Button")
        .collect();
    assert!(rest.is_empty(), "exported and named nowhere: {rest:?}");
}

/// **B2-037: "Pilot card helpers (`snora::design::card`) — `surface`, `raised`, `selected`"** (the bullet). `snora::design::card` exports
/// exactly those three (`{raised, selected, surface}`), so a fourth helper, or one removed, fails.
///
/// **What it would not catch:** the helpers' behaviour, which `design_card.rs` and the card tests hold.
#[test]
fn the_card_helpers_are_the_pages_three() {
    let design = code(&read("crates/snora/src/design.rs"));
    let at = design.find("pub mod card {").expect("`pub mod card`");
    let body = &design[at..at + design[at..].find("\n}").unwrap()];
    let mut exports = pub_use_leaves(body);
    exports.sort();
    let page = read("docs/src/design/overview.md");
    let mut named: Vec<String> = backticked_identifiers(&bullet(&page, "- **Pilot card helpers**"))
        .into_iter()
        .filter(|n| !["snora", "design", "card"].contains(&n.as_str()))
        .collect();
    named.sort();
    assert_eq!(
        named,
        ["raised", "selected", "surface"],
        "the bullet names other helpers than the three"
    );
    assert_eq!(
        exports, named,
        "snora::design::card's exports and the bullet's helpers differ"
    );
}

/// A group of `design.rs` that is named on neither the overview nor a design page it links, with **the page that names it**.
///
/// | group | page |
/// |---|---|
/// | `surfaces` | `stability.md` (the frozen surface; **not** a page the overview links, and not `feature-flags.md`'s list of `snora::design::*`): a gap, finding F-3 |
const NOT_ON_THE_LINKED_PAGES: [(&str, &str); 1] = [("surfaces", "stability.md")];

/// **B2-038: "What it provides" as the list of what design provides.** Every `pub mod`, `pub fn` and `pub use` group of `design.rs`
/// (the token types are the first two tests') is named in backticks on the overview, or on a design page the overview links
/// (`aaa-presets.md`, `../reference/feature-flags.md`: the second lists the `snora::design::*` re-exports), or is in
/// [`NOT_ON_THE_LINKED_PAGES`] with the page that does. The 19 groups are **written out**.
///
/// **What it would not catch:** that the page says anything true of a group; and a group that is a `pub mod` nested in another.
#[test]
fn every_group_of_snora_design_is_named_on_the_overview_or_a_page_it_links() {
    let groups = design_groups(&read("crates/snora/src/design.rs"));
    let groups_written_out = [
        "button",
        "card",
        "checkbox",
        "chip",
        "contrast",
        "control",
        "notice",
        "progress",
        "radio_group",
        "render",
        "responsive_render",
        "select",
        "slider",
        "style",
        "surfaces",
        "text_input",
        "theme",
        "toggler",
        "widget",
    ];
    assert_eq!(
        groups, groups_written_out,
        "snora::design has other groups than the 19 this guard names"
    );

    let overview = read("docs/src/design/overview.md");
    let mut linked = sibling_links(&overview);
    // The Feature flags page moved to Reference (RFC-152 B-3); the overview links it there, and it lists the re-exports.
    assert!(
        overview.contains("](../reference/feature-flags.md)"),
        "premise: the overview links the Feature flags page, which lists the `snora::design::*` re-exports"
    );
    let mut named: Vec<String> = backticked_identifiers(&overview);
    named.extend(backticked_identifiers(&read(
        "docs/src/reference/feature-flags.md",
    )));
    linked.push("../reference/feature-flags.md".to_owned());
    assert!(
        linked.len() >= 2,
        "premise: the overview links design pages ({linked:?})"
    );
    for page in &linked {
        if !page.starts_with("../") {
            named.extend(backticked_identifiers(&read(&format!(
                "docs/src/design/{page}"
            ))));
        }
    }
    let missing: Vec<&str> = groups_written_out
        .iter()
        .copied()
        .filter(|g| !named.iter().any(|n| n == g))
        .collect();
    let listed: Vec<&str> = NOT_ON_THE_LINKED_PAGES.iter().map(|(g, _)| *g).collect();
    assert_eq!(
        missing, listed,
        "the groups named on neither the overview nor the pages it links ({linked:?}) are not the entries of NOT_ON_THE_LINKED_PAGES"
    );
    for (group, page) in NOT_ON_THE_LINKED_PAGES {
        assert!(
            backticked_identifiers(&read(&format!("docs/src/design/{page}")))
                .iter()
                .any(|n| n == group),
            "`{group}` is not named on docs/src/design/{page} any more: update its entry"
        );
    }
}
