# Implementation handoff — 0.68, the coverage release: the triage, and two small items

**Ruled.** The owner, 2026-11-30 ("Yes. Accepted." on Q-1 and Q-2), on the architect's scope
(`.git-exclude/tasks/architect/scope-0-68.md`): triage every row first, then build the T rows by risk, with tranches 1
and 2 in 0.68 and tranches 3 to 5 alongside 0.69 to 0.71. Classes H, N and E are each a stated reason why no test can
exist.
**Release target.** 0.68.0.
**Starts now.** Unit 0's first request and Unit 1 can run in parallel.
**Where.** The triage is read-only: nothing is committed, as with an audit. Unit 1's test goes on `main` by the
one-`main` route, **after the review approves it**.

## The rows

Every row whose verdict is **"Guarded in part"** or **"Unguarded, true"** in these tables:

| Request | Source tables | Rows (about) |
|---|---|---|
| **R1** | 0.62: `.git-exclude/review-request/audit-0-62-a/claims.md`, `audit-0-62-b/claims.md` (the 106 its follow-up left: the follow-up's review results say which it covered) | 106 |
| **R2** | 0.63: `audit-0-63-a/claims.md`, `audit-0-63-b/claims.md` | 277 |
| **R3** | 0.67: `audit-0-67-a/claims.md`, `audit-0-67-b/claims.md` | 297 |
| **R4** | 0.67: `audit-0-67-c/claims.md`, `audit-0-67-d/claims.md` | 276 |

Count them yourself from the tables, and print the counts. My numbers are from the tables' summaries. **Send R1 first,
and I review it before you send R2 to R4,** so that a misread rule is caught once, not four times. R2 to R4 may then
go together.

## Unit 0 — the triage: one class per row, by these rules

Read each row against `main` as it is now (the claim may have changed since the audit).

| Class | The rule | What the register records |
|---|---|---|
| **G** | The sentence is no longer in the book, or says something else now (corrected since) | the commit that changed it (`git log -S` or `-L`) |
| **C** | A test or guard landed **since the audit** asserts the claim | its name, **and the line where it asserts the claim**. A name alone is not enough (the audit's own rule) |
| **T** | A claim about **snora's own behaviour or public API** that a change to snora's code could make false without any test failing | a proposed test: what it asserts, from what it reads (pixels, layout, messages, source), its suite, its tranche (1 to 5, below), and the **cluster** id of the rows one test would cover |
| **H** | A record of the past: a dated status, a historical figure, an earlier release's number, a "was" | nothing more: the class is the reason |
| **N** | Rationale, scope, process or policy, or a fact about something outside snora (iced, Cargo, the OS) | nothing more |
| **E** | How an example app is wired (`examples/*`) | nothing more, **unless** the claim is really about snora's behaviour, which makes it T |

**Order of the questions:** G, then C, then T, then H, N, E. A claim that is both a record and a behaviour is T. **When
unsure between T and N, choose T and say why in one line.** I would rather see a test proposed and decline it than
miss one.

**The tranches, for each T row:**
1. accessibility floors and contrast across every preset;
2. keyboard, focus and the overlay laws;
3. right-to-left and layout direction;
4. the public API's shape: what is exported, what each builder does;
5. the rest.

**Output, per request:** `.git-exclude/review-request/coverage-0-68-r<N>/register.md`:
- one table of every row: source id, the claim (short), the class, and the class's field above;
- counts per class, and per tranche for T;
- **the T rows grouped by cluster**, each cluster with its one proposed test;
- **any row you find FALSE now:** report it at the top. It is not re-audited, and I correct the book.

## Unit 1 — two items, ruled in 0.67's reviews

1. **A raised card's shadow is asserted present** (audit B, B1-005). The drop-shadow sweep's exception needs only the
   cell under 3:1, so a card with no shadow passes too.
   - Write a test that reads the drawn card and finds its shadow: darker pixels just outside the bottom edge, on both
     renderers and every preset **but the high-contrast ones**. RFC-144 will remove shadows there; today, report what
     they draw and assert nothing about them yet.
   - Breakage row: the shadow removed from `card_raised`.
2. **`cargo-semver-checks` against 0.67.0, measured, nothing changed** (audit D):
   - run it on each published crate, against the 0.67.0 crate on crates.io, at the current `main`;
   - report its version, its run time, what it reports, and **which findings are false positives**, with features in
     play in particular (this workspace's features are the hard part);
   - say whether it could run in CI, and at what cost. I rule on adopting it only from the numbers.

## Acceptance criteria

1. R1 reviewed before R2 to R4. Every row classed by the rules, each C naming its asserting line, and each T row's
   test proposed.
2. Unit 1's test shown able to fail. Every `ci.yaml` command run locally before its push, after the review approves
   it.
3. `cargo-semver-checks`: measured and reported, nothing adopted.
4. **Not yours:** the book corrections for any row found FALSE, and RFC-144's step-1 handoff (the architect).
