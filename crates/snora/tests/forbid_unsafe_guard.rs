//! 0.67 follow-up, Unit 2, guard 3: **every publishable library crate of the workspace forbids `unsafe`**, and the list of
//! crates is read from the workspace, not written here.
//!
//! The book says snora contains no `unsafe` code. The six `lib.rs` files each carry `#![forbid(unsafe_code)]` today, and
//! nothing fails the day a seventh crate is added without it, or the line is dropped from one of the six in a refactor.
//!
//! # How the list is built
//!
//! The root `Cargo.toml`'s `members = [...]` array is read, each `dir/*` pattern is expanded to the directories under it
//! that hold a `Cargo.toml`, and a member counts as a **publishable library** if it has a `src/lib.rs` and its manifest
//! does not say `publish = false` (the examples do, so `examples/book_snippets`, which has a `lib.rs` and is not shipped,
//! is not asked). Each such `lib.rs` must carry the attribute **as its own line**, in this exact spelling.
//!
//! # What it cannot see
//!
//! A crate whose `lib.rs` forbids unsafe code but that gets `unsafe` through a macro from another crate is not the question
//! (`forbid` rejects that too). A member that is a library but lives outside the `members` array is not a member. A
//! different spelling (`#![forbid(unsafe_code, missing_docs)]`) fails this guard, which is the safe direction: a person
//! reads the line and either writes the exact form or changes this test with a reason.

use std::path::{Path, PathBuf};

const ATTRIBUTE: &str = "#![forbid(unsafe_code)]";

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The quoted strings of the `members = [ ... ]` array, without `#` comments.
fn member_patterns(manifest: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut inside = false;
    for line in manifest.lines() {
        let line = line.split('#').next().unwrap_or("");
        if !inside {
            let Some(rest) = line.trim_start().strip_prefix("members") else {
                continue;
            };
            let Some(rest) = rest.trim_start().strip_prefix('=') else {
                continue;
            };
            inside = true;
            collect_quoted(rest, &mut out);
            if rest.contains(']') {
                inside = false;
            }
            continue;
        }
        collect_quoted(line, &mut out);
        if line.contains(']') {
            inside = false;
        }
    }
    out
}

fn collect_quoted(text: &str, out: &mut Vec<String>) {
    let mut parts = text.split('"');
    parts.next();
    while let Some(quoted) = parts.next() {
        out.push(quoted.to_string());
        parts.next();
    }
}

/// Member directories: a `dir/*` pattern lists the sub-directories that hold a `Cargo.toml`, anything else is one directory.
fn member_dirs(root: &Path, patterns: &[String]) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    for p in patterns {
        if let Some(parent) = p.strip_suffix("/*") {
            let mut found: Vec<PathBuf> = std::fs::read_dir(root.join(parent))
                .unwrap_or_else(|e| panic!("cannot read {parent}: {e}"))
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|d| d.join("Cargo.toml").is_file())
                .collect();
            found.sort();
            dirs.extend(found);
        } else {
            dirs.push(root.join(p));
        }
    }
    dirs
}

fn says_publish_false(manifest: &str) -> bool {
    manifest.lines().any(|l| {
        let l = l.split('#').next().unwrap_or("").replace(' ', "");
        l == "publish=false"
    })
}

fn has_attribute(lib_rs: &str) -> bool {
    lib_rs
        .lines()
        .any(|l| l.trim_start().starts_with(ATTRIBUTE))
}

/// The parser, on a literal manifest: a comment, a glob, a plain path, the array over several lines.
#[test]
fn the_member_list_is_read_from_the_manifest_text() {
    let manifest = "[workspace]\nresolver = \"3\"\nmembers = [\n    \"crates/*\", # the crates\n    \"examples/*\",\n    \"tools/one\",\n]\n\n[workspace.package]\nname = \"not-a-member\"\n";
    assert_eq!(
        member_patterns(manifest),
        vec!["crates/*", "examples/*", "tools/one"]
    );
    assert_eq!(
        member_patterns("members = [\"a\", \"b\"]\n"),
        vec!["a", "b"]
    );
    assert!(says_publish_false("[package]\npublish = false\n"));
    assert!(says_publish_false("publish=false # not shipped\n"));
    assert!(!says_publish_false("[package]\nname = \"x\"\n"));
    assert!(has_attribute("//! doc\n#![forbid(unsafe_code)]\n"));
    assert!(!has_attribute(
        "// #![forbid(unsafe_code)]\n#![deny(unsafe_code)]\n"
    ));
}

#[test]
fn every_publishable_library_crate_forbids_unsafe_code() {
    let root = workspace_root();
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).expect("the root Cargo.toml");
    let dirs = member_dirs(&root, &member_patterns(&manifest));

    let mut checked = Vec::new();
    let mut missing = Vec::new();
    for d in dirs {
        let lib = d.join("src/lib.rs");
        if !lib.is_file() {
            continue;
        }
        let own = std::fs::read_to_string(d.join("Cargo.toml")).expect("a member's Cargo.toml");
        if says_publish_false(&own) {
            continue;
        }
        let name = d.file_name().unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(&lib).expect("a member's lib.rs");
        if !has_attribute(&text) {
            missing.push(name.clone());
        }
        checked.push(name);
    }

    // The premise: the enumeration found the library crates. A parser that finds none, or only a few, would pass vacuously.
    assert!(
        checked.len() >= 6,
        "the workspace lists at least the six snora crates as publishable libraries, found {checked:?}"
    );
    assert!(
        missing.is_empty(),
        "these library crates do not carry `{ATTRIBUTE}` as a line of their lib.rs: {missing:?} (checked {checked:?})"
    );
}
