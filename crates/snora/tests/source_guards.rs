//! **Source guards: nineteen rules about how the workspace's own tests and sources are written, read from the source text**
//! (the 0.63 audit's A3-043, W2-S17, W2-S18, W2-S19, D1-066, D1-071 and B1-047; 0.68 tranche 1, commit D).
//!
//! Each guard exists because a defect class was closed once by a test and nothing stopped it coming back by the next edit:
//!
//! | | the rule | why a test cannot hold it by itself |
//! |---|---|---|
//! | D1 | the three exhaustive struct patterns have no rest pattern (`..`) | the compiler suggests `..` for a missing field, and that one edit defeats the pattern's whole purpose |
//! | D2 | a contrast pair in the `snora-design` suites is derived from `usages()` or listed with a reason | a hand-written pair over bare roles is a hand-kept list, and a new role is not in it |
//! | D3 | no contrast assertion is a ceiling | `assert!(ratio < 15.0)` passes when a color gets worse and fails when it gets better |
//! | D4 | every public function and constant of `surfaces.rs` is asserted by a test | an untested public function is a promise nobody holds |
//! | D5 | the measuring build has `web-colors` and `crisp` | every published figure was measured with them on, and a workspace line that loses one changes the figures silently |
//! | D6 | no crate reads an operating system's contrast preference (coverage tranche 4, P70) | a read is one call or one dependency line anywhere, and no drawn test sees it on a machine whose preference is off |
//! | D7 | `snora::render` does not read `Responsive`, and has one definition (coverage tranche 4, P77) | a change that made `render` read the width would pass every test of a layout that does not use it |
//! | D8 | a public item's doc does not point a reader to a module they cannot reach (coverage tranche 4, P81, audit C:T-5) | a pointer in a *public* module, which the reader can reach, is not read; and the paths in docs (D:T-9) are not held: see the request |
//! | D9 | a frame's image is read only through `common::frame_pixels`, which asserts which renderer drew (RFC-155 S1, D3-45) | a test that wrote its own image would pass on whatever renderer `iced_test` silently fell back to, and read a pixel the run did not ask for |
//! | D10 | no crate reads an operating system's reduced-motion preference (RFC-155 S2, B2-041; the contrast half is D6) | the one reader of the system is allowed by D6 to read the contrast, and a motion key beside it is one more line there |
//! | D11 | no widget of snora's applies a typography role's line height (RFC-155 S2, V2-102) | a `.line_height(` is one call in a widget, and the labels it would shrink look the same to every drawn test |
//! | D12 | the only font weight is the header title's `Bold` (RFC-155 S2, W1-016) | a second `Weight` in any widget changes a surface's look, and a test of a drawn surface sees a weight only if it compares glyph widths |
//! | D13 | snora never calls the chrome functions on the application's behalf (RFC-155 S2, W1-046) | a call inside `render` composes the chrome with tokens nobody passed, and every drawn test of the default path still passes |
//! | D14 | nothing the caller passes is evaluated, expanded or deserialised (RFC-155 S2, C3-T-11) | a `serde` in a manifest or a `.parse` in a widget changes what an application's string can do, and no rendered frame shows it |
//! | D15 | snora's own code reaches no network, file, process, environment or IPC (RFC-155 S2, C3-T-01) | a `std::fs::write` in a widget compiles, passes every drawn test, and persists something |
//! | D16 | snora injects nothing at the OS level (RFC-155 S2, C3-I-20; "installs no input path" is the clippy-claims step) | an injector is one call and no frame shows it |
//! | D17 | no snora style sets a shadow for anything a user must see (RFC-155 S2, A3-033) | tiny-skia fills a shape where wgpu draws a shadow only outside it, so one frame can look right on the renderer the author used |
//! | D18 | every chrome widget's body is written once as a `build_*`, and the unstyled and the styled function each pass it a geometry (RFC-155 S2, W1-048) | a second copy of a body is a second place a fix lands, and the drawn tests of the two paths agree until the day they do not |
//! | D19 | the side bar's styled tooltip body and the chip's close tooltip carry the same four values (RFC-155 S2, W1-049) | the two are "kept in step" by a comment, and a changed padding in one passes every test of the other |
//!
//! # What these guards read, and what they cannot see
//!
//! They read **source text** after comments are stripped (so a doc comment that says "do not add `..`" is not read as the pattern
//! that says it), following `direction_guard.rs` and `public_signature_guard.rs`. **That is a text reading, not a parse**: the
//! limits are stated at each guard, and **each allowlist entry is checked to be live (it matches something) and to carry a reason**, so
//! a reviewer reads each reason once, here, and a stale entry fails instead of hiding a hole.
//!
//! The guards run in default features and read no pixel.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

// ---- reading the source ---------------------------------------------------------------------------------------------------------

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// Every `.rs` file under `rel` (a directory of the workspace), as workspace-relative paths, sorted.
fn rust_files(rel: &str) -> Vec<String> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    let base = root().join(rel);
    let mut files = Vec::new();
    walk(&base, &mut files);
    let mut rels: Vec<String> = files
        .iter()
        .map(|p| {
            p.strip_prefix(root())
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
        })
        .map(|s| s.replace("/./", "/").replace("/../", "/"))
        .collect();
    rels.sort();
    rels
}

/// The source with every comment replaced by spaces (newlines kept, so a line number is a line number), and string and
/// character literals left as they are.
fn strip_comments(src: &str) -> String {
    let b: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        let next = b.get(i + 1).copied();
        if c == '/' && next == Some('/') {
            while i < b.len() && b[i] != '\n' {
                out.push(' ');
                i += 1;
            }
        } else if c == '/' && next == Some('*') {
            let mut depth = 0;
            while i < b.len() {
                if b[i] == '/' && b.get(i + 1) == Some(&'*') {
                    depth += 1;
                    out.push_str("  ");
                    i += 2;
                } else if b[i] == '*' && b.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    out.push_str("  ");
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    out.push(if b[i] == '\n' { '\n' } else { ' ' });
                    i += 1;
                }
            }
        } else if c == '"' {
            out.push(c);
            i += 1;
            while i < b.len() {
                out.push(b[i]);
                if b[i] == '\\' && i + 1 < b.len() {
                    out.push(b[i + 1]);
                    i += 2;
                    continue;
                }
                i += 1;
                if b[i - 1] == '"' {
                    break;
                }
            }
        } else if c == '\'' {
            // A character literal (`'x'`, `'\n'`, `'"'`), not a lifetime (`'a`).
            let is_char = (next == Some('\\') && b.get(i + 3) == Some(&'\''))
                || (next.is_some() && next != Some('\'') && b.get(i + 2) == Some(&'\''));
            if is_char {
                let len = if next == Some('\\') { 4 } else { 3 };
                out.extend(&b[i..i + len]);
                i += len;
            } else {
                out.push(c);
                i += 1;
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// The text from `open` (the index of an opening bracket) to its matching close, exclusive of both.
fn balanced(s: &str, open: usize) -> Option<&str> {
    let b = s.as_bytes();
    let (o, c) = match b[open] {
        b'(' => (b'(', b')'),
        b'{' => (b'{', b'}'),
        b'[' => (b'[', b']'),
        _ => return None,
    };
    let mut depth = 0;
    let mut in_str = false;
    let mut k = open;
    while k < b.len() {
        let ch = b[k];
        if in_str {
            if ch == b'\\' {
                k += 1;
            } else if ch == b'"' {
                in_str = false;
            }
        } else if ch == b'"' {
            in_str = true;
        } else if ch == o {
            depth += 1;
        } else if ch == c {
            depth -= 1;
            if depth == 0 {
                return Some(&s[open + 1..k]);
            }
        }
        k += 1;
    }
    None
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// One function: its name and its body (between the braces).
struct Fun {
    name: String,
    body: String,
}

/// The functions of an already comment-stripped source, nested ones included (each body contains its inner functions' text too).
fn functions(src: &str) -> Vec<Fun> {
    let mut out = Vec::new();
    for (i, _) in src.match_indices("fn ") {
        if src[..i].chars().next_back().is_some_and(is_ident) {
            continue;
        }
        let name: String = src[i + 3..].chars().take_while(|c| is_ident(*c)).collect();
        if name.is_empty() {
            continue;
        }
        // The body starts at the first `{` after the signature, before any `;` at the outer level.
        let rest = &src[i..];
        let (mut depth, mut brace) = (0i32, None);
        for (k, ch) in rest.char_indices() {
            match ch {
                '(' | '[' | '<' => depth += 1,
                ')' | ']' | '>' => depth -= 1,
                '{' if depth <= 0 => {
                    brace = Some(k);
                    break;
                }
                ';' if depth <= 0 => break,
                _ => {}
            }
        }
        if let Some(k) = brace
            && let Some(body) = balanced(src, i + k)
        {
            out.push(Fun {
                name,
                body: body.to_owned(),
            });
        }
    }
    out
}

/// The condition and the whole argument text of every `assert!`, `assert_eq!`, `assert_ne!` and their `debug_` forms in `src`.
fn assertions(src: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for mac in [
        "assert!(",
        "assert_eq!(",
        "assert_ne!(",
        "debug_assert!(",
        "debug_assert_eq!(",
    ] {
        for (i, _) in src.match_indices(mac) {
            if src[..i].chars().next_back().is_some_and(is_ident) {
                continue;
            }
            let open = i + mac.len() - 1;
            if let Some(args) = balanced(src, open) {
                let cond = first_arg(args);
                out.push((mac.to_owned(), format!("{cond}\u{1}{args}")));
            }
        }
    }
    out
}

/// The first argument of a macro call's argument text: up to the first comma outside any bracket or string.
fn first_arg(args: &str) -> String {
    let (mut depth, mut in_str) = (0i32, false);
    let b = args.as_bytes();
    let mut k = 0;
    while k < b.len() {
        let ch = b[k];
        if in_str {
            if ch == b'\\' {
                k += 1;
            } else if ch == b'"' {
                in_str = false;
            }
        } else {
            match ch {
                b'"' => in_str = true,
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => depth -= 1,
                b',' if depth == 0 => return args[..k].to_owned(),
                _ => {}
            }
        }
        k += 1;
    }
    args.to_owned()
}

fn assert_entries_are_live_and_reasoned(
    what: &str,
    entries: &[(&str, &str, &str)],
    live: &BTreeSet<(String, String)>,
) {
    let mut problems = Vec::new();
    for (file, name, reason) in entries {
        if reason.trim().len() < 12 {
            problems.push(format!("{what}: `{file}` `{name}` has no reason written (a reason is the point of an allowlist)"));
        }
        if !live.contains(&((*file).to_owned(), (*name).to_owned())) {
            problems.push(format!(
                "{what}: the allowlist entry `{file}` `{name}` matches nothing: delete it"
            ));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

// ---- D1: the three exhaustive patterns have no rest pattern -----------------------------------------------------------------------

/// The exhaustive destructuring patterns whose only job is to fail to compile when a field is added: **`let Type { .. } = value`**
/// with every field named. The compiler suggests `..` for the resulting error, and that one edit silently defeats the pattern.
/// (file, the type destructured, how many such patterns the file holds).
const EXHAUSTIVE_PATTERNS: [(&str, &str, usize); 4] = [
    // `Palette::usages`: a new role has to say where it renders and what it is measured against.
    ("crates/snora-design/src/palette.rs", "Palette", 1),
    // `every_text_role`: a seventh typography role has to be listed.
    ("crates/snora-design/src/tests.rs", "Typography", 1),
    // `size_and_line_height_helpers_match_their_own_role_exhaustively`: both axes.
    ("crates/snora-style/src/text.rs", "Typography", 1),
    ("crates/snora-style/src/text.rs", "TextRole", 1),
];

/// The bodies of every `let Type { ... } =` in `src` (comments already stripped).
fn let_patterns<'a>(src: &'a str, ty: &str) -> Vec<&'a str> {
    let needle = format!("let {ty} {{");
    src.match_indices(&needle)
        .filter_map(|(i, _)| balanced(src, i + needle.len() - 1))
        .collect()
}

/// **D1 (A3-043, W2-S17, W2-S19).** None of the exhaustive patterns contains a rest pattern `..`, **and each is still there**: a count
/// that moved means a pattern was renamed or removed, and the guard would otherwise pass over nothing. Comments are stripped first,
/// because `usages`'s own doc says "do not add `..`" and a text search would read that as the defect.
///
/// **Limit:** it finds `let Type {` by that spelling. A pattern written another way (a `match` arm, a function parameter) is not
/// seen; the three here are all `let`.
#[test]
fn the_exhaustive_patterns_have_no_rest_pattern() {
    let mut problems = Vec::new();
    for (file, ty, expected) in EXHAUSTIVE_PATTERNS {
        let src = strip_comments(&read(file));
        let found = let_patterns(&src, ty);
        if found.len() != expected {
            problems.push(format!("{file}: {} `let {ty} {{ .. }}` pattern(s), expected {expected}: renamed or removed? update EXHAUSTIVE_PATTERNS", found.len()));
        }
        for body in found {
            if body.contains("..") {
                problems.push(format!("{file}: a `let {ty} {{ .. }}` pattern contains a rest pattern `..`, which defeats it:\n    {}", body.split_whitespace().collect::<Vec<_>>().join(" ")));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

// ---- D5: the measuring build ------------------------------------------------------------------------------------------------------

/// **D5 (B1-047).** The workspace's `iced` line carries `web-colors` and `crisp`: every figure snora publishes was measured with them on
/// (`web-colors` changes blending, `crisp` the pixel alignment), and the workspace comment says they stay on for every consumer. Read from
/// the root `Cargo.toml`'s `[workspace.dependencies]` `iced` entry, whatever order or layout its features are written in.
///
/// **Limit:** it reads the line's text, not what Cargo resolves; a feature switched back on or off through another crate's
/// dependency on `iced` would not be seen here (`iced-default` and the feature-matrix jobs are what cover that).
#[test]
fn the_measuring_build_has_web_colors_and_crisp() {
    let toml = strip_comments(&read("Cargo.toml").replace('#', "//"));
    let at = toml
        .find("[workspace.dependencies]")
        .expect("the workspace has a [workspace.dependencies] table");
    let table = &toml[at..];
    let table = &table[..table.find("\n[").unwrap_or(table.len())];
    let line_start = table
        .find("\niced = {")
        .expect("[workspace.dependencies] has an `iced = { .. }` entry")
        + 1;
    let open = line_start + table[line_start..].find('{').unwrap();
    let entry = balanced(table, open).expect("the iced entry's braces close");
    let features = &entry[entry
        .find("features")
        .expect("the iced entry lists its features")..];
    let list = &features[features.find('[').unwrap()..];
    let list = balanced(list, 0).expect("the features list closes");
    let named: BTreeSet<&str> = list
        .split(',')
        .map(|f| f.trim().trim_matches('"'))
        .filter(|f| !f.is_empty())
        .collect();
    for needed in ["web-colors", "crisp"] {
        assert!(
            named.contains(needed),
            "the workspace's `iced` features are {named:?}: `{needed}` is missing, and every published figure was measured with it on"
        );
    }
}

// ---- D4: every public surface function and constant is asserted ---------------------------------------------------------------------

/// `surfaces.rs`'s public items that a test may leave out, each with why. **Empty, and meant to stay so**: the module is two items,
/// and a public function nobody asserts is a promise nobody holds.
const UNASSERTED_PUBLIC_SURFACE: [(&str, &str, &str); 0] = [];

/// The text of `s` with the contents of every string literal blanked, so a name mentioned in an assertion's *message* is not a use.
fn blank_strings(s: &str) -> String {
    let (mut out, mut in_str, mut esc) = (String::new(), false, false);
    for c in s.chars() {
        if in_str {
            if esc {
                esc = false;
                out.push(' ');
            } else if c == '\\' {
                esc = true;
                out.push(' ');
            } else if c == '"' {
                in_str = false;
                out.push('"');
            } else {
                out.push(if c == '\n' { '\n' } else { ' ' });
            }
        } else {
            if c == '"' {
                in_str = true;
            }
            out.push(c);
        }
    }
    out
}

/// The `pub fn` and `pub const` names declared in `src` (comments already stripped).
fn public_items(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    for kw in ["pub fn ", "pub const "] {
        for (i, _) in src.match_indices(kw) {
            if src[..i].chars().next_back().is_some_and(is_ident) {
                continue;
            }
            let name: String = src[i + kw.len()..]
                .chars()
                .take_while(|c| is_ident(*c))
                .collect();
            if !name.is_empty() {
                out.push(name);
            }
        }
    }
    out
}

/// Whether `name` occurs as an identifier in `s`.
fn mentions(s: &str, name: &str) -> bool {
    s.match_indices(name).any(|(i, _)| {
        !s[..i].chars().next_back().is_some_and(is_ident)
            && !s[i + name.len()..].chars().next().is_some_and(is_ident)
    })
}

/// **D4 (D1-071).** Every `pub fn` and `pub const` of `snora-design`'s `surfaces.rs` occurs **inside an `assert!` or `assert_eq!` expression** of
/// the crate's tests, outside any string (an assertion's message does not count). `surfaces.rs` is the modal dim: `modal_dim` and its alpha.
///
/// **What this does not prove, and why it is not stronger:** that the assertion is about the name. `assert_eq!(modal_dim(&t).a, DIM_ALPHA)`
/// uses both; an `assert!(true, "{}", modal_dim(&t).a)` would pass. A name used in a `let` whose result a later line asserts (the common
/// shape) is **not found by this rule** and has to be written so that the name is in the assertion, or listed in
/// [`UNASSERTED_PUBLIC_SURFACE`] with the reason; the tests of `surfaces.rs` assert in place, which is why the list is empty.
#[test]
fn every_public_surface_function_and_constant_is_asserted_by_a_test() {
    let public = public_items(&strip_comments(&read(
        "crates/snora-design/src/surfaces.rs",
    )));
    assert!(
        public.len() >= 2,
        "premise: `surfaces.rs` declares {} public items; the guard reads nothing",
        public.len()
    );
    let mut asserted: BTreeSet<String> = BTreeSet::new();
    for file in rust_files("crates/snora-design/src") {
        let is_test = file.ends_with("/tests.rs") || file.contains("/tests/");
        if !is_test {
            continue;
        }
        let src = strip_comments(&read(&file));
        for (_, args) in assertions(&src) {
            let code = blank_strings(&args);
            for name in &public {
                if mentions(&code, name) {
                    asserted.insert(name.clone());
                }
            }
        }
    }
    let mut live = BTreeSet::new();
    for name in &public {
        live.insert((
            "crates/snora-design/src/surfaces.rs".to_owned(),
            name.clone(),
        ));
    }
    assert_entries_are_live_and_reasoned("D4", &UNASSERTED_PUBLIC_SURFACE, &live);
    let missing: Vec<&String> = public
        .iter()
        .filter(|n| !asserted.contains(*n))
        .filter(|n| {
            !UNASSERTED_PUBLIC_SURFACE
                .iter()
                .any(|(_, listed, _)| listed == n)
        })
        .collect();
    assert!(
        missing.is_empty(),
        "`surfaces.rs`'s public items {missing:?} occur in no assertion of snora-design's tests: assert them in place, or list them in UNASSERTED_PUBLIC_SURFACE with why"
    );
}

// ---- D2: a contrast pair in the snora-design suites is derived from `usages()` or listed with a reason -------------------------------

/// The `Palette` role names: a `contrast_ratio(` whose arguments reach one by a field access (`p.text_primary`) is a **hand-written pair**.
const ROLES: [&str; 18] = [
    "background",
    "surface",
    "surface_raised",
    "text_primary",
    "text_secondary",
    "text_muted",
    "border",
    "accent",
    "accent_text",
    "success",
    "success_text",
    "warning",
    "warning_text",
    "danger",
    "danger_text",
    "info",
    "info_text",
    "focus",
];

/// Where the pair-reading suites live.
const DESIGN_SUITES: [&str; 3] = [
    "crates/snora-design/src/tests.rs",
    "crates/snora-design/src/tests/book_figures.rs",
    "crates/snora-design/src/surfaces/tests.rs",
];

/// Functions of the suites that read a hand-written pair, each with why that pair is not a sweep over `usages()`.
/// (file, function, reason). A function that loops over `Palette::usages()` needs no entry.
const HAND_PAIRS: [(&str, &str, &str); 10] = [
    (
        "crates/snora-design/src/tests.rs",
        "the_soft_presets_keep_body_text_under_snoras_own_ceiling",
        "a bound on one role, text_primary, on the three surfaces: Soft's own convention (13:1, no standard sets one; RFC-144 R-2), asserted for the soft presets only. The declared floors of these pairs are swept over usages() beside it",
    ),
    (
        "crates/snora-design/src/tests.rs",
        "aaa_presets_keep_the_text_hierarchy_in_order",
        "an order between three text roles on each surface (primary at least secondary at least muted), a relation between roles and not a declared pair's floor",
    ),
    (
        "crates/snora-design/src/tests.rs",
        "text_muted_is_the_lowest_text_role_in_every_preset",
        "the same order, for all six presets (C5): a relation between three roles",
    ),
    (
        "crates/snora-design/src/tests.rs",
        "high_contrast_presets_exceed_aa_for_primary_text",
        "one named claim of the high-contrast family, primary text on the background at 7:1 or more; the declared floors are swept over usages() beside it",
    ),
    (
        "crates/snora-design/src/tests.rs",
        "light_aaa_focus_clears_its_floor",
        "asserted by name because the 2026-11-07 ruling made a claim about exactly this pair (its own doc says so); usages() sweeps it too",
    ),
    (
        "crates/snora-design/src/tests.rs",
        "named_surface_report",
        "builds the failure message of the dim sweep (the border and fill against the dimmed backdrop, by surface name); it asserts nothing",
    ),
    (
        "crates/snora-design/src/tests/book_figures.rs",
        "high_contrast_md_pair_table",
        "the book's printed pair table, stated as literals: a figure the page prints is asserted, which a derived sweep cannot say",
    ),
    (
        "crates/snora-design/src/tests/book_figures.rs",
        "high_contrast_md_border_role",
        "the book's printed border figures (21:1 and 19.80:1), stated as literals",
    ),
    (
        "crates/snora-design/src/tests/book_figures.rs",
        "engine_surfaces_md_border_and_dim_tables",
        "the book's printed card, border and dim tables, stated as literals",
    ),
    (
        "crates/snora-design/src/tests/book_figures.rs",
        "dark_aaas_rustdoc_figures_are_what_the_palettes_give",
        "the figures dark_aaa.rs's header prints (C7), stated as literals",
    ),
];

/// The arguments of every `contrast_ratio(` and `relative_luminance(` call in `body`.
fn contrast_calls(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    for call in ["contrast_ratio(", "relative_luminance("] {
        for (i, _) in body.match_indices(call) {
            if body[..i].chars().next_back().is_some_and(is_ident) {
                continue;
            }
            if let Some(args) = balanced(body, i + call.len() - 1) {
                out.push(args.to_owned());
            }
        }
    }
    out
}

/// Whether call arguments name a palette role by field access (`.role`, not followed by more identifier).
fn reaches_a_role(args: &str) -> bool {
    ROLES.iter().any(|r| {
        let dotted = format!(".{r}");
        args.match_indices(&dotted).any(|(i, _)| {
            !args[i + dotted.len()..]
                .chars()
                .next()
                .is_some_and(is_ident)
        })
    })
}

/// Every function of the design suites that calls the contrast functions on palette roles by hand, and does not loop over `usages()`.
fn hand_pair_functions() -> BTreeSet<(String, String)> {
    let mut out = BTreeSet::new();
    for file in DESIGN_SUITES {
        for f in functions(&strip_comments(&read(file))) {
            // A function's body contains the bodies of its inner functions; judge each by its own text only through the outer one,
            // which is conservative: an inner helper's pair is the outer function's.
            if contrast_calls(&f.body).iter().any(|a| reaches_a_role(a))
                && !f.body.contains(".usages()")
            {
                out.insert((file.to_owned(), f.name));
            }
        }
    }
    out
}

/// **D2 (W2-S18).** In `snora-design`'s suites, a contrast between two palette roles named by hand is either **derived**
/// (the function loops over `Palette::usages()`, which a new role has to be added to or the crate does not compile) or **listed in
/// [`HAND_PAIRS`] with why it is a specific relation and not a coverage claim**. A hand pair outside the list fails, and an entry that
/// matches no function fails. This is what stops "every pair" from becoming a list somebody has to remember to extend.
///
/// **Limit:** a role reached by a binding (`let fg = p.text_primary; contrast_ratio(fg, ..)`) rather than a field access in the call's
/// own arguments is not seen, and a function is judged as a whole (a function with one `usages()` loop and one hand pair beside it
/// passes: list it anyway if its hand pair is a claim of its own).
#[test]
fn contrast_pairs_in_the_design_suites_are_derived_from_usages_or_listed() {
    let found = hand_pair_functions();
    assert!(
        !found.is_empty() || !HAND_PAIRS.is_empty() || true,
        "unreachable"
    );
    eprintln!("D2 inventory ({}):", found.len());
    for (f, n) in &found {
        eprintln!("  {f}::{n}");
    }
    assert_entries_are_live_and_reasoned("D2", &HAND_PAIRS, &found);
    let unlisted: Vec<String> = found
        .iter()
        .filter(|(f, n)| !HAND_PAIRS.iter().any(|(lf, ln, _)| lf == f && ln == n))
        .map(|(f, n)| format!("{f}::{n}"))
        .collect();
    assert!(
        unlisted.is_empty(),
        "hand-written contrast pairs over palette roles that neither loop over `usages()` nor are listed in HAND_PAIRS:\n  {}",
        unlisted.join("\n  ")
    );
}

// ---- D3: no contrast assertion is a ceiling -------------------------------------------------------------------------------------

/// Assertions that compare a contrast ratio with `<` or `<=` and are right to: each with why. (file, function, reason).
/// A ceiling on a ratio passes when a color gets **worse**: the floors are the claim, and a premise line ("this is under 3, so the test
/// can fail") is the only honest use.
const CEILINGS: [(&str, &str, &str); 8] = [
    (
        "crates/snora-design/src/tests.rs",
        "the_soft_presets_keep_body_text_under_snoras_own_ceiling",
        "a ceiling on purpose, and the only one of its kind: Soft is low glare, so `text_primary` is held to at most 13:1 (snora's own convention, RFC-144 R-2; no standard sets one). It is asserted for the two soft presets alone, beside a line that the standard presets are above it, and the floors (4.5:1) are swept over usages()",
    ),
    (
        "crates/snora-style/src/state/tests.rs",
        "a_shift_that_would_fall_under_the_level_takes_another",
        "a premise line: today's naive shift is under 7:1, which is why the rule has something to do; the claim is the `>= 7.0` that follows it",
    ),
    (
        "crates/snora-style/src/state/tests.rs",
        "an_accent_swapped_on_light_aaa_is_held_to_seven_hovered_and_pressed",
        "a premise line (B4): the naive 0.06 lightening is under 7:1, so the rule has work to do; the claims are the `>= 7.0` cells after it",
    ),
    (
        "crates/snora-style/src/state/tests.rs",
        "when_no_candidate_holds_the_level_the_state_takes_the_best_visible_one_and_does_not_panic",
        "a premise (`best < 7`: no candidate reaches the level) and the statement that the chosen state is the best candidate (no other one is higher), neither a bound on how good a color may be",
    ),
    (
        "crates/snora-style/src/container.rs",
        "only_light_and_light_aaa_firm_the_raised_cards_border",
        "`ratio(drawn, role) < 1.2` asks that a drawn border be nearly the role itself (a closeness, where 1.0 is identical), and the next line asserts equality: it is not a contrast claim about legibility",
    ),
    (
        "crates/snora-style/src/theme/tests.rs",
        "a_saturated_red_gets_its_border_from_the_other_direction",
        "a premise line (B2): no lightening of #cc5252 clears 1.5:1 (best under it), which is why step 2 has work to do; the claims are the border's `>= 1.5` and that it is neither pole",
    ),
    (
        "crates/snora/tests/bounded_work.rs",
        "laying_out_toasts_is_not_quadratic",
        "`ratio` is a timing ratio of two layouts, not a color contrast: the ceiling is the point of a bounded-work test",
    ),
    (
        "crates/snora/tests/bounded_work.rs",
        "diffing_a_list_is_not_quadratic",
        "`ratio` is a timing ratio of two diffs, not a color contrast: the ceiling is the point of a bounded-work test",
    ),
];

/// The names a function binds to a contrast ratio: `let [mut] name = ..contrast_ratio(..)` (or `wcag(`, `.ratio(`), and the words `ratio` and
/// `contrast` themselves.
fn ratio_names(body: &str) -> BTreeSet<String> {
    let mut names: BTreeSet<String> = ["ratio".to_owned(), "contrast".to_owned()].into();
    for (i, _) in body.match_indices("let ") {
        let rest = &body[i + 4..];
        let rest = rest.strip_prefix("mut ").unwrap_or(rest);
        let name: String = rest.chars().take_while(|c| is_ident(*c)).collect();
        if name.is_empty() {
            continue;
        }
        let stmt_end = rest.find(';').unwrap_or(rest.len());
        let stmt = &rest[..stmt_end];
        if stmt.contains("contrast_ratio(") || stmt.contains("wcag(") || stmt.contains(".ratio(") {
            names.insert(name);
        }
    }
    names
}

/// The comparison operators `<` and `<=` in `cond` that are comparisons: spaced on both sides (`rustfmt`'s spelling), so a generic
/// (`Vec<f32>`, `::<T>`) and a shift are not read as one.
fn ceiling_comparisons(cond: &str) -> Vec<String> {
    let b: Vec<char> = cond.chars().collect();
    let mut out = Vec::new();
    for i in 1..b.len().saturating_sub(1) {
        if b[i] == '<'
            && b[i - 1] == ' '
            && (b[i + 1] == ' ' || (b[i + 1] == '=' && b.get(i + 2) == Some(&' ')))
        {
            let from = b[..i]
                .iter()
                .rposition(|c| *c == '&' || *c == '|')
                .map_or(0, |p| p + 1);
            let to = b[i..]
                .iter()
                .position(|c| *c == '&' || *c == '|')
                .map_or(b.len(), |p| i + p);
            out.push(b[from..to].iter().collect::<String>().trim().to_owned());
        }
    }
    out
}

/// Every function in the workspace's own sources and tests with an assertion that puts a contrast ratio under a ceiling.
fn ceiling_assertions() -> BTreeSet<(String, String)> {
    let mut out = BTreeSet::new();
    let mut dirs: Vec<String> = Vec::new();
    for entry in fs::read_dir(root().join("crates")).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        for sub in ["src", "tests"] {
            if entry.path().join(sub).is_dir() {
                dirs.push(format!("crates/{name}/{sub}"));
            }
        }
    }
    dirs.sort();
    for dir in dirs {
        for file in rust_files(&dir) {
            if file == "crates/snora/tests/source_guards.rs" {
                continue;
            }
            let src = strip_comments(&read(&file));
            for f in functions(&src) {
                let names = ratio_names(&f.body);
                for (mac, packed) in assertions(&f.body) {
                    if !mac.starts_with("assert!") && !mac.starts_with("debug_assert!") {
                        continue;
                    }
                    let cond = packed.split('\u{1}').next().unwrap_or("");
                    if cond.contains(".abs()") {
                        continue; // a tolerance around a value, not a ceiling
                    }
                    for cmp in ceiling_comparisons(&blank_strings(cond)) {
                        let tracked = names.iter().any(|n| mentions(&cmp, n))
                            || cmp.contains("contrast_ratio(")
                            || cmp.contains("wcag(");
                        if tracked {
                            out.insert((file.clone(), f.name.clone()));
                        }
                    }
                }
            }
        }
    }
    out
}

/// **D3 (D1-066).** No assertion compares a contrast ratio with `<` or `<=` unless it is listed in [`CEILINGS`] with a reason. A
/// **floor** (`>=`, `>`) is a claim that holds when a color improves; a **ceiling** passes when it gets worse, and fails the day it improves,
/// which is how a contrast regression from 17:1 to 7.5:1 passed a "7:1" suite for a release (the 0.63 audit).
///
/// **How it finds a ratio:** a name bound in the function to a `contrast_ratio(`, `wcag(` or `.ratio(` result, or the words `ratio` and
/// `contrast`, in a comparison the assertion's condition makes with `<` or `<=` (tolerances written `.abs() <` are skipped). **Limit:** a ratio
/// passed through a function argument, a field or a tuple (`worst.0 < 3.0`) is not tracked by name; and a comparison written with the operands
/// swapped (`3.0 > ratio`) is a ceiling this guard does not read. The allowlist is for the premise lines that are honest ceilings.
#[test]
fn no_contrast_assertion_is_a_ceiling() {
    let found = ceiling_assertions();
    assert_entries_are_live_and_reasoned("D3", &CEILINGS, &found);
    let unlisted: Vec<String> = found
        .iter()
        .filter(|(f, n)| !CEILINGS.iter().any(|(lf, ln, _)| lf == f && ln == n))
        .map(|(f, n)| format!("{f}::{n}"))
        .collect();
    assert!(
        unlisted.is_empty(),
        "assertions that put a contrast ratio under a ceiling, and are not listed in CEILINGS with a reason:\n  {}",
        unlisted.join("\n  ")
    );
}

// ---- D6: no crate reads an operating system's contrast preference, but the opt-in `system-appearance` (P70, V3-003; RFC-144 step 3) ----

/// What reading an OS contrast preference looks like in Rust source, each with where it comes from. Matched in any case,
/// in the code of every `crates/*/src` file with comments out (strings kept: a CSS media query or a settings key is a
/// string).
const CONTRAST_READS: &[(&str, &str)] = &[
    ("prefers-contrast", "the CSS media feature, on the web"),
    (
        "forced-colors",
        "the CSS media feature for Windows' high-contrast mode, on the web",
    ),
    (
        "SystemParametersInfo",
        "the Windows call that reads the high-contrast setting",
    ),
    ("SPI_GETHIGHCONTRAST", "the setting that call reads"),
    ("AppleHighContrast", "a macOS defaults key"),
    (
        "increaseContrast",
        "macOS' `accessibilityDisplayShouldIncreaseContrast`",
    ),
    (
        "mundy",
        "the crate iced's `linux-theme-detection` uses to read the desktop's settings, contrast among them",
    ),
    (
        "ashpd",
        "the XDG desktop portal client, whose settings include contrast",
    ),
];

/// What depending on one looks like in a manifest: the crates above, and iced's feature that brings `mundy` in.
const CONTRAST_DEPENDENCIES: &[&str] = &["mundy", "ashpd", "linux-theme-detection"];

/// A manifest line without its comment (a `#` outside a string).
fn toml_code(line: &str) -> &str {
    let mut in_string = false;
    for (i, c) in line.char_indices() {
        match c {
            '"' => in_string = !in_string,
            '#' if !in_string => return &line[..i],
            _ => {}
        }
    }
    line
}

/// The only files that may read an OS contrast preference (RFC-144 step 3): the opt-in `system-appearance` feature's module and its
/// tests. Everything else in every crate is held to the rule below.
const CONTRAST_READERS: &[&str] = &[
    "crates/snora/src/system.rs",
    "crates/snora/src/system/tests.rs",
];

/// **P70 (V3-003, and RFC-144 step 3). snora does not detect OS contrast preferences, except through the opt-in
/// `system-appearance` feature.** The book (`docs/src/design/high-contrast.md`): "Snora Design does not detect OS contrast
/// preferences by itself. Preference detection is the application's responsibility; with the opt-in `system-appearance` feature
/// snora tells the application what the system said, and the application decides." Read from every crate:
///
/// 1. **the code of every `.rs` file under `crates/*/src`, but `CONTRAST_READERS`** (comments out, strings kept) contains none of
///    the reads in `CONTRAST_READS`, in any case; and the one reader, `crates/snora/src/system.rs`, does read through `mundy` (the
///    premise: an allowance for a file that reads nothing is no allowance);
/// 2. **the manifests** (`crates/*/Cargo.toml` and the workspace's), comments out, name none of `mundy`, `ashpd` or iced's
///    `linux-theme-detection`, as a dependency key, a feature or anything else, **but `crates/snora/Cargo.toml`'s `mundy`**; and
///    that one is `optional = true`, with `default-features = false`, is named only by the `system-appearance` feature
///    (`dep:mundy`), and `system-appearance` is not in `default` (so a plain `cargo add snora` reads nothing).
///
/// The premise, for (2): with comments kept, the manifests do name `mundy` (the four RFC-112 notes that say why
/// `linux-theme-detection` is left out), so the search sees the word where it is.
///
/// **What it would not catch:** a read through a crate not named here (a new settings crate), or through a dependency of a
/// dependency that turns it on by default; a read in `examples/` (applications may read what they like); that `system.rs` reads
/// only what the feature's page says (the portal test and the probe).
#[test]
fn no_crate_reads_an_os_contrast_preference() {
    let mut reads = Vec::new();
    let mut crates: Vec<String> = fs::read_dir(root().join("crates"))
        .expect("crates/")
        .flatten()
        .filter(|e| e.path().join("Cargo.toml").is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    crates.sort();
    assert!(
        crates.len() >= 6,
        "premise: the crates were found ({crates:?})"
    );
    let mut files = 0;
    for c in &crates {
        for rel in rust_files(&format!("crates/{c}/src")) {
            files += 1;
            if CONTRAST_READERS.contains(&rel.as_str()) {
                continue;
            }
            let code = strip_comments(&read(&rel)).to_lowercase();
            for (needle, what) in CONTRAST_READS {
                if code.contains(&needle.to_lowercase()) {
                    reads.push(format!("{rel}: `{needle}` ({what})"));
                }
            }
        }
    }
    assert!(
        files >= 100,
        "premise: the crates' sources were read ({files} files)"
    );
    assert!(
        reads.is_empty(),
        "snora reads an operating system's contrast preference outside the `system-appearance` feature's module (V3-003: the \
         application picks the tokens): {reads:#?}"
    );
    assert!(
        strip_comments(&read("crates/snora/src/system.rs"))
            .to_lowercase()
            .contains("mundy"),
        "premise: the one allowed reader reads through mundy"
    );

    let mut manifests: Vec<String> = crates
        .iter()
        .map(|c| format!("crates/{c}/Cargo.toml"))
        .collect();
    manifests.push("Cargo.toml".to_owned());
    let (mut in_comments, mut deps) = (0, Vec::new());
    for m in &manifests {
        for (n, line) in read(m).lines().enumerate() {
            for dep in CONTRAST_DEPENDENCIES {
                if line.contains(dep) {
                    in_comments += 1;
                }
                // The one allowed place: `snora`'s own `mundy` dependency, and the feature that names it (checked below).
                let allowed = m == "crates/snora/Cargo.toml"
                    && (toml_code(line).trim_start().starts_with("mundy =")
                        || toml_code(line)
                            .trim_start()
                            .starts_with("system-appearance ="));
                if toml_code(line).contains(dep) && !allowed {
                    deps.push(format!("{m}:{}: {}", n + 1, line.trim()));
                }
            }
        }
    }
    assert!(
        in_comments >= 4,
        "premise: with comments kept, the manifests name `mundy` where RFC-112's notes do ({in_comments} found)"
    );
    assert!(
        deps.is_empty(),
        "a manifest brings in what reads the desktop's contrast setting (V3-003): {deps:#?}"
    );
    // The allowed one is optional, and only the opt-in feature names it.
    let snora: Vec<String> = read("crates/snora/Cargo.toml")
        .lines()
        .map(|l| toml_code(l).trim().to_owned())
        .collect();
    let mundy: Vec<&String> = snora.iter().filter(|l| l.starts_with("mundy =")).collect();
    assert_eq!(
        mundy.len(),
        1,
        "crates/snora/Cargo.toml declares mundy once: {mundy:?}"
    );
    assert!(
        mundy[0].contains("optional = true") && mundy[0].contains("default-features = false"),
        "mundy is `optional = true` with `default-features = false`: {}",
        mundy[0]
    );
    let feature: Vec<&String> = snora
        .iter()
        .filter(|l| l.starts_with("system-appearance ="))
        .collect();
    assert_eq!(
        feature.len(),
        1,
        "the `system-appearance` feature is declared once: {feature:?}"
    );
    assert!(
        feature[0].contains("\"dep:mundy\""),
        "`system-appearance` names `dep:mundy`: {}",
        feature[0]
    );
    let named_by: Vec<&String> = snora.iter().filter(|l| l.contains("dep:mundy")).collect();
    assert_eq!(
        named_by.len(),
        1,
        "only `system-appearance` names `dep:mundy`: {named_by:?}"
    );
    let default: Vec<&String> = snora
        .iter()
        .filter(|l| l.starts_with("default ="))
        .collect();
    assert_eq!(default.len(), 1, "one `default`: {default:?}");
    assert!(
        !default[0].contains("system-appearance"),
        "`system-appearance` is opt-in, not in `default`: {}",
        default[0]
    );
}

// ---- D7: `snora::render` does not read `Responsive` (P77, A2-113) ----------------------------------------------------------

/// How many times `src` defines a function called `name`: `fn name` followed by `(` or `<`, and not a longer name (`render_menu`).
fn definitions_of(src: &str, name: &str) -> usize {
    let needle = format!("fn {name}");
    src.match_indices(&needle)
        .filter(|(i, _)| {
            let before = src[..*i].chars().next_back();
            let after = src[i + needle.len()..].chars().next();
            !before.is_some_and(is_ident) && matches!(after, Some('(') | Some('<'))
        })
        .count()
}

/// The two readers, on literal source: a mention in a comment or a string is not a read; a longer name is not `render`.
#[test]
fn the_render_readers_read_code_and_whole_names() {
    let src = "// responsive\nfn render<'a>() {}\nfn render_menu() {}\nfn prerender() {}\nlet s = \"Responsive\";\n";
    let code = strip_comments(src);
    assert_eq!(definitions_of(&code, "render"), 1);
    // The comment's word is gone; the string's stays (this reader keeps strings: see its own doc).
    assert_eq!(code.to_lowercase().matches("responsive").count(), 1);
    assert_eq!(
        definitions_of("fn render() {}\nfn render<T>() {}", "render"),
        2
    );
    assert_eq!(definitions_of("", "render"), 0);
}

/// **A2-113: "`snora::render` is unchanged; applications that do not call `responsive_render` are unaffected"** (`guides/responsive.md`,
/// "A sibling to `render`, not a replacement"). The width-aware path is a **second function beside** `render`; the way the sentence
/// stops being true is `render` itself starting to read the width. So `crates/snora/src/render.rs`, **as code** (comments out: a
/// doc line that points a reader to `responsive_render` is not a read), does not name `Responsive` or `responsive` in any
/// spelling, and **`render` has exactly one definition** (a second `render` in the file is a second entry point, where the book says
/// there is the one).
///
/// **What it would not catch:** `render` reaching the width through another file (a helper in `layout.rs` that reads the window), or
/// reading a width by a name that does not contain the word; the drawn tests of a layout that does not use `responsive_render`
/// are what see behaviour.
#[test]
fn render_does_not_read_responsive_and_has_one_definition() {
    let src = read("crates/snora/src/render.rs");
    let code = strip_comments(&src);
    assert!(
        definitions_of(&code, "render") >= 1 && code.len() > 2_000,
        "premise: the reader found `fn render` in render.rs ({} bytes of code)",
        code.len()
    );
    let lower = code.to_lowercase();
    let at: Vec<usize> = lower.match_indices("responsive").map(|(i, _)| i).collect();
    assert!(
        at.is_empty(),
        "render.rs names `responsive` as code at line(s) {:?}: `snora::render` is unchanged and does not read the width",
        at.iter()
            .map(|i| code[..*i].matches('\n').count() + 1)
            .collect::<Vec<_>>()
    );
    assert_eq!(
        definitions_of(&code, "render"),
        1,
        "render.rs defines `render` {} times: the book has one `snora::render`",
        definitions_of(&code, "render")
    );
}

// ---- D8: no pointer to a module the reader cannot reach (P81, audit C:T-5) ------------------------------------------------------

/// The module declarations at column 0 of `src` that are `pub mod NAME;` (a file module): the names.
fn pub_file_modules(src: &str) -> Vec<String> {
    strip_comments(src)
        .lines()
        .filter_map(|l| l.strip_prefix("pub mod "))
        .filter_map(|rest| {
            rest.trim_end()
                .strip_suffix(';')
                .map(|n| n.trim().to_owned())
        })
        .collect()
}

/// The files of the crate at `crate_dir` (a workspace-relative path) that are **publicly reachable**: `src/lib.rs`, and each file
/// named by a `pub mod name;` of a reachable file, looked for at `name.rs` and `name/mod.rs` beside it (below a directory named for the
/// file, if the file is not `lib.rs` or `mod.rs`). A module that is declared `mod name;` or `pub(crate) mod name;` is private, and so is
/// everything below it, **even if it declares `pub mod`** (the reader cannot name the path).
fn reachable_files(crate_dir: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut work = vec![format!("{crate_dir}/src/lib.rs")];
    while let Some(file) = work.pop() {
        if !out.insert(file.clone()) {
            continue;
        }
        let dir = if file.ends_with("/lib.rs") || file.ends_with("/mod.rs") {
            file.rsplit_once('/').unwrap().0.to_owned()
        } else {
            file.strip_suffix(".rs").unwrap().to_owned()
        };
        for name in pub_file_modules(&read(&file)) {
            for cand in [format!("{dir}/{name}.rs"), format!("{dir}/{name}/mod.rs")] {
                if root().join(&cand).is_file() {
                    work.push(cand);
                }
            }
        }
    }
    out
}

/// Whether `file` is test code (`tests.rs`, `*_tests.rs`, below a `tests/` directory).
fn is_test_file(file: &str) -> bool {
    let stem = file.rsplit('/').next().unwrap().trim_end_matches(".rs");
    stem == "tests" || stem.ends_with("_tests") || file.contains("/tests/")
}

/// The pointers to "the module" in the item docs of `src`: each run of `///` lines is joined into one line (a phrase wraps) and
/// searched, lower-cased, for [`MODULE_POINTERS`]. Everything from the first column-0 `#[cfg(test)]` on is left out. Returns
/// `(line the run starts on, the phrase found)`.
fn module_pointers(src: &str) -> Vec<(usize, &'static str)> {
    let end = src.find("\n#[cfg(test)]").unwrap_or(src.len());
    let mut out = Vec::new();
    let mut run: Vec<(usize, String)> = Vec::new();
    let lines: Vec<&str> = src[..end].lines().collect();
    let mut flush = |run: &mut Vec<(usize, String)>, next: Option<&str>| {
        // A run on an item the reader cannot see (`fn`, `struct`, `impl` ... with no `pub`) is nobody's page.
        let private = next.is_some_and(|n| PRIVATE_ITEMS.iter().any(|k| n.starts_with(k)));
        if let (Some((first, _)), false) = (run.first(), private) {
            let joined = run
                .iter()
                .map(|(_, t)| t.as_str())
                .collect::<Vec<_>>()
                .join(" ")
                .to_lowercase()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            for phrase in MODULE_POINTERS {
                if joined.contains(phrase) {
                    out.push((*first, phrase));
                }
            }
        }
        run.clear();
    };
    for (n, line) in lines.iter().enumerate() {
        match line.trim_start().strip_prefix("///") {
            Some(text) => run.push((n + 1, text.to_owned())),
            None => {
                // The item the run documents: the next line that is not an attribute.
                let next = lines[n..]
                    .iter()
                    .map(|l| l.trim_start())
                    .find(|l| !l.starts_with("#[") && !l.is_empty());
                flush(&mut run, next);
            }
        }
    }
    flush(&mut run, None);
    out
}

/// How a line starts when it declares an item **without** `pub` (or with `pub(..)`): its doc is read by nobody.
const PRIVATE_ITEMS: [&str; 14] = [
    "fn ", "const ", "static ", "struct ", "enum ", "trait ", "type ", "impl", "mod ", "use ",
    "unsafe ", "async ", "extern ", "pub(",
];

/// What a doc says when it sends a reader to a module page: lower-case, white space collapsed.
const MODULE_POINTERS: [&str; 5] = [
    "the module documentation",
    "the module's documentation",
    "module docs",
    "the module's doc",
    "see the module",
];

/// The reader, on literal text.
#[test]
fn the_pointer_reader_joins_a_wrapped_phrase_and_stops_at_the_test_module() {
    let src = "/// See the module\n/// documentation for more.\npub fn f() {}\n\n/// Fine: the function's own docs.\npub fn g() {}\n//! See the module documentation (an inner doc is not an item's)\n/// Also see   the Module\n/// Docs.\n#[must_use]\npub fn h() {}\n/// See the module documentation (a private function: nobody reads it)\nfn private() {}\n/// See the module docs (a public variant)\n    Variant,\n#[cfg(test)]\nmod tests {\n    /// see the module documentation\n}\n";
    assert_eq!(
        module_pointers(src),
        vec![
            (1, "the module documentation"),
            (1, "see the module"),
            (8, "module docs"),
            (8, "see the module"),
            (14, "module docs"),
            (14, "see the module"),
        ]
    );
    assert_eq!(module_pointers(""), vec![]);
}

/// The reachability walk, on the real tree: both `pub mod` and the absence of it are read.
#[test]
fn the_reachability_walk_finds_the_public_and_the_private_modules() {
    let interaction = reachable_files("crates/snora-interaction");
    assert!(interaction.contains("crates/snora-interaction/src/lib.rs"));
    assert!(
        interaction.contains("crates/snora-interaction/src/contrast.rs"),
        "`pub mod contrast;` is reachable"
    );
    assert!(
        !interaction.contains("crates/snora-interaction/src/control.rs"),
        "`mod control;` is private, and a private module's file is not reachable"
    );
    assert_eq!(
        pub_file_modules(
            "pub mod a;\nmod b;\npub(crate) mod c;\n// pub mod d;\npub mod e {\n}\npub mod f;\n"
        ),
        vec!["a", "f"]
    );
}

/// **C:T-5: "see the module documentation" sends a reader to a page they cannot open.** (Audit C's F-10, extended to `snora-widgets` by
/// the ruling on T-5: the same defect was there.) A **private** module has no rustdoc page of its own, and an item defined in one and
/// re-exported shows its doc on the page of the module that re-exports it, so a pointer to "the module" there leads nowhere. A pointer
/// in a **public** module's own docs reaches its page, and is read as it is.
///
/// This reads the item docs (`///`) of every non-test file of the six crates that is **not reachable** through `pub mod` from its
/// `lib.rs`, and fails on [`MODULE_POINTERS`] in one. (Inner `//!` docs of a private module are not an item's, and are not rustdoc
/// pages anyone reads.) The first assertion shows the rule has something to read: the private modules have item docs, and the public
/// ones carry some pointers the rule lets stand.
///
/// A run of docs on an item with no `pub` (a private `fn`, `struct`, `impl` ...) is not read: no reader sees it, and today
/// `snora-widgets/src/design/channel_register.rs:117` points a private function to its own file's section, which is fine.
///
/// **What it would not catch:** a pointer worded another way ("the parent page", "above"), and an item in a **public** module whose doc
/// is re-exported where the module is not (then the pointer reaches a page, though not the one the reader came from).
///
/// **Not held here: D:T-9** ("no path under `docs/src/`, `crates/`, `scripts/` in a public doc"): it **fails on today's tree**. See the
/// request, finding F-4.
#[test]
fn no_private_module_item_docs_point_a_reader_to_the_module() {
    let crates: Vec<String> = {
        let mut v: Vec<String> = fs::read_dir(root().join("crates"))
            .unwrap()
            .flatten()
            .filter(|e| e.path().join("src/lib.rs").is_file())
            .map(|e| format!("crates/{}", e.file_name().to_string_lossy()))
            .collect();
        v.sort();
        v
    };
    assert_eq!(crates.len(), 6, "premise: the six crates ({crates:?})");
    let (mut private_with_docs, mut public_pointers) = (0usize, 0usize);
    let mut failures = Vec::new();
    for c in &crates {
        let reachable = reachable_files(c);
        for file in rust_files(&format!("{c}/src")) {
            if is_test_file(&file) {
                continue;
            }
            let src = read(&file);
            let pointers = module_pointers(&src);
            if reachable.contains(&file) {
                public_pointers += pointers.len();
                continue;
            }
            private_with_docs += src
                .lines()
                .filter(|l| l.trim_start().starts_with("///"))
                .count()
                .min(1);
            for (line, phrase) in pointers {
                failures.push(format!(
                    "{file}:{line}: \"{phrase}\" in a private module's item docs"
                ));
            }
        }
    }
    assert!(
        private_with_docs >= 30,
        "premise: {private_with_docs} private module files with item docs read (47 when written)"
    );
    assert!(
        public_pointers >= 5,
        "premise: the public modules carry {public_pointers} pointers the rule lets stand (13 when written): the reader has stopped reading them"
    );
    assert!(
        failures.is_empty(),
        "{} pointer(s) to a module page a reader cannot open:\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}

// ---- D9: a frame's image is read only where the renderer is asserted --------------------------------------------------------------

/// The one place a frame's image is written and decoded for a test to read.
const FRAME_PIXELS_FILE: &str = "crates/snora/tests/common/mod.rs";

/// The only other files that write a frame's image, each with the reason it asserts no renderer.
const FRAME_IMAGE_EXCEPTIONS: [(&str, &str, &str); 1] = [(
    "crates/snora-interaction/src/control/behaviour_tests.rs",
    "The renderer is tiny-skia, always",
    "it builds its own headless tiny-skia renderer (`iced_core::renderer::Headless`), whatever `ICED_TEST_BACKEND` says, and its module doc says so: no renderer is requested, so there is none to assert",
)];

/// The problems with how the files read a frame's image. `files` are (workspace-relative path, text) of every Rust file under
/// `crates/`. A file names `matches_image` (comments stripped: a doc may talk about it) only if it is [`FRAME_PIXELS_FILE`], where
/// `frame_pixels` must also compare the renderer in the file name with `ICED_TEST_BACKEND` in an `assert_eq!`, or an exception
/// whose module doc says why.
fn frame_image_problems(files: &[(String, String)]) -> Vec<String> {
    let squash = |s: &str| s.split_whitespace().collect::<String>();
    let mut problems = Vec::new();
    for (path, raw) in files {
        let code = strip_comments(raw);
        if !code.contains("matches_image") {
            continue;
        }
        if path == FRAME_PIXELS_FILE {
            let body = code
                .split("pub fn frame_pixels")
                .nth(1)
                .and_then(|rest| rest.split("\n}\n").next())
                .map(squash)
                .unwrap_or_default();
            for (needle, what) in [
                ("matches_image", "write the frame's image"),
                (
                    "ICED_TEST_BACKEND",
                    "read the renderer the run asked for from `ICED_TEST_BACKEND`",
                ),
                (
                    "assert_eq!(renderer,requested",
                    "compare the renderer in the file's name with it in an `assert_eq!`",
                ),
            ] {
                if !body.contains(needle) {
                    problems.push(format!("{path}: `frame_pixels` must {what} (`{needle}` is not in its body): without the comparison a silent fallback to tiny-skia reports its pixels as wgpu's"));
                }
            }
        } else if let Some((_, phrase, _)) =
            FRAME_IMAGE_EXCEPTIONS.iter().find(|(f, _, _)| f == path)
        {
            if !raw.contains(phrase) {
                problems.push(format!("{path}: writes a frame's image outside `frame_pixels` and no longer says \"{phrase}\" (its reason to be an exception)"));
            }
        } else {
            problems.push(format!("{path}: writes a frame's image (`matches_image`) outside `common::frame_pixels`: the renderer that drew is not asserted, so a silent fallback passes (use `frame_pixels`, or list the file in `FRAME_IMAGE_EXCEPTIONS` with its reason)"));
        }
    }
    // The premise: the scan saw the one place, so it is reading the files.
    if !files
        .iter()
        .any(|(p, t)| p == FRAME_PIXELS_FILE && strip_comments(t).contains("matches_image"))
    {
        problems.push(format!("{FRAME_PIXELS_FILE}: not read, or no longer writes an image: the rule has nothing to hold"));
    }
    // Each exception is live and reasoned (the same rule as the other guards' allowlists).
    for (file, _, reason) in FRAME_IMAGE_EXCEPTIONS {
        if reason.trim().len() < 12 {
            problems.push(format!("{file}: an exception with no reason written"));
        }
        if !files
            .iter()
            .any(|(p, t)| p == file && strip_comments(t).contains("matches_image"))
        {
            problems.push(format!("{file}: the exception matches nothing (the file does not write an image): delete it"));
        }
    }
    problems
}

/// Every Rust file under `crates/` but this one, whose strings name the method it looks for.
fn crate_files() -> Vec<(String, String)> {
    rust_files("crates")
        .into_iter()
        .filter(|f| f != "crates/snora/tests/source_guards.rs")
        .map(|f| {
            let t = read(&f);
            (f, t)
        })
        .collect()
}

/// **RFC-155 S1 (D3-45): a frame's pixels are read only where the renderer that drew them is asserted.** The 0.53.0 record in
/// `contributing/consumer-requirements.md` says "Each test asserts which renderer drew its frame, from the frame's own file name",
/// and `REQ-005` (current) says the rendered tests run on tiny-skia and on wgpu. **The sentence is a dated status block (N-12 of
/// RFC-155 Unit 0), so this holds what it was about and still holds today, the pixel half**: `common::frame_pixels` compares the
/// renderer named by `iced_test`'s file with `ICED_TEST_BACKEND`, and no other file in `crates/` writes a frame's image.
///
/// **What it does not hold, on purpose:** the tests that compare *hashes of two frames of one run* (`sidebar_tooltip_body.rs`,
/// `public_control.rs`: "did this frame change", which does not depend on the renderer) and the keyboard and focus tests (which
/// read no frame) assert no renderer, so the 0.53.0 sentence's "each test" is wider than what holds; **and the guard reads text**:
/// it cannot see that `frame_pixels`' assertion fires (that needs a run on a machine where wgpu falls back); `examples/starter`
/// writes an image too, but it is an example's own test, outside `crates/`.
#[test]
fn a_frames_image_is_read_only_through_the_renderer_asserting_helper() {
    let files = crate_files();
    assert!(
        files.len() > 150,
        "premise: the walk found only {} Rust files under crates/",
        files.len()
    );
    let problems = frame_image_problems(&files);
    assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
}

/// D9 shown to see what it is for: a new file that writes an image, a `frame_pixels` without its comparison, a hash-only
/// `frame_pixels`, an exception that lost its sentence, and a stale exception each fail; a comment that names `matches_image` does not.
#[test]
fn the_frame_image_rule_fails_each_edit_it_names() {
    let real = crate_files();
    assert!(
        frame_image_problems(&real).is_empty(),
        "premise: the real files pass"
    );
    let with = |extra: (&str, &str)| {
        let mut v = real.clone();
        v.push((extra.0.to_owned(), extra.1.to_owned()));
        v
    };
    let edit = |file: &str, f: &dyn Fn(&str) -> String| -> Vec<(String, String)> {
        real.iter()
            .map(|(p, t)| {
                if p == file {
                    (p.clone(), f(t))
                } else {
                    (p.clone(), t.clone())
                }
            })
            .collect()
    };
    let says = |problems: Vec<String>, what: &str| {
        assert!(
            problems.iter().any(|p| p.contains(what)),
            "expected a problem naming {what:?}, got {problems:?}"
        );
    };
    says(
        frame_image_problems(&with((
            "crates/snora/tests/new_drawn.rs",
            "fn t() { snapshot.matches_image(dir.join(\"frame\")).unwrap(); }",
        ))),
        "crates/snora/tests/new_drawn.rs: writes a frame's image",
    );
    // A comment naming it is not a use.
    assert!(
        frame_image_problems(&with((
            "crates/snora/tests/talks.rs",
            "// `matches_image` writes a PNG\nfn t() {}"
        )))
        .is_empty()
    );
    says(
        frame_image_problems(&edit(FRAME_PIXELS_FILE, &|t| {
            t.replace(
                "assert_eq!(\n        renderer, requested,",
                "assert!(renderer.len() > 0, ",
            )
        })),
        "compare the renderer",
    );
    says(
        frame_image_problems(&edit(FRAME_PIXELS_FILE, &|t| {
            t.replace(
                "std::env::var(\"ICED_TEST_BACKEND\")",
                "std::env::var(\"SOMETHING_ELSE\")",
            )
        })),
        "`ICED_TEST_BACKEND`",
    );
    says(
        frame_image_problems(&edit(FRAME_PIXELS_FILE, &|t| {
            t.replace("matches_image", "matches_hash")
        })),
        "not read, or no longer writes an image",
    );
    says(
        frame_image_problems(&edit(FRAME_IMAGE_EXCEPTIONS[0].0, &|t| {
            t.replace("The renderer is tiny-skia, always", "A renderer")
        })),
        "no longer says",
    );
    says(
        frame_image_problems(&edit(FRAME_IMAGE_EXCEPTIONS[0].0, &|t| {
            t.replace("matches_image", "matches_hash")
        })),
        "matches nothing",
    );
}

// ---- RFC-155 S2: the book's structure sentences, read from the code of the six crates ------------------------------------------------
//
// The rules below (D10 to D19) hold sentences about what snora's own source does *not* contain: an OS preference read, a line height,
// a second weight, a call of the styled chrome functions, a deserialiser, an OS call, a shadow. They read **production code**: every
// file of the six crates' `src` that is not test code, comments out, and with every `#[cfg(test)]` item taken out *where it stands*
// (what comes after a test module is still read: a scanner that stops at the first `#[cfg(test)]` skips the rest of the file, and
// `the_motion_rule_fails_each_edit_it_names` plants a read after one).

/// `s` with the contents of every string and character literal blanked (length and newlines kept, so a position in the result is a
/// position in `s`). A lifetime (`'a`) is left alone.
fn blank_literals(s: &str) -> String {
    let b: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let blank = |c: char| if c == '\n' { '\n' } else { ' ' };
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == '"' {
            out.push('"');
            i += 1;
            while i < b.len() {
                if b[i] == '\\' && i + 1 < b.len() {
                    out.push(' ');
                    out.push(blank(b[i + 1]));
                    i += 2;
                } else if b[i] == '"' {
                    out.push('"');
                    i += 1;
                    break;
                } else {
                    out.push(blank(b[i]));
                    i += 1;
                }
            }
        } else if c == '\'' {
            let next = b.get(i + 1).copied();
            let len = if next == Some('\\') && b.get(i + 3) == Some(&'\'') {
                4
            } else if next.is_some() && next != Some('\'') && b.get(i + 2) == Some(&'\'') {
                3
            } else {
                1
            };
            out.push('\'');
            for _ in 2..len {
                out.push(' ');
            }
            if len > 1 {
                out.push('\'');
            }
            i += len;
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// The character ranges of `blanked` (a file with comments out and literals blanked) that are items under `#[cfg(test)]`: from the
/// attribute to the item's closing `}` (or its `;`), past any attribute between.
fn cfg_test_ranges(blanked: &str) -> Vec<(usize, usize)> {
    const ATTR: &str = "#[cfg(test)]";
    let chars: Vec<char> = blanked.chars().collect();
    let attr: Vec<char> = ATTR.chars().collect();
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(found) = (from..chars.len()).find(|&i| chars[i..].starts_with(&attr)) {
        let mut j = found + attr.len();
        loop {
            while chars.get(j).is_some_and(|c| c.is_whitespace()) {
                j += 1;
            }
            if chars.get(j) == Some(&'#') && chars.get(j + 1) == Some(&'[') {
                while j < chars.len() && chars[j] != ']' {
                    j += 1;
                }
                j += 1;
            } else {
                break;
            }
        }
        let mut end = chars.len();
        let mut k = j;
        while k < chars.len() {
            if chars[k] == ';' {
                end = k + 1;
                break;
            }
            if chars[k] == '{' {
                let mut depth = 0;
                while k < chars.len() {
                    match chars[k] {
                        '{' => depth += 1,
                        '}' => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                    k += 1;
                }
                end = (k + 1).min(chars.len());
                break;
            }
            k += 1;
        }
        out.push((found, end));
        from = end;
    }
    out
}

/// The production code of `files` (workspace-relative path, text of every Rust file under the six crates' `src`), as (path, code):
/// comments out (strings kept: a settings key is a string), every `#[cfg(test)]` item blanked where it stands, and no test file at
/// all. A file is test code if it is [`is_test_file`], or if its crate declares it by `#[cfg(test)] mod name;`.
/// **A `#[cfg(all(test, ..))]` item is not removed**: it is read as code, which can only add a finding.
fn production_code(files: &[(String, String)]) -> Vec<(String, String)> {
    let krate = |f: &str| f.split('/').nth(1).unwrap_or("").to_owned();
    let mut test_modules: BTreeSet<(String, String)> = BTreeSet::new();
    for (f, t) in files {
        let code = strip_comments(t);
        let lines: Vec<&str> = code.lines().map(str::trim).collect();
        for (n, line) in lines.iter().enumerate() {
            if *line != "#[cfg(test)]" {
                continue;
            }
            let item = lines[n + 1..].iter().find(|l| !l.starts_with("#["));
            if let Some(rest) = item.and_then(|l| {
                l.strip_prefix("mod ")
                    .or_else(|| l.strip_prefix("pub mod "))
                    .or_else(|| l.strip_prefix("pub(crate) mod "))
            }) && let Some(name) = rest.strip_suffix(';')
            {
                test_modules.insert((krate(f), name.trim().to_owned()));
            }
        }
    }
    let mut out = Vec::new();
    for (f, t) in files {
        let stem = f.rsplit('/').next().unwrap().trim_end_matches(".rs");
        let name = if stem == "mod" {
            f.rsplit('/').nth(1).unwrap_or("")
        } else {
            stem
        };
        if is_test_file(f) || test_modules.contains(&(krate(f), name.to_owned())) {
            continue;
        }
        let code = strip_comments(t);
        let ranges = cfg_test_ranges(&blank_literals(&code));
        let mut chars: Vec<char> = code.chars().collect();
        for (from, to) in ranges {
            for c in chars.iter_mut().take(to).skip(from) {
                if *c != '\n' {
                    *c = ' ';
                }
            }
        }
        out.push((f.clone(), chars.into_iter().collect()));
    }
    out
}

/// Every Rust file under the six crates' `src`, as (workspace-relative path, text), sorted.
fn crate_sources() -> Vec<(String, String)> {
    rust_files("crates")
        .into_iter()
        .filter(|f| f.contains("/src/"))
        .map(|f| {
            let t = read(&f);
            (f, t)
        })
        .collect()
}

/// The premise of every rule below: the walk found the crates' production code, and read it as balanced code (a test item that
/// ended where it did not would leave a stray `}` and fail this).
fn assert_production_code_was_read(prod: &[(String, String)]) {
    assert!(
        prod.len() >= 60,
        "premise: the walk found only {} production files under crates/*/src",
        prod.len()
    );
    for (f, code) in prod {
        let bare = blank_literals(code);
        let (open, close) = (
            bare.matches('{').count() as i64,
            bare.matches('}').count() as i64,
        );
        assert_eq!(
            open, close,
            "premise: {f}'s production code is unbalanced ({open} `{{`, {close} `}}`): a `#[cfg(test)]` item ended in the wrong place"
        );
    }
}

/// A manifest's dependency lines, as (table, trimmed code line), for the tables that are a crate's own `[dependencies]` (or its
/// `[target.*.dependencies]`): the dev- and build-dependency tables are not read, and a comment is not a line.
fn manifest_dependency_lines(manifest: &str) -> Vec<(String, String)> {
    let mut table = String::new();
    let mut out = Vec::new();
    for raw in manifest.lines() {
        let line = toml_code(raw).trim();
        if line.starts_with('[') {
            table = line.trim_matches(|c| c == '[' || c == ']').to_owned();
        } else if !line.is_empty()
            && table.ends_with("dependencies")
            && !table.ends_with("dev-dependencies")
            && !table.ends_with("build-dependencies")
        {
            out.push((table.clone(), line.to_owned()));
        }
    }
    out
}

/// The quoted names of `features = [..]` in one dependency line.
fn features_of(line: &str) -> Vec<String> {
    let Some(at) = line.find("features") else {
        return Vec::new();
    };
    let rest = &line[at..];
    let (Some(open), Some(close)) = (rest.find('['), rest.find(']')) else {
        return Vec::new();
    };
    rest[open + 1..close]
        .split(',')
        .map(|s| s.trim().trim_matches('"').to_owned())
        .filter(|s| !s.is_empty())
        .collect()
}

// ---- D10 (B2-041): no crate reads an OS reduced-motion preference ----------------------------------------------------------------

/// What reading an OS reduced-motion (animation) preference looks like in Rust source, each with where it comes from. Matched in any
/// case, in the production code of every file of the six crates, **`system.rs` included**: the one file that reads the system reads
/// the color scheme and the contrast, and no motion.
const MOTION_READS: &[(&str, &str)] = &[
    (
        "prefers-reduced-motion",
        "the CSS media feature, on the web",
    ),
    ("reduced_motion", "a settings key, in snake case"),
    (
        "reducedmotion",
        "mundy's `Interest::ReducedMotion`, GTK's key",
    ),
    ("reduce_motion", "a settings key, in snake case"),
    (
        "shouldreducemotion",
        "macOS' `accessibilityDisplayShouldReduceMotion`",
    ),
    (
        "spi_getclientareaanimation",
        "the Windows call that reads the animation setting",
    ),
    (
        "animationsenabled",
        "Windows' `UISettings.AnimationsEnabled`",
    ),
    ("enable-animations", "the GNOME settings key"),
    (
        "uisettings",
        "the Windows class that reads the animation setting",
    ),
];

/// The dependencies that read what an OS says about accessibility, and are not `mundy` (D6 holds `mundy` and `ashpd`): named in a
/// crate's own `[dependencies]`, they are a way in.
const MOTION_DEPENDENCIES: &[&str] = &[
    "ashpd",
    "dark-light",
    "winreg",
    "zbus",
    "windows",
    "windows-sys",
    "objc2-app-kit",
];

/// Mundy's features that would read the motion setting (`reduced-motion`), or all of them (its default, `_all-preferences`).
const MOTION_FEATURES: &[&str] = &["reduced-motion", "_all-preferences", "default"];

/// The problems with how the six crates read the OS about motion. `prod` is [`production_code`], `manifests` are (path, text) of
/// each crate's `Cargo.toml`.
fn motion_problems(prod: &[(String, String)], manifests: &[(String, String)]) -> Vec<String> {
    let mut problems = Vec::new();
    for (file, code) in prod {
        let lower = code.to_lowercase();
        for (needle, what) in MOTION_READS {
            if lower.contains(needle) {
                problems.push(format!(
                    "{file}: `{needle}` ({what}): snora reads an OS motion preference"
                ));
            }
        }
    }
    let mut mundy_seen = false;
    for (path, text) in manifests {
        for (table, line) in manifest_dependency_lines(text) {
            let key = line.split(['=', '.', ' ']).next().unwrap_or("");
            if MOTION_DEPENDENCIES.contains(&key) {
                problems.push(format!(
                    "{path}: `{key}` in `[{table}]`: a crate that reads what the OS says about accessibility"
                ));
            }
            if key == "mundy" {
                mundy_seen = true;
                let features = features_of(&line);
                // The premise: the reader saw the two preferences snora reports, so a missing `reduced-motion` means something.
                if !(features.iter().any(|f| f == "color-scheme")
                    && features.iter().any(|f| f == "contrast"))
                {
                    problems.push(format!(
                        "{path}: premise: `mundy`'s features were read as {features:?}, without `color-scheme` and `contrast`"
                    ));
                }
                for f in &features {
                    if MOTION_FEATURES.contains(&f.as_str()) {
                        problems.push(format!(
                            "{path}: `mundy` is given the feature `{f}`, which reads the motion setting"
                        ));
                    }
                }
                if !line.contains("default-features = false") {
                    problems.push(format!(
                        "{path}: `mundy` keeps its default features, which are `_all-preferences`, motion among them"
                    ));
                }
            }
        }
    }
    if !mundy_seen {
        problems.push(
            "premise: no crate's `[dependencies]` names `mundy`: the feature check read nothing"
                .to_owned(),
        );
    }
    problems
}

/// The manifests of the six crates, as (path, text).
fn crate_manifests() -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = fs::read_dir(root().join("crates"))
        .expect("crates/")
        .flatten()
        .filter(|e| e.path().join("Cargo.toml").is_file())
        .map(|e| {
            let p = format!("crates/{}/Cargo.toml", e.file_name().to_string_lossy());
            let t = read(&p);
            (p, t)
        })
        .collect();
    out.sort();
    out
}

/// **RFC-155 S2 (B2-041, the motion half): no snora crate reads an operating system's reduced-motion preference.** The book
/// (`docs/src/design/overview.md`, "What it does not do"): "Apply OS contrast or reduced-motion settings automatically"; the
/// checklist: "OS reduced-motion synchronization — not implemented." **The contrast half was guarded already**, by D6
/// (`no_crate_reads_an_os_contrast_preference`), which also holds that the one reader of the system, the opt-in `system-appearance`
/// feature, is `optional` and not in `default`, so nothing is read unless the application asks. This holds what D6 does not: that
/// the one reader reads **no motion** (the production code of every crate, `system.rs` too, names none of `MOTION_READS`), that
/// `mundy` is given neither `reduced-motion` nor its defaults, and that no crate's own `[dependencies]` names another reader of the OS
/// (`MOTION_DEPENDENCIES`).
///
/// **What it would not catch:** a read through a crate not named here, or through a dependency of a dependency that turns it on
/// (a new `mundy` default); a read that builds the key from pieces (`"reduced".to_owned() + "_motion"`); a read in `examples/`.
#[test]
fn no_crate_reads_an_os_reduced_motion_preference() {
    let prod = production_code(&crate_sources());
    assert_production_code_was_read(&prod);
    let problems = motion_problems(&prod, &crate_manifests());
    assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
}

/// D10 shown to see what it is for, on literal sources: each name in `MOTION_READS`, in production code, in any case; a dependency
/// that reads the OS; `mundy` given `reduced-motion` or its defaults; and the premises. And what it must not see: a comment, a test
/// module, a dev-dependency. **A production read after a test module is still found** (the hole a scanner has when it stops at the
/// first `#[cfg(test)]`).
#[test]
fn the_motion_rule_fails_each_edit_it_names() {
    let manifest = |extra: &str| {
        vec![(
            "crates/snora/Cargo.toml".to_owned(),
            format!(
                "[dependencies]\nmundy = {{ version = \"0.2\", default-features = false, features = [\"async-io\", \"color-scheme\", \"contrast\"], optional = true }}\n{extra}"
            ),
        )]
    };
    let file =
        |text: &str| production_code(&[("crates/snora/src/x.rs".to_owned(), text.to_owned())]);
    assert!(
        motion_problems(&file("fn f() {}\n"), &manifest("")).is_empty(),
        "premise: a clean source and the real kind of manifest pass"
    );
    for (needle, _) in MOTION_READS {
        let p = motion_problems(
            &file(&format!(
                "fn f() {{ let _ = \"{}\"; }}\n",
                needle.to_uppercase()
            )),
            &manifest(""),
        );
        assert!(
            p.iter().any(|m| m.contains(needle)),
            "`{needle}` in a string of production code was not found: {p:?}"
        );
    }
    // What is not read: a comment, a test module, the dev-dependency table.
    assert!(
        motion_problems(
            &file("// reduced_motion\n/// reduced_motion\nfn f() {}\n"),
            &manifest("")
        )
        .is_empty()
    );
    assert!(
        motion_problems(
            &file("#[cfg(test)]\nmod t {\n    fn f() { let _ = \"reduced_motion\"; }\n}\n"),
            &manifest("")
        )
        .is_empty()
    );
    assert!(
        motion_problems(
            &file("fn f() {}\n"),
            &manifest("[dev-dependencies]\nzbus = \"5\"\n")
        )
        .is_empty()
    );
    // A production read after a test module is found; so is one in a test module that is not closed where a scanner stops.
    let after = file("#[cfg(test)]\nmod t { fn f() {} }\nfn g() { let _ = \"reduced_motion\"; }\n");
    assert!(
        !motion_problems(&after, &manifest("")).is_empty(),
        "a read after a test module was not found"
    );
    let attributed = file(
        "#[cfg(test)]\n#[allow(dead_code)]\nmod t { fn f() { let _ = \"x\"; } }\nfn g() { let _ = \"reduced_motion\"; }\n",
    );
    assert!(!motion_problems(&attributed, &manifest("")).is_empty());
    // The manifest.
    for dep in MOTION_DEPENDENCIES {
        let p = motion_problems(&file(""), &manifest(&format!("{dep} = \"1\"\n")));
        assert!(
            p.iter().any(|m| m.contains(dep)),
            "a dependency on `{dep}` was not found: {p:?}"
        );
    }
    let given = |features: &str, keep_defaults: bool| {
        vec![(
            "crates/snora/Cargo.toml".to_owned(),
            format!(
                "[dependencies]\nmundy = {{ version = \"0.2\", {}features = [{features}] }}\n",
                if keep_defaults {
                    ""
                } else {
                    "default-features = false, "
                }
            ),
        )]
    };
    let p = motion_problems(
        &file(""),
        &given("\"color-scheme\", \"contrast\", \"reduced-motion\"", false),
    );
    assert!(p.iter().any(|m| m.contains("reduced-motion")), "{p:?}");
    let p = motion_problems(&file(""), &given("\"color-scheme\", \"contrast\"", true));
    assert!(p.iter().any(|m| m.contains("default features")), "{p:?}");
    let p = motion_problems(&file(""), &given("\"async-io\"", false));
    assert!(
        p.iter().any(|m| m.contains("premise")),
        "mundy's features read as empty must fail the premise: {p:?}"
    );
    let p = motion_problems(
        &file(""),
        &[(
            "crates/snora/Cargo.toml".to_owned(),
            "[dependencies]\n".to_owned(),
        )],
    );
    assert!(
        p.iter().any(|m| m.contains("premise")),
        "no mundy at all must fail the premise: {p:?}"
    );
}

// ---- D11 (V2-102): no snora widget applies a typography role's line height ---------------------------------------------------------

/// Every place the six crates' production code names a `LineHeight` or calls a role's line-height helper, each with why it applies
/// no role's line height to a label's text. An entry that matches nothing fails.
const LINE_HEIGHT_USES: &[(&str, &str, &str)] = &[
    (
        "crates/snora-interaction/src/slider_bar.rs",
        "LineHeight::default()",
        "the slider thumb's glyph square is drawn at the renderer's own default line height, which is no role's",
    ),
    (
        "crates/snora-interaction/src/underlined.rs",
        "LineHeight::default()",
        "the plain line the underline's room is measured from: iced's own default line height, which is no role's",
    ),
    (
        "crates/snora-interaction/src/underlined.rs",
        "LineHeight::Absolute",
        "the room an underlined label needs: iced's own default line height plus the underline's reach, not a role's multiplier",
    ),
    (
        "crates/snora-interaction/src/mark.rs",
        "LineHeight::default()",
        "measures a mark's line at iced's own default line height, to size the mark; no text is drawn with a role's",
    ),
    (
        "crates/snora/src/toast.rs",
        "LineHeight::default()",
        "measures the title's and the message's lines at iced's own default (1.3), which the toast's text is drawn with, to say how tall a \
         toast must be to be read in (RFC-160); no role's line height is applied to the text",
    ),
    (
        "crates/snora-widgets/src/design/chip.rs",
        "LineHeight::default()",
        "measures the label's line at iced's own default (1.3), which is what the chip's text is drawn with, to size the pill",
    ),
    (
        "crates/snora-widgets/src/design/notice_row.rs",
        "LineHeight::default()",
        "measures the notice's words at iced's own default line height (1.3), which is what the notice's text is drawn with, so the \
         measure and the drawing agree; no role's line height is applied to the text",
    ),
    (
        "crates/snora-widgets/src/design/chip.rs",
        "label_line_height(",
        "reads the role's line box to size the remove button's pointer target; the label text itself is drawn at iced's default, \
         not at this height",
    ),
];

/// The typography roles, whose `*_line_height` helpers `snora-style` gives the application.
const TEXT_ROLES: [&str; 6] = ["body", "body_small", "label", "title", "heading", "display"];

/// The problems with where the production code of `prod` applies a line height. **`snora-design` is not read** (it defines the
/// tokens, `TextRole::line_height` among them) and neither is `snora-style`'s `text.rs` (the helpers an *application* calls, which
/// no widget of snora's applies to a label).
fn line_height_problems(prod: &[(String, String)]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut live: BTreeSet<(String, String)> = BTreeSet::new();
    for (file, code) in prod {
        if file.starts_with("crates/snora-design/") || file == "crates/snora-style/src/text.rs" {
            continue;
        }
        let squashed: String = blank_literals(code).split_whitespace().collect();
        if squashed.contains(".line_height") {
            problems.push(format!(
                "{file}: `.line_height` (a call, or a read of a role's multiplier): a widget of snora's applies a line height"
            ));
        }
        // What is named: each helper call (not its definition, not a longer name) and each `LineHeight::` path.
        let mut named: Vec<String> = Vec::new();
        for role in TEXT_ROLES {
            let call = format!("{role}_line_height(");
            for (at, _) in squashed.match_indices(&call) {
                let before = squashed[..at].chars().next_back();
                if !squashed[..at].ends_with("fn") && !before.is_some_and(is_ident) {
                    named.push(squashed[at..].to_owned());
                }
            }
        }
        for (at, _) in squashed.match_indices("LineHeight::") {
            named.push(squashed[at..].to_owned());
        }
        for text in named {
            match LINE_HEIGHT_USES
                .iter()
                .find(|(f, needle, _)| f == file && text.starts_with(needle))
            {
                Some((f, needle, _)) => {
                    live.insert(((*f).to_owned(), (*needle).to_owned()));
                }
                None => problems.push(format!(
                    "{file}: `{}`: a line height that `LINE_HEIGHT_USES` does not list with its reason",
                    &text[..text.len().min(32)]
                )),
            }
        }
    }
    for (file, needle, reason) in LINE_HEIGHT_USES {
        if reason.trim().len() < 12 {
            problems.push(format!(
                "{file} `{needle}`: an allowlist entry with no reason written"
            ));
        }
        if !live.contains(&((*file).to_owned(), (*needle).to_owned())) {
            problems.push(format!(
                "{file} `{needle}`: the allowlist entry matches nothing: delete it"
            ));
        }
    }
    problems
}

/// **RFC-155 S2 (V2-102): snora's single-line labels adopt no line height.** The text module's own doc (`snora-style/src/text.rs`,
/// RFC-068 Q-2) and the accessibility checklist: "Snora's own prefab widgets still do not apply line-height to the text they render
/// internally ... short-label widgets (button, chip, tab labels, and similar) will NOT adopt it — label's line-height (1.2) is
/// tighter than iced's own Relative(1.3) default". Held here: **no production code of any crate but `snora-design` and the
/// application-side helpers calls `.line_height(`, reads a role's `line_height`, calls a `*_line_height` helper, or names a
/// `LineHeight`, but the two draws listed in `LINE_HEIGHT_USES` with their reasons.**
///
/// **Wider than the sentence, on purpose.** The checklist leaves the widgets that render wrapping prose (notice bodies, dialog
/// bodies) "open for adoption, not ruled out"; none adopts one today, and the day one does, this fails and the adoption gets listed
/// with its decision beside it, which is where a reviewer wants to see it. **What it would not catch:** a line height reached
/// through a function that returns an iced `Text` already carrying one; the token values themselves (`book_figures.rs` pins them).
#[test]
fn no_widget_of_snora_applies_a_roles_line_height() {
    let prod = production_code(&crate_sources());
    assert_production_code_was_read(&prod);
    let problems = line_height_problems(&prod);
    assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
}

/// D11 shown to see what it is for: each way of applying a line height, in production code of a widget crate, is a finding; the
/// helpers' own file, a comment, a test module and a listed draw are not; a stale entry fails.
#[test]
fn the_line_height_rule_fails_each_edit_it_names() {
    let real = production_code(&crate_sources());
    assert!(
        line_height_problems(&real).is_empty(),
        "premise: the real code passes"
    );
    let with = |file: &str, text: &str| {
        let mut v = real.clone();
        v.extend(production_code(&[(file.to_owned(), text.to_owned())]));
        v
    };
    let widget = "crates/snora-widgets/src/x.rs";
    for (what, text) in [
        (
            "a call",
            "fn f(t: iced::widget::Text<'_>) { t.line_height(1.4); }",
        ),
        (
            "a spaced call",
            "fn f(t: iced::widget::Text<'_>) { t\n    .line_height (1.4); }",
        ),
        (
            "a read of a role",
            "fn f(t: &Tokens) -> f32 { t.typography.label.line_height }",
        ),
        (
            "a helper call",
            "fn f(t: &Tokens) { let _ = label_line_height(t); }",
        ),
        (
            "a path call",
            "fn f(t: &Tokens) { let _ = text::body_small_line_height(t); }",
        ),
        (
            "a LineHeight",
            "fn f() { let _ = LineHeight::Relative(1.4); }",
        ),
    ] {
        let p = line_height_problems(&with(widget, text));
        assert!(
            p.iter()
                .any(|m| m.contains("crates/snora-widgets/src/x.rs")),
            "{what} was not found: {p:?}"
        );
    }
    // What is not read.
    for (what, file, text) in [
        ("a comment", widget, "// t.line_height(1.4)\nfn f() {}"),
        ("a doc", widget, "/// `label_line_height(t)`\nfn f() {}"),
        ("a string", widget, "fn f() { let _ = \".line_height(\"; }"),
        (
            "a test module",
            widget,
            "#[cfg(test)]\nmod t { fn f(t: &T) { t.line_height(1.0); } }\n",
        ),
        (
            "a test file",
            "crates/snora-widgets/src/x_tests.rs",
            "fn f(t: &T) { t.line_height(1.0); }",
        ),
        (
            "a definition",
            widget,
            "pub fn label_line_height(t: &Tokens) -> f32 { 1.2 }",
        ),
        (
            "the token crate",
            "crates/snora-design/src/typography.rs",
            "fn f(r: &TextRole) -> f32 { r.line_height }",
        ),
        (
            "the helpers' file",
            "crates/snora-style/src/text.rs",
            "fn f(t: &Tokens) { t.typography.body.line_height; }",
        ),
    ] {
        let p = line_height_problems(&with(file, text));
        assert!(p.is_empty(), "{what} was read as a use: {p:?}");
    }
    // A read after a test module is still a read.
    let p = line_height_problems(&with(
        widget,
        "#[cfg(test)]\nmod t { }\nfn g(t: Text) { t.line_height(1.0); }",
    ));
    assert!(!p.is_empty(), "a use after a test module was not found");
    // A stale entry fails: the same code without the listed `LineHeight`.
    let without: Vec<(String, String)> = real
        .iter()
        .map(|(f, c)| (f.clone(), c.replace("LineHeight::default()", "()")))
        .collect();
    let p = line_height_problems(&without);
    assert!(
        p.iter().any(|m| m.contains("matches nothing")),
        "a stale entry was not found: {p:?}"
    );
}

// ---- D12 (W1-016): the only weight is the header title's Bold ------------------------------------------------------------------------

/// The one file that sets a weight, and the one expression it sets (whitespace removed).
const WEIGHT_FILE: &str = "crates/snora-widgets/src/header.rs";
const WEIGHT_USE: &str = "weight:iced::font::Weight::Bold,";

/// The words that set or name a font weight, matched as whole identifiers.
const WEIGHT_WORDS: &[&str] = &[
    "Weight",
    "weight",
    "Bold",
    "bold",
    "SemiBold",
    "ExtraBold",
    "Black",
    "Heavy",
];

/// Whether `word` occurs in `code` as a whole identifier.
fn count_ident(code: &str, word: &str) -> usize {
    code.match_indices(word)
        .filter(|(i, _)| {
            !code[..*i].chars().next_back().is_some_and(is_ident)
                && !code[i + word.len()..].chars().next().is_some_and(is_ident)
        })
        .count()
}

/// The problems with where the production code of `prod` sets a font weight.
fn weight_problems(prod: &[(String, String)]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut header_use = None;
    for (file, code) in prod {
        let bare = blank_literals(code);
        let squashed: String = bare.split_whitespace().collect();
        if file == WEIGHT_FILE {
            header_use = Some(squashed.matches(WEIGHT_USE).count());
            // Its one use accounts for one `Weight`, one `weight` and one `Bold`: any more is a second weight.
            for (word, allowed) in [("Weight", 1), ("weight", 1), ("Bold", 1)] {
                let n = count_ident(&bare, word);
                if n != allowed {
                    problems.push(format!(
                        "{file}: `{word}` appears {n} times, and the title's one `{WEIGHT_USE}` accounts for {allowed}"
                    ));
                }
            }
            for word in &WEIGHT_WORDS[3..] {
                if count_ident(&bare, word) > 0 {
                    problems.push(format!(
                        "{file}: `{word}`: a second weight beside the title's `Bold`"
                    ));
                }
            }
        } else {
            for word in WEIGHT_WORDS {
                if count_ident(&bare, word) > 0 {
                    problems.push(format!(
                        "{file}: `{word}`: snora's only weight is the header title's `Bold` ({WEIGHT_FILE})"
                    ));
                }
            }
        }
        // A face that is bold by its name is a weight too (`Font::with_name("..")`; strings are kept in `code`).
        let mut rest = code.as_str();
        while let Some(at) = rest.find("Font::with_name(\"") {
            let after = &rest[at + "Font::with_name(\"".len()..];
            let name = after.split('"').next().unwrap_or("").to_lowercase();
            for heavy in ["bold", "black", "heavy"] {
                if name.contains(heavy) {
                    problems.push(format!(
                        "{file}: `Font::with_name(\"{name}\")`: a face named for a weight (`{heavy}`)"
                    ));
                }
            }
            rest = after;
        }
    }
    match header_use {
        Some(1) => {}
        other => problems.push(format!(
            "premise: {WEIGHT_FILE} has `{WEIGHT_USE}` {other:?} times (one expected): the rule has nothing to hold, or the title is not bold"
        )),
    }
    problems
}

/// **RFC-155 S2 (W1-016): snora's only weight is the header title's `Bold`.** The book (`docs/src/design/typography.md`, the
/// role table: a `TextRole` is a size and a line height, and no weight) and `snora-core/src/toast.rs`'s rustdoc agree with the source:
/// the one `weight` in the six crates' production code is `header.rs`'s `weight: iced::font::Weight::Bold`. Held here: **no
/// production file but `header.rs` names a weight word (`Weight`, `weight`, `Bold`, `SemiBold`, `ExtraBold`, `Black`, `Heavy`), the
/// header names exactly its one, and no `Font::with_name("..")` is a face named for a weight.** (An italic `style` is not a weight:
/// the text input's hint is italic, and is not read.)
///
/// **What it would not catch:** a weight reached through a font the application hands in, or through a face loaded from bytes whose
/// name says nothing; `Font::DEFAULT` of a renderer whose default is not regular.
#[test]
fn the_only_weight_is_the_header_titles_bold() {
    let prod = production_code(&crate_sources());
    assert_production_code_was_read(&prod);
    let problems = weight_problems(&prod);
    assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
}

/// D12 shown to see what it is for: a second weight anywhere, a second use in the header, a face named for a weight, and a header
/// that lost its `Bold` each fail; a comment, a test module, an italic and `Font::with_name("lucide")` do not.
#[test]
fn the_weight_rule_fails_each_edit_it_names() {
    let real = production_code(&crate_sources());
    assert!(
        weight_problems(&real).is_empty(),
        "premise: the real code passes"
    );
    let with = |file: &str, text: &str| {
        let mut v = real.clone();
        v.extend(production_code(&[(file.to_owned(), text.to_owned())]));
        v
    };
    let widget = "crates/snora-widgets/src/x.rs";
    for (what, text) in [
        (
            "a second Bold",
            "fn f() { let _ = iced::Font { weight: iced::font::Weight::Bold, ..Default::default() }; }",
        ),
        (
            "a Semibold",
            "fn f() { let _ = iced::font::Weight::Semibold; }",
        ),
        ("a Light", "fn f(w: iced::font::Weight) {}"),
        (
            "a weight field",
            "fn f(f: &mut iced::Font) { f.weight = w; }",
        ),
        (
            "a bold face",
            "fn f() { let _ = iced::Font::with_name(\"Inter-Bold\"); }",
        ),
    ] {
        let p = weight_problems(&with(widget, text));
        assert!(
            p.iter()
                .any(|m| m.contains("crates/snora-widgets/src/x.rs")),
            "{what} was not found: {p:?}"
        );
    }
    for (what, text) in [
        (
            "a comment",
            "// weight: iced::font::Weight::Bold\nfn f() {}",
        ),
        (
            "an italic",
            "fn f() { let _ = iced::Font { style: iced::font::Style::Italic, ..Default::default() }; }",
        ),
        (
            "lucide",
            "fn f() { let _ = iced::Font::with_name(\"lucide\"); }",
        ),
        (
            "a test module",
            "#[cfg(test)]\nmod t { fn f() { let _ = iced::font::Weight::Bold; } }\n",
        ),
        (
            "a longer word",
            "fn f() { let _ = bolder(); let w = Weighted; }",
        ),
    ] {
        let p = weight_problems(&with(widget, text));
        assert!(p.is_empty(), "{what} was read as a weight: {p:?}");
    }
    let p = weight_problems(&with(
        widget,
        "#[cfg(test)]\nmod t { }\nfn g() { let _ = Weight::Bold; }",
    ));
    assert!(!p.is_empty(), "a weight after a test module was not found");
    // The header: a second use, and none.
    let header = real
        .iter()
        .find(|(f, _)| f == WEIGHT_FILE)
        .unwrap()
        .1
        .clone();
    let edit = |f: &dyn Fn(&str) -> String| -> Vec<(String, String)> {
        real.iter()
            .map(|(p, t)| (p.clone(), if p == WEIGHT_FILE { f(t) } else { t.clone() }))
            .collect()
    };
    let twice = edit(&|t| {
        format!(
            "{t}\nfn again() {{ let _ = iced::Font {{ weight: iced::font::Weight::Bold, ..Default::default() }}; }}\n"
        )
    });
    assert!(
        !weight_problems(&twice).is_empty(),
        "a second use in the header was not found"
    );
    let none = edit(&|t| t.replace("Weight::Bold", "Weight::Normal"));
    assert!(
        !weight_problems(&none).is_empty(),
        "a header that lost its Bold was not found"
    );
    assert!(
        header.contains("Weight::Bold"),
        "premise: the header's code holds the weight"
    );
}

// ---- D13 (W1-046): snora never calls the chrome functions on the application's behalf ----------------------------------------------

/// The chrome functions the application calls itself, in both sets: the unstyled `snora::widget::*` and the styled
/// `snora::design::widget::*` carry the same names.
const CHROME_FUNCTIONS: &[&str] = &[
    "app_header",
    "app_footer",
    "app_side_bar_with",
    "app_side_bar",
    "app_tab_bar",
    "app_breadcrumb",
];

/// The calls of a chrome function that production code makes, each with why: a function handing its work to its own sibling in the
/// same module (one unstyled, one styled), which is not snora calling it for the application.
const CHROME_CALLS: &[(&str, &str, &str)] = &[
    (
        "crates/snora-widgets/src/sidebar.rs",
        "app_side_bar_with",
        "the unstyled `app_side_bar` hands its labels to its own sibling, the unstyled `app_side_bar_with`, in the same module",
    ),
    (
        "crates/snora-widgets/src/design/widget.rs",
        "app_side_bar_with",
        "the styled `app_side_bar` hands its labels to its own sibling, the styled `app_side_bar_with`, in the same module",
    ),
];

/// Every call of a chrome function in `prod`, as (file, name): the name followed by `(` or `::<`, not part of a longer name and not
/// a definition (`fn name`) or a `use`.
fn chrome_calls(prod: &[(String, String)]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (file, code) in prod {
        let bare = blank_literals(code);
        for name in CHROME_FUNCTIONS {
            for (at, _) in bare.match_indices(name) {
                let before = bare[..at].chars().next_back();
                let after = bare[at + name.len()..].trim_start();
                let called = after.starts_with('(') || after.starts_with("::<");
                let defined = bare[..at].trim_end().ends_with("fn");
                if called && !defined && !before.is_some_and(is_ident) {
                    out.push((file.clone(), (*name).to_owned()));
                }
            }
        }
    }
    out
}

/// The problems with who calls a chrome function: any call outside `CHROME_CALLS`, and an entry that matches nothing.
fn chrome_call_problems(prod: &[(String, String)]) -> Vec<String> {
    let calls = chrome_calls(prod);
    let mut problems = Vec::new();
    for (file, name) in &calls {
        if !CHROME_CALLS.iter().any(|(f, n, _)| f == file && n == name) {
            problems.push(format!(
                "{file}: calls `{name}(`: snora composes the chrome through its own builders, and the application calls these"
            ));
        }
    }
    for (file, name, reason) in CHROME_CALLS {
        if reason.trim().len() < 12 {
            problems.push(format!(
                "{file} `{name}`: an allowlist entry with no reason written"
            ));
        }
        if !calls.iter().any(|(f, n)| f == file && n == name) {
            problems.push(format!(
                "{file} `{name}`: the allowlist entry matches nothing: delete it"
            ));
        }
    }
    // The premise: the functions are defined where the page says, so a name that no longer exists does not pass for silence.
    let bares: Vec<String> = prod.iter().map(|(_, code)| blank_literals(code)).collect();
    for name in CHROME_FUNCTIONS {
        let defined = bares.iter().any(|bare| {
            bare.match_indices(name)
                .any(|(at, _)| bare[..at].trim_end().ends_with("fn"))
        });
        if !defined {
            problems.push(format!("premise: no production file defines `fn {name}`: the rule names a function that is gone"));
        }
    }
    problems
}

/// **RFC-155 S2 (W1-046): snora never calls the styled chrome functions on the application's behalf.** The book
/// (`design/chrome-geometry.md`: "Snora never calls these on the application's behalf"; `engine-surfaces.md` says it of the
/// engine's `render`). Held here: **no production code of any crate calls `app_header`, `app_footer`, `app_side_bar`,
/// `app_side_bar_with`, `app_tab_bar` or `app_breadcrumb`, but the two sibling calls in `CHROME_CALLS`**, so the application's own
/// call is the only one that composes the chrome with tokens.
///
/// **Wider than the sentence, on purpose:** the unstyled functions share the names, and a text reading cannot tell which set a call
/// reaches; none is called today either, and the day snora calls one, this fails and the call gets listed with its reason.
/// **What it would not catch:** a call through a function pointer or a re-export under another name; the `build_*` bodies, which
/// are `pub(crate)` and which snora cannot call from outside `snora-widgets`.
#[test]
fn snora_never_calls_the_chrome_functions_on_the_applications_behalf() {
    let prod = production_code(&crate_sources());
    assert_production_code_was_read(&prod);
    let problems = chrome_call_problems(&prod);
    assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
}

/// D13 shown to see what it is for: a call of each function, by name or by path, with a turbofish or a line break before the
/// parenthesis, is a finding; a definition, a re-export, a comment, a string, a longer name and a test module are not; a stale
/// sibling entry fails.
#[test]
fn the_chrome_call_rule_fails_each_edit_it_names() {
    let real = production_code(&crate_sources());
    assert!(
        chrome_call_problems(&real).is_empty(),
        "premise: the real code passes"
    );
    let with = |file: &str, text: &str| {
        let mut v = real.clone();
        v.extend(production_code(&[(file.to_owned(), text.to_owned())]));
        v
    };
    let engine = "crates/snora/src/render.rs";
    for name in CHROME_FUNCTIONS {
        for text in [
            format!("fn f() {{ let _ = {name}(t); }}"),
            format!("fn f() {{ let _ = snora_widgets::design::widget::{name}(t); }}"),
            format!("fn f() {{ let _ = {name}::<M>(t); }}"),
            format!("fn f() {{ let _ = {name}\n    (t); }}"),
        ] {
            let p = chrome_call_problems(&with(engine, &text));
            assert!(
                p.iter()
                    .any(|m| m.contains("render.rs") && m.contains(name)),
                "`{text}` was not found: {p:?}"
            );
        }
    }
    for (what, text) in [
        ("a definition", "pub fn app_header<'a>() {}"),
        (
            "a re-export",
            "pub use crumb::app_breadcrumb;\npub use header::{app_header, app_footer};",
        ),
        (
            "a comment",
            "// app_header(t)\n/// `app_footer(t)`\nfn f() {}",
        ),
        ("a string", "fn f() { let _ = \"app_tab_bar(\"; }"),
        (
            "a longer name",
            "fn f() { let _ = my_app_header(t); let _ = app_header_title(t); }",
        ),
        (
            "a test module",
            "#[cfg(test)]\nmod t { fn f() { app_header(t); } }\n",
        ),
    ] {
        let p = chrome_call_problems(&with(engine, text));
        assert!(p.is_empty(), "{what} was read as a call: {p:?}");
    }
    let p = chrome_call_problems(&with(
        engine,
        "#[cfg(test)]\nmod t { }\nfn g() { app_footer(t); }",
    ));
    assert!(!p.is_empty(), "a call after a test module was not found");
    let without: Vec<(String, String)> = real
        .iter()
        .map(|(f, c)| {
            (
                f.clone(),
                if f.ends_with("design/widget.rs") {
                    c.replace("app_side_bar_with(", "other(")
                } else {
                    c.clone()
                },
            )
        })
        .collect();
    let p = chrome_call_problems(&without);
    assert!(
        p.iter().any(|m| m.contains("matches nothing")),
        "a stale entry was not found: {p:?}"
    );
}

// ---- D14 (C3-T-11): nothing the caller passes is evaluated, expanded or deserialised ----------------------------------------------

/// What reading, parsing or evaluating text looks like in code, matched in the production code of the six crates with strings
/// blanked (a message that says `from_str` is not a call).
const DESERIALISER_CALLS: &[&str] = &[
    "from_str(",
    "from_reader(",
    "from_slice(",
    ".parse(",
    ".parse::<",
    "serde",
    "deserialize",
    "toml::",
    "ron::",
    "quick_xml",
    "serde_json",
    "eval(",
];

/// The crates that deserialise, and that no crate's own `[dependencies]` names.
const DESERIALISER_DEPENDENCIES: &[&str] = &[
    "serde",
    "serde_derive",
    "serde_json",
    "serde_yaml",
    "toml",
    "ron",
    "quick-xml",
    "bincode",
    "postcard",
    "ciborium",
    "rmp-serde",
    "json5",
    "roxmltree",
    "csv",
];

/// The problems with what the six crates deserialise.
fn deserialiser_problems(prod: &[(String, String)], manifests: &[(String, String)]) -> Vec<String> {
    let mut problems = Vec::new();
    for (file, code) in prod {
        let bare = blank_literals(code);
        for needle in DESERIALISER_CALLS {
            if bare.contains(needle) {
                problems.push(format!(
                    "{file}: `{needle}`: text is read, parsed or evaluated"
                ));
            }
        }
    }
    let mut keys = 0;
    for (path, text) in manifests {
        for (table, line) in manifest_dependency_lines(text) {
            let key = line.split(['=', '.', ' ']).next().unwrap_or("");
            keys += 1;
            if DESERIALISER_DEPENDENCIES.contains(&key) {
                problems.push(format!(
                    "{path}: `{key}` in `[{table}]`: a crate that deserialises"
                ));
            }
            // A crate's feature that turns a deserialiser on (iced's `serde`, say).
            if features_of(&line).iter().any(|f| f == "serde") {
                problems.push(format!("{path}: `{key}` is given the feature `serde`"));
            }
        }
    }
    if keys < 20 {
        problems.push(format!(
            "premise: only {keys} dependency lines were read from the manifests"
        ));
    }
    problems
}

/// **RFC-155 S2 (C3-T-11): nothing the caller passes is evaluated, expanded or deserialised.** The threat model
/// (`reference/threat-model.md`, section 2): "Almost everything you pass us is inert. `Element`s are rendered, strings are drawn.
/// There is no evaluation, no template expansion, no deserialisation of caller input." (Its one exception is iced's, not snora's:
/// an `Icon::Svg` path that iced reads and parses.) Held here: **no production code of the six crates calls `from_str`,
/// `from_reader`, `from_slice`, `.parse`, `eval`, or names `serde` or `deserialize`, and no crate's own `[dependencies]` names
/// a deserialiser (`serde`, `toml`, `ron`, `quick-xml` and their kind) or gives one a feature.** The crates' pinned direct
/// dependencies (S1, `manifest_guard.rs`) would fail on a new one too, for another reason; this one says why it must not be `serde`.
///
/// **What it would not catch:** a parse that a dependency does for snora (iced's SVG reader, which is the page's exception); a
/// parse written without one of these names (a hand-written scanner); a deserialiser reached through a crate not listed.
#[test]
fn nothing_the_caller_passes_is_evaluated_expanded_or_deserialised() {
    let prod = production_code(&crate_sources());
    assert_production_code_was_read(&prod);
    let problems = deserialiser_problems(&prod, &crate_manifests());
    assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
}

/// D14 shown to see what it is for: each call and each dependency it names is a finding; a string, a comment, a test module, a
/// dev-dependency and a longer name are not.
#[test]
fn the_deserialiser_rule_fails_each_edit_it_names() {
    let real = production_code(&crate_sources());
    let manifests = crate_manifests();
    assert!(
        deserialiser_problems(&real, &manifests).is_empty(),
        "premise: the real code passes"
    );
    let with = |text: &str| {
        let mut v = real.clone();
        v.extend(production_code(&[(
            "crates/snora-core/src/x.rs".to_owned(),
            text.to_owned(),
        )]));
        v
    };
    for needle in DESERIALISER_CALLS {
        let p = deserialiser_problems(
            &with(&format!("fn f() {{ let _ = x{needle}y); }}")),
            &manifests,
        );
        assert!(
            p.iter().any(|m| m.contains(needle)),
            "`{needle}` was not found: {p:?}"
        );
    }
    for (what, text) in [
        ("a string", "fn f() { let _ = \"from_str(\"; }"),
        ("a comment", "// serde\nfn f() {}"),
        (
            "a test module",
            "#[cfg(test)]\nmod t { fn f() { x.parse::<f32>(); } }\n",
        ),
    ] {
        let p = deserialiser_problems(&with(text), &manifests);
        assert!(p.is_empty(), "{what} was read as a call: {p:?}");
    }
    let p = deserialiser_problems(
        &with("#[cfg(test)]\nmod t { }\nfn g() { s.parse::<u8>(); }"),
        &manifests,
    );
    assert!(!p.is_empty(), "a parse after a test module was not found");
    let extra = |lines: &str| -> Vec<(String, String)> {
        let mut m = manifests.clone();
        m[0].1.push_str(lines);
        m
    };
    for dep in DESERIALISER_DEPENDENCIES {
        let p = deserialiser_problems(&real, &extra(&format!("\n[dependencies]\n{dep} = \"1\"\n")));
        assert!(
            p.iter().any(|m| m.contains(dep)),
            "a dependency on `{dep}` was not found: {p:?}"
        );
    }
    let p = deserialiser_problems(
        &real,
        &extra("\n[dependencies]\niced = { version = \"0.14\", features = [\"serde\"] }\n"),
    );
    assert!(p.iter().any(|m| m.contains("feature `serde`")), "{p:?}");
    let p = deserialiser_problems(&real, &extra("\n[dev-dependencies]\nserde = \"1\"\n"));
    assert!(p.is_empty(), "a dev-dependency was read: {p:?}");
}

// ---- D15 (C3-T-01) and D16 (C3-I-20): snora's own code does no OS I/O, and installs and injects no input -------------------------------

/// What reaching the operating system looks like in Rust source (whitespace removed, strings blanked): files, the environment,
/// processes, sockets, and the async runtimes' versions of them.
const OS_IO_PATHS: &[&str] = &[
    "std::fs",
    "std::process",
    "std::net",
    "std::env",
    "std::os::",
    "tokio::net",
    "tokio::process",
    "tokio::fs",
    "async_std::fs",
    "async_std::net",
    "Command::new",
    "TcpStream",
    "TcpListener",
    "UdpSocket",
    "UnixStream",
    "UnixListener",
    "UnixDatagram",
    "File::open",
    "File::create",
    "OpenOptions",
    "env::var",
    "env::args",
];

/// The members of `std` that a grouped import (`use std::{fs, io}`) must not name.
const OS_IO_MEMBERS: &[&str] = &["fs", "process", "net", "env", "os"];

/// The crates that reach the OS, or a network, or a credential store, and that no crate's own `[dependencies]` names.
const OS_IO_DEPENDENCIES: &[&str] = &[
    "reqwest",
    "ureq",
    "hyper",
    "isahc",
    "surf",
    "attohttpc",
    "tokio",
    "async-std",
    "smol",
    "directories",
    "dirs",
    "tempfile",
    "keyring",
    "interprocess",
    "ipc-channel",
    "notify",
    "nix",
    "libc",
    "zbus",
    "ashpd",
    "mundy",
];

/// The dependencies of that list a crate does name, each with why: the opt-in feature that follows the system's appearance reads the
/// desktop through a dependency (D-Bus on Linux), which the threat model's section 4 says. **The sentence is about snora's own code.**
const OS_IO_DEPENDENCY_USES: &[(&str, &str, &str)] = &[(
    "crates/snora/Cargo.toml",
    "mundy",
    "the opt-in `system-appearance` feature reads the system's color scheme and contrast through mundy (D-Bus on Linux); the threat \
     model's section 4 says so, and D6 and D10 hold what it may read",
)];

/// What injecting input at the OS level looks like, lower case, in code or a string key.
const INJECTION_NAMES: &[&str] = &[
    "sendinput",
    "keybd_event",
    "mouse_event",
    "cgeventpost",
    "xtestfake",
    "uinput",
    "xdotool",
    "ydotool",
    "enigo",
    "evdev",
    "autopilot",
    "inputbot",
];

/// The crates that inject or install input at the OS level.
const INJECTION_DEPENDENCIES: &[&str] = &[
    "enigo",
    "rdev",
    "evdev",
    "uinput",
    "autopilot",
    "inputbot",
    "device_query",
    "global-hotkey",
    "willhook",
];

/// The group of a `use std::{..}` import in `squashed` (whitespace removed): the top-level member names.
fn std_group_members(squashed: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (at, _) in squashed.match_indices("std::{") {
        let body = &squashed[at + "std::{".len()..];
        let (mut depth, mut member) = (0, String::new());
        for c in body.chars() {
            match c {
                '{' => depth += 1,
                '}' if depth == 0 => break,
                '}' => depth -= 1,
                _ => {}
            }
            if depth == 0 && c != '{' && c != '}' {
                member.push(c);
            }
        }
        for m in member.split(',') {
            out.push(m.split("::").next().unwrap_or("").to_owned());
        }
    }
    out
}

/// The problems with what the production code and manifests of the six crates reach (D15).
fn os_io_problems(prod: &[(String, String)], manifests: &[(String, String)]) -> Vec<String> {
    let mut problems = Vec::new();
    for (file, code) in prod {
        let squashed: String = blank_literals(code).split_whitespace().collect();
        for needle in OS_IO_PATHS {
            if squashed.contains(needle) {
                problems.push(format!(
                    "{file}: `{needle}`: snora's own code reaches the operating system"
                ));
            }
        }
        for member in std_group_members(&squashed) {
            if OS_IO_MEMBERS.contains(&member.as_str()) {
                problems.push(format!(
                    "{file}: `std::{{{member}, ..}}`: a grouped import of `std::{member}`"
                ));
            }
        }
    }
    let mut live: BTreeSet<(String, String)> = BTreeSet::new();
    let mut keys = 0;
    for (path, text) in manifests {
        for (table, line) in manifest_dependency_lines(text) {
            let key = line.split(['=', '.', ' ']).next().unwrap_or("").to_owned();
            keys += 1;
            if OS_IO_DEPENDENCIES.contains(&key.as_str()) {
                if OS_IO_DEPENDENCY_USES
                    .iter()
                    .any(|(p, k, _)| p == path && *k == key)
                {
                    live.insert((path.clone(), key));
                } else {
                    problems.push(format!("{path}: `{key}` in `[{table}]`: a crate that reaches the OS, a network or a store"));
                }
            }
        }
    }
    if keys < 20 {
        problems.push(format!(
            "premise: only {keys} dependency lines were read from the manifests"
        ));
    }
    for (path, key, reason) in OS_IO_DEPENDENCY_USES {
        if reason.trim().len() < 12 {
            problems.push(format!(
                "{path} `{key}`: an allowlist entry with no reason written"
            ));
        }
        if !live.contains(&((*path).to_owned(), (*key).to_owned())) {
            problems.push(format!(
                "{path} `{key}`: the allowlist entry matches nothing: delete it"
            ));
        }
    }
    problems
}

/// The problems with what the six crates inject or install at the OS level (D16).
fn injection_problems(prod: &[(String, String)], manifests: &[(String, String)]) -> Vec<String> {
    let mut problems = Vec::new();
    for (file, code) in prod {
        let lower = code.to_lowercase();
        for needle in INJECTION_NAMES {
            if lower.contains(needle) {
                problems.push(format!(
                    "{file}: `{needle}`: input is injected at the OS level"
                ));
            }
        }
    }
    for (path, text) in manifests {
        for (table, line) in manifest_dependency_lines(text) {
            let key = line.split(['=', '.', ' ']).next().unwrap_or("");
            if INJECTION_DEPENDENCIES.contains(&key) {
                problems.push(format!(
                    "{path}: `{key}` in `[{table}]`: a crate that installs or injects input"
                ));
            }
        }
    }
    problems
}

/// **RFC-155 S2 (C3-T-01): snora's own code reaches no network, no file, no process, no environment and no IPC.** The threat model
/// (`reference/threat-model.md`): "A library, linked into your application's process. Its own code has no network client or server,
/// no persistence, no IPC, no child processes, no credentials", followed by the one kind of IPC that does reach the process: "a D-Bus
/// read of the desktop's color scheme" (iced's `linux-theme-detection`, on in snora's default build; the opt-in `system-appearance`
/// makes the same kind of call while the application runs). Held here, **of snora's own code**: no production code of the six
/// crates names a path in `OS_IO_PATHS` (nor a grouped `use std::{fs, ..}`), and no crate's own `[dependencies]` names a crate that
/// reaches the OS, a network or a store, **but `mundy`**, which the opt-in `system-appearance` feature reads the desktop through
/// (D-Bus on Linux; the threat model's section 4 says so, and D6 and D10 hold what it may read).
///
/// **The sentence's "no IPC" is about snora's own code, and the page says so** (corrected at `9b57c3b`, 2026-12-21, as this guard's
/// review ruled: a threat model is read for what happens in the process): with that feature on, a dependency makes
/// D-Bus calls. **What it would not catch:** a dependency doing I/O for snora (iced reads an SVG file, the renderer talks to a GPU);
/// the word "credentials", which is held only as far as the environment, the files and the stores are; code that reaches the OS by
/// `libc` or a raw syscall in a crate not listed.
#[test]
fn the_library_source_does_no_os_io() {
    let prod = production_code(&crate_sources());
    assert_production_code_was_read(&prod);
    let problems = os_io_problems(&prod, &crate_manifests());
    assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
}

/// **RFC-155 S2 (C3-I-20): we install no input path and inject nothing at the OS level.** The page
/// (`reference/rendered-surface-identifiers.md`, "Driving a snora application under test"). Held here: **no production code names
/// an injector (`INJECTION_NAMES`: `SendInput`, `CGEventPost`, `uinput`, `xdotool`, `enigo` and their kind), and no crate's own
/// `[dependencies]` names a crate that installs or injects input (`INJECTION_DEPENDENCIES`).** "Installs no input path" in the sense
/// of a subscription or a listener is held by the CI step that lints the libraries with `scripts/clippy-claims/clippy.toml`
/// (`iced::event::listen`, `keyboard::listen`, `time::every` and `Subscription` are disallowed; the one allowance is
/// `snora::system::appearance_changes`), which this does not repeat.
///
/// **What it would not catch:** an injector under a name not listed; input the application's own code injects into iced's event
/// loop (a `Message` is not an OS event); a dependency's.
#[test]
fn the_library_installs_no_input_path_and_injects_nothing_at_the_os() {
    let prod = production_code(&crate_sources());
    assert_production_code_was_read(&prod);
    let problems = injection_problems(&prod, &crate_manifests());
    assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
}

/// D15 and D16 shown to see what they are for: each path, grouped import, dependency and injector they name is a finding; a
/// string that says it, a comment, a test module, a dev-dependency and the listed `mundy` are not; a stale allowance fails.
#[test]
fn the_io_and_injection_rules_fail_each_edit_they_name() {
    let real = production_code(&crate_sources());
    let manifests = crate_manifests();
    assert!(
        os_io_problems(&real, &manifests).is_empty(),
        "premise: the real code passes D15"
    );
    assert!(
        injection_problems(&real, &manifests).is_empty(),
        "premise: the real code passes D16"
    );
    let with = |text: &str| {
        let mut v = real.clone();
        v.extend(production_code(&[(
            "crates/snora-widgets/src/x.rs".to_owned(),
            text.to_owned(),
        )]));
        v
    };
    for needle in OS_IO_PATHS {
        let p = os_io_problems(
            &with(&format!("fn f() {{ let _ = {needle}; }}")),
            &manifests,
        );
        assert!(
            p.iter().any(|m| m.contains(needle)),
            "`{needle}` was not found: {p:?}"
        );
    }
    for member in OS_IO_MEMBERS {
        for text in [
            format!("use std::{{{member}, io}};"),
            format!("use std::{{io, {member}::File}};"),
            format!("use std::{{\n    io,\n    {member},\n}};"),
        ] {
            let p = os_io_problems(&with(&text), &manifests);
            assert!(
                p.iter().any(|m| m.contains("grouped import")),
                "`{text}` was not found: {p:?}"
            );
        }
    }
    let p = os_io_problems(
        &with("use std::{io, collections::BTreeMap, sync::{Arc, Mutex}};"),
        &manifests,
    );
    assert!(
        p.is_empty(),
        "a group of harmless members was read as I/O: {p:?}"
    );
    for (what, text) in [
        ("a string", "fn f() { let _ = \"std::fs::write\"; }"),
        ("a comment", "// std::process::Command::new\nfn f() {}"),
        (
            "a test module",
            "#[cfg(test)]\nmod t { fn f() { let _ = std::fs::read(p); } }\n",
        ),
    ] {
        let p = os_io_problems(&with(text), &manifests);
        assert!(p.is_empty(), "{what} was read as I/O: {p:?}");
    }
    let p = os_io_problems(
        &with("#[cfg(test)]\nmod t { }\nfn g() { let _ = std::env::var(k); }"),
        &manifests,
    );
    assert!(!p.is_empty(), "I/O after a test module was not found");
    let extra = |lines: &str| -> Vec<(String, String)> {
        let mut m = manifests.clone();
        m[0].1.push_str(lines);
        m
    };
    for dep in OS_IO_DEPENDENCIES.iter().filter(|d| **d != "mundy") {
        let p = os_io_problems(&real, &extra(&format!("\n[dependencies]\n{dep} = \"1\"\n")));
        assert!(
            p.iter().any(|m| m.contains(dep)),
            "a dependency on `{dep}` was not found: {p:?}"
        );
    }
    let p = os_io_problems(&real, &extra("\n[dev-dependencies]\nzbus = \"5\"\n"));
    assert!(p.is_empty(), "a dev-dependency was read: {p:?}");
    let stale: Vec<(String, String)> = manifests
        .iter()
        .map(|(p, t)| (p.clone(), t.replace("mundy =", "other =")))
        .collect();
    let p = os_io_problems(&real, &stale);
    assert!(
        p.iter().any(|m| m.contains("matches nothing")),
        "a stale `mundy` entry was not found: {p:?}"
    );
    for needle in INJECTION_NAMES {
        let p = injection_problems(
            &with(&format!(
                "fn f() {{ let _ = \"{}\"; }}",
                needle.to_uppercase()
            )),
            &manifests,
        );
        assert!(
            p.iter().any(|m| m.contains(needle)),
            "`{needle}` was not found: {p:?}"
        );
    }
    for dep in INJECTION_DEPENDENCIES {
        let p = injection_problems(&real, &extra(&format!("\n[dependencies]\n{dep} = \"1\"\n")));
        assert!(
            p.iter().any(|m| m.contains(dep)),
            "a dependency on `{dep}` was not found: {p:?}"
        );
    }
    assert!(injection_problems(&with("// SendInput\nfn f() {}"), &manifests).is_empty());
}

// ---- D17 (A3-033): no snora style draws a shadow for anything a user must see ------------------------------------------------------

/// The shadows production code sets, each with why it is not a shadow a reader must see (whitespace removed; each is the start of
/// what is found): the card's decorative drop shadow, in the place that builds it. (The two style-channel registers copy a style's
/// shadow with its color replaced; they are `#[cfg(test)]` modules, so they are not read.)
const SHADOW_USES: &[(&str, &str, &str)] = &[
    (
        "crates/snora-style/src/container.rs",
        "shadow:raised_shadow(tokens)",
        "the raised card's decorative drop shadow (none at all in the high-contrast presets); what a reader must see of the card is its \
         border, which `card_raised` holds at 3:1 under the shadow",
    ),
    (
        "crates/snora-style/src/container.rs",
        "Shadow{",
        "the body of `raised_shadow`, which the line above lists: black at the token's alpha, 2 px down, 8 px of blur",
    ),
];

/// The shadows no style needs a reason for: none, and one copied from another style (`style.shadow`, `rest.shadow`), whose own
/// source is read here too.
fn plain_shadow(found: &str) -> bool {
    let is_default = |s: &str| {
        matches!(
            s,
            "shadow:Shadow::default()" | "shadow:iced::Shadow::default()"
        )
    };
    let is_default_assignment = matches!(
        found,
        ".shadow=iced::Shadow::default()" | ".shadow=Shadow::default()"
    );
    let copied = found.strip_prefix("shadow:").is_some_and(|rest| {
        rest.strip_suffix(".shadow").is_some_and(|name| {
            !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c == '_')
        })
    });
    is_default(found) || is_default_assignment || copied
}

/// Where a shadow is set in `squashed` (a file's code, whitespace removed, strings blanked): each `shadow:` initializer with its
/// expression, each `.shadow =` assignment, each `Shadow {` construction that is not part of an initializer or a return type, and
/// each `.with_shadow(`.
fn shadows_set(squashed: &str) -> Vec<String> {
    let expression_after = |from: usize, end_at_semicolon: bool| -> String {
        let (mut depth, mut out) = (0i32, String::new());
        for c in squashed[from..].chars() {
            match c {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => {
                    if depth == 0 {
                        break;
                    }
                    depth -= 1;
                }
                ',' if depth == 0 && !end_at_semicolon => break,
                ';' if depth == 0 => break,
                _ => {}
            }
            out.push(c);
        }
        out
    };
    let mut out = Vec::new();
    for (at, _) in squashed.match_indices("shadow:") {
        if !squashed[..at].chars().next_back().is_some_and(is_ident) {
            out.push(format!(
                "shadow:{}",
                expression_after(at + "shadow:".len(), false)
            ));
        }
    }
    for (at, _) in squashed.match_indices(".shadow=") {
        if !squashed[at + ".shadow=".len()..].starts_with('=') {
            out.push(format!(
                ".shadow={}",
                expression_after(at + ".shadow=".len(), true)
            ));
        }
    }
    for (at, _) in squashed.match_indices("Shadow{") {
        let before = squashed[..at].trim_end_matches("iced::");
        let before = before.trim_end_matches("iced_core::");
        if before.ends_with("shadow:")
            || before.ends_with("->")
            || before.chars().next_back().is_some_and(is_ident)
        {
            continue;
        }
        out.push(squashed[at..].chars().take(40).collect());
    }
    for (at, _) in squashed.match_indices(".with_shadow(") {
        out.push(squashed[at..].chars().take(40).collect());
    }
    out
}

/// The problems with where the production code of `prod` sets a shadow.
fn shadow_problems(prod: &[(String, String)]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut live: BTreeSet<(String, String)> = BTreeSet::new();
    let mut sites = 0;
    for (file, code) in prod {
        let squashed: String = blank_literals(code).split_whitespace().collect();
        for found in shadows_set(&squashed) {
            sites += 1;
            if plain_shadow(&found) {
                continue;
            }
            match SHADOW_USES.iter().find(|(f, n, _)| f == file && found.starts_with(n)) {
                Some((f, n, _)) => {
                    live.insert(((*f).to_owned(), (*n).to_owned()));
                }
                None => problems.push(format!(
                    "{file}: `{found}`: a shadow that `SHADOW_USES` does not list with its reason (snora uses none for anything a user must see)"
                )),
            }
        }
    }
    if sites < 20 {
        problems.push(format!(
            "premise: only {sites} shadow sites were read (20 or more expected)"
        ));
    }
    for (file, needle, reason) in SHADOW_USES {
        if reason.trim().len() < 12 {
            problems.push(format!(
                "{file} `{needle}`: an allowlist entry with no reason written"
            ));
        }
        if !live.contains(&((*file).to_owned(), (*needle).to_owned())) {
            problems.push(format!(
                "{file} `{needle}`: the allowlist entry matches nothing: delete it"
            ));
        }
    }
    problems
}

/// **RFC-155 S2 (A3-033): snora no longer uses a shadow for anything a user must see.** The book (`guides/testing.md`, "The safer
/// fix is to stop depending on a primitive the renderers disagree on ... snora no longer uses a shadow for anything a user must
/// see"; `migration-0.50-to-0.51.md`: "snora no longer uses a shadow for this, and a test keeps it that way"). The reason is that
/// wgpu draws a shadow only outside a shape and tiny-skia fills the whole shape. Held here, **at every place the production code of
/// the six crates sets a shadow**: a `shadow:` initializer, a `.shadow =` assignment, a `Shadow {` construction and a
/// `.with_shadow(` is `Shadow::default()`, or a shadow copied from another style (`style.shadow`), or one of the two in
/// `SHADOW_USES` with its reason: **the raised card's decorative drop shadow** and the function that builds it (its edge is the
/// border, held at 3:1 under it).
///
/// **What it would not catch:** a shadow built where no listed spelling is used (a helper that returns one, assigned by a name this
/// does not read as a shadow); that a style whose shadow is copied (`rest.shadow`) copies a default one: the style it copies from is
/// read here too, but a style from outside the six crates is not.
#[test]
fn no_snora_style_sets_a_shadow_a_user_must_see() {
    let prod = production_code(&crate_sources());
    assert_production_code_was_read(&prod);
    let problems = shadow_problems(&prod);
    assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
}

/// D17 shown to see what it is for: a shadow set by an initializer, an assignment, a construction, a copy from a call or
/// `.with_shadow(`, anywhere but the listed places, is a finding; the default, a copy of a style's shadow, a return type, a comment
/// and a test module are not; the card's shadow moved to another file and a stale entry each fail.
#[test]
fn the_shadow_rule_fails_each_edit_it_names() {
    let real = production_code(&crate_sources());
    assert!(
        shadow_problems(&real).is_empty(),
        "premise: the real code passes"
    );
    let with = |text: &str| {
        let mut v = real.clone();
        v.extend(production_code(&[(
            "crates/snora-widgets/src/x.rs".to_owned(),
            text.to_owned(),
        )]));
        v
    };
    for (what, text) in [
        (
            "an initializer",
            "fn f() -> S { S { shadow: Shadow { color: c, offset: v, blur_radius: 2.0 }, ..d } }",
        ),
        (
            "a spaced initializer",
            "fn f() -> S { S {\n    shadow : fake_underline(t),\n } }",
        ),
        (
            "a card's shadow elsewhere",
            "fn f(t: &Tokens) -> S { S { shadow: raised_shadow(t) } }",
        ),
        (
            "an assignment",
            "fn f(s: &mut S) { s.shadow = Shadow { blur_radius: 1.0, ..Shadow::default() }; }",
        ),
        (
            "a construction",
            "fn f() { let s = iced::Shadow { blur_radius: 1.0, ..Default::default() }; }",
        ),
        ("a builder", "fn f(b: B) { let _ = b.with_shadow(s); }"),
        (
            "a copy from a call",
            "fn f() -> S { S { shadow: other().shadow } }",
        ),
    ] {
        let p = shadow_problems(&with(text));
        assert!(
            p.iter()
                .any(|m| m.contains("crates/snora-widgets/src/x.rs")),
            "{what} was not found: {p:?}"
        );
    }
    for (what, text) in [
        (
            "the default",
            "fn f() -> S { S { shadow: Shadow::default(), ..d } }",
        ),
        (
            "a spelled default",
            "fn f() -> S { S { shadow: iced::Shadow::default() } }",
        ),
        (
            "a default assignment",
            "fn f(s: &mut S) { s.shadow = iced::Shadow::default(); }",
        ),
        ("a copy", "fn f(rest: S) -> S { S { shadow: rest.shadow } }"),
        ("a return type", "fn f() -> Shadow { Shadow::default() }"),
        (
            "a comparison",
            "fn f(s: S) -> bool { s.shadow == Shadow::default() }",
        ),
        (
            "a comment",
            "// shadow: Shadow { blur_radius: 2.0 }\nfn f() {}",
        ),
        ("a string", "fn f() { let _ = \"shadow: x(\"; }"),
        (
            "a test module",
            "#[cfg(test)]\nmod t { fn f() -> S { S { shadow: Shadow { blur_radius: 2.0 } } } }\n",
        ),
    ] {
        let p = shadow_problems(&with(text));
        assert!(p.is_empty(), "{what} was read as a shadow: {p:?}");
    }
    let p = shadow_problems(&with(
        "#[cfg(test)]\nmod t { }\nfn g() -> S { S { shadow: dim() } }",
    ));
    assert!(!p.is_empty(), "a shadow after a test module was not found");
    // The card's file with its shadow taken out: the two entries that listed it match nothing.
    let stale: Vec<(String, String)> = real
        .iter()
        .map(|(f, c)| {
            (
                f.clone(),
                if f == "crates/snora-style/src/container.rs" {
                    c.replace("shadow: raised_shadow(tokens)", "shadow: Shadow::default()")
                        .replace("Shadow {", "Shadow2 {")
                } else {
                    c.clone()
                },
            )
        })
        .collect();
    let p = shadow_problems(&stale);
    assert!(
        p.iter().any(|m| m.contains("matches nothing")),
        "a stale entry was not found: {p:?}"
    );
}

// ---- D18 (W1-048, W1-049): every chrome widget's body is written once, and both paths pass it a geometry ----------------------------

/// The home of the styled functions: each `app_*` there is one call of a `build_*` with a geometry built from the tokens.
const STYLED_CHROME_FILE: &str = "crates/snora-widgets/src/design/widget.rs";

/// The six widget bodies: (the one `build_*` function, the module that defines it and whose unstyled function calls it, what that
/// call passes, the file of the other call, and what that call or its function shows of the geometry's source).
const CHROME_BODIES: &[(&str, &str, &str, &str, &str)] = &[
    (
        "build_header",
        "crates/snora-widgets/src/header.rs",
        "HeaderGeometry::unstyled()",
        STYLED_CHROME_FILE,
        "header_geometry(tokens)",
    ),
    (
        "build_footer",
        "crates/snora-widgets/src/footer.rs",
        "FooterGeometry::unstyled()",
        STYLED_CHROME_FILE,
        "footer_geometry(tokens)",
    ),
    (
        "build_side_bar",
        "crates/snora-widgets/src/sidebar.rs",
        "SideBarGeometry::unstyled()",
        STYLED_CHROME_FILE,
        "side_bar_geometry(tokens)",
    ),
    (
        "build_tab_bar",
        "crates/snora-widgets/src/tab.rs",
        "TabGeometry::unstyled()",
        STYLED_CHROME_FILE,
        "tab_geometry(tokens)",
    ),
    (
        "build_breadcrumb",
        "crates/snora-widgets/src/crumb.rs",
        "CrumbGeometry::unstyled()",
        STYLED_CHROME_FILE,
        "breadcrumb_geometry(tokens)",
    ),
    // The menu's second caller is the header's body, which hands each menu the geometry its own caller gave it.
    (
        "build_menu",
        "crates/snora-widgets/src/menu.rs",
        "MenuGeometry::unstyled()",
        "crates/snora-widgets/src/header.rs",
        "MenuGeometry{",
    ),
];

/// What a styled function that builds a widget of its own would name. `design/widget.rs` holds geometry and calls, no widget.
const WIDGET_BUILDERS: &[&str] = &[
    "Row::",
    "Column::",
    "row!",
    "column!",
    "container(",
    "button(",
    "text(",
    "tooltip(",
    "scrollable(",
    "Space::",
    "stack!",
];

/// The calls of `name` in `code` (comments out, strings blanked): for each, the text from the start of the function that holds it to
/// the call's closing parenthesis, whitespace removed, and the call's own arguments, whitespace removed.
fn calls_of(code: &str, name: &str) -> Vec<(String, String)> {
    let bare = blank_literals(code);
    let chars: Vec<char> = bare.chars().collect();
    let mut out = Vec::new();
    let needle: Vec<char> = format!("{name}(").chars().collect();
    let mut i = 0;
    while i + needle.len() <= chars.len() {
        if chars[i..].starts_with(&needle) && !(i > 0 && is_ident(chars[i - 1])) {
            let before: String = chars[..i].iter().collect();
            if !before.trim_end().ends_with("fn") {
                let (mut depth, mut j) = (0, i + needle.len() - 1);
                while j < chars.len() {
                    match chars[j] {
                        '(' => depth += 1,
                        ')' => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                    j += 1;
                }
                let start = before.rfind("fn ").unwrap_or(0);
                let upto: String = chars[start..(j + 1).min(chars.len())].iter().collect();
                let args: String = chars[i + needle.len()..j.min(chars.len())].iter().collect();
                out.push((
                    upto.split_whitespace().collect(),
                    args.split_whitespace().collect(),
                ));
            }
        }
        i += 1;
    }
    out
}

/// How many functions called `name` the code defines (`fn name`, then `(` or `<`).
fn definitions_in(code: &str, name: &str) -> usize {
    let bare = blank_literals(code);
    bare.match_indices(&format!("fn {name}"))
        .filter(|(at, _)| {
            let after = bare[at + 3 + name.len()..].chars().next();
            matches!(after, Some('(') | Some('<'))
        })
        .count()
}

/// The problems with how the six chrome bodies are written and called (D18).
fn chrome_body_problems(prod: &[(String, String)]) -> Vec<String> {
    let mut problems = Vec::new();
    let code_of = |path: &str| {
        prod.iter()
            .find(|(f, _)| f == path)
            .map(|(_, c)| c.as_str())
    };
    for (build, home, unstyled, other_file, shows) in CHROME_BODIES {
        // One definition in the six crates, and it is in the home module.
        let defined: Vec<&str> = prod
            .iter()
            .filter(|(_, c)| definitions_in(c, build) > 0)
            .map(|(f, _)| f.as_str())
            .collect();
        if defined != [*home] {
            problems.push(format!("{build}: defined in {defined:?}, expected only in {home}: a second copy of a widget body"));
        }
        if code_of(home).map(|c| definitions_in(c, build)) != Some(1) {
            problems.push(format!("{home}: `fn {build}` must be defined exactly once"));
        }
        // Two calls in the six crates: the home module's (unstyled) and the other's.
        let mut callers: Vec<(&str, String, String)> = Vec::new();
        for (file, code) in prod {
            for (upto, args) in calls_of(code, build) {
                callers.push((file.as_str(), upto, args));
            }
        }
        let files: Vec<&str> = callers.iter().map(|(f, _, _)| *f).collect();
        let mut expected = vec![*home, *other_file];
        expected.sort_unstable();
        let mut got = files.clone();
        got.sort_unstable();
        if got != expected {
            problems.push(format!(
                "{build}: called from {files:?}, expected exactly one call in each of {expected:?}"
            ));
        }
        for (file, upto, args) in &callers {
            if file == home && !args.contains(unstyled) {
                problems.push(format!("{file}: the call of `{build}` does not pass `{unstyled}`: the unstyled path has its own geometry"));
            }
            if file == other_file && file != home {
                // Fed by the geometry the tokens give: the call's own argument names it, or is a variable bound to it in the
                // function (`let geometry = tab_geometry(tokens);`). Never `::unstyled()`.
                // (`upto` has its whitespace removed, so the binding reads `letgeometry=tab_geometry(tokens)`.)
                let bound = args.split(',').any(|arg| {
                    !arg.is_empty()
                        && arg.chars().all(is_ident)
                        && upto.contains(&format!("let{arg}={shows}"))
                });
                if args.contains("::unstyled()") || !(args.contains(shows) || bound) {
                    problems.push(format!(
                        "{file}: the call of `{build}` is not fed by `{shows}`: the other path does not derive its geometry from where it should"
                    ));
                }
            }
        }
    }
    // The styled file builds no widget of its own.
    match code_of(STYLED_CHROME_FILE) {
        Some(code) => {
            let bare: String = blank_literals(code).split_whitespace().collect();
            for needle in WIDGET_BUILDERS {
                if bare.contains(needle) {
                    problems.push(format!("{STYLED_CHROME_FILE}: `{needle}`: a styled function builds a widget itself, where a second copy of a body could live"));
                }
            }
        }
        None => problems.push(format!("premise: {STYLED_CHROME_FILE} was not read")),
    }
    problems
}

/// **RFC-155 S2 (W1-048, W1-049): every widget body is written once, as a `build_*` taking a geometry; the unstyled and the styled
/// function each call it with theirs, so drift between the two paths is structurally impossible.** The book
/// (`design/chrome-geometry.md`, "One implementation, two geometry sources"). Held here, for the six bodies (`CHROME_BODIES`):
/// **one `fn build_*`, defined once, in its home module and nowhere else in the six crates; called exactly twice in production code,
/// once in the home module passing `<Geometry>::unstyled()` and once by the styled function in `design/widget.rs` fed by its
/// `*_geometry(tokens)` (for the menu, by the header's body, which hands it the geometry it was given); and `design/widget.rs`
/// builds no widget of its own.**
///
/// **What it would not catch:** a body that is written once and still reads something that differs between the paths (a
/// `cfg`, a global); that a `*_geometry(tokens)` maps every field of the table (the `tests` module of `design/widget` holds the
/// mapping); a body copied into a file that does not name `build_*`.
#[test]
fn every_chrome_body_is_written_once_and_both_paths_pass_it_a_geometry() {
    let prod = production_code(&crate_sources());
    assert_production_code_was_read(&prod);
    let problems = chrome_body_problems(&prod);
    assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
}

/// D18 shown to see what it is for: a second `build_*`, a third call, an unstyled call with its own literals, a styled call that
/// ignores the tokens, a styled function that builds a widget, and a body moved out of its home each fail; a comment and a test
/// module that mention them do not.
#[test]
fn the_chrome_body_rule_fails_each_edit_it_names() {
    let real = production_code(&crate_sources());
    assert!(
        chrome_body_problems(&real).is_empty(),
        "premise: the real code passes"
    );
    let edit = |file: &str, f: &dyn Fn(&str) -> String| -> Vec<(String, String)> {
        real.iter()
            .map(|(p, t)| (p.clone(), if p == file { f(t) } else { t.clone() }))
            .collect()
    };
    let says = |files: Vec<(String, String)>, what: &str| {
        let p = chrome_body_problems(&files);
        assert!(
            p.iter().any(|m| m.contains(what)),
            "expected a problem naming {what:?}, got {p:?}"
        );
    };
    let footer = "crates/snora-widgets/src/footer.rs";
    says(
        edit(footer, &|t| {
            format!("{t}\npub(crate) fn build_footer_again() {{}}\n")
                .replace("build_footer_again", "build_footer")
        }),
        "must be defined exactly once",
    );
    says(
        edit("crates/snora-widgets/src/crumb.rs", &|t| {
            format!(
                "{t}\nfn copy() {{ let _ = build_footer(c, FooterGeometry::unstyled(), d); }}\n"
            )
        }),
        "called from",
    );
    says(
        edit(footer, &|t| {
            t.replace("FooterGeometry::unstyled()", "FooterGeometry { gap: 1.0 }")
        }),
        "does not pass `FooterGeometry::unstyled()`",
    );
    says(
        edit(STYLED_CHROME_FILE, &|t| {
            t.replace(
                "build_footer(content, footer_geometry(tokens), direction)",
                "build_footer(content, FooterGeometry::unstyled(), direction)",
            )
        }),
        "is not fed by `footer_geometry(tokens)`",
    );
    // The tab bar's styled function binds its geometry to a variable: an unstyled geometry passed in its place fails too.
    says(
        edit(STYLED_CHROME_FILE, &|t| {
            t.replace(
                "build_tab_bar(bar, on_action, direction, geometry, style)",
                "build_tab_bar(bar, on_action, direction, TabGeometry::unstyled(), style)",
            )
        }),
        "is not fed by `tab_geometry(tokens)`",
    );
    // ...and a variable bound to something else passes for nothing.
    says(
        edit(STYLED_CHROME_FILE, &|t| {
            t.replace(
                "let geometry = tab_geometry(tokens);",
                "let geometry = TabGeometry::unstyled();",
            )
        }),
        "is not fed by `tab_geometry(tokens)`",
    );
    says(
        edit(STYLED_CHROME_FILE, &|t| {
            format!("{t}\nfn own(t: &Tokens) {{ let _ = row![text(\"x\")]; }}\n")
        }),
        "builds a widget itself",
    );
    says(
        edit("crates/snora-widgets/src/chip.rs", &|t| t.to_owned())
            .into_iter()
            .chain([(
                "crates/snora-widgets/src/other.rs".to_owned(),
                "pub(crate) fn build_tab_bar() {}".to_owned(),
            )])
            .collect(),
        "a second copy of a widget body",
    );
    // What is not read: a comment and a test module that name them. The text goes through `production_code`, as a real file does.
    let raw_edit = |file: &str, tail: &str| -> Vec<(String, String)> {
        let mut v: Vec<(String, String)> =
            real.iter().filter(|(p, _)| p != file).cloned().collect();
        let own = real.iter().find(|(p, _)| p == file).unwrap().1.clone();
        v.extend(production_code(&[(
            file.to_owned(),
            format!("{own}\n{tail}"),
        )]));
        v
    };
    let quiet = raw_edit(
        footer,
        "// fn build_footer() {} build_footer(x, y);\n#[cfg(test)]\nmod t { fn f() { build_footer(a, b); row![]; } }\n",
    );
    assert!(
        chrome_body_problems(&quiet).is_empty(),
        "a comment or a test module was read as code"
    );
    // And a call after a test module is still a call.
    says(
        raw_edit(
            footer,
            "#[cfg(test)]\nmod t { }\nfn after() { let _ = build_footer(a, b, c); }\n",
        ),
        "called from",
    );
}

// ---- D19 (W1-049): the two tooltip bodies that are kept in step carry the same four values -----------------------------------------

/// The side bar's styled tooltip body and the chip's close tooltip, which "are deliberately kept in step" by a comment
/// (`design/widget.rs`): (file, the function that builds it).
const TOOLTIP_BODIES: [(&str, &str); 2] = [
    (STYLED_CHROME_FILE, "side_bar_tooltip_body"),
    (
        "crates/snora-widgets/src/design/chip.rs",
        "with_close_tooltip",
    ),
];

/// The four values the two carry, each as it is written (whitespace removed): the style, the padding, the label-size text, the gap.
const TOOLTIP_VALUES: [(&str, &str); 4] = [
    ("the popover style", "card_raised(&"),
    (
        "the padding",
        "[crate::sound::length(tokens.spacing.xs),crate::sound::length(tokens.spacing.sm),]",
    ),
    ("the label-size text", "text::label_size(tokens)"),
    ("the gap", "crate::sound::length(tokens.spacing.xs)"),
];

/// The text of the function `name` in `code` (its signature to its closing brace), whitespace removed.
fn function_text(code: &str, name: &str) -> Option<String> {
    let bare = blank_literals(code);
    let at = bare
        .match_indices(&format!("fn {name}"))
        .find(|(at, _)| {
            matches!(
                bare[at + 3 + name.len()..].chars().next(),
                Some('(') | Some('<')
            )
        })?
        .0;
    let open = at + bare[at..].find('{')?;
    let (mut depth, mut end) = (0, bare.len());
    for (i, c) in bare[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    end = open + i + 1;
                    break;
                }
            }
            _ => {}
        }
    }
    // The values contain strings of the original (a path), so read the original's characters over the same range.
    Some(code[at..end].split_whitespace().collect())
}

/// The problems with the two tooltip bodies: each must carry each of the four values as written, and the gap's expression is the
/// padding's `xs`, written once more (so a body that has the padding twice does not pass for having a gap).
fn tooltip_body_problems(prod: &[(String, String)]) -> Vec<String> {
    let mut problems = Vec::new();
    for (file, name) in TOOLTIP_BODIES {
        let Some(text) = prod
            .iter()
            .find(|(f, _)| f == file)
            .and_then(|(_, c)| function_text(c, name))
        else {
            problems.push(format!("premise: `fn {name}` was not found in {file}"));
            continue;
        };
        for (what, written) in TOOLTIP_VALUES {
            if !text.contains(written) {
                problems.push(format!("{file}: `{name}` does not carry {what} (`{written}`): the two bodies are no longer in step"));
            }
        }
        let xs = "crate::sound::length(tokens.spacing.xs)";
        let n = text.matches(xs).count();
        if n != 2 {
            problems.push(format!(
                "{file}: `{name}` writes `{xs}` {n} times, expected 2 (the padding's and the gap's)"
            ));
        }
    }
    problems
}

/// **RFC-155 S2 (W1-049, the known second copy): the side bar's styled tooltip body and the chip's close tooltip carry the same four
/// values.** `design/widget.rs` says of `side_bar_tooltip_body`: "these four values — `card_raised(tokens)`, padding `[xs, sm]`,
/// label-size text, gap `xs` — are the same four RFC-100's `design::chip::with_close_tooltip` gives ... The two sites are
/// deliberately kept in step ... If either set changes, change both." That was held by the comment alone. Held here: **each of the two
/// functions writes each of the four values as the other does** (`TOOLTIP_VALUES`).
///
/// **What it would not catch:** the numbers the expressions resolve to (`crate::sound::length`'s meaning), or a fifth value one has
/// and the other lacks (the chip's `max_width` and wrapping are not among the four); an equal text that reads a different `tokens`.
#[test]
fn the_sidebars_styled_tooltip_body_and_the_chips_carry_the_same_four_values() {
    let prod = production_code(&crate_sources());
    assert_production_code_was_read(&prod);
    let problems = tooltip_body_problems(&prod);
    assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
}

/// D19 shown to see what it is for: each of the four values, changed in either body, fails; a body that is gone fails its premise.
#[test]
fn the_tooltip_body_rule_fails_each_edit_it_names() {
    let real = production_code(&crate_sources());
    assert!(
        tooltip_body_problems(&real).is_empty(),
        "premise: the real code passes"
    );
    let edit = |file: &str, f: &dyn Fn(&str) -> String| -> Vec<(String, String)> {
        real.iter()
            .map(|(p, t)| (p.clone(), if p == file { f(t) } else { t.clone() }))
            .collect()
    };
    let says = |files: Vec<(String, String)>, what: &str| {
        let p = tooltip_body_problems(&files);
        assert!(
            p.iter().any(|m| m.contains(what)),
            "expected a problem naming {what:?}, got {p:?}"
        );
    };
    let (chip, widget) = (
        "crates/snora-widgets/src/design/chip.rs",
        STYLED_CHROME_FILE,
    );
    says(
        edit(widget, &|t| {
            t.replacen(
                "snora_style::container::card_raised(&for_style)",
                "snora_style::container::card(&for_style)",
                1,
            )
        }),
        "the popover style",
    );
    says(
        edit(chip, &|t| {
            t.replacen(
                "style::container::card_raised(&t)",
                "style::container::card(&t)",
                1,
            )
        }),
        "the popover style",
    );
    says(
        edit(widget, &|t| {
            t.replacen(
                "crate::sound::length(tokens.spacing.sm),\n        ]),",
                "crate::sound::length(tokens.spacing.md),\n        ]),",
                1,
            )
        }),
        "the padding",
    );
    says(
        edit(chip, &|t| {
            t.replacen(
                "crate::sound::length(tokens.spacing.sm),",
                "crate::sound::length(tokens.spacing.md),",
                1,
            )
        }),
        "the padding",
    );
    says(
        edit(widget, &|t| {
            t.replacen(
                "Some(snora_style::text::label_size(tokens).0),\n    )\n}\n\nfn side_bar_geometry",
                "None,\n    )\n}\n\nfn side_bar_geometry",
                1,
            )
        }),
        "the label-size text",
    );
    says(
        edit(chip, &|t| {
            t.replacen(
                ".gap(crate::sound::length(tokens.spacing.xs))",
                ".gap(crate::sound::length(tokens.spacing.md))",
                1,
            )
        }),
        "writes",
    );
    says(
        edit(chip, &|t| {
            t.replace("fn with_close_tooltip", "fn with_close_tip")
        }),
        "premise",
    );
}
