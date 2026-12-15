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
    // (17 when the guard was written; 16 since 0.73.0 removed `ToastAttention`.)
    assert!(
        enums.len() >= 16,
        "snora-core has 16 `pub enum`s; the parser found {}: {enums:?}",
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

// ---- A1-081 (coverage tranche 4, P75): the variants of `ToastIntent` are the page's list --------------------------------------------

/// The variant names of `pub enum <name> { .. }` in `src`: lines at four spaces that start with a capital letter, after any doc
/// comment, up to the closing `}` at column 0. Comments are not variants.
fn enum_variants(src: &str, name: &str) -> Vec<String> {
    let header = format!("pub enum {name} {{");
    let start = src
        .find(&header)
        .unwrap_or_else(|| panic!("`{header}` not found"));
    src[start + header.len()..]
        .lines()
        .skip(1)
        .take_while(|l| *l != "}")
        .filter(|l| {
            l.starts_with("    ") && !l.starts_with("     ") && !l.trim_start().starts_with("//")
        })
        .map(|l| {
            l.trim_start()
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect::<String>()
        })
        .filter(|n| n.chars().next().is_some_and(char::is_uppercase))
        .collect()
}

/// The backticked names in the sentence of `text` that starts at `opening` and ends at the first full stop followed by white space.
fn names_in_sentence(text: &str, opening: &str) -> Vec<String> {
    let at = text
        .find(opening)
        .unwrap_or_else(|| panic!("the sentence `{opening}` is not on the page"));
    let rest = &text[at..];
    let end = rest
        .char_indices()
        .find(|(i, c)| *c == '.' && rest[i + 1..].starts_with(char::is_whitespace))
        .map_or(rest.len(), |(i, _)| i);
    rest[..end]
        .split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

/// The two readers, on literal text.
#[test]
fn the_variant_and_sentence_readers_read_what_they_say() {
    let src = "pub enum Other {\n    X,\n}\n\n#[derive(Debug)]\npub enum Intent {\n    /// Doc.\n    Debug,\n    // a comment\n    Info,\n    /// Doc\n    ///   more.\n    Error(u8),\n    #[allow(dead_code)]\n    Wild { a: u8 },\n}\n";
    assert_eq!(
        enum_variants(src, "Intent"),
        vec!["Debug", "Info", "Error", "Wild"]
    );
    let page = "Intro. `Intent` is one of `A`, `B`,\n`C`. Then `D` is not in it.";
    assert_eq!(
        names_in_sentence(page, "`Intent` is one of"),
        vec!["Intent", "A", "B", "C"]
    );
}

/// **A1-081: "`ToastIntent` is one of `Debug`, `Info`, `Success`, `Warning`, `Error`"** (`04-toasts.md`, "Intent → color"). The variants of
/// the enum, read from `snora-core/src/toast.rs`, and the names in that sentence, read from the page as mdBook shows it, are the same
/// **set**, and that set is the five written out here. A sixth variant fails until the page names it, and a name the page keeps
/// after a variant is removed fails the same way. (`vocabulary_guard`'s first test reads only that the *enum's name* is on
/// `vocabulary.md`; this is the one that reads what is in it.)
///
/// **What it would not catch:** that the page says the right *thing* about a variant, or a seventh word that is not a variant
/// (`Hint`) named in the same sentence on purpose: it would fail here, and that is the test saying the sentence is a list.
#[test]
fn toast_intent_variants_are_the_pages_list() {
    let root = root();
    let source =
        std::fs::read_to_string(root.join("crates/snora-core/src/toast.rs")).expect("toast.rs");
    let mut variants = enum_variants(&source, "ToastIntent");
    variants.sort();

    let page_path = root.join("docs/src/getting-started/04-toasts.md");
    let page = std::fs::read_to_string(&page_path).expect("04-toasts.md");
    let shown = expand_includes(&page, page_path.parent().unwrap());
    let mut listed = names_in_sentence(&shown, "`ToastIntent` is one of");
    assert_eq!(
        listed.first().map(String::as_str),
        Some("ToastIntent"),
        "the sentence starts with the type's name"
    );
    listed.remove(0);
    listed.sort();

    let five = ["Debug", "Error", "Info", "Success", "Warning"];
    assert_eq!(
        listed, five,
        "premise: the page's sentence names the five (sorted); if the book changed, the claim changed"
    );
    assert_eq!(
        variants, listed,
        "`ToastIntent`'s variants and the list on 04-toasts.md disagree: a variant needs a word on the page, and a word on the page needs a variant"
    );
}
