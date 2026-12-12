//! Coverage tranche 4, P80 (B2-001, B2-004, B2-007, B2-020; audit D:T-6): **the style bridge is the modules and the functions the book
//! lists, and `snora::design::style` reaches all but `theme`.**
//!
//! The book names the surface of `snora-style` three times: `contributing/api-governance.md` ("the `color`, `button`, `chip` (0.62),
//! `container`, `form` (0.65), `progress`, `tab` (0.63), `text`, and `theme` modules, nine in all"), `design/stability.md` (the same
//! nine), and `design/iced-style-bridge.md` ("Available functions: `primary`, `secondary`, `ghost`, `danger`" for buttons, and
//! `card_surface`, `card_raised`, `card_selected` for containers). `snora::design::style` re-exports the modules an application
//! styles widgets with. Nothing held any of these lists against the code: a tenth module, a fifth button function, or a module that
//! fell out of the facade was seen by nobody.
//!
//! | test | claim |
//! |---|---|
//! | `snora_style_has_the_nine_modules_the_book_names` | the public modules of `snora-style/src/lib.rs` are the nine written out; both book pages name all nine (B2-001, B2-004) |
//! | `the_facade_reaches_the_eight_modules_and_not_theme` | `snora::design::style` re-exports exactly the eight that are not `theme`, and each is reachable by `use` (B2-007) |
//! | `the_button_and_container_functions_are_the_pages_lists` | `button.rs` has exactly `primary`, `secondary`, `ghost`, `danger`, and `container.rs` exactly `card_surface`, `card_raised`, `card_selected`; the bridge page lists the same names (B2-020, D:T-6) |
//!
//! **What this cannot see:** the other modules' functions (this holds the two the page lists), and what any function draws (the
//! per-widget tests).
#![cfg(feature = "design")]

use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The source with `//` comments blanked (newlines kept), so a word in a doc line is not code.
fn code(src: &str) -> String {
    src.lines()
        .map(|l| l.find("//").map_or(l, |i| &l[..i]))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The name that follows `prefix` at the start of a line, for every line of `src` (`pub mod x;` gives `x`; a `pub mod x {` too).
fn names_after(src: &str, prefix: &str) -> Vec<String> {
    let mut out: Vec<String> = code(src)
        .lines()
        .filter_map(|l| l.strip_prefix(prefix))
        .map(|rest| {
            rest.chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect::<String>()
        })
        .collect();
    out.sort();
    out
}

/// The backticked names in `text` (the whole span), in order.
fn backticked(text: &str) -> Vec<String> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

/// The readers, on literal text.
#[test]
fn the_readers_read_what_they_say() {
    let src = "// pub mod hidden;\npub mod a;\npub(crate) mod private;\npub mod b {\n}\nmod c;\n    pub mod indented;\n";
    assert_eq!(names_after(src, "pub mod "), vec!["a", "b"]);
    let f = "pub fn one(x: u8) {}\nfn two() {}\npub fn three<T>() {}\n    pub fn nested() {}\n";
    assert_eq!(names_after(f, "pub fn "), vec!["one", "three"]);
    assert_eq!(
        backticked("is `a`, `b::c` and not d, then `e`"),
        vec!["a", "b::c", "e"]
    );
}

/// **B2-001, B2-004: "the `color`, `button`, `chip`, `container`, `form`, `progress`, `tab`, `text`, and `theme` modules, nine in all"**
/// (`api-governance.md`; `stability.md` lists the same nine). The public modules of `snora-style/src/lib.rs` are the nine **written out
/// here** (`state` and `sound` are private, and not on the list), and each of the two pages names each of them in backticks.
///
/// **What it would not catch:** a module that is public through a `pub use` instead of `pub mod`, and the pages' words about each.
#[test]
fn snora_style_has_the_nine_modules_the_book_names() {
    let mods = names_after(&read("crates/snora-style/src/lib.rs"), "pub mod ");
    let nine = [
        "button",
        "chip",
        "color",
        "container",
        "form",
        "progress",
        "tab",
        "text",
        "theme",
    ];
    assert_eq!(
        mods, nine,
        "snora-style's public modules are not the nine the book names"
    );
    for page in [
        "docs/src/contributing/api-governance.md",
        "docs/src/design/stability.md",
    ] {
        let named = backticked(&read(page));
        for m in nine {
            assert!(
                named.iter().any(|n| n == m),
                "{page} does not name the `{m}` module in backticks"
            );
        }
    }
    assert!(
        read("docs/src/contributing/api-governance.md").contains("nine in all"),
        "api-governance.md no longer says \"nine in all\": the count is the claim"
    );
}

/// **B2-007: the facade.** `snora::design::style` re-exports `snora-style`'s modules **except `theme`** (which has its own place,
/// `snora::design::theme`): exactly the eight **written out here**, each one `pub use snora_style::<name>;` inside `pub mod style`. The
/// `use` below is the compiler's own check that each one is reachable by that path.
///
/// **What it would not catch:** a facade module that is another crate's module of the same name.
#[test]
fn the_facade_reaches_the_eight_modules_and_not_theme() {
    let design = code(&read("crates/snora/src/design.rs"));
    let at = design.find("pub mod style {").expect("`pub mod style`");
    let body = &design[at..at + design[at..].find("\n}").unwrap()];
    let mut reexported: Vec<String> = body
        .lines()
        .filter_map(|l| l.trim().strip_prefix("pub use snora_style::"))
        .map(|r| r.trim_end_matches(';').to_owned())
        .collect();
    reexported.sort();
    assert_eq!(
        reexported,
        [
            "button",
            "chip",
            "color",
            "container",
            "form",
            "progress",
            "tab",
            "text"
        ],
        "snora::design::style is not the eight modules (every module of snora-style but `theme`)"
    );
    // Reachable.
    #[allow(unused_imports)]
    use snora::design::style::{button, chip, color, container, form, progress, tab, text};
}

/// **B2-020, D:T-6: the two function lists on `iced-style-bridge.md`.** `button.rs` has exactly the four public functions the page lists
/// ("Available functions: `primary`, `secondary`, `ghost`, `danger`"), and `container.rs` the three ("`card_surface`, `card_raised`,
/// `card_selected`"); and the page's sentences name the same, so a fifth function with no sentence fails, and a sentence for a
/// function that is gone fails.
///
/// **What it would not catch:** a function that is public through a `pub use`, and what any of them draws.
#[test]
fn the_button_and_container_functions_are_the_pages_lists() {
    let page = read("docs/src/design/iced-style-bridge.md");
    for (file, opening, want) in [
        (
            "crates/snora-style/src/button.rs",
            "Available functions:",
            vec!["danger", "ghost", "primary", "secondary"],
        ),
        (
            "crates/snora-style/src/container.rs",
            "Available functions:",
            vec!["card_raised", "card_selected", "card_surface"],
        ),
    ] {
        let mut in_code = names_after(&read(file), "pub fn ");
        in_code.sort();
        assert_eq!(
            in_code, want,
            "{file}: the public functions are not the page's list"
        );

        // The page's sentence that names this set (the first `Available functions:` whose names are this set's).
        let sentences: Vec<Vec<String>> = page
            .match_indices(opening)
            .map(|(i, _)| {
                let line = page[i..].lines().next().unwrap();
                let mut names = backticked(line);
                names.sort();
                names
            })
            .collect();
        assert!(
            sentences.iter().any(|s| s == &want),
            "docs/src/design/iced-style-bridge.md has no `{opening}` sentence naming exactly {want:?} (it has {sentences:?})"
        );
    }
}
