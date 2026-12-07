# Handoff — coverage tranche 3 (alongside 0.69): right-to-left and layout direction

**Ruled.**
- **The owner, 2026-11-26**, on the 0.66 scoping: the coverage release takes every row that is guarded in part, or true
  and unguarded.
- **The architect, in the register's review** (`.git-exclude/reviewed/coverage-0-68-r2/review-result.md`): tranches 3,
  4 and 5 get their build lists at the start of 0.69, 0.70 and 0.71.
- **The ROADMAP's 0.69 line** lists tranche 3 alongside step 1 of RFC-144.

**The rows.** Every T row of tranche 3 in the four registers: `.git-exclude/review-request/coverage-0-68-r1/register.md`
to `…-r4/register.md`. That is 18 in R2 to R4, plus R1's tranche-3 rows; count them, and say the total.
**Method.** Exactly as tranches 1 and 2. Read `.git-exclude/reviewed/coverage-0-68-r2/review-result.md` ("The build,
in 0.68") and `.git-exclude/reviewed/coverage-0-68-t2-buildlist/review-result.md` §1. Its rules carry over unchanged.
**When.** It can start once RFC-144 step 1 is on `main`. **It does not gate the 0.69 cut.** These are tests and the book,
not a crate change, so they land when they are ready.

---

## 1. A build list first, for review, before any test is written

Send it as `.git-exclude/review-request/coverage-0-69-t3-buildlist/README.md`.
- **Merge the clusters into the tests that will be built.** For each test, give:
  - its file;
  - what it reads (pixels, layout, messages, source);
  - every row it closes;
  - its breakage row.
- **Every row is closed exactly once,** with a script that fails otherwise, as in tranche 2.
- **Re-read each row against today's tree.** Several RTL claims were written before RFC-144's palettes and RFC-147's
  scroll, and the RTL start edge of an oversize control is a stated limit (RFC-147 R-2). A row that is no longer true is
  a finding: report it, and hold it out.
- **Direction is measured in both directions,** on both paths. A claim about the start side is drawn LTR and RTL, and
  read from the frame.

## 2. Then build

- **One commit per suite, or per about fifteen tests,** each reviewed before its push.
- **Each test is shown able to fail,** from a named backup restored with `sha256sum -c`.
- **A new test that fails on today's tree is a finding,** held out and reported.
- **Every `ci.yaml` command is run locally,** and the summary line is recorded.
- **Cost:** anything over about 60 s on wgpu runs on tiny-skia only, with the reason in its doc. Since RFC-144 step 1,
  which presets each renderer runs is `par::runs`'s list. A tranche-3 test that draws presets reads that list, never
  `Tokens::presets()`.

## Who can start

**The dev team can start the build list once RFC-144 step 1 is on `main`.**
