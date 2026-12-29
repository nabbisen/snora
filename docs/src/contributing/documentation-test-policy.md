# Documentation policy

This page defines how Snora keeps code blocks in `docs/src` valid as
the vocabulary evolves.

## Code fence classifications

Every Rust code block in `docs/src` uses one of four fences:

| Fence | Meaning | When to use |
|---|---|---|
| `rust,ignore` | Not compiled by mdBook. **Since 0.66 it is compiled elsewhere, or marked:** outside the migration guides, every such fence is an `\{{#include}}` of compiled code in `examples/book_snippets`, or carries `<!-- not compiled: <reason> -->`; see [Book snippets](#book-snippets-compiled-or-marked-with-the-reason-rfc-136-066) | Anything importing `snora`, which is nearly everything |
| `rust,no_run` | Compiles, does not execute | A **self-contained** snippet with no `snora` import — e.g. pure `std`/`iced`-only code — see the caveat below |
| `rust` (plain) | **Prohibited in prose docs** | Only used in crate doctests (`///`/`//!` comments in `src/`), where crate context is available |
| `bash` / `toml` / `text` | Non-Rust code | Shell commands, config, plain diagrams |

### Rule: no bare `rust` fence in `docs/src`

Bare ` ```rust ` blocks in mdBook prose are sent to `rustc` during
`mdbook test`. Because most prose snippets are partial or require
a full `iced::Application` context, they fail unless tagged. The
rule is simple: **tag every Rust fence in `docs/src` at write time**.

The CI `docs` job runs `mdbook test docs` and enforces this.

## Book snippets: compiled, or marked with the reason (RFC-136, 0.66)

**Every Rust snippet in `docs/src` outside the migration guides is either compiled or marked with
the reason it is not.** `scripts/check-book-snippets.py` enforces it in CI's Docs job, beside
`mdbook test`.

### Why the fence tag is still `rust,ignore`

`mdbook test` has no library path to `snora` (`docs/book.toml` has no `[rust]` section), so no fence
that imports `snora` can compile *inside mdBook*. The tag says only that mdBook does not compile the
fence. **It does not mean nothing does:** since 0.66, something else compiles nearly every one.

### Compiled: `examples/book_snippets` and `\{{#include}}` (RFC-069's mechanism)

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

`scripts/check-book-snippets.py` prints the counts on every run of the Docs job (94 compiled and 13 marked, at 0.73). **A change to the API that a compiled snippet
calls fails the workspace build,** and that was shown by planting one (RFC-136, K06).

## Crate doctests

Crate-level doctests (`///`/`//!` comments in `src/`) are tested by
`cargo test -p <crate> --doc` (or `cargo test --workspace --all-features`
for all six crates at once). Unlike the `docs/src` prose fences above,
these run inside the crate's own compilation context, so a bare
` ```rust ` fence compiles **and executes**.

**Needing `iced` as a dependency does not imply needing a renderer at
runtime.** Constructing a style or a widget *value* is a pure function
call; only running an `iced::application` needs an event loop. This
distinction was missed when `snora-style` (RFC-055, 0.32.0) inherited
`snora-widgets`'s "needs a full `iced::Application`" guidance by analogy,
which is how it ended up with all four of its doctests `ignore`d while
`snora-design` — genuinely pure, no `iced` dependency at all — ran 8 of 8.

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
application, a real event loop with no headless mode). "Obvious to
whoever wrote it" is not a reason; it is how fences drift apart from
identical justifications without anyone noticing (RFC-064).

A grep for unexplained `ignore` fences
(`grep -rn '```rust,ignore\|```ignore' crates/ --include="*.rs"`) is
mechanisable and could become a CI gate. **Deferred as of RFC-064**: the
audit and this written rule ship first, so the fence count is known,
small, and stable before a gate is pointed at it.

### Current counts

As of **0.78.0** (`db67097`), from `cargo test -p <crate> --doc` run once for each crate, with `--all-features` for all but
`snora-core` and `snora-design`: the sum of the crate's doc-test summary lines. Against 0.77.0:
`snora-core` ignores one more, an example of `MenuAction`. It could compile, so it does since the commit after the release: 27 and 0 there. Do not read the counts off CI's log by position: its `Doc-tests` headers and its result
lines are two streams, and a header there can stand above another target's result.

| Crate | Full run + `no_run` | `ignore` |
|---|---|---|
| `snora-core` | 26 | 1 |
| `snora-design` | 16 | 0 |
| `snora-style` | 7 | 1 |
| `snora-interaction` | 1 | 0 |
| `snora-widgets` | 15 | 0 |
| `snora` | 21 | 1 |
| **Total** | **86** | **3** |

Tracked in the [release checklist](release-process.md). Do not
accidentally break these by changing vocabulary without updating the
examples in the doc comments.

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
   `<!-- not compiled: <reason> -->`** ([Book snippets](#book-snippets-compiled-or-marked-with-the-reason-rfc-136-066)).
4. Run `mdbook test docs` and `python3 scripts/check-book-snippets.py` locally before committing.
5. If the page is direction-sensitive, complete the
   [ABDD checklist](abdd-checklist.md).

## Documentation scope when a capability arrives, leaves, a standing answer is invisible, or a claim is withdrawn

**When a capability lands, every default-path page that states it is
absent is part of the change scope. When a capability — or a path to
one — is removed, every page that states it still resolves is part of
the change scope, symmetrically. When a governance decision or policy
answers a question a consumer would ask — a stability guarantee, the
true scope of a constraint — recording it only in a contributor
document is the same defect as either of the above. And when a release
withdraws or narrows a claim consumers may have relied on, correcting
it in our own docs is *again* the same defect, in a fourth shape:**
the answer (or the correction) exists, and the consumer who needs it
cannot reach it, or reaches it without knowing what to do about it.
Documenting the change (or the standing answer) in `docs/src/design/`
or a migration guide is necessary and not sufficient: a consumer who
never reads that page, or never reads `contributing/`, is left without
the answer, or worse, with a stale one.

**The fourth case has a distinction the other three do not need:
announcing a correction is not the same as prompting the action a
consumer who relied on the withdrawn claim needs to take (RFC-067).**
snora's 0.34.0 release withdrew two consumer-facing claims and
explained each withdrawal thoroughly — the `text_muted` entry runs to a
paragraph including "That invented exemption is why the role went untested, and it is
withdrawn" (`changelog/0.3x.md`; quoted wrongly here until 2026-11-28). Neither explanation named what a consumer who had **already
acted on the claim** should now do. The same release proves we already
know the difference: its *rendered* change (a border-color repair)
carries "re-check any screenshot tests or visual regression baselines
that include card or dialog borders…"; its *documentary* withdrawal
carries nothing. A withdrawal note must do what the rendered-change
note already does: name the re-check, not only the correction. A page
that states "X is withdrawn" without stating "if you relied on X,
re-check Y" has announced a correction, not retracted the claim from
where it landed. **The re-check statement lands in the migration guide
(RFC-080), not in correspondence.** A letter to a team with a known
stake in the withdrawal may point at the guide in one line, but the
guide is the canonical statement — it is what reaches a team we never
wrote to, and a future adopter jumping through that version who was
never in a position to be written to at all.

This is not hypothetical. Eleven downstream/review reports, across all
four cases, were the same omission:

| Report | Change | Page or record that still carried the old claim |
|---|---|---|
| apimokka (2026-08-04) | focus/AT limitation documented under `contributing/` | consumer-facing docs had no route to it |
| arama (2026-08-15) | dialog card, RFC-039, v0.27.0 (**arrival**) | `guides/overlays.md` still said "positioner, not a styler" with no scope |
| RFC-056 review (2026-08-15) | `snora_widgets::design::{style, theme}` removed (**removal**) | `design/feature-flags.md`, `contributing/api-governance.md`, `contributing/semantic-accessibility.md` still named the removed path — one of them asserting it "keeps resolving" |
| tekstide, RFC-059 (1) (2026-08-17) | the `BLOCKED` focus-ring label over-scoped a constraint (**standing answer, mis-scoped**) | `design/iced-style-bridge.md` — consumer-facing — repeated the same over-scoped claim the contributor copy was fixed for |
| tekstide, RFC-059 (2) (2026-08-17) | the token-surface stability covenant answers "does it churn?" (**standing answer, undiscoverable**) | no consumer-facing page stated it; only `contributing/api-governance.md` and two passing mentions existed |
| orbok (2026-08-19) | `text_muted` "exempt from mandatory contrast" invented and withdrawn, 0.34.0 (**claim withdrawn**) | orbok's WCAG conformance record cited the exemption as justification |
| knotra (2026-08-19) | same withdrawal (**claim withdrawn**) | excluded the role from their WCAG AA suite, naming our doc comment as the authority; renders it as select-widget placeholder text |
| aaai (2026-08-19) | same withdrawal (**claim withdrawn**) | excluded it from their contrast test across **28 call sites** — diff line numbers, a "Not selected" status, onboarding steps |
| apimokka (2026-08-19) | focus ring "cannot be rendered" on iced 0.14, over-scoped, withdrawn, 0.34.0 (**claim withdrawn**) | written into **RFC MK-023**, their accessibility contract, as a reason full Tab traversal might be unachievable |
| orbok (2026-08-19) | same withdrawal (**claim withdrawn**) | carried the same statement "almost verbatim" |
| knotra, RFC-072 (2026-08-19) | contrast thresholds are floors, never ceilings — never stated to consumers (**standing answer, undiscoverable**) | knotra asserted `border` against `surface` *stays below* AA (4.5) to justify excluding a notice tone — a bound snora has never held and does not guarantee; no consumer-facing page said thresholds are one-directional until this RFC |

Eleven downstream/review reports, across all four cases, and every one of
the five withdrawal-propagation instances found by the consumer — two
of them only while reading a
seven-release migration bundle. Naming five instances is not a claim
that the propagation list is complete: four consumers told us; the
others were not asked.

RFC-039 correctly documented the dialog card in `docs/src/design/`. What
neither that RFC nor its review caught was that
`docs/src/guides/overlays.md` — the page a consumer actually reads about
dialogs — still stated the opposite. Adding the new page was not the
whole job; retracting the old denial was the missed half.

RFC-056 was the mirror-image miss: the implementation grepped `crates/`
for stale references to the removed shim and fixed what it found there,
but the rule as originally written only named capabilities *landing*,
so the equivalent sweep of `docs/src/` for the capability *leaving*
wasn't in scope until review caught it.

RFC-059's two instances are neither arrival nor removal — nothing about
snora changed. A review control (`BLOCKED`) closed a question with an
over-scoped claim, and a governance covenant answered a question that was
never asked outside `contributing/`. Both are **standing answers**: true
facts about snora that already existed, reachable only from the half of
the book a consumer does not read. tekstide declined to adopt snora
partly for want of the second one — the cost of this omission is not
hypothetical either.

When gating, ungating, or removing a capability (or a specific path to
one) behind `design` (or any feature) — or when recording a governance
decision that answers a question a consumer would ask — grep the
default-path docs for the specific claim the change contradicts, or add
a consumer-facing page/line stating the answer, before considering the
documentation done. Arrival claims ("X is not available") when adding,
resolution claims ("X resolves at this path") when removing, and a
reachable statement of the answer when it is a standing one. An empty
grep is not the acceptance signal by itself — read each surviving hit
and confirm it is still true for the path it describes; a claim can
also hide across a line wrap that a naive single-line grep pattern
misses.

**And when a release withdraws or narrows a claim consumers may have
relied on**, the release note names what to re-check, not only what
changed — in the same voice and the same place as the re-check line an
appearance change already carries (see, e.g., the modal-dim migration
guides' "re-check any screenshot tests…" convention). There is no grep
for "we stopped asserting something" — this is not a check to
mechanise, it is a question the release-note author answers, because
they are the person who knows: *did this release withdraw, narrow, or
correct anything we previously told consumers? If so, does the note say
what a consumer who acted on it should now do?*
