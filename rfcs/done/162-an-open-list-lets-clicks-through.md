# RFC-162 — An open list lets clicks through between its items

**Status.** Done — shipped v0.78.0. Accepted 2026-12-27 (owner): "Accepted." Q-1 and Q-2 as suggested. Unit 0: `rfcs/handoffs/162-an-open-list-lets-clicks-through/unit0-handoff.md`. Proposed the same day (architect).
**Amended 2026-12-27 after Unit 0 (owner): "Accepted as recommended."** Unit 1: `rfcs/handoffs/162-an-open-list-lets-clicks-through/unit1-handoff.md`.

**Raised.** By knotra, 2026-12-27, on 0.72, for the select. Reproduced the same day on 0.77.0, for the select and for a header's menu.

**Release target.** 0.78 if it is ready. **It does not hold the cut.**

---

## The finding

**In an open list, only the words are the item.** Each item is as wide as its own label, and the card is as wide as the longest. On the rest of the card, to the side of a short label, there is nothing of the list's.

Measured on 0.77.0 (headless, three labels, "Light", "A much longer option label" and "Dark"; one click on every 4 px of the area the items span):

| Open list | Clicks that choose an item | Clicks beside a label | What those do |
|---|---|---|---|
| select, without `on_close_menus` | 835 | 660 (44 %) | **press what is under the list** |
| select, with `on_close_menus` | 835 | 660 (44 %) | close the list, and choose nothing |
| header menu, without `on_close_menus` | 697 | 660 (49 %) | **press what is under the menu** |
| header menu, with `on_close_menus` | 697 | 660 (49 %) | close the menu, and choose nothing |

Right to left gives the same within 7 clicks.

- **The first is not safe:** the reader aims at a row of a list and presses a control that the list hides.
- **The second is a surprise:** the reader aims at a row, and the list goes away without an answer.

**The cause.** iced gives a press to the page whenever the overlay says that it has nothing under the pointer, and snora's list says so wherever no item is.

## Proposal

> **An open list owns its whole card, and an item is a whole row.**

**R-1. A row is as wide as the card.** What a click chooses, the highlight under the pointer and the focus ring are all the same rectangle. The labels stay where they are, at the start edge, and the card stays as wide as its longest label.

**R-2. The card keeps every press on it.** A press on the card that is on no row (its edge, beside the scrollbar) does nothing: it does not reach the page, and it does not close the list. The page shows no hover beneath the card.

**R-3. It holds for every list snora draws,** with and without `on_close_menus`: the select, a header's menu, and a menu in a layer of its own.

**There is no setting, and an application changes nothing.**

## Amended after Unit 0 (2026-12-27)

Unit 0 showed that R-1 holds: in 144 of 144 cases every row is as wide as the card, and no card and no label moved. R-2 holds too. A wheel turn over a menu in a layer of its own stops reaching the page with R-1 alone.

**A-1. A menu's row shows the same highlight as a select's.** R-1 says that the highlight is the row, and a menu's row had none: it looked the same at rest, under the pointer and pressed. It takes the style that a select's row has, on both paths. A menu's
**title** does not change.

**A-2. Under right-to-left, a header menu's labels stand at the start edge,** which is the right, as a select's do and as RFC-133 put the items of a menu in a layer. The header's dropdown had been missed. **It is the one place where a label moves.**

## What was weighed and not chosen

- **R-2 without R-1:** the wrong press goes away, and a click on a row still does nothing. People click a row, not its words.
- **R-1 without R-2:** the edges of the card would still let a press through.

## Units

- **Unit 0, measurement and prototype:**
  1. The table above for a menu in a layer of its own, which has not been measured.
  2. A prototype of R-1 and R-2. **The card must not grow to the window's width** (in iced, a child that fills makes its column fill), and a long label must still wrap as it does today, at 100 % and 200 % text, with Japanese labels, in both directions.
  3. A list that scrolls: the rows, the ring and the scrollbar beside each other, and the wheel over the card.
  4. **A select in an application that never set `on_close_menus`:** what a press outside the open list does today, and whether the select's own close message could cover the page without it. Measure and report; this RFC does not decide it.
- **Unit 1:** R-1 to R-3, with the tests and the book.

## Checked against the owner's principles

- **Safe:** a press never reaches a control the reader cannot see.
- **Nobody can misunderstand it:** what is highlighted is what is pressed.
- **Accessible by default:** the target is the whole row, which helps everyone whose pointing is not exact, and nothing has to be turned on.
- **Less is more:** no setting and no new name.
- **Correspondence:** it needs no letter to every team; knotra asked and gets an answer.

## Questions for the owner

- **Q-1.** Is an item as wide as the card (R-1)? *Suggested: yes.*
- **Q-2.** Does the card keep every press on it, without closing the list (R-2)? *Suggested: yes.*
