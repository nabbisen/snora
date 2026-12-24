# RFC-159 — What does not fit is gone, and can still be pressed

**Status.** Done — shipped v0.76.0. **Accepted 2026-12-23 (owner): "Yes. Accepted."** Q-1 to Q-5 as suggested. Unit 0 is reviewed (2026-12-24);
Units 1 to 3: `rfcs/handoffs/159-what-does-not-fit-is-gone-and-can-still-be-pressed/units1-3-handoff.md`. Proposed 2026-12-23 (architect).

**Raised.** By checking whether 0.76's scope was complete against the owner's principles (owner's question, 2026-12-23). RFC-158 had
shown that a bar loses what does not fit, so the other surfaces that hold several things were measured.

**Release target.** 0.76. **It is the first thing in 0.76, and 0.76 is not cut without it** (Q-4).

---

## The findings

Measured on `main` at `e391e67`, 2026-12-23, tiny-skia, with CI's fonts (`.git-exclude/tasks/architect/rfc159-evidence/zz_fit.rs`).

### F-1. A dialog taller than the window loses its buttons, and the keyboard still presses them

A confirmation dialog, 360 px wide, in an 800 × 600 window: a title, a message, *Delete*, then *Cancel*. On both paths:

| Message | 100 % text | 150 % | 200 % |
|---|---|---|---|
| 56 words | both buttons shown | both shown | **both 0 px tall** |
| 112 words | both shown | **both 0 px tall** | **both 0 px tall** |

- **A pointer user cannot answer the dialog.**
- **A keyboard user answers it blind.** Tab focuses *Delete*, and **nothing on the screen changes**. Enter then sends *Delete*.
- **It is worst for the readers who enlarge text,** on the one surface that exists to prevent a mistake.

### F-2. A side bar with more items than room loses the last ones, at the default text size

Names beneath the icons, the default form, design path:

| Window | Text | Items | Shown whole | **0 px tall** |
|---|---|---|---|---|
| 800 × 600 | **100 %** | 10 | 7 | **3** |
| 800 × 600 | 200 % | 10 | 6 | **4** |
| 480 × 640 | 100 % | 10 | 7 | **3** |

**Tab still stops on each of them.** Focus is then nowhere to be seen.

### Why no test saw it

`size_sweep.rs` looks for "a control out of reach", but every scene it draws fits. None is crowded.

**A sheet and a menu do not have the fault:** both scroll what does not fit, and focus scrolls into view (0.69, 0.71).

## Proposal

> **Nothing snora draws disappears because there is no room for it, and nothing that cannot be seen can be pressed.**

**R-1. A dialog that does not fit scrolls,** as a sheet does: the card is never taller than the window, focus scrolls into view, and Page Up, Page Down,
Home and End work as they do in a sheet. A dialog that fits does not change by a pixel.

**R-2. A side bar that does not fit scrolls,** in the same way. One that fits does not change by a pixel.

**R-3. A control with no visible size cannot be pressed or focused.** A snora control laid out 0 px wide or tall is skipped by Tab and
ignores Enter, Space and shortcuts, wherever it is.
- R-1, R-2 and RFC-158 remove the cases we know. This one holds for an application's own layouts too, and for the next case nobody has thought of.
- It is a last defense, and not the fix: a control that is skipped is also out of reach. So a debug build says it, once, naming the control.

**R-4. The size sweep draws crowded scenes:** more than fits, for every snora surface that holds several things. It is shown failing on today's code first.

## What was weighed and not chosen

- **Keeping a dialog's buttons fixed at the bottom while the message scrolls.** It is a better look, but a dialog's content is one element to
  snora, which cannot tell the buttons from the rest. It would need a new API that an application must use, so the readers of every other
  application would keep the fault. It can be added later if an adopter asks.
- **Shrinking the text to fit.** The reader asked for that size.
- **Only telling applications to add a scroll area.** Safety cannot depend on remembering to.

## Units

- **Unit 0, measurement and prototype:** the crowded scenes of R-4, on both paths, both directions and the five text steps. Pictures of a scrolling dialog
  and side bar. What an application that already puts its own scroll area, or content that fills the height, inside a dialog gets.
- **Unit 1:** the dialog (R-1). **Unit 2:** the side bar (R-2). **Unit 3:** the last defense and the sweep (R-3, R-4).

## Checked against the owner's principles

- **Safe:** nobody confirms what they cannot see.
- **Accessible by default:** no application has to do anything.
- **Nobody can misunderstand it:** a dialog, a sheet, a menu and a side bar all answer "too much" in the same way.
- **Less is more:** no new API and no setting.

## Questions for the owner

- **Q-1.** Is the rule as quoted? *Suggested: yes.*
- **Q-2.** Do the dialog and the side bar scroll what does not fit, as the sheet does? *Suggested: yes.*
- **Q-3.** Is a control with no visible size neither focusable nor pressable, anywhere (R-3)? *Suggested: yes.*
- **Q-4.** Does 0.76 wait for this RFC's Units 1 to 3? *Suggested: yes. The other items ship with it if they are ready.*
- **Q-5.** Are the teams told now, or with the release that fixes it? *Suggested: with the release. It is not new, the accessibility guide says now what to do, and one
  letter then gives them the fix as well.*

## Made exact at acceptance (architect, 2026-12-23)

Checked once more against the owner's principles. Nothing in the ruling changes; two sentences could be misread:
- **"No visible size" in R-3 is the control's own size after layout.** A control scrolled out of view has its size, still takes focus, and is scrolled to. Otherwise the rule would
  take controls away from the keyboard, which is the opposite of its purpose.
- **An application whose dialog already scrolls, or fills the height, must not break on the upgrade.** Unit 0 measures it before the shape is fixed.

## Amended after Unit 0 (architect, 2026-12-24)

Unit 0 measured 1560 crowded cells, and in 664 of them Tab stops on a control that nobody sees. The prototype leaves none at 0 px, and what fits keeps its pixels. Each of these holds the
accepted rule where the measurement found that the text did not reach:
- **A-1. A menu drawn inline scrolls too** (`render_menu` outside the header, as a context menu is): of 40 items, 28 to 35 were 0 px tall.
- **A-2. A side bar shows its active item** when it first appears and when the active item changes. A bar that the reader scrolled is otherwise left alone.
- **A-3. R-3 lands after RFC-158's Unit 1,** and 0.76 waits for that unit too (owner, 2026-12-24). Until the header, the breadcrumb and the notice wrap, a menu title or a dismiss button that has
  no room is reached only by the Tab stop that R-3 takes away.
- **A-4. A dialog that scrolls may be as tall as the window.** A sheet leaves a strip of dim because it covers the window from side to side; a dialog keeps its sides.

**Recorded as a limit:** the scrollbar is on the right under right-to-left too, as the sheet's is.

**Recorded as a limit (owner, 2026-12-24: "Yes to both."): a tab bar does not scroll.** It wraps, and with very many tabs it is taller than the window. 20 tabs with short names are whole at every text size in 800 × 600 and 480 × 640 px;
of 24, the last few are below the edge at 175 and 200 % in the smaller window. The accessibility guide says so, and the ROADMAP names the trigger: an adopter needs more tabs than fit.
