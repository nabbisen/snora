# Developer handoff — RFC-158 Unit 1: every name whole, and nothing pushed out beside it

**Governing RFC.** [RFC-158](../../accepted/158-a-long-name-is-cut-and-hides-what-comes-after-it.md), with its amendments.
**Scheduled.** 0.76, **which now waits for this unit** (owner, 2026-12-24): RFC-159's R-3 lands after it.
**You can start now.** The owner accepted the look of Unit 0's pictures on 2026-12-24.
**Start from** Unit 0's prototype (`e3a9f26`), and read its review result first: `.git-exclude/reviewed/rfc158-unit0/review-result.md`. Where this page differs, this page holds.

## Build

1. **R-1:** `WordOrGlyph` on every name, as prototyped.
2. **R-2:** the header and the breadcrumb wrap, as prototyped. The end controls are at the end edge of the line they land on.
   - **The current page lines up with the crumbs above it:** when it begins a line, its words start where theirs do, in both directions. (In the prototype they start 4 px before.) A trail on one line
     keeps its pixels.
3. **One wrapping row.** `FlowRow` becomes the only one: the tab bar and the notice's buttons use it, and `LogicalRow::wrapping` goes. It and the notice's row are `pub(crate)` in
   `snora-widgets`, and nothing is added to `snora-interaction`. The tab bar keeps its pixels.
4. **A-1, with the rule of A-2.** A notice's buttons go below the message when **either** is true:
   - a word of the message would be broken because of them; or
   - **the notice is then shorter.** If both are equally tall, they stay beside it.

   For the first, use the shaper's own breaking and not `split_whitespace`, which takes a Japanese sentence for one word: lay the text out with `Wrapping::Word` in the width beside the
   buttons, and see whether `min_bounds().width` is more than that width. Use the font, size and line height that the notice draws with. Thai has no word breaks for the shaper, so its
   buttons may go below early: say so in a comment.

   Buttons that need two lines keep the × at the end edge.

**Why the second condition.** With the prototype's rule, the message "Your changes were saved to the shared folder and will be sent when you are online." with "Open the settings page" at 200 %
is 125 px tall in a 560 px window and **499 px tall in a 640 px one**: a wider window made it a column of single words.

## Tests, each shown failing first

- Unit 0's grid as a guard, at a size that runs in seconds: no name cut, and no neighbor or control gone. Add a **Japanese** name for the notice, the header and the breadcrumb.
- **A wider window never makes a notice taller,** from 320 to 800 px at the five text steps. The prototype fails it.
- The menu under its own title on the second line, both directions. Tab and Shift+Tab in order on a wrapped header and trail.
- What fits keeps its pixels: the header, the trail, the notice and the tab bar.

## Measure, and say

- **The notices in the owner's pictures must come out as the owner saw them** (480 and 800 px, 100 and 200 %, and the right-to-left one). If the new rule changes one, stop and send it.
- What was open after Unit 0: a header of five menus, a header with no menus, a trail of seven crumbs, a notice with a title line, and wgpu (one thread).

## Pictures for the owner

The long message above with "Open the settings page" at 200 %, in 560, 640 and 800 px: the prototype's rule and this one. And one wrapped breadcrumb with the words in line. Label them in plain words.

## Not to do

- No ellipsis, no sideways scrolling, no limit on a title's width. No new API for applications and no setting. `snora::control`'s content is the application's.
- No real windows. **Never touch the owner's settings.** Builds and tests go through `.git-exclude/tools/heat-guard.sh`.
- A CHANGELOG entry under `[Unreleased]`, in the reader's words. The book is the architect's. **No push before the review.**

Send `.git-exclude/review-request/rfc158-unit1/README.md`, with `evidence/`.
