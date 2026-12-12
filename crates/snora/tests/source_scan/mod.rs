//! Shared by the source-reading guards of tranche 4's commit 10 (`manifest_guard.rs`, `feature_graph.rs`, `feature_surface.rs`): a
//! reader for the little of TOML a `Cargo.toml` uses here, and a scanner for the top-level items of a Rust source file, with the
//! `#[cfg(..)]` attributes above each. Each file under `tests/` is its own crate, so this is included with `mod source_scan;` (a
//! directory with a `mod.rs` is not a test target).
//!
//! **`snora` has no TOML parser among its dependencies, and a guard must not add one.** The reader has tests of its own, on literal
//! sources, in `manifest_guard.rs`; the item scanner's are in `feature_surface.rs`.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("cannot read {rel}: {e}"))
}

/// `line` up to its first `#` that is not inside a string.
pub fn strip_comment(line: &str) -> &str {
    let mut in_str = false;
    for (i, c) in line.char_indices() {
        match c {
            '"' => in_str = !in_str,
            '#' if !in_str => return &line[..i],
            _ => {}
        }
    }
    line
}

/// How much `text` opens and does not close, outside strings: `[` and `{` count up, `]` and `}` down.
pub fn depth_change(text: &str) -> i32 {
    let mut in_str = false;
    let mut d = 0;
    for c in text.chars() {
        match c {
            '"' => in_str = !in_str,
            '[' | '{' if !in_str => d += 1,
            ']' | '}' if !in_str => d -= 1,
            _ => {}
        }
    }
    d
}

/// `text` with every space, tab and newline outside a string removed: `{ workspace = true, optional = true }` becomes
/// `{workspace=true,optional=true}`.
pub fn compact(text: &str) -> String {
    let mut in_str = false;
    let mut out = String::new();
    for c in text.chars() {
        if c == '"' {
            in_str = !in_str;
        }
        if in_str || !c.is_whitespace() {
            out.push(c);
        }
    }
    out
}

/// Every `key = value` of the table `[section]`, in order, with the value compacted and joined over its lines. A key under another
/// table is not returned; a multi-line value under another table is read through, so that its lines are not taken for keys.
pub fn entries(manifest: &str, section: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut pending: Option<(String, String, i32, bool)> = None; // key, text so far, depth, in the wanted table
    for raw in manifest.lines() {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        if let Some((key, text, depth, wanted)) = pending.as_mut() {
            text.push_str(line);
            *depth += depth_change(line);
            if *depth <= 0 {
                if *wanted {
                    out.push((key.clone(), compact(text)));
                }
                pending = None;
            }
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') && !line.contains('=') {
            current = line[1..line.len() - 1].trim().to_owned();
            continue;
        }
        let Some(eq) = line.find('=') else { continue };
        let (key, value) = (
            line[..eq].trim().trim_matches('"').to_owned(),
            line[eq + 1..].trim(),
        );
        let depth = depth_change(value);
        let wanted = current == section;
        if depth > 0 {
            pending = Some((key, value.to_owned(), depth, wanted));
        } else if wanted {
            out.push((key, compact(value)));
        }
    }
    out
}

pub fn entry(manifest: &str, section: &str, key: &str) -> Option<String> {
    entries(manifest, section)
        .into_iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v)
}

/// The quoted strings of a compacted array (or table) value, in order, without their quotes.
pub fn strings(value: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur: Option<String> = None;
    for c in value.chars() {
        if c == '"' {
            match cur.take() {
                Some(done) => out.push(done),
                None => cur = Some(String::new()),
            }
        } else if let Some(s) = cur.as_mut() {
            s.push(c);
        }
    }
    out
}

/// Whether a feature's list is exactly `want`, in order.
pub fn is_exactly(list: &Option<Vec<String>>, want: &[&str]) -> bool {
    list.as_ref()
        .is_some_and(|l| l.len() == want.len() && l.iter().zip(want).all(|(a, b)| a == b))
}

/// A feature's list, or none if the manifest has no such feature.
pub fn feature(manifest: &str, name: &str) -> Option<Vec<String>> {
    entry(manifest, "features", name).map(|v| strings(&v))
}

/// Whether the dependency `name`, in `[section]`, is declared with `flag` (`optional=true`, `workspace=true`) in its inline table.
pub fn dep_has(manifest: &str, section: &str, name: &str, flag: &str) -> Option<bool> {
    entry(manifest, section, name).map(|v| v.contains(flag))
}

/// The manifest of every crate under `crates/`: (directory name, text).
pub fn crate_manifests() -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = std::fs::read_dir(root().join("crates"))
        .expect("crates/")
        .flatten()
        .filter(|e| e.path().join("Cargo.toml").is_file())
        .map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let text = std::fs::read_to_string(e.path().join("Cargo.toml")).unwrap();
            (name, text)
        })
        .collect();
    out.sort();
    out
}

// ---- the top-level items of a Rust source file ---------------------------------------------------------------------------

/// A top-level item of a source file (at column 0): the names it exports, and the `#[cfg(..)]` conditions directly above it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// The names a reader can write after the module's path: a `pub mod` or `pub fn` name, a `pub use`'s leaves (an `as` rename gives
    /// the new name).
    pub names: Vec<String>,
    /// The inside of each `#[cfg(..)]` above the item, whitespace removed outside strings: `feature="widgets"`.
    pub cfgs: Vec<String>,
    /// The first line of the item, trimmed.
    pub head: String,
    /// 1-based line.
    pub line: usize,
}

impl Item {
    /// Whether any `#[cfg(..)]` above this item names `feature`. (`all(feature = "widgets", feature = "lucide-icons")` names both.)
    pub fn gated_on(&self, feature: &str) -> bool {
        let want = format!("feature=\"{feature}\"");
        self.cfgs.iter().any(|c| c.contains(&want))
    }
}

/// The leaves of one `pub use ...;` statement: `a::{b, c}` gives `b` and `c`, `a::b` gives `b`, `a::b as c` gives `c`.
fn use_leaves(stmt: &str) -> Vec<String> {
    let names: Vec<&str> = match (stmt.find('{'), stmt.rfind('}')) {
        (Some(open), Some(close)) => stmt[open + 1..close].split(',').collect(),
        _ => vec![stmt.rsplit("::").next().unwrap_or(stmt)],
    };
    names
        .into_iter()
        .map(|n| n.rsplit(" as ").next().unwrap_or(n).trim().to_owned())
        .filter(|n| !n.is_empty() && n != "self")
        .collect()
}

/// The first identifier after `keyword` in `line`.
fn name_after(line: &str, keyword: &str) -> Option<String> {
    let rest = line.split_once(keyword)?.1.trim_start();
    let name: String = rest
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    (!name.is_empty()).then_some(name)
}

/// The top-level (column 0) `pub use`, `pub mod`, `pub fn`, `pub struct`, `pub enum`, `pub const`, `pub type` and `pub trait` items of
/// `src`, in order, each with the `#[cfg(..)]` attributes in the contiguous run of attribute, doc and comment lines above it. A
/// `//` comment inside a `pub use` statement is dropped.
pub fn items(src: &str) -> Vec<Item> {
    let lines: Vec<&str> = src.lines().collect();
    let mut out = Vec::new();
    let keywords = [
        "pub use ",
        "pub mod ",
        "pub fn ",
        "pub struct ",
        "pub enum ",
        "pub const ",
        "pub type ",
        "pub trait ",
    ];
    for (i, line) in lines.iter().enumerate() {
        let Some(kw) = keywords.iter().find(|k| line.starts_with(**k)) else {
            continue;
        };
        let names = if *kw == "pub use " {
            let mut stmt = String::new();
            for l in &lines[i..] {
                stmt.push_str(l.find("//").map_or(*l, |at| &l[..at]));
                stmt.push(' ');
                if l.contains(';') {
                    break;
                }
            }
            let stmt = stmt
                .trim()
                .trim_start_matches("pub use ")
                .trim_end_matches(';')
                .trim()
                .to_owned();
            use_leaves(&stmt)
        } else {
            name_after(line, kw.trim_end()).into_iter().collect()
        };
        let mut cfgs = Vec::new();
        let mut j = i;
        while j > 0 {
            let above = lines[j - 1].trim();
            if let Some(attr) = above.strip_prefix("#[cfg(") {
                let inner = attr.strip_suffix(")]").unwrap_or(attr);
                cfgs.push(compact(inner));
            } else if !(above.starts_with("#[") || above.starts_with("//")) {
                break;
            }
            j -= 1;
        }
        out.push(Item {
            names,
            cfgs,
            head: line.trim().to_owned(),
            line: i + 1,
        });
    }
    out
}

/// The item of `src` that exports `name`, if any.
pub fn item_named<'a>(items: &'a [Item], name: &str) -> Option<&'a Item> {
    items.iter().find(|it| it.names.iter().any(|n| n == name))
}
