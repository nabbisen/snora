# Developer handoff — RFC-152 Unit 0: an inventory of every page of the book

**Governing RFC.** [RFC-152](../../accepted/152-the-book-is-not-checked-as-a-whole-for-what-is-current.md), its
"Proposal" and Q-1 to Q-3.
**Status.** Inherited from RFC-152.
**Scheduled.** 0.74 (the owner, 2026-12-16, H-2). It runs beside RFC-151 Unit 1a. **The 0.74 cut waits for the
corrections this inventory finds.**

**You can start now.** This unit changes nothing: it reads, searches and reports.

## What to measure

Answer the owner's four questions for every page in scope: **is it modular, is it organized, is it current, and is it
free of stale, old or wrong statements?**

**Scope:**
- the 127 pages under `docs/src/`;
- the repository `README.md` (all six crates publish it as their crates.io page) and `docs/README.md`;
- the rustdoc of the six crates, **for the gone-names search only** (its claims were audited in 0.69).

**Not in scope:** `CHANGELOG.md`, `changelog/`, the RFCs, and `ROADMAP.md` (restated by the architect on 2026-12-16).

**Read everything at one commit:** `origin/main` when you start. Name the commit in the register. Unit 1a will change
a few pages (`design/buttons.md`, `design/chips.md` and others); those are read again when the corrections land.

**One row per page,** with six columns:

| Column | The question | How |
|---|---|---|
| **For** | who reads it, and what for, in one line | reading |
| **Same as** | which other pages say the same thing, and whether the split is deliberate (*modular?*) | reading. A split the page itself explains is recorded as deliberate. Example: `contributing/architecture.md` and `reference/architecture.md` are a deliberate split |
| **Place** | is it where its reader would look in `SUMMARY.md` (*organized?*) | reading, against its "For" |
| **Tied to a time** | each statement tied to a version, a date, or words like "now", "currently", "not yet", "will" (*current?*) | the time search (below), then reading each hit against today's code |
| **Gone names** | names the code no longer has (*stale?*) | the gone-names search (below) |
| **Unguarded claims** | how many claims on the page no earlier audit or test holds (*wrong?*) | **counted, not verified** (below) |

**Each finding gets one class:**
- **Wrong**: false today.
- **Stale**: true once, not now.
- **Old**: true, but written for a release a reader no longer has in mind ("new in 0.21").
- **Structure**: the page's place, an overlap, or a split.

**Each finding gives the sentence it proposes instead** (or "delete", or "move to …"), so that the correction is
reviewed, not rewritten.

## The two searches, and the records rule

**The gone-names search (mechanical).**
- Derive the list from every `### Removed` and `### Deprecated` section in `CHANGELOG.md` and `changelog/*.md`: the
  backticked items.
- Search the scope for each.
- **A hit counts only if the name is not in today's public API.** Check each against `crates/*/src/`: several names
  have come back, or are shared with iced (`on_key` against iced's `on_key_press`, for example).
- A line that says when the name was removed or deprecated ("removed in 0.73") is not a finding.

**The time search.** Version numbers (`0.N`, `0.N.M`, `vN`), dates (`2026-…`), and the words now, currently, today,
yet, not yet, will, planned, upcoming, soon, new in, as of, since, until, for now, at the moment.
- Read each hit. A "*Corrected YYYY-MM-DD*" note, or a sentence about what happened in a past release, is not a
  finding.
- A sentence that says something is planned is a finding unless it points to the ROADMAP: the book says what is, and
  the ROADMAP says what will be.

**Records (Q-2).** The 56 migration guides (`docs/src/guides/migration-*.md`) are records of their release.
- Check them **only** for statements false about their own release, and for broken links. Never against today.
- **If you think another page is a record** (its subject is one release), mark it "record?" with your reason. Do not
  treat it as one until the review agrees. `design/v021-primitives.md` is a candidate to look at, not a record by its
  name.

**Unguarded claims (counted, not verified).**
- A claim is a sentence a reader could act on that says what snora does. The definition and verdicts are in
  `docs/src/contributing/documentation-test-policy.md`, "Auditing the book's claims".
- For each page, say which earlier audit covered it, if any: 0.62 (keyboard, overlays), 0.63 (visual guarantees), 0.67
  (adopter pages), 0.69 (public rustdoc).
- For a page none covered, count its claims. Do not verify them: the owner rules on a further audit from the count.
- **Exception:** a claim you see is false while reading is a **Wrong** finding. Report it, with how you saw it.

## Step 0, before the inventory: the method, and each reader shown able to fail

Put these at the top of the review request, before any row.
- **The page list:** the commit, and the file list with its count. It must match 127 pages plus the two READMEs, or
  say why not.
- **The gone-names list:** how it was derived, its count, and the names dropped because they exist today.
- **Each search shown able to fail**, on a scratch copy of one page in `.git-exclude/tmp/`, never the worktree's own
  file:
  - a planted removed name is found;
  - a planted "currently" is found;
  - a removed name that exists again today is **not** counted.
- **Prior art to reuse, not redo:**
  - the 0.38 staleness audit, `.git-exclude/review-request/docs-and-comments-staleness-audit/`: three passes by section,
    every load-bearing claim verified;
  - the four claims audits' registers, `.git-exclude/handoffs-before-2026-12-16/audit-0-6{2,3,7,9}-*/` and
    `.git-exclude/review-request/audit-0-6{2,3,7,9}-*/`, which tell you which pages each covered.

## What to send back

**Review request:** `.git-exclude/review-request/rfc152-unit0/README.md`, with `evidence/`.
- **Step 0's method and the readers' failing-first output.**
- **The register,** one row per page (`evidence/register.tsv`): the six columns, then the findings with their class
  and proposed sentence, each with file and line.
- **Counts:** findings per class and per section; unguarded claims per page.
- **Wrong findings first,** at the top of the README.
  - For each, say whether teams were told it: search the sent letters in `.git-exclude/upstream/send/`. A wrong
    statement teams were told needs a letter (RFC-067), so it is the most urgent kind.
  - **Send a Wrong finding that teams were told as soon as you find it,** as a short section of the README. Do not
    wait for the whole register.
- **Structure findings as a list for the owner:** what would merge, split, move or be renamed, and why. No moves are
  made in this unit.
- **"Not checked":** what you did not read, and why.

## Not in this unit

- **No file outside `.git-exclude/` changes.** Corrections land in the next unit, after review. Moves land after the
  owner's ruling, each with its redirect.
- No CI guard yet. Q-3's guard is built only if this inventory finds a gone name in a page that is not a record.

## The owner's machine rules (2026-12-16, `.git-exclude/rules/`)

- **Work in your own worktree** under `.git-exclude/tmp/`, detached at `origin/main`. Never in the shared checkout,
  and never in another unit's worktree.
- **Reading and searching are not heavy runs.** Anything that builds (for example `mdbook build`, if you need the
  built pages) goes through `.git-exclude/tools/heat-guard.sh <command>`. Report its duration and peak temperature.
- **Build output** goes in `.git-exclude/tmp/`, one directory, removed when you are done.
- **No real windows.**
- **Questions and proposals go in the review request,** never as a chat question.
