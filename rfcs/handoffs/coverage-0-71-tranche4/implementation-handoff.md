# Handoff — coverage tranche 4 (alongside 0.71 and 0.72): the public API's shape, and the 0.69 audit's tests

**Ruled.**
- **The owner, 2026-11-26:** the coverage release takes every row that is guarded in part, or true and unguarded.
- **The architect, in the register's review:** tranches 3, 4 and 5 get their build lists in turn. The ROADMAP puts
  tranche 4's list after 0.70, against the API that 0.70 settled.
- **The 0.69 rustdoc audit's reviews** (A to D, in `.git-exclude/reviewed/audit-0-69-*/review-result.md`) add
  their accepted tests and two small changes to this tranche.

**When.**
- **It gates no release.** These are tests and the book, plus two small crate changes (§C) that ship with whichever
  release follows them.
- **§A and §B can start now.**

---

## A. First: the token inventory (audit D, ruling 1)

**Send it as `.git-exclude/review-request/tokens-bad-numbers-u0/README.md`.** It is a measurement: no change.

**The outcome is ruled:**
- no value in `Tokens` panics a draw, on either renderer;
- a colour out of range is reported by `Palette::check` (every role, not only the declared pairs), not silently
  repaired;
- what snora does to an unusable value is stated on `Tokens`' page.

**What I need, in order to rule the mechanism:**
1. **Every place snora reads a numeric token:**
   - colours (`to_iced_color` and anything else that converts);
   - `spacing`, `typography` sizes and line heights;
   - `radius`, `elevation`, `focus` and `targets`.
   - Give file and line, grouped by crate.
2. **For each, what NaN, ±infinity, a negative and `f32::MAX` do,** on tiny-skia **and wgpu** (D's P7d ran tiny-skia
   only).
   - Mark what is snora's and what is iced's or tiny-skia's.
   - Mark which of them snora could avoid at its own read.
3. **The fewest places that make every one safe,** with what each costs:
   - a per-frame cost, if any;
   - a new public item, if any (**name it, and say whether it is a second way to do something**);
   - what a reader of `Tokens`' page would be told.
4. **The tests that would fail first,** one per panic or hang that snora can avoid.

## B. The build list, for review, before any test is written

**Send it as `.git-exclude/review-request/coverage-0-71-t4-buildlist/README.md`.**

### The rows

1. **The register's tranche-4 rows:** every T row of tranche 4 in `.git-exclude/review-request/coverage-0-68-r1/register.md`
   to `…-r4/register.md`. The ROADMAP says 161. **Count them, and say the total.**
2. **The audit's accepted tests:**

| From | Rows | Notes |
|---|---|---|
| A | U-1, U-3, U-4 | U-1 is a script beside `check-version-snippets.sh`, run in CI |
| B | T-1 to T-6 | **T-6 first** (a form control with no handler looks disabled, on both paths) |
| C | T-1 to T-10 | **T-3 right after B's T-6** (Success's mark: the one guarded claim that no plant could fail). T-1 pins the documented `header_menu` sentence (C ruling 1). T-10 is not optional: it is ruling 2's guard (§C.1) |
| D | T-2 to T-9 | T-6 is the compile test for `snora::design::style::form`; T-7 asserts `DIM_ALPHA == UNSTYLED_DIM_ALPHA`; **T-9 merges with C's T-5**: one source guard over every crate's public docs (`///`, and `//!` of public modules) for pointers to private modules and for repository paths |
| the chord finding | `press_on` | **Measure first:** which existing tests would change if the rig's `press_on` sent the `text` a real keyboard sends. Report; do not change `press_on` in this list |

3. **Two measurement rows for the API's shape**, each reported and not built:
   - **The token groups' `new` (`TargetTokens::new`, `FocusTokens::new`, `Elevation::new`, and any other):**
     - each is a second way to set a field;
     - on a `#[non_exhaustive]` group, it resets any later field without a word.
     - Report every group with a `new` and every use of one (in the crates, examples, book, and the consumers' code
       you have). **I write the RFC from that**; it is an API change, so not this tranche's to make.
   - **Audit D's N-8 "v0.20" tenses:** list each one with its sentence. I remove those that now mislead.

### Method: exactly as tranche 3

- **Merge the rows into the tests that will be built.** For each test, give:
  - its file;
  - what it reads (pixels, layout, messages, source);
  - every row it closes;
  - its breakage row.
- **Every row is closed exactly once,** with a script that fails otherwise.
- **Re-read each row against today's tree.** Tranche 4's rows were written before RFC-144, RFC-148 and RFC-149. A
  row that is no longer true is a finding: report it, and hold it out.

## C. Two small changes, each its own commit, after the build list's review

1. **"Not for applications" on every public item of `snora-interaction`** (C ruling 2):
   - one line each;
   - the guard (C's T-10): every public item is used by `snora` or `snora-widgets`, or is on a reasoned allowlist,
     **and** its page carries the line.
2. **snora's internal types never panic on a number that is not finite** (C ruling 3):
   - `SliderBar::new(NaN)`, `StatusMark::em`, `pixels` and `beside_line`, and `Underlined::size` each draw a frame for
     NaN, ±infinity and `f32::MAX`;
   - a non-finite value is treated as the default, and one too large is clamped to a size iced can lay out;
   - `Glyph::new(_, -1.0)` hangs as iced's own `text().size(-1)` does. That one is iced's: record it, and give it no
     workaround.
   - This is C's T-4.

**Each change gets its tests failing first.** Neither needs an RFC: one is documentation with a guard, and the other
applies a rule already ruled.

## D. Then build

- **One commit per suite, or per about fifteen tests,** each reviewed before its push.
- **Each test is shown able to fail,** from a named backup restored with `sha256sum -c`. **Restore with `cp` and then
  `touch`, never `cp -p`** (D ruling 2): an old mtime keeps a planted build fresh.
- **A new test that fails on today's tree is a finding,** held out and reported.
- **Every `ci.yaml` command is run locally,** and the summary line is recorded.
- **Cost:**
  - anything over about 60 s on wgpu runs on tiny-skia only, with the reason in its doc;
  - a test that draws presets reads `par::runs`'s list, never `Tokens::presets()`;
  - **at 200 % text**, where a row's claim depends on the size, read it at both 100 % and 200 % (RFC-144 step 2).

## Who can start

**The dev team can start now: §A first (small), then §B.** RFC-146's Unit 1 handoff, when the owner answers Q-6,
comes before §C and §D.
