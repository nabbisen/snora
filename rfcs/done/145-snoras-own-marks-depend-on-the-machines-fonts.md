# RFC-145 — snora's own tick, chevron and × depend on the machine's fonts

**Status.** Done — shipped v0.69.0. Accepted 2026-12-04 (owner): Q-1 the font route, Q-2 Lucide's size, with the chevron floor ("I want our app kind
to the elder and the visually impaired"). Built in `165cc23`; ships in 0.69.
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

**R-1. The tick, the chevron and the × never come from the machine's fonts.** snora draws them from a font of its
own, which it loads itself, in every build and on both renderers. They are identical byte for byte across the two
(amended 2026-12-04, from the font unit; the first wording, "drawn from shapes, never typed", ruled out the route
that turned out best). The code lives in `snora-interaction`, below every caller.

**R-2. Each keeps its meaning and its place:**
- the same size rule as today (the tick and the chevron at the size of the text beside them; the × in its 24 px target
  or larger);
- the same colour rule (RFC-135, held at 3:1, swept);
- mirrored under RTL only where the shape has a direction. The tick, the × and a down-pointing chevron have none, so
  they are drawn the same in both directions.

**R-3. The × is made more legible.** Its ink reaches the size of Lucide's "X" at the same text size: 10 to 11 px at the
toast's size, at scale 1, where today's is 6 to 10 px depending on the font. The target does not change.

**R-4. A shape can only be drawn if both renderers can draw a diagonal line.**
*(The four candidates below are the RFC's first list. The second unit found a fifth, snora's own font, which
needs no drawn diagonal: see "Unit 0 results".)*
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

## Unit 0 results (2026-12-03 and 2026-12-04)

Two units, reviewed in `.git-exclude/reviewed/rfc145-unit0/` and `.git-exclude/reviewed/rfc145-unit0b/`.

| Route | Both renderers | Clean | Cost | Verdict |
|---|---|---|---|---|
| 1. mesh | **no:** tiny-skia draws no meshes | on wgpu | +896 B | out |
| 2. canvas | yes, with `iced_tiny_skia >= 0.14.1` | yes | `widgets_diff_bytes` at 152 % of the bar; 6 crates | over budget |
| 3. svg | yes | yes | +1.9 MB in every application; 34 crates | **a security regression:** `rustybuzz`'s advisory onto every build's path |
| 4. quads | yes | stepped, or seamed at 1.25 and 1.5 | +256 B | rougher than today for every reader |
| **5. snora's own font** | **yes, byte-identical** | yes, anti-aliased as text | **+2,176 B engine; no crate** | **suggested** |
| (keep the characters) | yes | where the font has them | nothing | marks differ by machine, and can vanish |

**The font route, as measured:**
- **The font:** 1,028 bytes, three glyphs. Family `snora-marks`, with a PostScript name, without which it is rejected
  silently. Code points in plane 16's private use area, U+10FD00 to U+10FD02, outside every font found here. Lucide
  and iced use the BMP's private area.
- **Loading:** snora loads it where a mark is first built, once per process (`std::sync::Once`), through
  `iced_graphics`'s public `font_system().load_font`. The application calls nothing. Measured: several windows, built
  during layout, text laid out before the first mark, the application loading its own fonts first or after, and the
  test rig.
- **With no system fonts** it draws the same pixels; today's tick and chevron draw nothing there.
- **If loading fails,** a machine with system fonts shows a missing-glyph box, and one without shows nothing. It never
  shows another font's mark.
- **Size:** engine +2,176 B. `widgets_diff_bytes` −896 B (73 % of the bar). No new crate; `snora-interaction` names
  `iced_graphics` directly, and the tree holds one.
- **Reproducible:** generated by a standard-library Python script holding the outlines. `--check` compares the
  committed file with the script's output, and was shown failing. Apache-2.0, snora's own shapes.
- **Not measured:** Windows, macOS and web. The rasterizer is the same crate; loading, hinting and wasm are unproven.

## What the build must do (if Q-1 takes the font)

- **Each mark announces its old character** ("✓", "▾", "×") to operations, so tests and selectors that find these
  controls by it keep working.
- **Per-glyph widths**, so each mark's box stays within a few pixels of today's. Today's already differs by machine.
- **The tests are rewritten against the drawn mark, never against the font's own numbers.** Each asserts, from the
  frame:
  - the shape, with ink inside the outline and none outside, which also rejects the missing-glyph box;
  - its place, centred in its target;
  - for the ×, R-3's size.

  The reference outline is written in the test, not imported from the generator.
- **No mark's ink is smaller than today's in any direction** (owner, 2026-12-04: "I want our app kind to the elder and
  the visually impaired"). Measured on CI's fonts at 16, 24 and 32 px and four scales. **The chevron is a filled
  triangle at least 0.6 em wide and 0.53 em tall.**
- **Gates:** the generator's `--check`, and `cargo tree --invert iced_graphics --depth 0`, which errors on two copies.
  The first ruling, `cargo tree -d -i`, lists unrelated duplicates and cannot fail.
- **Every place is read with the machine's fonts removed.** A shape test cannot tell a typed ▾ from snora's; a typed
  character draws nothing there.
- **A real window** on X11, both renderers, capturing the eight places.
- **The public name** for the mark is `MarkGlyph` (variants `Tick`, `Chevron`, `Cross`), beside `Glyph`, in the "not
  for applications" tier.
- **The book:** `accessibility.md` and `icons.md` say the marks come from snora's own font. The untested platforms
  are a stated limit.

## Questions for the owner

- **Q-1. Which route. Suggest: snora's own font (route 5).** It is the only route that is the same on every machine
  and both renderers, clean, small, and adds no dependency. The first suggestion was "keep the characters". It was the
  best of routes 1 to 4, on cost, and because no desktop reader was known to be affected. A route costing about 2 KB
  removes that reason. Keeping them leaves marks that differ by machine and can vanish. RFC-143 already ruled that a
  mark that can vanish cannot be relied on.
- **Q-2. How large the ×'s ink should be. Suggest: Lucide's "X" at the same size** (R-3). The font reaches it.
- **Q-3. When. Suggest:** alongside 0.69, as its own commits, reviewed separately from RFC-144's step 1.

## Correspondence

None now. logolig asked for no reply. The 0.69 release news says what changed, and credits them.
