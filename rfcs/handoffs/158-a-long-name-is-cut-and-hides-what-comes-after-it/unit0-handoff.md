# Developer handoff — RFC-158 Unit 0: what a long name hides, measured, with a prototype

**Governing RFC.** [RFC-158](../../accepted/158-a-long-name-is-cut-and-hides-what-comes-after-it.md), accepted by the owner 2026-12-23, with amendment A-1.
**Scheduled.** 0.76 (ROADMAP, "Now").
**You can start now.** Nothing lands from this unit: no push, no commit on `main`. The owner rules on the look from your pictures.

## Measure

1. **Every surface of F-1 and the notice (A-1),** on both paths, at 100, 125, 150, 175 and 200 % text, left to right and right to left, in windows of 320, 480 and
   800 px. For each: is a long word cut, and what beside it is under 2 px wide or outside the window?
   - Two kinds of name: one long word, and ordinary words. The architect's probe is `.git-exclude/tasks/architect/rfc158-evidence/zz_cut.rs`, to read and
     not to copy.
   - Include the progress label, which was not measured, and a removable chip in a narrow parent.
2. **Show that your probe can see a cut and a vanished neighbor** (one planted case of each) before you report a "none".

## Prototype

- **R-1:** `WordOrGlyph` on every name. **Any label that is not cut today keeps its pixels:** compare frames, with the change and without it.
- **R-2:** the header and the breadcrumb wrap as the tab bar does. `LogicalRow::wrapping` exists and mirrors under right to left.
  - The header's order is title, menus, end controls. Say what you do with the filler that pushes the end controls to the far edge once the row wraps.
  - A separator stays with the crumb before it.
- **A-1:** the notice's buttons go below the message when they do not fit beside it.

## Answer, by measuring

- Does an open menu sit under its own title when that title is on the second line, in both directions? What does the page below do as the header grows?
- Do Tab, the arrow keys in the header, F6 and focus after a press keep their order?
- Which of the examples change at all, at 100 % text in their own windows? The answer should be none; name any.
- What does the header look like at 320 px and 200 %, the worst case?

## Pictures for the owner

The header, the breadcrumb and the notice, before and after: 480 and 800 px, 100 and 200 %, left to right, and one of each right to left. Put them in one sheet, labeled in
plain words. Under each say what the reader could not reach before.

## Not to do

- No ellipsis, no sideways scrolling, no limit on the title's width: the RFC weighed them.
- `snora::control`'s content is the application's. Do not touch it.
- No real windows. Never touch the owner's settings. Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak.

Send `.git-exclude/review-request/rfc158-unit0/README.md`, with `evidence/`.
