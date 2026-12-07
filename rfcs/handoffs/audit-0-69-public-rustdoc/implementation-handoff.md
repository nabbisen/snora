# Handoff — the 0.69 audit: is every claim in the public rustdoc true, and guarded?

**Ruled.**
- **The owner, 2026-11-26** ("Yes. Accepted."), on the 0.66 scoping. That scoping recommended the public rustdoc as the
  next audit, after 0.67's follow-up, and recorded it on the ROADMAP.
- **The owner, 2026-11-27,** on the themes schedule, which runs it alongside 0.69, read-only.

**What it produces.** Review requests, each a claims table and findings. **No code and no rustdoc change in this work.**
The architect rules the corrections. They become 0.70's, unless one is a defect that 0.69 must not ship.
**Method.** 0.62's audit (`rfcs/handoffs/audit-0-62-keyboard-and-overlay-claims/implementation-handoff.md`): its
verdict words, its columns and "What counts as a claim" apply unchanged. 0.67's "What differs" points 1, 3 and 5
(`audit-0-67-adopter-pages/implementation-handoff.md`) apply as written there. This handoff says only what differs.
**When.** It can start now, because it is read-only. **RFC-144 step 1's landing comes first** if both are waiting.
**It does not gate the 0.69 cut.**

## Why

- **docs.rs is the first page many developers read,** and no audit has read the rustdoc outside the keyboard and
  overlay surface. 0.62 read that surface, and 0.63 read `snora-design`'s and `snora-style`'s contrast sentences.
- **That is about 9,000 doc lines across six crates,** more than the book.
- **Every audit so far found false sentences,** and several were defects in the code, not in the words.

## Scope: what docs.rs shows

**The rustdoc of every public item, as `cargo doc --no-deps --all-features` renders it** (without
`--document-private-items`), in the six published crates. Read it from the rendered output or from the source of
public items. A private item's doc comment is not in scope.

| Request | Crates | Doc lines (all items, before removing private) |
|---|---|---|
| **A** | `snora` (the facade: what most applications import) | about 2,070 |
| **B** | `snora-widgets` | about 2,390 |
| **C** | `snora-interaction`, `snora-core` | about 3,140 |
| **D** | `snora-design`, `snora-style` | about 1,490 |

**Not in scope:**
- the items 0.62 read: `snora::keyboard`, `snora::control`, `snora::design::control`, and `AppLayout`'s
  `on_close_modals`, `on_close_menus`, `escape` and `shortcuts`;
- the contrast sentences 0.63's request A read;
- in both cases, cite their rows instead of reading them again;
- items marked "not for applications" (for example `keeps_place`, `unwarned`), apart from one check: does the marking
  itself appear on docs.rs?
- the book, which earlier audits read.

## What differs from 0.62 and 0.67

1. **A doc example is a claim.** A doc-test that compiles is not proof that its prose is true. Read the sentence beside
   it, and say whether a test asserts what the sentence says.
2. **A sentence that names a type, a method or a feature is checked against the signature.** A doc that describes a
   parameter that is not there, a default that the code does not have, or a feature gate that is wrong is FALSE.
3. **"Panics", "Errors" and "Safety" sections are claims.** Check each against the code. A function that can panic
   with no "Panics" section is a finding (Rust API Guidelines C-FAILURE).
4. **Deprecated items:** each note names its replacement, and the replacement exists. Snora's rule is that a
   superseded item is marked deprecated, shims and re-exports included.
5. **A completeness claim is checked by enumeration** (0.67 point 1): "every variant", "all presets" and "the full
   list" are compared against the enum, `presets()` or the exports.
6. **Since RFC-144 step 1 there are eight presets.** A doc that still says six is FALSE, unless it describes history.

## Requests, in this order

1. `.git-exclude/review-request/audit-0-69-a/`
2. `.git-exclude/review-request/audit-0-69-b/`
3. `.git-exclude/review-request/audit-0-69-c/`
4. `.git-exclude/review-request/audit-0-69-d/`

**Each is reviewed before the next is sent.**

## Who can start

**The dev team can start request A now,** after RFC-144 step 1 has landed if both are waiting. Read it against `main`
as it is when you start, and name the commit.
