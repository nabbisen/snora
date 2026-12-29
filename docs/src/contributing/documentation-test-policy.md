# Documentation policy

How the book is written, how its code is kept true, and what a release owes the reader when something changes.

## What a page says

- **The book describes the current release.** A page about `main` says so.
- **A page states what is true now.** It does not say what it used to say, who found the error, which RFC ruled, or in which release a
  thing arrived, unless the reader must act on it. The place for those is the CHANGELOG, the migration guide, the RFC and git.
- **A withdrawn claim goes into the migration guide's re-check section,** with what to check, and not into a note on the page.
- **One page, one subject; one fact, one place.** A second page links to it. A copied list or number drifts.
- **A page for application developers names no process:** no audit, no unit, no owner's ruling, no team.
- **A "## Record" section** holds history that a maintainer still needs. It is at the end, and only on contributor pages and the two
  budget pages.
- **Released text is frozen:** a released CHANGELOG section and the guide of a released minor change only to repair a broken link or
  a plain defect.
- **A page that moves leaves its address behind:** add the old one to `[output.html.redirect]` in `docs/book.toml`, a renamed heading
  included.

## Code fence classifications

Every Rust code block in `docs/src` uses one of four fences:

| Fence | Meaning | When to use |
|---|---|---|
| `rust,ignore` | Not compiled by mdBook. **It is compiled elsewhere, or marked:** outside the migration guides, every such fence is an `\{{#include}}` of compiled code in `examples/book_snippets`, or carries `<!-- not compiled: <reason> -->`; see [Book snippets](#book-snippets-compiled-or-marked-with-the-reason) | Anything importing `snora`, which is nearly everything |
| `rust,no_run` | Compiles, does not execute | A **self-contained** snippet with no `snora` import — e.g. pure `std`/`iced`-only code |
| `rust` (plain) | **Prohibited in prose docs** | Only used in crate doctests (`///`/`//!` comments in `src/`), where crate context is available |
| `bash` / `toml` / `text` | Non-Rust code | Shell commands, config, plain diagrams |

### Rule: no bare `rust` fence in `docs/src`

Bare ` ```rust ` blocks in mdBook prose are sent to `rustc` during
`mdbook test`. Because most prose snippets are partial or require
a full `iced::Application` context, they fail unless tagged. The
rule is simple: **tag every Rust fence in `docs/src` at write time**.

The CI `docs` job runs `mdbook test docs` and enforces this.

## Book snippets: compiled, or marked with the reason

**Every Rust snippet in `docs/src` outside the migration guides is either compiled or marked with
the reason it is not.** `scripts/check-book-snippets.py` enforces it in CI's Docs job, beside
`mdbook test`.

### Why the fence tag is still `rust,ignore`

`mdbook test` has no library path to `snora` (`docs/book.toml` has no `[rust]` section), so no fence
that imports `snora` can compile *inside mdBook*. The tag says only that mdBook does not compile the
fence. **It does not mean nothing does:** something else compiles nearly every one.

### Compiled: `examples/book_snippets` and `\{{#include}}` 

1. The code lives in `examples/book_snippets`, a `publish = false` workspace member that the
   workspace build compiles (and `cargo test -p snora-book-snippets` runs, for the snippets that are
   tests). It sits between mdBook anchors, `// ANCHOR: name` and `// ANCHOR_END: name`.
2. The page pulls the anchored region in with `\{{#include}}`, naming the path and the anchor.
3. **What a fragment takes for granted goes outside the anchor:** an application's `Message`, its
   state, `self`, a `direction`. It is in `scaffold.rs` for the design pages, and in each guide's own
   module for the guides. The page shows only what it showed.
4. **Anchors sit at column 0, with `#[rustfmt::skip]` on the wrapper,** because mdBook keeps the
   indentation of an included region.
5. **Type listings** (a page that shows `pub enum LayoutDirection { … }`) are kept as the page shows
   them. An exhaustive `match` or a struct pattern converts the listing to and from the real type,
   so a variant or field the real type gains, loses or retypes fails the build.
6. **Signatures** become calls with every argument named, so a changed signature is a compile error.
   A copied signature is not kept.
7. **Clippy runs on `book_snippets` like any crate.** A lint a page's text needs is allowed by name,
   on the narrowest item, with `#[expect(…, reason = "…")]`. A `correctness` or `suspicious` lint is
   never allowed: if a page trips one, the page is wrong.

### Marked: `<!-- not compiled: <reason> -->`

On the line directly before the fence, an HTML comment with a reason a reader can check:
- pseudo-code;
- a sketch of a type snora does not have;
- a fragment that spans several functions of an application;
- private engine arithmetic;
- or similar.

**"Illustrative" is not a reason,** and the check rejects it, as it rejects an empty marker and a
marker above no snippet. 0.64's eight signature changes left ten "illustrative" pages wrong with no
test failing. That is why the rule changed.

### Out of scope: the migration guides

Snippets under `guides/migration-*.md` show the APIs of their time on purpose. Compiling them against
today's would make them false, so they are neither compiled nor marked.

### Counts

`scripts/check-book-snippets.py` prints the counts on every run of the Docs job. **A change to the API that a compiled snippet
calls fails the workspace buildcalls fails the workspace build.**

## Crate doctests

Crate-level doctests (`///`/`//!` comments in `src/`) are tested by
`cargo test -p <crate> --doc` (or `cargo test --workspace --all-features`
for all six crates at once). Unlike the `docs/src` prose fences above,
these run inside the crate's own compilation context, so a bare
` ```rust ` fence compiles **and executes**.

**Needing `iced` as a dependency does not imply needing a renderer at
runtime.** Constructing a style or a widget *value* is a pure function
call; only running an `iced::application` needs an event loop.

### The three-rung ladder

Every crate doctest fence is placed at the **highest rung it can reach**:

| Rung | Fence | Behaviour | Use when |
|---|---|---|---|
| Full run | bare ` ```rust ` | compiles **and executes** | the snippet asserts something (e.g. `assert_eq!`) |
| `no_run` | ` ```rust,no_run ` | compiles, does not execute | complete and compilable, but only demonstrates API shape |
| `ignore` | ` ```rust,ignore ` | **not compiled at all** | genuinely cannot compile — partial fragments, undefined types, event loops |

`ignore` is the weakest rung and buys nothing: an ignored fence is not a
test, it is a comment that looks like one, and it silently rots as the API
moves. `no_run` is the important middle rung — it costs no runtime and
still catches API drift.

**Every fence left at `ignore` must carry a one-line reason directly above
the fence**, stating what specifically prevents it from compiling (a
partial fragment, an undefined type standing in for the reader's own
application, a real event loop with no headless mode).

### Current counts

From `cargo test -p <crate> --doc`, run once for each crate, with `--all-features` for all but `snora-core` and `snora-design`: the
sum of the crate's doc-test summary lines. Do not read them off CI's log by position: its `Doc-tests` headers and its result lines
are two streams.

| Crate | Full run + `no_run` | `ignore` |
|---|---|---|
| `snora-core` | 27 | 0 |
| `snora-design` | 16 | 0 |
| `snora-style` | 7 | 1 |
| `snora-interaction` | 1 | 0 |
| `snora-widgets` | 15 | 0 |
| `snora` | 21 | 1 |
| **Total** | **87** | **2** |

Update the table when a doc-test is added, removed, promoted or newly ignored.

## Auditing the book's claims

The fences and doctests above check that the book's **code** compiles. A claims audit checks that what the book
**says** is held by a test. snora ran one for keyboard and overlays (0.62), for visual guarantees (0.63), for the
adopter pages (0.67) and for the public rustdoc (0.69), each by this method. Their registers are dated records, kept
in git history; the 0.62 one is [here](https://github.com/nabbisen/snora/tree/7980a941ba03d9b36847a36084baaf56a5a74d79/rfcs/handoffs/audit-0-62-keyboard-and-overlay-claims).

**A claim is a sentence a reader could act on that says what snora does:** a behaviour, a guarantee, a rule or a
limit. *"Escape publishes the overlay's escape message if one is set"*, *"a disabled control is not a focus target"*,
*"the ring clears 3:1 in every preset"* and *"snora installs no subscription"* are claims. One sentence can hold
several; split them.

**Each claim gets one verdict:**

| Verdict | Meaning | What the register gives |
|---|---|---|
| **Guarded** | a test exists whose assertion is this claim, and it would fail if the claim were false | the test's file and name; for about one claim in five, shown failing by a planted breakage (named backups and `sha256sum -c`, never `git checkout`) |
| **Guarded in part** | a test covers some of it: one renderer, one path, one overlay | what is covered, and what is not |
| **Unguarded, true** | no test, and a probe shows it holds | the probe, and a proposed test |
| **Unguarded, false** | no test, and a probe shows it does not hold | reported at once, first in the register. It is a defect: the sentence is fixed or withdrawn, and if teams were told it, a letter says so (RFC-067) |
| **Not testable here** | about iced, a platform, or a real window | why, and what check would settle it |

**A claim held by a test that cannot fail is not guarded.** The pattern, as found in this project:
- an assertion that passes whether or not the behaviour holds;
- a test that reads the frame after an operation that repairs what it checks (RFC-123);
- a second mechanism that produces the same result (RFC-125).

Before trusting a guard, show that it can fail.

## Running docs tests locally

```bash
mdbook test docs
```

Requires mdBook ≥ 0.5. Install with:

```bash
cargo install mdbook --no-default-features --features search --vers "^0.5" --locked
```

## How to add a new doc page

1. Write the page.
2. Choose the right fence tag for every Rust block at write time.
3. **For a Rust snippet, put the code in `examples/book_snippets` and `\{{#include}}` it, or mark it
   `<!-- not compiled: <reason> -->`** ([Book snippets](#book-snippets-compiled-or-marked-with-the-reason)).
4. Run `mdbook test docs` and `python3 scripts/check-book-snippets.py` locally before committing.
5. If the page is direction-sensitive, complete the
   [ABDD checklist](abdd-checklist.md).

## Documentation scope: when something arrives, leaves, or was wrong

**Writing the new page is not the whole job. Finding every page that now says something false is the other half.** A reader meets the
page they have, not the one you added.

| What happened | What is in the change's scope |
|---|---|
| **A capability arrives** | Every default-path page that says it does not exist |
| **A capability, or a path to it, leaves** | Every page that says it is still there: search `docs/`, not only `crates/` |
| **A decision answers a consumer's question** (a stability promise, the real scope of a limit) | A statement on a page consumers read. In `contributing/` alone, it does not reach them |
| **A claim is withdrawn or narrowed** | The page is corrected, and the migration guide says **what to re-check if you relied on it** |

**The fourth is the one no search finds.** The author of the release note answers it: *did this release withdraw, narrow or correct
anything we told consumers? If so, does the guide say what someone who acted on it should do now?* "X is withdrawn" announces a
correction. "If you relied on X, re-check Y" reaches the work that rests on it. It has mattered: when snora withdrew an exemption for
`text_muted` in 0.34.0, one team had cited it in a conformance record, and another had left the role out of its contrast tests at 28 call
sites.

**When you search, read each hit.** A claim can hide across a line break, and an empty result is not by itself a pass.
