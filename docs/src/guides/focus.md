# Where focus goes

Focus is the control the keyboard acts on. This page says where it goes when something happens, what your application can
declare, and the limits. The keys themselves are in the [Keyboard map](keyboard.md).

| After | Focus |
|---|---|
| a modal closes | back to the control that had it, unless the page now has another number of controls or you moved it. A header menu title or a tab or side bar item of snora's gets it back **even if the page changed** |
| a header menu closes, by Escape or by an item chosen | back to its title, if the title had it, however many controls the page has by then |
| the focused control goes away (a chip removed, a notice dismissed, a toast closed) | [its nearest neighbour in the same group](#when-the-focused-control-goes-away), or nothing |
| the focused control is disabled (by you, or by its own press) | [**nothing is focused**](#when-the-focused-control-is-disabled); Tab carries on from it |
| a control that declares [`keeps_focus(id)`](#a-control-that-stays-declares-it) shows or hides others | **it keeps focus**, wherever it now is |
| a tab or a side bar item of snora's is pressed, and the view switches | **it keeps focus**, however many controls the new view has |
| rows arrive, leave or move with no press, and the focused control has **an id that stays the same**, or the rows are a **`snora::list`** | **it keeps focus**, wherever its row went. Without either: [where iced leaves it](#rows-that-arrive) |
| a toast elsewhere expires | stays where it was |
| a shortcut | taken away; Tab carries on from the shortcut's target |
| a click | taken away, unless the click is on the control that has it; no control gets it. Tab carries on from the clicked control, or from the top if the click was on none |

**Your own focus wins.** If your `update` moves focus itself, snora leaves it there.

**A pressed tab, side bar item or menu title keeps focus, even when its own label changes. If the press changes the bar
itself, focus stays on the item with the same name, or nowhere.** snora knows these items by their place and their names.
Where another item has moved into the place, where a label changed **together with** other items of the bar, or where the bar
is gone, **nothing is focused**, rather than an item the reader did not choose. An item replaced in its place, with every
other one named as before, cannot be told from a renamed one, so it has focus. Two items with the same name cannot be told
apart.

## When the focused control goes away

> **Focus moves to its nearest neighbour in the same group: the next one, or else the previous one. Otherwise, nothing is
> focused.**

Removing a chip moves focus to the next chip's label, not its ×, so pressing Enter again cannot chain into removing more.
Dismissing a notice moves focus to the control after it. Closing a toast moves focus to the next toast's ×. Pressing an
ancestor breadcrumb other than the root keeps focus in the breadcrumb bar; pressing the root, which becomes the only crumb,
leaves nothing focused.

What the two sentences mean exactly:

- **"The same group"** is the innermost container that held the control and is still there: a chip row, the toast stack, the
  breadcrumb bar, your list. It never reaches beyond its layer (the page, a sheet, a dialog, the toasts). **If your container
  is left with no control in it, snora treats it as gone,** and focus moves to the nearest control in the container around it.
- **"Otherwise"** is when the group has no control left, or snora cannot tell which controls went: you removed more than the
  pressed control, such as a row with both Edit and Delete, or the focused target is not a snora control. Leaving nothing
  focused is the safe answer. An inherited focus is what would let one more Enter press a control nobody chose.
- **A press that leaves the count unchanged** returns focus to the pressed control's place **only if that place still holds
  the pressed control's own state**. A control replaced by one of the same kind in the same place (Play becoming Pause)
  therefore keeps the focus, as a reader expects.

The known limits. In each, the answer is "nothing is focused" unless the entry says otherwise:

- **A press that disables only other controls, and leaves the pressed one enabled,** reads as controls that went away.
  Declare [`keeps_focus(id)`](#a-control-that-stays-declares-it) on the pressed control and it keeps focus.
- **A press that also adds or removes controls earlier in the page** than the group: snora can no longer match the group. If
  you need the neighbour there, set focus yourself.
- **Removing a different item from the one focused, in your own list,** can move focus to another control, because iced keeps
  widget state by position. Use a [`snora::list`](#a-snoralist-every-row-keeps-its-own-state), or give the controls ids.
- **A removal that arrives after a frame was drawn** passes the pressed look along with the focus, until the key is let go.
  Declare `keeps_focus(id)` where the control stays, or use a `snora::list`.

## When the focused control is disabled

> **A control that is disabled lets go of focus. Nothing is focused, and the next Tab carries on from that control. Enabling
> it again does not give focus back.**

It is the same whether your `update` disabled it or the reader's own press did (*Save* that disables itself while it saves),
and for a `snora::text_input` as for a control. Tab goes to the control after it and Shift+Tab to the one before, going round
at the ends. F6 counts from the disabled control's zone.

- **After a press that disables its own control, one more Enter presses nothing.**
- **A dialog that closes over it:** if the control had focus when the dialog opened and is disabled by the time it closes,
  Tab carries on from it. If it is enabled again under the dialog, the dialog gives focus back.
- **A control with an `id` does not get focus back either,** and nor does one that you focused by a task.
- **A button that stays enabled and says what is missing is usually better** than one that is disabled: a reader who cannot
  see why a button does nothing has nowhere to look. See
  [Say what is missing, instead of disabling](../design/recipes/say-whats-missing.md).

## A control that stays declares it

**A control that shows or hides others after it** (a disclosure such as "Advanced settings", a tree node, a "show details"
row) **says so with `keeps_focus(id)`.** After a press from the keyboard, focus stays on it:

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_keyboard.rs:keeps_focus}}
```

- **Name the item, not its place.** The control is found again by its id, wherever it now is, so controls added or removed
  before it do not matter. A row number would name a different node once a folder above it opens.
- **Without it, nothing is focused** after a press that changes how many controls can take focus. snora cannot tell a
  disclosure, which stays, from a control that went. Navigation you build from `snora::control` needs it too; snora's own tab
  bar and side bar do not.
- **If the declaration is wrong** (the control did go away), or two controls have the id, nothing is focused. Focus never
  goes to whichever control took its place.
- **It is `.id(id)` plus the declaration,** so `focus(id)` reaches the control too. A click is unchanged: it focuses nothing.
- **A control that replaces itself is not a disclosure.** "Show more" goes and leaves new items where it was. Do not declare
  it: focus the first new item by its id in the same `update`, and your focus wins.

## Rows that arrive

> **Give a control an id that stays the same, and focus stays on it when rows arrive.**
> **Or make the rows a `snora::list`, and every row keeps its own state, with no id on any of them.**

iced keeps a widget's state, and so which control has focus, by its place in the tree. Put rows in above the focused control
without a press (a feed, a background load, a filter, a re-sort) and focus stays in its place, which is now another row: the
next Enter presses something the reader did not choose. **If the focused control has an id that stays the same, snora puts
focus back on it, wherever its row went.**

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_keyboard.rs:rows_id}}
```

- **Which ids count.** An id you gave: `.id(..)` on `snora::control`, `text_input` or `text_editor`. It must be the same on
  every build, so name the row, not its place: its own key, not its index. **An id made in `view` (`Id::unique()`) is new on
  every build, so it counts as none.** Make an input's id once, in your state. **An id on two controls cannot say which was
  chosen:** nothing is focused, rather than another control.
- **A reader who pressed Escape in an input has let go of it,** and rows arriving do not give it back.
- **Following never scrolls.** Rows arriving never move the page; a control pushed out of view keeps focus there, and the
  next Tab scrolls to where it goes.
- **The caret of a followed input goes to its end.** The caret lives in the widget state iced paired by place, and snora
  cannot read it. The text is yours and stays.

**The limit, plainly:** a control without an id that stays the same, **in rows that are not a `snora::list`**, above all one
of several with the same words (a "Delete" on every row), can keep focus on another row when rows arrive. snora cannot read
anything that tells those controls apart, so it does not guess. **In a debug build snora says so:** once per control, on
standard error, naming the fix.

**Every control of snora's that an application can name takes an id:** a `design::button` (every variant), a chip
(`chip::filter`, and `chip::removable` with one for the label and one, `remove_id`, for the ×), the form controls,
`snora::control` and `snora::design::control`. A toast's close mark stays on its own toast, and is named from the toast's id
(`snora-toast-{id}-close`). These are snora's own, are not followed, and the warning is never about them:

- **A notice's action and dismiss buttons.** A notice that arrives above a focused one can leave focus on another notice's
  button.
- **A menu's items,** and the trigger of a `render_menu` of your own in your own tree.
- **The tab and side bar items** follow their own rule (a place, by name). **A breadcrumb's crumbs** change on a press, not
  under the reader.

### A `snora::list`: every row keeps its own state

`snora::list(items, key, view)` is a column that names each row by a key you give. **Each row keeps its own state (focus,
caret, scroll, open or shut) at every change:** rows put in above, taken out, re-sorted, swapped or filtered, with no id on
any control, and in every kind of control, including the ones that cannot take an id.

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_keyboard.rs:rows_list}}
```

- **The key is `Hash + Eq + Clone + 'static`,** and it comes from the item with the row, so a row cannot be given another's
  key. A row that no item gives (a header, an input as the last row) is added with `.push(key, element)`, of the same key
  type: an enum with a variant for it, as above.
- **Build the list always; an empty list is fine.** A list that appears together with its first row cannot keep that row's
  state: the row is new, and so is the list.
- **A row that moves between two lists starts afresh.** A key belongs to one list; in the other it is new, and nothing is
  focused. An id follows it, as above.
- **Give every row its own key.** Two rows with one key cannot be told apart, so both start afresh at every change, and
  nothing is focused rather than the wrong row. A debug build says so, once per list, naming the rows by position.
- **A closing dialog gives focus back to the row by its key,** wherever the row went.
- **iced's `keyed_column` is not enough for rows that change.** It keeps a row's state when rows are put in at the start or
  taken out, and gets rows put in in the middle or at the end, a re-sort and a swap wrong. A plain `column` gets every one of
  those wrong but an append.
- **A list is not a focus target and takes no key of its own.** Tab moves through its rows' controls in row order.

## Focus is scrolled into view

**Focus that moves without the pointer is scrolled into view, with nothing to call:** Tab and Shift+Tab, F6, a removal, a
closing dialog or menu, a menu's arrows, and your own `focus(id)`, `focus_next` and `focus_previous`. Every scrollable around
the focused control moves by the least distance that shows the control and its focus ring. A control already in view moves
nothing. One too large for its scrollable shows its top and its start side.

- **A pointer press never scrolls.** The reader pressed what they could see.
- **Closing a dialog or a menu is a move,** even when it was closed with the pointer: the page scrolls to show the control
  focus goes back to.
- **Rows added around the focused control never move the page. The one exception: a `keeps_focus` control pressed from the
  keyboard is in view afterwards.**
- **After a removal from the keyboard,** the control focus goes to is in view, **unless the same press puts as many controls
  back as it took:** snora cannot see that anything went.
- **An `on_scroll` handler of yours** hears snora's scroll as it hears the reader's.
- **An input is told from another by its `id`,** and by where iced keeps it. Make an input's id once, in your state, not in
  `view`: an id made anew on every `view` makes the focused input another one each time, and it is pulled back into view after
  each message.

The limits:

- **A menu can still cover a focused control,** so WCAG 2.4.11 is not claimed in full. Toasts stand aside from it, with
  [three exceptions](../getting-started/04-toasts.md#a-toast-does-not-cover-what-the-keyboard-is-on).
- **A focus task of yours that completes later, with no message in front of it, is not drawn until the next event.** iced
  asks for no redraw after an operation. (`focus_zone` asks for one.)
- **`focus(id)` on an input that has taken the focused one's place does not scroll, where the inputs have no id that stays
  the same.** snora cannot tell that from rows added.
- **A widget of your own that moves focus between its own states in `update`,** with no operation and no press, may be moved
  back, if the control it moved focus from has an id that stays the same. Move focus with `focus(id)`, which wins.
- **A widget that is not snora's reports no ring,** so a ring it draws outside its bounds is cut at the edge of the
  scrollable. A control flush with the edge of the scrolled content cannot show that side of its ring either: give the
  content some padding.
- **A control too wide for its scrollable shows the page's start side,** even inside a part of your own laid out the other
  way (a `row_dir` section).
- **Focus inside an overlay of your own widget** is not seen.
- **Every widget's `operate` runs once per frame,** your own included. It must have no side effects, and a focus target it
  registers must keep its state from frame to frame.
- **Not measured:** Wayland, Windows, macOS, the web, touch.
