# RFC-152 — The book is not checked as a whole for what is current

**Status.** Done — shipped v0.74.0. **Accepted 2026-12-16 (owner): "Yes. Accepted."** Every question as suggested (Q-1 to Q-3). Unit 0:
`rfcs/handoffs/152-the-book-is-not-checked-as-a-whole-for-what-is-current/unit0-handoff.md`.
Proposed 2026-12-16 (architect).

**Raised.** By the owner, 2026-12-16: "audit the whole documentation. Are they modular and organized? Does it reflect
the latest situation? Are they kept without any stale, old, or wrong statements? To proceed on it, we may be able to
ask the dev team to help."
- The plan was authorized the same day (H-2): an RFC, written first among the 0.74 RFCs, whose Unit 0 is the
  measurement; the dev team's inventory runs beside RFC-151 Unit 1a; corrections land before the 0.74 cut; a
  reorganization follows the owner's ruling on the inventory.
- The ROADMAP is not part of this RFC: the architect restructures it before the 0.74 cut (H-1).

**Release target.**
- **Unit 0, during 0.74.** A measurement; no change promised.
- **Corrections of wrong, stale or old statements: before the 0.74 cut.**
- **A reorganization: when the owner has ruled it,** in 0.74 or placed in 0.75 on the ROADMAP, decided when its size
  is known.

---

## The findings

Measured on `main` at `adacd99`, 2026-12-16.

**The book is 127 pages, about 18,700 lines.**

| Section | Pages | Lines |
|---|---|---|
| guides (56 of them migration guides) | 66 | 7,974 |
| contributing | 18 | 4,955 |
| design | 25 | 2,629 |
| reference | 9 | 2,363 |
| getting-started | 7 | 561 |

Outside the book, a reader also meets the repository's `README.md` (every crate publishes it as its crates.io page),
`docs/README.md`, and the rustdoc.

**What is checked today, and what is not.**

| Check | Asks | Covers |
|---|---|---|
| Claims audits: 0.62 (keyboard, overlays), 0.63 (visual guarantees), 0.67 (adopter pages), 0.69 (public rustdoc) | is each claim held by a test? | the claims in their scope, at that release |
| The release checklist: "every doc verified against what changed" | did this release's change make a page wrong? | what changed in this release |
| Scripts in CI: links, snippets, version snippets, migration guides, defaults, budget prose | is this one mechanical property true? | the property, on every commit |
| — | **is the book, as a whole, organized and current?** | **nothing** |

**What this misses, from the last two cuts:**
- `feature-gating-criteria.md`'s rows 3 and 4 were not re-derived at the 0.72 cut. Found and fixed at 0.73.
- The threat model's "310 packages" had drifted. Corrected at 0.73 to "about 270 third-party packages… about 400 across
  every platform".
- Both were found by chance, while doing something else. A release's check looks at what that release changed. A
  statement that went stale through earlier releases is found only if someone happens to read it.

**Candidates seen while measuring.** These are not findings: each needs the inventory's reading.
- `design/v021-primitives.md` is named after a version, and points to the dedicated pages for the three primitives
  it lists.
- `contributing/abdd-checklist.md` is about direction (logical edges), while ABDD names snora's whole first principle;
  `contributing/accessibility-checklist.md` sits beside it.
- `contributing/architecture.md` and `reference/architecture.md` look like an overlap, but are **a deliberate split**
  (for people changing the source, and for consumers; the first says so in its opening line).
  - So "overlap" needs reading, not a search. The inventory reports, and the owner rules.

## Proposal

### Unit 0: an inventory of every page (dev team, during 0.74)

**Reading and searching only.** No heavy runs, except `mdbook build` through the heat guard. Nothing is changed.

**Scope:** the 127 pages; the repository `README.md` (every crate's crates.io page) and `docs/README.md`. The rustdoc
only for the search of names (below): its claims were audited in 0.69.

**Not in scope:** `CHANGELOG.md`, `changelog/`, the RFCs, and the ROADMAP (H-1).

**One row per page:**

| Column | The question | How it is answered |
|---|---|---|
| **For** | who reads it, and what for, in one line | reading |
| **Same as** | which other pages say the same thing, and whether the split is deliberate (*modular?*) | reading. A split the page itself explains is recorded as deliberate |
| **Place** | is it where its reader would look in `SUMMARY.md` (*organized?*) | reading, against its "For" |
| **Tied to a time** | every statement tied to a version, a date, or "now / currently / not yet / will", read against today's code (*current?*) | a search for those words and version numbers, then reading each hit |
| **Gone names** | names the code no longer has (*stale?*) | **mechanical:** every item in the "Removed" and "Deprecated" sections of the CHANGELOG and `changelog/`, searched across the scope, including the rustdoc |
| **Unguarded claims** | how many claims on the page no earlier audit or test holds (*wrong?*) | **counted, not verified:** a page an earlier audit covered says so, with the audit; a page none covered gets its claims counted |

**Each finding gets one class:**
- **Wrong**: false today.
- **Stale**: true once, not now.
- **Old**: true, but written for a release a reader no longer has in mind ("new in 0.21").
- **Structure**: the page's place, overlap or split.

**Each finding gives the replacement sentence it proposes,** so that a correction is reviewed, not rewritten.

**Records are read differently (Q-2).** A record is a migration guide, or a page whose subject is one release. It is
checked only for:
- statements false about its own release;
- broken links.

It is never checked against today. "In 0.21, X was added" stays true.

**Every reader is shown able to fail first.**
- The name search must find a planted removed name.
- The time search must find a planted "currently".

**Send back:**
- the register (one row per page, findings with their class and proposed sentence);
- the counts per class and per section;
- for unguarded claims, the count per page.

### What follows Unit 0

- **Corrections (wrong, stale, old) land before the 0.74 cut.**
  - The architect reviews each proposed sentence. The dev team or the architect lands them.
  - If teams were told a wrong statement, a letter says so (RFC-067), by the correspondence bar.
- **The owner rules on structure** from the register: pages merged, split, renamed or moved.
  - **A moved page keeps its old address as a redirect** (`[output.html.redirect]` in `book.toml`). Teams'
    bookmarks and earlier letters' links keep working, and no letter is needed for a move.
- **The owner rules on the unguarded claims, with their count.** The choice is whether, and when, a claims audit
  (by the existing method in `documentation-test-policy.md`, "Auditing the book's claims") covers the pages no earlier
  audit covered. It is decided on the count, not on a guess.
- **A guard, if Unit 0 finds a gone name in a page that is not a record (Q-3).** A script in CI's docs job:
  - it derives the removed names from the CHANGELOG itself (no hand-kept list);
  - it fails when one appears outside a record, unless the same line says "removed in 0.N" or "deprecated in 0.N",
    a rule a writer can predict and a machine can check;
  - it is shown able to fail on a planted name.
  - This turns the one class a machine can see into a mechanism, not a habit. If Unit 0 finds none, no guard is built
    (no hardening without a trigger).

## Questions for the owner

- **Q-1.** Unit 0 as above: an inventory of every page in scope, with the six columns and four classes; reading and
  searching only; nothing changed? **Suggest: yes.**
- **Q-2.** Records: a migration guide, or a page about one release, is checked only for statements false about its own
  release and for broken links, never against today. This is the rule the CHANGELOG already has ("a released entry is
  frozen at its tag"), applied to the guides. Corrections go **beneath** the text, not over it, as the guides already
  do. **Suggest: yes.**
- **Q-3.** If Unit 0 finds a removed name in a page that is not a record, a CI guard derived from the CHANGELOG is
  built with the corrections? **Suggest: yes.**

## The structure (owner, 2026-12-16)

Ruled from Unit 0's first pass ("Yes to all"), each then verified against the owner's philosophy. They are carried
out in the correction batch, after Round 2. Every moved page keeps its old address as a redirect.

- **B-1.** `docs/README.md` becomes a pointer: what the directory is, where the book is published, and how to build it.
  The reading order lives in the book only.
- **B-2.** The migration index stays one page. Its per-release list is stated, once, as records. The index's own
  statements about today (such as "guide not yet written") are corrected to what is true.
- **B-3 (as revised, B-3', owner 2026-12-16).** "Feature flags" moves from Snora Design to Reference, and holds
  **the only table of the features**: feature, on by default, what it adds, and when to turn it on. The install page
  keeps the default set, one example line and a link. One list, so it needs no guard.
- **B-4.** `design/v021-primitives.md` is removed, once anything unique has moved to the dedicated pages.
- **B-5.** The ABDD checklist is retitled "Direction checklist (ABDD: logical edges)". Its file name stays.
- **B-6.** A current page states what is true now. Its dated history blocks go, unchanged, into one final section
  named "Record", treated as a record (Q-2).
  - **Inline "*Corrected YYYY-MM-DD:*" notes stay beside their sentence** (RFC-067: the reader who acted on the old
    sentence must see it there).
  - A dated decision still in force is current, not history.
- **B-7.** The 1.0 gate counts are stated in the register only, once. The ROADMAP links to it.
- **B-8.** Q-3's guard is not built. The first pass found no removed name used as live API. Its trigger is in the
  ROADMAP's "Wanted, not scheduled".

## After Round 2 (owner, 2026-12-16)

Ruled from Round 2 ("Yes to all"), each then verified against the owner's philosophy.

- **R-1.** The migration guides are listed newest first in `SUMMARY.md`, as in the index and the CHANGELOG.
- **R-2.** A "Changed in 0.N" note stays for three minors after 0.N (the deprecation window), then goes at a cut. A
  reason it carries that the page does not otherwise state stays, in the present tense. The "Corrected" notes stay
  (RFC-067).
- **R-3.** A long chain of corrections inside a current page moves into its "Record". One inline note stays at the
  corrected sentence.
- **R-4.** The documentation-scope rule moves from `feature-gating-criteria.md` into `documentation-test-policy.md`,
  retitled "Documentation policy". The file name stays, so links from records keep working.
- **R-5.** `release-process.md` holds the release.
  - Its versioning summary is replaced by a link, after its one sentence the policy lacks (all member crates share one
    version) moves there.
  - The incident reports and the closed deferrals go into its "Record".
  - The open deferral joins the ROADMAP's "Wanted, not scheduled", and the two places that point at the register are
    repointed there.
- **R-6.** No separate claims audit of the 18 pages no earlier audit covered. Round 2 read every line against source,
  and the five consumer-page claims not held are closed in the correction batch.

## Review against snora's principles

| | Holds because |
|---|---|
| **Schedule-first, design-first** | An RFC whose Unit 0 is the measurement. On the ROADMAP, first among 0.74's RFCs |
| **Nobody can misunderstand** | The book says what is true today, and each record says what was true in its release, with no mix of the two |
| **Predictable** | One rule for records (frozen, corrections beneath), the CHANGELOG's own. A fixed set of columns and classes |
| **Robust: mechanisms over habits** | The one class a machine can see gets a guard, derived from the CHANGELOG, only if Unit 0 finds a case |
| **Correspondence cost** | Moves keep redirects. Letters only for a wrong statement teams were told |
| **Not decided by initial cost** | The scope of a further claims audit is ruled on a count |
| **Less is more** | No new page type, no new folder. The register lives with the review request, like every earlier audit's |
