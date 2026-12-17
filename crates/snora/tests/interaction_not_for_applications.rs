//! **Every public item of `snora-interaction` says it is not for applications, and is used by `snora` or `snora-widgets`**
//! (coverage 0.71, tranche 4, §C.1; audit 0.69 C's N-2 and T-10, "ruling 2").
//!
//! `snora-interaction`'s own page says: *"This crate exists to serve snora's own crates, and applications should not depend on
//! it … its public items are there for those two crates."* A reader who reaches `Control`'s page from a search never sees that
//! front page, and a line on 14 of 47 pages reads as "the other 33 are for you". So the rule is one test:
//!
//! * **every public item** (what the crate re-exports at its root, and the items of its one public module, `contrast`, with
//!   the module itself) is imported by `snora` or `snora-widgets` in code that ships, **or** is on [`ALLOWED_UNUSED`], with
//!   the reason;
//! * **and its own page says it is not for applications:** the item's own `///` doc, not the `//!` of the private module it
//!   lives in, which no reader sees on docs.rs. A public module's page is its `//!`.
//! * **and the crate page says so once** (`lib.rs`'s `//!`).
//!
//! The items are read from the source (`lib.rs`'s `pub use` and `pub mod`, and each definition), not from a list kept here, so
//! a new public item with no line, or with no user, fails the day it is added.
//!
//! # What the source reader does
//!
//! It blanks comments, strings and char literals, drops items under `#[cfg(test)]` (and the files they declare), and reads
//! each `pub` definition at the top level of a file. The readers have their own tests, on literal source, below.
//!
//! # What it would not catch
//!
//! That a line says anything true: the test reads for the words "not for applications", not for who the clause names. That an
//! item is *really* used (a name imported and never called passes). A public item that is not a top-level definition of a
//! file (a `pub` item inside a function or an `impl` is not one). And it does not hold that the book agrees: the crate page's
//! sentence is the book's, and this reads it.
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// What a page must say, once whitespace is collapsed and case is dropped.
const PHRASE: &str = "not for applications";

/// A floor under the readers: today's count of pages (47) and, roughly, of the names the two crates import (44).
const PAGES_FLOOR: usize = 45;
const USES_FLOOR: usize = 30;

/// A public item that neither `snora` nor `snora-widgets` imports, **with the reason**. Each entry is live: the item is
/// public, and still unused; the day a crate uses it, or it goes, its entry fails and is removed. (`lib.rs`'s page lists the first three, which no crate will use; the last two are Unit 1b's to take off, and so are not on it.)
const ALLOWED_UNUSED: [(&str, &str); 5] = [
    (
        "ToastReport",
        "deprecated in 0.73.0 and removed in 0.76.0: nothing in snora uses it since 0.73, when the toast relay it served was removed (`ToastStack::report` is its only use, and nothing calls that)",
    ),
    (
        "contrast::AA_TEXT",
        "read by `readable_text` inside its own module; neither crate names it (snora's CI checks that it agrees with the other copies of the number)",
    ),
    (
        "contrast::relative_luminance",
        "read by `contrast_ratio` inside its own module; neither crate names it",
    ),
    (
        "slash_room",
        "`SlashFace` reads it inside this crate (RFC-151 R-3); `snora-widgets`' text input (Unit 1b) is the other caller, and it takes this entry off the day it lands: the guard then fails the entry, by design",
    ),
    (
        "SlashRoom",
        "what `slash_room` returns; `snora-widgets`' text input (Unit 1b) names it or reads its fields, and takes this entry off the day it lands",
    ),
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

// ---- the reader ------------------------------------------------------------------------------------------------------

fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// `src` with comments, strings and char literals replaced by spaces. Every newline is kept, so a line number means the same
/// thing before and after. A lifetime (`'a`) is code and stays.
fn blank(src: &str) -> String {
    let c: Vec<char> = src.chars().collect();
    let n = c.len();
    let keep_nl = |ch: char| if ch == '\n' { '\n' } else { ' ' };
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    while i < n {
        let ch = c[i];
        if ch == '/' && i + 1 < n && c[i + 1] == '/' {
            while i < n && c[i] != '\n' {
                out.push(' ');
                i += 1;
            }
        } else if ch == '/' && i + 1 < n && c[i + 1] == '*' {
            let mut depth = 0;
            while i < n {
                if c[i] == '/' && i + 1 < n && c[i + 1] == '*' {
                    depth += 1;
                    out.push_str("  ");
                    i += 2;
                } else if c[i] == '*' && i + 1 < n && c[i + 1] == '/' {
                    depth -= 1;
                    out.push_str("  ");
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    out.push(keep_nl(c[i]));
                    i += 1;
                }
            }
        } else if ch == 'r' && (i == 0 || !is_ident_char(c[i - 1])) && {
            let mut j = i + 1;
            while j < n && c[j] == '#' {
                j += 1;
            }
            j < n && c[j] == '"'
        } {
            let mut hashes = 0;
            let mut j = i + 1;
            while c[j] == '#' {
                hashes += 1;
                j += 1;
            }
            j += 1;
            // Up to the closing quote followed by as many hashes.
            loop {
                if j >= n {
                    break;
                }
                if c[j] == '"' && (0..hashes).all(|k| j + 1 + k < n && c[j + 1 + k] == '#') {
                    j += 1 + hashes;
                    break;
                }
                j += 1;
            }
            for &x in &c[i..j.min(n)] {
                out.push(keep_nl(x));
            }
            i = j.min(n);
        } else if ch == '"' {
            out.push(' ');
            i += 1;
            while i < n && c[i] != '"' {
                if c[i] == '\\' && i + 1 < n {
                    out.push(' ');
                    out.push(keep_nl(c[i + 1]));
                    i += 2;
                } else {
                    out.push(keep_nl(c[i]));
                    i += 1;
                }
            }
            if i < n {
                out.push(' ');
                i += 1;
            }
        } else if ch == '\'' {
            if i + 1 < n && c[i + 1] == '\\' {
                let mut j = i + 3;
                while j < n && c[j] != '\'' {
                    j += 1;
                }
                let end = (j + 1).min(n);
                for _ in i..end {
                    out.push(' ');
                }
                i = end;
            } else if i + 2 < n && c[i + 2] == '\'' {
                out.push_str("   ");
                i += 3;
            } else {
                out.push(ch);
                i += 1;
            }
        } else {
            out.push(ch);
            i += 1;
        }
    }
    out
}

/// Whether `text` has `word` with no identifier character on either side.
fn has_word(text: &str, word: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    let w: Vec<char> = word.chars().collect();
    (0..chars.len().saturating_sub(w.len() - 1)).any(|i| {
        chars[i..i + w.len()] == w[..]
            && (i == 0 || !is_ident_char(chars[i - 1]))
            && (i + w.len() == chars.len() || !is_ident_char(chars[i + w.len()]))
    })
}

/// The blanked `code` with every `#[cfg(..test..)]` item blanked (an attribute that names `test` and not `not(`), and the
/// names of the files such an item declares (`#[cfg(test)] mod x;`).
fn strip_tests(code: &str) -> (String, Vec<String>) {
    let mut c: Vec<char> = code.chars().collect();
    let n = c.len();
    let mut declared = Vec::new();
    let mut i = 0;
    while i + 1 < n {
        if !(c[i] == '#' && c[i + 1] == '[') {
            i += 1;
            continue;
        }
        let attr_end = match matching(&c, i + 1) {
            Some(e) => e,
            None => break,
        };
        let attr: String = c[i..=attr_end].iter().collect();
        let is_test =
            attr.starts_with("#[cfg(") && has_word(&attr, "test") && !attr.contains("not(");
        if !is_test {
            i = attr_end + 1;
            continue;
        }
        // The item: past further attributes, up to its `;` or the end of its `{ .. }`.
        let mut j = attr_end + 1;
        loop {
            while j < n && c[j].is_whitespace() {
                j += 1;
            }
            if j + 1 < n && c[j] == '#' && c[j + 1] == '[' {
                j = matching(&c, j + 1).map_or(n, |e| e + 1);
            } else {
                break;
            }
        }
        let head: String = c[j..n.min(j + 80)].iter().collect();
        let mut words = head
            .split(|x: char| !is_ident_char(x))
            .filter(|w| !w.is_empty());
        let mut first = words.next();
        if first == Some("pub") {
            first = words.next();
        }
        let mod_name = if first == Some("mod") {
            words.next().map(str::to_string)
        } else {
            None
        };
        let mut k = j;
        let mut bracket = 0i32;
        let end = loop {
            if k >= n {
                break n;
            }
            match c[k] {
                '{' => break matching(&c, k).map_or(n, |e| e + 1),
                '[' | '(' => bracket += 1,
                ']' | ')' => bracket -= 1,
                ';' if bracket == 0 => {
                    if let Some(name) = &mod_name {
                        declared.push(name.clone());
                    }
                    break k + 1;
                }
                _ => {}
            }
            k += 1;
        };
        for x in &mut c[i..end] {
            if *x != '\n' {
                *x = ' ';
            }
        }
        i = end;
    }
    (c.into_iter().collect(), declared)
}

/// The index of the bracket that closes the one at `open` (`{`, `[` or `(`), in blanked code.
fn matching(c: &[char], open: usize) -> Option<usize> {
    let (o, cl) = match c[open] {
        '{' => ('{', '}'),
        '[' => ('[', ']'),
        '(' => ('(', ')'),
        _ => return None,
    };
    let mut depth = 0;
    for (k, &ch) in c.iter().enumerate().skip(open) {
        if ch == o {
            depth += 1;
        } else if ch == cl {
            depth -= 1;
            if depth == 0 {
                return Some(k);
            }
        }
    }
    None
}

/// One source file: its path under the crate's `src`, its text, and its code (blanked, tests stripped).
struct Src {
    rel: String,
    raw: String,
    code: String,
}

/// The files of one crate that ship: tests stripped inside each, and the files that `#[cfg(test)] mod x;` declares left out
/// (with everything under them).
fn prepare(files: Vec<(String, String)>) -> Vec<Src> {
    let mut skip: BTreeSet<String> = BTreeSet::new();
    let mut all = Vec::new();
    for (rel, raw) in files {
        let (code, declared) = strip_tests(&blank(&raw));
        let p = Path::new(&rel);
        let stem = p.file_stem().unwrap().to_string_lossy().into_owned();
        let parent = p.parent().unwrap_or(Path::new("")).to_path_buf();
        let sub = if ["lib", "main", "mod"].contains(&stem.as_str()) {
            parent
        } else {
            parent.join(&stem)
        };
        for m in declared {
            skip.insert(sub.join(format!("{m}.rs")).to_string_lossy().into_owned());
            skip.insert(sub.join(&m).join("mod.rs").to_string_lossy().into_owned());
        }
        all.push(Src { rel, raw, code });
    }
    let skipped: Vec<String> = skip.iter().cloned().collect();
    all.into_iter()
        .filter(|f| {
            !skipped.iter().any(|s| {
                f.rel == *s
                    || f.rel
                        .starts_with(&format!("{}/", s.trim_end_matches(".rs")))
            })
        })
        .collect()
}

/// Every `.rs` file under `dir`, as (path relative to `dir`, text), in a fixed order.
fn read_dir(dir: &Path) -> Vec<(String, String)> {
    fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, String)>) {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                walk(&p, base, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                let rel = p.strip_prefix(base).unwrap().to_string_lossy().into_owned();
                out.push((rel, std::fs::read_to_string(&p).unwrap()));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out
}

/// A page a reader of docs.rs can reach: an item, or the public module.
struct Page {
    /// `Control`, `contrast::AA_TEXT`, or `contrast (module)`.
    name: String,
    /// The last segment: what an importing crate names.
    leaf: String,
    /// The page's own docs, lower case, whitespace collapsed.
    doc: String,
    at: String,
    /// False where `lib.rs` exports a name whose definition cannot be found.
    found: bool,
}

fn norm(s: &str) -> String {
    s.to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The `///` doc of the item whose definition is on `line` (0-based) of `raw`: the lines above it, past its attributes.
fn doc_of(raw: &str, line: usize) -> String {
    let lines: Vec<&str> = raw.lines().collect();
    let mut docs = Vec::new();
    let mut i = line as isize - 1;
    while i >= 0 {
        let t = lines[i as usize].trim();
        if let Some(d) = t.strip_prefix("///") {
            docs.push(d.to_string());
            i -= 1;
        } else if t.starts_with("#[") {
            i -= 1;
        } else if t.ends_with(']') || t.ends_with(")]") {
            // The close of an attribute that began lines above.
            let mut j = i;
            while j >= 0 && !lines[j as usize].trim().starts_with("#[") {
                j -= 1;
            }
            if j < 0 || i - j > 12 {
                break;
            }
            i = j - 1;
        } else {
            break;
        }
    }
    docs.reverse();
    norm(&docs.join("\n"))
}

/// The `pub` definitions at the top level of `f`: (kind, name, line).
fn top_level_pub(f: &Src) -> Vec<(String, String, usize)> {
    const KINDS: [&str; 8] = [
        "struct", "enum", "trait", "fn", "type", "const", "static", "union",
    ];
    let mut depth = 0i32;
    let mut out = Vec::new();
    for (ln, line) in f.code.lines().enumerate() {
        let t = line.trim_start();
        if depth == 0
            && let Some(rest) = t.strip_prefix("pub ")
        {
            {
                let mut words = rest.split_whitespace().peekable();
                // `const fn`, `unsafe fn`, `async fn`: a qualifier, then the keyword.
                while let Some(&w) = words.peek() {
                    let next_is_item = {
                        let mut look = words.clone();
                        look.next();
                        look.peek().is_some_and(|n| {
                            KINDS.contains(n) || ["unsafe", "async", "const"].contains(n)
                        })
                    };
                    if ["const", "unsafe", "async"].contains(&w) && next_is_item {
                        words.next();
                    } else {
                        break;
                    }
                }
                if let (Some(kind), Some(name)) = (words.next(), words.next())
                    && KINDS.contains(&kind)
                {
                    let name: String = name.chars().take_while(|&c| is_ident_char(c)).collect();
                    if !name.is_empty() {
                        out.push((kind.to_string(), name, ln));
                    }
                }
            }
        }
        depth += line.matches('{').count() as i32 - line.matches('}').count() as i32;
    }
    out
}

/// `lib.rs`'s public surface: the names its `pub use` statements export, and its `pub mod` names.
fn lib_surface(lib: &Src) -> (Vec<String>, Vec<String>) {
    let mut names = Vec::new();
    let mut mods = Vec::new();
    let code = &lib.code;
    for line in code.lines() {
        let t = line.trim();
        if let Some(m) = t.strip_prefix("pub mod ") {
            mods.push(m.trim_end_matches(';').trim().to_string());
        }
    }
    let mut rest = code.as_str();
    while let Some(at) = rest.find("pub use ") {
        let after = &rest[at + "pub use ".len()..];
        let end = after.find(';').expect("a `pub use` with no `;`");
        let body = &after[..end];
        assert!(
            !body.contains('*'),
            "the reader does not follow a glob export: {body}"
        );
        assert!(
            !body.contains(" as "),
            "the reader does not follow `as` in an export: {body}"
        );
        if let Some(open) = body.find('{') {
            let close = body.rfind('}').expect("a `{` with no `}`");
            let inner = &body[open + 1..close];
            assert!(
                !inner.contains('{'),
                "the reader does not follow nested braces: {body}"
            );
            names.extend(
                inner
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty() && *s != "self")
                    .map(str::to_string),
            );
        } else {
            names.push(body.trim().rsplit("::").next().unwrap().to_string());
        }
        rest = &after[end..];
    }
    (names, mods)
}

/// Every page of the crate: what `lib.rs` exports, and the `pub mod`s with their own `pub` items.
fn pages(files: &[Src]) -> Vec<Page> {
    let lib = files.iter().find(|f| f.rel == "lib.rs").expect("lib.rs");
    let (exports, mods) = lib_surface(lib);
    let mut defs: BTreeMap<String, Vec<(usize, usize)>> = BTreeMap::new();
    for (fi, f) in files.iter().enumerate() {
        for (_, name, ln) in top_level_pub(f) {
            defs.entry(name).or_default().push((fi, ln));
        }
    }
    let mut out = Vec::new();
    for name in exports {
        match defs.get(&name).map(Vec::as_slice) {
            Some([(fi, ln)]) => out.push(Page {
                name: name.clone(),
                leaf: name,
                doc: doc_of(&files[*fi].raw, *ln),
                at: format!("{}:{}", files[*fi].rel, ln + 1),
                found: true,
            }),
            _ => out.push(Page {
                leaf: name.clone(),
                name,
                doc: String::new(),
                at: "lib.rs".into(),
                found: false,
            }),
        }
    }
    for m in mods {
        let file = files
            .iter()
            .find(|f| f.rel == format!("{m}.rs") || f.rel == format!("{m}/mod.rs"))
            .unwrap_or_else(|| panic!("`pub mod {m};` has no file"));
        let top: Vec<&str> = file
            .raw
            .lines()
            .map(str::trim)
            .filter_map(|l| l.strip_prefix("//!"))
            .collect();
        out.push(Page {
            name: format!("{m} (module)"),
            leaf: m.clone(),
            doc: norm(&top.join("\n")),
            at: format!("{}:1", file.rel),
            found: true,
        });
        for (_, name, ln) in top_level_pub(file) {
            out.push(Page {
                name: format!("{m}::{name}"),
                leaf: name,
                doc: doc_of(&file.raw, ln),
                at: format!("{}:{}", file.rel, ln + 1),
                found: true,
            });
        }
    }
    out
}

/// Tokens of blanked code: identifiers, `::`, and every other character alone.
fn tokens(code: &str) -> Vec<String> {
    let c: Vec<char> = code.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        if is_ident_char(c[i]) {
            let s = i;
            while i < c.len() && is_ident_char(c[i]) {
                i += 1;
            }
            out.push(c[s..i].iter().collect());
        } else if c[i] == ':' && i + 1 < c.len() && c[i + 1] == ':' {
            out.push("::".into());
            i += 2;
        } else {
            if !c[i].is_whitespace() {
                out.push(c[i].to_string());
            }
            i += 1;
        }
    }
    out
}

fn is_ident(t: &str) -> bool {
    t.chars()
        .next()
        .is_some_and(|c| c.is_alphabetic() || c == '_')
}

/// What one `snora_interaction::..` path (or `{ .. }` group) names, from token `i`; returns the next index.
fn path_names(
    t: &[String],
    mut i: usize,
    modules: &BTreeSet<String>,
    out: &mut Vec<String>,
    glob: &mut bool,
) -> usize {
    if i >= t.len() {
        return i;
    }
    if t[i] == "{" {
        i += 1;
        while i < t.len() && t[i] != "}" {
            i = path_names(t, i, modules, out, glob);
            if i < t.len() && t[i] == "," {
                i += 1;
            }
        }
        return i + 1;
    }
    if t[i] == "*" {
        *glob = true;
        return i + 1;
    }
    if is_ident(&t[i]) {
        let name = t[i].clone();
        out.push(name.clone());
        i += 1;
        if i + 1 < t.len() && t[i] == "as" {
            return i + 2;
        }
        if i + 1 < t.len() && t[i] == "::" && modules.contains(&name) {
            return path_names(t, i + 1, modules, out, glob);
        }
        return i;
    }
    i + 1
}

/// What a crate's shipping code takes from `snora_interaction`.
#[derive(Default)]
struct Uses {
    names: BTreeSet<String>,
    /// Names under a `pub use snora_interaction::..` (not `pub(crate)`): an application could reach them.
    reexported: BTreeSet<String>,
    glob: bool,
    aliased: bool,
}

fn uses_in(files: &[Src], modules: &BTreeSet<String>) -> Uses {
    let mut u = Uses::default();
    for f in files {
        let t = tokens(&f.code);
        for i in 0..t.len() {
            if t[i] != "snora_interaction" {
                continue;
            }
            if t.get(i + 1).is_some_and(|x| x == "as") {
                u.aliased = true;
            }
            if t.get(i + 1).is_some_and(|x| x == "::") {
                let mut names = Vec::new();
                path_names(&t, i + 2, modules, &mut names, &mut u.glob);
                let public = i >= 2 && t[i - 1] == "use" && t[i - 2] == "pub";
                for n in names {
                    if public {
                        u.reexported.insert(n.clone());
                    }
                    u.names.insert(n);
                }
            }
        }
    }
    u
}

// ---- the readers' own tests ------------------------------------------------------------------------------------------

#[test]
fn the_blanker_keeps_code_and_lines_and_drops_comments_strings_and_chars() {
    let src = "let a = 'x'; // pub struct Hidden;\nlet s = \"pub fn Nope\"; let l: &'static str = r#\"pub fn Raw\"#;\n/* pub enum Block */ pub fn real<'a>() {}\n";
    let b = blank(src);
    assert_eq!(
        b.matches('\n').count(),
        src.matches('\n').count(),
        "every newline is kept"
    );
    assert!(
        b.contains("pub fn real<'a>() {}"),
        "code stays, a lifetime with it: {b}"
    );
    assert!(
        b.contains("&'static str"),
        "a lifetime is not a char literal: {b}"
    );
    for gone in ["Hidden", "Nope", "Raw", "Block", "'x'"] {
        assert!(
            !b.contains(gone),
            "`{gone}` is a comment, a string or a char: {b}"
        );
    }
}

#[test]
fn test_items_are_dropped_and_the_files_they_declare_are_named() {
    let src = "pub struct Keep;\n#[cfg(test)]\nmod tests { pub struct T; fn f() { let x = { 1 }; } }\n#[cfg(all(test, feature = \"design\"))]\nmod more;\n#[cfg(not(test))]\npub struct NotTest;\n#[cfg(test)]\nfn helper() {}\npub struct After;\n";
    let (code, declared) = strip_tests(&blank(src));
    for kept in ["Keep", "NotTest", "After"] {
        assert!(code.contains(kept), "`{kept}` ships: {code}");
    }
    for gone in ["struct T;", "helper", "mod more"] {
        assert!(!code.contains(gone), "`{gone}` is test code: {code}");
    }
    assert_eq!(
        declared,
        vec!["more".to_string()],
        "`mod more;` is the one file a test attribute declares"
    );
    assert_eq!(
        code.matches('\n').count(),
        src.matches('\n').count(),
        "every newline is kept"
    );
}

fn page<'a>(pages: &'a [Page], name: &str) -> &'a Page {
    pages.iter().find(|p| p.name == name).unwrap_or_else(|| {
        panic!(
            "no page `{name}` in {:?}",
            pages.iter().map(|p| &p.name).collect::<Vec<_>>()
        )
    })
}

#[test]
fn pages_are_the_exports_and_the_public_modules_items_with_their_own_docs() {
    let files = prepare(vec![
        ("lib.rs".into(), "mod a;\npub mod m;\npub use a::{One, f};\n#[allow(deprecated)]\npub use a::Old;\npub use a::Missing;\n".into()),
        (
            "a.rs".into(),
            "/// One thing. **Not for\n/// applications:** x.\n#[derive(Debug)]\npub struct One;\n/// A function.\npub fn f() {}\n/// Old.\n#[deprecated(\n    note = \"x\"\n)]\npub struct Old;\npub(crate) struct Hidden;\nimpl One { pub fn method() {} }\n".into(),
        ),
        (
            "m.rs".into(),
            "//! Module page. Not for applications.\n/// Item.\npub const K: u8 = 1;\npub(crate) fn private() {}\n#[cfg(test)]\nmod tests { pub fn t() {} }\n".into(),
        ),
    ]);
    let ps = pages(&files);
    let mut names: Vec<&str> = ps.iter().map(|p| p.name.as_str()).collect();
    names.sort();
    assert_eq!(
        names,
        ["Missing", "Old", "One", "f", "m (module)", "m::K"],
        "the exports, the module, its one public item; not `Hidden`, `method`, `private`, `t`"
    );
    assert!(
        page(&ps, "One").doc.contains(PHRASE),
        "a phrase wrapped across `///` lines is read whole"
    );
    assert!(!page(&ps, "f").doc.contains(PHRASE));
    assert!(
        !page(&ps, "Old").doc.contains(PHRASE),
        "a multi-line attribute is walked past, to the doc above it"
    );
    assert_eq!(page(&ps, "Old").doc, "old.");
    assert!(
        page(&ps, "m (module)").doc.contains(PHRASE),
        "a public module's page is its `//!`"
    );
    assert!(
        !page(&ps, "m::K").doc.contains(PHRASE),
        "an item's page is its own `///`, not the module's `//!`"
    );
    assert!(
        !page(&ps, "Missing").found,
        "an export with no definition is reported, not skipped"
    );
    assert_eq!(page(&ps, "One").at, "a.rs:4");
}

#[test]
fn imports_are_read_through_groups_modules_and_paths_but_not_comments_or_tests() {
    let src = "use snora_interaction::{Control, contrast::{contrast_ratio as cr, readable_text}, Role};\n\
        fn f() { snora_interaction::zone_focus::<()>(a); snora_interaction::Underlined::new(x); let _ = snora_interaction::contrast::stronger_pole; }\n\
        // snora_interaction::InComment\n\
        #[cfg(test)]\nmod tests { use snora_interaction::OnlyInTests; }\n\
        pub use snora_interaction::Exposed;\npub(crate) use snora_interaction::Private;\n";
    let files = prepare(vec![("lib.rs".into(), src.into())]);
    let modules: BTreeSet<String> = ["contrast".to_string()].into();
    let u = uses_in(&files, &modules);
    for want in [
        "Control",
        "contrast",
        "contrast_ratio",
        "readable_text",
        "Role",
        "zone_focus",
        "Underlined",
        "stronger_pole",
        "Exposed",
        "Private",
    ] {
        assert!(
            u.names.contains(want),
            "`{want}` is imported: {:?}",
            u.names
        );
    }
    for not in ["InComment", "OnlyInTests", "new", "cr"] {
        assert!(
            !u.names.contains(not),
            "`{not}` is a comment, test code, a method or an alias: {:?}",
            u.names
        );
    }
    assert_eq!(
        u.reexported,
        ["Exposed".to_string()].into(),
        "only a plain `pub use` is public; `pub(crate) use` is not"
    );
    assert!(!u.glob && !u.aliased);
}

// ---- the claim -------------------------------------------------------------------------------------------------------

#[test]
fn every_public_item_of_snora_interaction_is_used_by_snora_or_snora_widgets_and_says_it_is_not_for_applications()
 {
    let crates = root().join("crates");
    let interaction = prepare(read_dir(&crates.join("snora-interaction/src")));
    let all_pages = pages(&interaction);
    assert!(
        all_pages.len() >= PAGES_FLOOR,
        "the reader found only {} pages; it has gone blind",
        all_pages.len()
    );

    let (_, mods) = lib_surface(interaction.iter().find(|f| f.rel == "lib.rs").unwrap());
    let modules: BTreeSet<String> = mods.into_iter().collect();
    let mut used: BTreeSet<String> = BTreeSet::new();
    let mut problems: Vec<String> = Vec::new();
    for krate in ["snora", "snora-widgets"] {
        let u = uses_in(
            &prepare(read_dir(&crates.join(krate).join("src"))),
            &modules,
        );
        assert!(
            !u.glob,
            "`{krate}` globs `snora_interaction`: the reader cannot tell what it uses"
        );
        assert!(
            !u.aliased,
            "`{krate}` renames `snora_interaction`: the reader cannot follow it"
        );
        for n in &u.reexported {
            problems.push(format!(
                "`{krate}` re-exports `snora_interaction::{n}` with `pub use`: an application can reach it, so it is not \"not for applications\""
            ));
        }
        used.extend(u.names);
    }
    assert!(
        used.len() >= USES_FLOOR,
        "the reader found only {} imported names; it has gone blind",
        used.len()
    );

    for p in &all_pages {
        if !p.found {
            problems.push(format!(
                "`{}` is exported by lib.rs and its definition cannot be found",
                p.name
            ));
            continue;
        }
        let allowed = ALLOWED_UNUSED.iter().find(|(n, _)| *n == p.name);
        match (used.contains(&p.leaf), allowed) {
            (false, None) => problems.push(format!(
                "`{}` ({}) is public and neither `snora` nor `snora-widgets` imports it: use it, make it private, or add it to ALLOWED_UNUSED with the reason",
                p.name, p.at
            )),
            (true, Some(_)) => problems.push(format!("`{}` is on ALLOWED_UNUSED and a crate imports it now: remove its entry", p.name)),
            _ => {}
        }
        if !p.doc.contains(PHRASE) {
            problems.push(format!(
                "`{}` ({}) does not say it is not for applications on its own page: add \"**Not for applications:** public because ..\" to its `///` (a private module's `//!` is on no page)",
                p.name, p.at
            ));
        }
    }
    for (name, _) in ALLOWED_UNUSED {
        if !all_pages.iter().any(|p| p.name == name) {
            problems.push(format!(
                "`{name}` is on ALLOWED_UNUSED and is no longer a public item: remove its entry"
            ));
        }
    }

    let lib = interaction.iter().find(|f| f.rel == "lib.rs").unwrap();
    let crate_page: Vec<&str> = lib
        .raw
        .lines()
        .map(str::trim)
        .filter_map(|l| l.strip_prefix("//!"))
        .collect();
    if !norm(&crate_page.join("\n")).contains(PHRASE) {
        problems
            .push("the crate page (lib.rs's `//!`) does not say it is not for applications".into());
    }

    assert!(
        problems.is_empty(),
        "{} problem(s):\n  {}",
        problems.len(),
        problems.join("\n  ")
    );
}
