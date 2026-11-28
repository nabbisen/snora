//! 0.67 follow-up, Unit 2, guard 1: **every `pub enum` of `snora-core` appears on `docs/src/reference/vocabulary.md`.**
//!
//! The page is the reference for the words an application's code uses: the enums it matches on and builds. An enum added
//! to `snora-core` with no line on that page is a word the reference does not know, and nothing says so today.
//!
//! # How it is built
//!
//! The enums are **enumerated from the source** (`crates/snora-core/src`, every `.rs` file, the lines that start with
//! `pub enum`, comments excluded), and the page is read as **mdBook shows it**: its `{{#include path:anchor}}` lines are
//! expanded from the files they name, because the page's enum definitions are included from the book's compiled listings
//! (`examples/book_snippets/src/listings.rs`), not typed on the page. An enum is on the page if its name occurs there as a
//! whole word. The enumeration and the page are independent sources: the guard reads the claim from neither.
//!
//! The premise is asserted, so a parser that finds nothing cannot pass: at least the 17 enums that `main` had when this was
//! written. A name needed on the page is added, and a count above 17 needs no edit here.
//!
//! # What it cannot see
//!
//! It proves the name is on the page, not that the page says anything true about it: a name in a sentence about something
//! else passes. That is the book's review, not a test's.

use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// The names of the `pub enum` items in `source`: lines that start with `pub enum`, so a doc line or a comment that mentions
/// the words is not an item.
fn pub_enums(source: &str) -> Vec<String> {
    source
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix("pub enum "))
        .map(|rest| {
            rest.chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect::<String>()
        })
        .filter(|n| !n.is_empty())
        .collect()
}

/// The lines of `text` between `ANCHOR: name` and `ANCHOR_END: name`, as mdBook includes them.
fn anchored(text: &str, name: &str) -> String {
    let start = format!("ANCHOR: {name}");
    let end = format!("ANCHOR_END: {name}");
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

/// `page` with each `{{#include path[:anchor]}}` replaced by the lines it names, relative to `base` (the page's directory).
/// Any other `{{#` directive is refused: this does not expand it, and a silent skip would hide names.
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
        let before = hay[..i].chars().next_back();
        let after = hay[i + word.len()..].chars().next();
        !before.is_some_and(is_word) && !after.is_some_and(is_word)
    })
}

/// The helpers, on literals: a comment is not an item, an anchor selects its lines, a word is a whole word.
#[test]
fn the_helpers_read_what_they_say() {
    let src = "/// pub enum Doc {}\n// pub enum Commented {}\npub enum Real<T> { A }\n    pub enum Indented {}\npub enumerate();\n";
    assert_eq!(pub_enums(src), vec!["Real", "Indented"]);

    let listing = "x\n// ANCHOR: a\nenum Foo {}\n// ANCHOR_END: a\ny\n// ANCHOR: b\nenum Bar {}\n// ANCHOR_END: b\n";
    assert_eq!(anchored(listing, "a"), "enum Foo {}");

    assert!(has_word("an `Edge` here", "Edge"));
    assert!(has_word("Edge::Start", "Edge"));
    assert!(!has_word("SheetEdge", "Edge"));
    assert!(!has_word("Edges", "Edge"));
}

#[test]
fn every_pub_enum_of_snora_core_is_on_the_vocabulary_page() {
    let root = root();
    let mut files = Vec::new();
    rs_files(&root.join("crates/snora-core/src"), &mut files);

    let mut enums: Vec<String> = Vec::new();
    for f in &files {
        enums.extend(pub_enums(
            &std::fs::read_to_string(f).expect("a source file"),
        ));
    }
    enums.sort();
    enums.dedup();

    // The premise: the parser found the enums `main` had. A parser that finds fewer would pass for the wrong reason.
    assert!(
        enums.len() >= 17,
        "snora-core had 17 `pub enum`s when this guard was written; the parser found {}: {enums:?}",
        enums.len()
    );

    let page_path = root.join("docs/src/reference/vocabulary.md");
    let page = std::fs::read_to_string(&page_path).expect("vocabulary.md");
    let shown = expand_includes(&page, page_path.parent().unwrap());

    let absent: Vec<&String> = enums.iter().filter(|e| !has_word(&shown, e)).collect();
    assert!(
        absent.is_empty(),
        "these `pub enum`s of snora-core are not on docs/src/reference/vocabulary.md (nor in a listing it includes): {absent:?}"
    );
}
