# RFC-145 — snora's own tick, chevron and × depend on the machine's fonts

**Status.** Proposed.
**Raised.** 2026-12-01, from logolig's letter on 0.67.0
(`.git-exclude/upstream/receive/0.67.0/logolig-to-snora-text-glyph-marks-2026-11-30.md`). The owner asked for this
RFC on 2026-12-01.
**Release target.** Written during 0.68. Built alongside 0.69, beside RFC-144's first step.
**Priority.** Not broken now: every state these marks show is also shown another way (below). But they depend on the
machine's fonts and are small, and both of those matter most for the readers RFC-144 is for.

---

## The finding

- **Since RFC-139 (0.66), four marks snora draws for itself are text characters in the text's own font:**

  | Mark | Where | Character |
  |---|---|---|
  | the checkbox tick | `snora-widgets/src/form.rs:280` | "✓", U+2713 |
  | the pick-list and select chevron | `form.rs:281` | "▾", U+25BE |
  | the toast's close mark | `snora/src/toast.rs:340` | "×", U+00D7 |
  | the removable chip's mark | `snora-widgets/src/design/chip.rs:117` | "×", U+00D7 |

- **A character the machine has no font for is not drawn as itself.** RFC-143's Unit 0 measured that snora's
  renderers then draw nothing at all, with no box. logolig's headless renderer draws a boxed "?" for the tick.
  - RFC-139's Q-3 said: "✓" and "▾" are in common desktop fonts but are not universal, and drawing them as shapes,
    if ever needed, is a separate RFC. **This is that RFC.**
- **What is lost today, if the tick is missing:** nothing that cannot be read some other way. A checked box is also
  filled with the accent (7.54:1 against the unchecked fill in Light, as logolig measured). But it then says "checked"
  by fill alone, where it was meant to say it by fill and by tick. And it says it differently on different machines.
- **The × is small.** At 1.125 em (RFC-115's amendment) its ink is about 7 px across inside a 24 px target. Lucide's
  "X" in 0.65 was about 11 px. logolig reads this as a loss for older readers.
- **The principle is already set:** RFC-143's status marks are "drawn, not typed", because a mark that can vanish
  cannot be relied on. The tick, the chevron and the × are marks of exactly the same kind.

## What this RFC does not do

- **It does not use Lucide when the host has loaded it,** which was logolig's wish:
  - snora cannot know whether a font was loaded, since iced 0.14 has no query for it (RFC-139, Q-2);
  - a Cargo feature that switched it would break RFC-139's principle: a feature never changes how snora draws;
  - a host setting would leave the font-free case as it is.

  One drawn mark serves both cases.
- **It does not change the application's own icons** (`Icon`, `icon_element`). Those are the application's choice.

## Proposal

**R-1. The tick, the chevron and the × are drawn by snora from shapes, never typed,** in every build, on both
renderers, in the same pixels. The code lives in `snora-interaction`, beside `mark.rs`, below every caller.

**R-2. Each keeps its meaning and its place:**
- the same size rule as today (the tick and the chevron at the size of the text beside them; the × in its 24 px target
  or larger);
- the same colour rule (RFC-135, held at 3:1, swept);
- mirrored under RTL only where the shape has a direction. The tick, the × and a down-pointing chevron have none, so
  they are drawn the same in both directions.

**R-3. The × is made more legible.** Its ink grows from about 7 px to a figure Unit 0 measures and the review rules.
The suggestion is the ink of Lucide's "X" at the same size, which logolig compared against. The target does not
change.

**R-4. A shape can only be drawn if both renderers can draw a diagonal line.**
- RFC-143's rounded rectangles cannot draw one, and a tick, a chevron and a × all need one.
- **This is the open technical question, and Unit 0 answers it before anything is designed.** The candidates:
  1. **A custom widget that draws triangles** (iced's `advanced` mesh drawing). It needs to be measured on both wgpu
     and tiny-skia.
  2. **iced's `canvas` feature** (path strokes). It was removed in RFC-088 as unused, so turning it back on costs
     build time and binary size, against the budgets.
  3. **iced's `svg` feature with built-in SVG data.** Today it is behind `svg-icons` only. Turning it on for everyone
     adds `resvg` to every build, against the budgets.
  4. **Small axis-aligned quads in steps.** This works everywhere and costs nothing to build, but it may look jagged at
     small sizes; the crops decide.
- **If no candidate is clean at a reasonable cost,** the RFC says so, the characters stay, and the limit is written
  down in `accessibility.md`. That is a valid outcome, not a failure.

**R-5. The book and the tests.**
- `accessibility.md` and `icons.md` say the marks are drawn.
- The sweeps assert which shape is drawn, not only that something is (lesson of RFC-139: a sweep proves visible, not
  right).
- A test asserts the marks are drawn on a machine with no font for "✓", "▾" or "×". CI can make that machine by
  loading no system fonts.

## Unit 0 (dev team, a measurement, no change promised)

1. **For each of R-4's four candidates:**
   - crops of the tick, the chevron and the × at 16 px, 24 px and 32 px of text, on both renderers;
   - the parity check's verdict;
   - the clean build time, and the change to the binary-size and build-cost budgets, measured against `main`'s last
     rows.
2. **The × today and Lucide's "X":** the ink of each, measured at the toast's and the chip's sizes.
3. **Today's coverage of "✓" and "▾" on CI's runner** (`fc-list ':charset=2713'` and the like), so the RFC states
   which machines are affected now.

## Questions for the owner (after Unit 0)

- **Q-1. Which drawing route,** from Unit 0's crops and costs? **Suggest:** the cheapest route that draws a clean
  diagonal on both renderers and stays inside the budgets. If none does, keep the characters and write the limit down.
- **Q-2. How large the ×'s ink should be.** **Suggest:** the ink of Lucide's "X" at the same size, inside an unchanged
  target.
- **Q-3. When.** **Suggest:** alongside 0.69, as its own commits, reviewed separately from RFC-144's step 1.

## Correspondence

None now. logolig asked for no reply. The 0.69 release news says what changed, and credits them.
