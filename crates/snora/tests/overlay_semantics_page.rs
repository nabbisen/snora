//! The overlay page's checked lines name tests that exist (0.68, H15; the register's C3-T-07 and C3-T-08).
//!
//! `docs/src/reference/overlay-interaction-semantics.md` says, law by law, which test guards it. Those sentences are
//! the page's evidence, and a test renamed or moved leaves them naming nothing: the claim reads as guarded and no
//! longer is. This reads the page as text and checks, mechanically:
//!
//! 1. **Every `### Law N` has a checked paragraph**: a line that starts or contains `**Held by` (the present-tense
//!    form, RFC-152 F-1), `**Checked` or `Guarded in`, somewhere between the law's heading and the next `### `
//!    heading. **Only the laws above the page's `## Record` section count:** the Record repeats the law headings as
//!    history (how each law came to be checked), so it is cut off before the laws are read. This does not read the
//!    Record's own sentences, so a test name that only the Record mentions is not held by this guard.
//! 2. **Every test file it names exists**: each backticked name ending in `.rs` (a bare name is looked for under
//!    `crates/snora/tests`, then anywhere under `crates/`; a path is taken from the repository root).
//! 3. **Every test it names exists**: each backticked snake_case name with an underscore, in the checked text, is
//!    a `fn` of that name somewhere under `crates/*/tests` or `crates/*/src`.
//!
//! **What the page itself says went away is listed here, with the page's own words**, so that a name added to this
//! list is a visible decision. It is not a way to skip a name: each entry is a test or function the page says was removed.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Names the page mentions in the past tense, as removed (Law 7: "Those tests went with the function in 0.60.0"; Law 8: `next_zone`).
const REMOVED: &[(&str, &str)] = &[
    (
        "dismiss_on_escape",
        "Law 7: the helper was superseded by `AppLayout::escape` in 0.57 and removed in 0.60.0",
    ),
    (
        "next_zone",
        "Law 8: \"`next_zone` and its tests were removed in 0.64.0\"",
    ),
    (
        "both_open_modal_takes_priority",
        "Law 7: one of the 7 unit tests that \"went with the function in 0.60.0\"",
    ),
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in read.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// The page's laws: `(number, the text from its heading to the next `### `)`.
fn laws(page: &str) -> Vec<(u32, &str)> {
    let mut starts: Vec<(usize, u32)> = Vec::new();
    let mut offset = 0;
    for line in page.split_inclusive('\n') {
        if let Some(rest) = line.strip_prefix("### Law ") {
            let n: u32 = rest
                .split(|c: char| !c.is_ascii_digit())
                .next()
                .and_then(|d| d.parse().ok())
                .unwrap_or_else(|| panic!("a Law heading with no number: {line:?}"));
            starts.push((offset, n));
        }
        offset += line.len();
    }
    let mut out = Vec::new();
    for (i, (start, n)) in starts.iter().enumerate() {
        let end = page[start + 1..]
            .find("\n### ")
            .map(|e| start + 1 + e)
            .or_else(|| page[start + 1..].find("\n## ").map(|e| start + 1 + e))
            .unwrap_or(page.len());
        let end = starts.get(i + 1).map_or(end, |(next, _)| end.min(*next));
        out.push((*n, &page[*start..end]));
    }
    out
}

/// The backticked spans of `text`.
fn spans(text: &str) -> Vec<&str> {
    text.split('`').skip(1).step_by(2).collect()
}

#[test]
fn every_law_has_a_checked_paragraph_and_every_test_it_names_exists() {
    let page =
        std::fs::read_to_string(root().join("docs/src/reference/overlay-interaction-semantics.md"))
            .expect("the overlay page");
    // The laws are above the Record; the Record repeats their headings as history (RFC-152 B-6).
    let page = page.split("\n## Record").next().unwrap_or(&page);
    let laws = laws(page);
    assert_eq!(
        laws.iter().map(|(n, _)| *n).collect::<Vec<_>>(),
        (1..=8).collect::<Vec<_>>(),
        "the page's laws: a law added or dropped needs this line read"
    );

    let mut files = Vec::new();
    rust_files(&root().join("crates"), &mut files);
    let sources: Vec<(PathBuf, String)> = files
        .into_iter()
        .map(|p| {
            let text = std::fs::read_to_string(&p).unwrap_or_default();
            (p, text)
        })
        .collect();
    let declared = |name: &str| {
        let needle = format!("fn {name}");
        sources.iter().any(|(_, text)| {
            text.match_indices(&needle).any(|(at, _)| {
                // `fn name` followed by `(` or `<`, so `fn name_two` does not count for `name`.
                matches!(text[at + needle.len()..].chars().next(), Some('(' | '<'))
            })
        })
    };

    let mut off = Vec::new();
    let mut named_files = BTreeSet::new();
    let mut named_tests = BTreeSet::new();
    for (n, law) in &laws {
        // The first of the markers: a law's paragraph is "Held by" (present tense) or, on a law not yet rewritten,
        // "Checked" / "Guarded in".
        let at = ["**Held by", "**Checked", "Guarded in", "Checked"]
            .iter()
            .filter_map(|marker| law.find(marker))
            .min();
        let Some(at) = at else {
            off.push(format!("Law {n}: no checked paragraph"));
            continue;
        };
        for span in spans(&law[at..]) {
            if let Some(file) = span.strip_suffix(".rs") {
                let name = format!("{file}.rs");
                named_files.insert(name.clone());
                let by_path = root().join(&name).is_file();
                let by_name = sources.iter().any(|(p, _)| {
                    p.file_name()
                        .is_some_and(|f| f.to_string_lossy() == name.rsplit('/').next().unwrap())
                });
                if !(by_path || by_name) {
                    off.push(format!(
                        "Law {n}: names the file `{name}`, which is not under crates/"
                    ));
                }
            } else if span.contains('_')
                && span
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
                && !span.starts_with('_')
            {
                if REMOVED.iter().any(|(r, _)| *r == span) {
                    continue;
                }
                named_tests.insert(span.to_owned());
                if !declared(span) {
                    off.push(format!(
                        "Law {n}: names `{span}`, and no `fn {span}` exists under crates/"
                    ));
                }
            }
        }
    }
    println!(
        "files named: {named_files:?}\ntests named: {} of them",
        named_tests.len()
    );
    assert!(
        named_tests.len() >= 8 && named_files.len() >= 3,
        "the premise: the page names tests and files ({} tests, {} files); did the page's shape change?",
        named_tests.len(),
        named_files.len()
    );
    assert!(
        off.is_empty(),
        "the overlay page's checked lines name what does not exist:\n  {}",
        off.join("\n  ")
    );
}
