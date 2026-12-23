# RFC-158 — A long name is cut, and hides what comes after it

**Status.** **Accepted 2026-12-23 (owner): "Yes. Accepted."** Q-1 to Q-3 as suggested. Unit 0:
`rfcs/handoffs/158-a-long-name-is-cut-and-hides-what-comes-after-it/unit0-handoff.md`. Amended the same day (A-1, below). Proposed 2026-12-23 (architect).

**Raised.**
- **F-1** by RFC-155's Unit 0 (A-048, 2026-12-19), and scoped by the owner for 0.76 (2026-12-23).
- **F-2** while that scope was verified against the owner's principles, the same day. It is the larger of the two.

**Release target.** 0.76 if it is ruled and built by then. It never holds the cut.

---

## The findings

Measured on `main` at `a2c2189`, 2026-12-23, tiny-skia, with CI's fonts, by a probe that was not committed
(`.git-exclude/tasks/architect/rfc158-evidence/zz_cut.rs`). F-1's first rows are RFC-155's.

### F-1. One word wider than its room is cut, on every name but a few

A file name, a path, an address or a long compound word is drawn on one line, and the rest of it is not shown. Nothing marks the cut.

| | Surfaces |
|---|---|
| **Cut** | every `design::button` and a notice's action buttons; all three chips' labels; tab labels; crumbs; menu titles and menu items; the header's title |
| **Same code, not measured** | the progress label |
| **Shown whole** (breaks inside the word) | toasts, notices, tooltips, side bar names, form control labels, links |

The book named seven, and missed the tag and the removable chip, a notice's buttons and a menu's title.

**RFC-105 left the bars out on purpose:** a tab, crumb, menu or header label "shrinks to its text, so it does not clip at a width". That
holds only while the bar has room. It does not at 200 % text, or in a narrow window.

### F-2. A long name takes all the room, and what comes after it disappears

**It needs no unusual word.** The header's title here is "Quarterly results for the northern region, second revision", with two menus and one
end control, on the engine path (the design path builds the same row, and Unit 0 measures it):

| Window | Text | Shown | **Gone** |
|---|---|---|---|
| 800 px | 100 % | everything | |
| **800 px** | **200 %** | the title, the first menu, a sliver of the second | **the end control** |
| **480 px** | **100 %** | the title | **both menus and the end control** |

- **Gone means 0 px wide.** A pointer user cannot reach them, and nothing says that they exist.
- **The breadcrumb does the same.** With one long word in the trail, in a 320 px window, **the last crumb, the page the reader is on, is 0 px
  wide.** With the sentence above as a crumb, at 200 % in 800 px, it is 4 px wide.
- **The tab bar does not.** Since 0.71 it wraps onto another line when it does not fit.
- **The cause:** a row gives each child what is left. The first long name takes all of it.

**Why it matters most to snora's readers:** a person who sets 200 % text, or zooms a small window, is the one who loses the menus.

### Fixing F-1 alone would make F-2 worse

Let a word break anywhere, and the crumb squeezed to 0 px is drawn as a column of single letters: "Here" becomes 4 lines, one letter
each, and the bar 83 px tall (measured in a plain iced row). So the two are one RFC.

## Proposal

> **Every name snora draws is shown whole. It breaks between words, and inside a word only when it must. It never takes the room of what comes
> after it.**

**R-1. Every name breaks inside a word when it must** (`WordOrGlyph`, as the toasts do), on every surface in F-1's first two rows, on both paths.
- A label that fits, or that wraps between words today, does not change by a pixel. That is asserted.

**R-2. The header and the breadcrumb wrap onto another line when they do not fit,** as the tab bar does.
- **The header** keeps the title first; the menus, then the end controls, go to the next line when they do not fit beside it. The bar grows.
- **The breadcrumb** wraps between crumbs, and a separator stays with the crumb before it.
- **A name is broken only when it is wider than a whole line,** never because of what is beside it. So no column of letters.
- One rule for the three bars, and nothing to switch on.

**R-3. An application's own text is its own.** `snora::control` draws what it is given, and snora cannot change how that text wraps. The book gives the one
line to add: `.wrapping(Wrapping::WordOrGlyph)`.

**R-4. The book's sentence becomes the rule above,** in place of two lists of surfaces.

## What was weighed and not chosen

- **An ellipsis ("Quarterly res…").** It hides the text, needs a tooltip to give it back, and a tooltip on text that is not a control has no
  keyboard route.
- **Scrolling a bar sideways.** It hides controls, and WCAG 1.4.10 (reflow) is about not needing that.
- **Limiting the title to a share of the header.** It keeps the menus, but it needs a number nobody can predict, and the title still wraps early
  when there is room.
- **Telling applications to keep names short.** They do not choose them: a title is often a file's name, and the reader chooses the text size.

## Units

**Unit 0, measurement and prototype; nothing lands.**
- Every surface in F-1, on both paths, at the five text steps, both directions: what is cut, and what is pushed out.
- R-2's prototype for the header and the breadcrumb: pictures at 320, 480 and 800 px, at 100 and 200 %, left to right and right to left.
- What moves with it: a menu's dropdown opens under its own title when that is on the second line; Tab, the arrow keys and F6 keep
  their order; the page below starts under the taller bar.
- Whether ordinary windows change at all: the examples' headers and trails, pixel for pixel.

**The look is ruled by the owner on Unit 0's pictures. Then Unit 1 builds it,** with each test shown failing first.

## Checked against the owner's principles

- **Accessible by default:** no application has to do anything, and the readers who enlarge text gain most.
- **Nobody can misunderstand it:** one rule in place of two lists.
- **Robust:** no length of name can remove a control from the page.
- **Less is more:** no new API, no setting, no number to choose.
- **Correspondence:** no letter. The migration guide says that a bar which did not fit is now taller.

## Questions for the owner

- **Q-1.** Is the rule as quoted, for F-1 and F-2 together? *Suggested: yes.*
- **Q-2.** Do the header and the breadcrumb wrap onto another line, as the tab bar does, and not end in an ellipsis? *Suggested: yes.*
- **Q-3.** May Unit 0 start as soon as this is accepted, with the look ruled on its pictures? *Suggested: yes.*

## Amendment A-1 (architect, 2026-12-23): the notice obeys the same rule

Found while checking that 0.76's scope was complete. **A notice's action button takes the message's room.** At 200 % text in a 480 px window, with the action
"Open the settings page", the message is 1 px wide and cannot be read. With "Retry" it is 254 px wide.

- The accepted rule already covers it: a name never takes the room of what is beside it. So this adds a surface, and no new decision.
- **The notice's buttons go below the message when they do not fit beside it.** A notice where they fit does not change.
- The owner sees it with the other pictures of Unit 0.

What is lost for want of **height** (a dialog, a side bar) is [RFC-159](../proposed/159-what-does-not-fit-is-gone-and-can-still-be-pressed.md).
