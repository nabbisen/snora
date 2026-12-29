# Keyboard map

Every key snora answers, the rules behind them, and what your application wires. The
designs are RFC-116 (keyboard access and shortcuts), RFC-119 (overlays), RFC-120 (focus
after a removal) and RFC-121 (a click does not focus).

## Tab

**`render` answers Tab and Shift+Tab, with nothing to wire** (0.77, RFC-161). Focus moves through every control on the page, through
the menus and lists that are open, and on to the toasts. A widget that takes Tab for itself, such as an iced `text_editor`
with a key binding for it, keeps the key.

**One kind of window needs a line: one that holds more than `render`,** or no `render` at all. Wrap its whole view, once:

<!-- not compiled: one line of an application's own `view`; the whole example is compiled on the Accessibility page and in the function's own documentation -->
```rust,ignore
snora::keyboard::answer_tab(stack![page, my_own_layer])
```

| The window holds | Without the wrapper |
|---|---|
| only `render` | everything works; the wrapper changes nothing |
| **a layer of your own stacked over `render`** | **Tab does not reach the layer's controls, and nothing says so.** `render` fills the window, takes the key, and cannot see the layer |
| your controls beside `render`, or padding around it | snora leaves the key to your application; a debug build says so once |
| no `render` | nothing answers Tab |

To use Tab for something else, take it in the widget that has focus, and give the reader another way out of that widget. An
`iced::keyboard::listen()` in your application does not hear a Tab that snora took. There is no setting to turn it off.

*Not known: whether a Wayland system sends Tab while a word is being composed (Japanese input, say).*

## What your application wires

Snora installs no subscription. **The shortcuts are yours to ask for,** from the same data your widgets get, and so is F6
([Accessibility](accessibility.md)):

<!-- not compiled: a fragment of an application's `view`, with its own bars -->
```rust,ignore
use snora::keyboard::{Digits, Escape, Shortcuts};

let shortcuts = Shortcuts::new()
    .side_bar(&side_bar)
    .tabs(&tab_bar, &on_tab_action)
    .crumbs(&crumbs, &on_crumb_action)
    .digits(Digits::Tabs); // the digit keys go to tabs, or to `Digits::SideBar`; one, never both

let layout = snora::AppLayout::new(body)
    .shortcuts(shortcuts)
    .escape(Escape { modal: Some(Message::CloseDialog), menu: None });
```

A route you leave out answers nothing. Without `.digits(…)`, no digit key does anything.

## The keys

| Keys (Windows, Linux) | Keys (macOS) | What it does | Needs |
|---|---|---|---|
| `Tab` / `Shift+Tab` | the same | Moves focus to the next / previous control. **Goes round** (0.78, RFC-163): after the last comes the first, and before the first the last | nothing (0.77); [one line](#tab) in a window that holds more than `render` |
| `Enter`, `Space` | the same | Presses the focused control, publishing exactly what a click publishes. **Held, it presses once.** With Ctrl, Alt or the logo key (`Cmd` on macOS) held it is not a press, and reaches your shortcuts; Shift does not count (0.62, RFC-130) | nothing |
| `Escape` (with or without modifiers) | the same | Closes the open overlay (a dialog, a sheet, then a menu) | a close message (below) |
| `F6` / `Shift+F6` | the same | Moves focus to the first control of the next / previous **zone** (header, sidebar, body, footer), from the zone that holds focus; wraps; nothing under a cover ([Accessibility](accessibility.md)) | `cycle_zones` and `focus_zone` (0.61) |
| `↓` / `↑`, `Home` / `End` | the same | **Inside an open snora menu:** the next / previous item (wrapping), the first / last. With nothing focused, ↓ is the first item and ↑ the last ([Menus](menus.md#the-keyboard-inside-an-open-menu-060-rfc-123)) | nothing (0.60) |
| `Ctrl+Tab` / `Ctrl+Shift+Tab`, and `Ctrl+PgDn` / `Ctrl+PgUp` | `Control+Tab` / `Control+Shift+Tab`, and `Shift+Cmd+]` / `Shift+Cmd+[` | Next / previous **tab**. **Wraps** from the last to the first, as browsers do | `.tabs(…)` |
| `Ctrl+1`…`Ctrl+9` | `Cmd+1`…`Cmd+9` | Tab *n*, or sidebar item *n*: whichever you chose with `.digits(…)`. `9` is the last; a digit beyond the count does nothing | `.digits(…)` and that destination |
| `Alt+↑` | `Cmd+↑` | The breadcrumb's parent: the crumb just before the current page | `.crumbs(…)` |

**Tab and Ctrl+Tab are different things, and both go round.** Tab moves *focus* through the controls; Ctrl+Tab changes the
*selected tab*. **↓ and ↑ inside a menu go round too.** So a reader is never stuck at an end, and never left with nothing focused: while
anything in the window can take focus, a press of Tab leaves something focused. With one control, focus stays on it. *(Until 0.78, Tab on
the last control took focus away and gave it to nothing, and the next Tab began at the first.)*

**The digits are the number row's physical keys,** so they work on every keyboard layout.
On a French AZERTY keyboard, `Ctrl+&`, the key marked 1, goes to destination 1. Named keys
(Tab, the arrows, Page Up and Page Down) are matched as named.

**macOS:** the macOS keys follow Apple's conventions, but **they have not yet been checked
on a Mac.** If one does not behave as this table says, please tell us (RFC-116's long-term
plan, L-8).

## Under right-to-left (0.63)

- **Tab, Shift+Tab, F6 and the tab shortcuts follow reading order** under both directions:
  start to end. Under `Rtl` that is right to left on screen. `Ctrl+Tab` goes to the declared next
  tab, which is the one on the left under `Rtl` (RFC-132). Before 0.63, Tab and `Ctrl+Tab` went
  left to right on screen under `Rtl`, which was reading order reversed.
- **Horizontal arrows follow the screen:** → moves right under both directions, as platforms do.
  Only a focused radio group or slider answers ← and →, and a focused text field keeps every arrow
  (RFC-132 R-5; see [Form controls](#form-controls)).

## The rules

1. **A shortcut does exactly what a click on that control does.** It publishes the same
   message, takes focus away from wherever it was, and makes that control the place Tab
   carries on from. A disabled control, or one not drawn, does nothing. After `Ctrl+2`,
   Tab therefore carries on from sidebar item 2 (or tab 2), exactly as after a click.
2. **A shortcut works unless the focused control uses that key, and a focused text field
   uses every arrow key, with any modifier.** A code editor keeps `Alt+↑`. A text field
   keeps `Cmd+↑` (macOS: start of text) and `Alt+↑`.
   **Ctrl (Cmd on macOS) with a key, and without Alt, never types a character** in anything
   `render` or `design::render` draws, overlays included. So `Ctrl+1` from a focused text
   field changes tab and types nothing, and an application's own listener hears
   `Ctrl+0` beside a field (0.71). Copy, cut, paste and select-all still work, and AltGr
   still types. A field an application places outside the element `render` returns is its
   own.
3. **Every shortcut needs a modifier** (Ctrl, Alt or Cmd). No single key is ever a
   shortcut, so a stray keystroke cannot trigger one.
4. **The keyboard does what the pointer can.** With a dialog, a sheet, or a menu with its
   outside-click backdrop open, Tab, Enter and every shortcut reach only the overlay and
   the toasts. Nothing beneath is reachable, as a click cannot reach it either.
5. **A click presses a control, and does not focus it.** The next Tab carries on from the
   control you clicked. **So it does from a control that was disabled while it had focus** (0.75): focus
   is let go, nothing is focused, Tab goes to the control after it and Shift+Tab to the one before, going round at the ends (0.78).
   There is one starting point at a time, the latest.

## Escape

| Your overlay has | Escape |
|---|---|
| an escape message (`.escape(Escape { modal, menu })`) | publishes it |
| no escape message, but a click-outside close message (`on_close_modals`, `on_close_menus`) | publishes the close message |
| neither, and it is an open header menu or select | asks for it to be closed: `MenuCloseRequested`, `on_open_change(false)` (0.78) |
| neither, and it is anything else | does nothing: the overlay's own close button is the way out |

For a header menu and a select, `escape.menu` counts only where `on_close_menus` is set too.

An escape message lets an overlay close on Escape but **not** on a stray click outside,
which is right for a destructive confirmation. A focused text field in a dialog takes the
first Escape itself; the second closes the dialog.

`snora::keyboard::dismiss_on_escape` was deprecated in 0.57.0, and is **removed in 0.60.0**.
Use `AppLayout::escape`. For an overlay of your own outside `AppLayout`, match the key
yourself:

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_keyboard.rs:keyboard_escape}}
```

## Where focus goes

| After | Focus |
|---|---|
| a modal closes | back to the control that had it, unless the page changed or you moved it. A header menu title or a tab or side bar item of snora's gets it back **even if the page changed** (0.69) |
| a header menu closes, by Escape or by an item chosen | back to its title, if the title had it, **however many controls the page has by then** (0.69) |
| the focused control goes away (a chip removed, a notice dismissed, a toast closed) | its nearest neighbour in the same group: the next, or else the previous; otherwise nothing |
| a control that keeps focus (`keeps_focus(id)`: a disclosure, a tree node) shows or hides others | **it keeps focus**, wherever it now is (0.66, RFC-137) |
| a tab or a side bar item of snora's is pressed, and the view switches | **it keeps focus**, however many controls the new view has (0.69) |
| rows arrive, leave or move with no press (a feed, a background load, a re-sort), and the focused control has **an id that stays the same**, or the rows are a **`snora::list`** | **it keeps focus**, wherever its row went (0.70 for the id, RFC-149; the list, RFC-149 part 2). Without either: [where iced leaves it](#rows-that-arrive) |
| a toast elsewhere expires | stays where it was |
| a shortcut | taken away; Tab carries on from the target (rule 1) |
| a click | unchanged by the click; Tab carries on from the clicked control |
| the focused control is disabled (by you, or by its own press) | **nothing is focused**; Tab carries on from it, Shift+Tab goes back from it, both going round at the ends (0.78); F6 counts from its zone; enabling it again gives nothing back (0.75, RFC-157) |

**A pressed tab, side bar item or menu title keeps focus, even when its own label changes. If the press
changes the bar itself, focus stays on the item with the same name, or nowhere.** snora knows them by
their place and their names, so an item with the same name counts where it is still in its place.
Where another item has moved into that place (one was put in or taken out before it, or the bar was
reordered), where a label changed **together with** other items of the bar, or where the bar or header
is gone, **nothing is focused**, rather than an item you did not choose. An item replaced in its place,
with every other one named as before, cannot be told from a renamed one, so it has focus. Two items
with the same name cannot be told apart.

### Rows that arrive

> **Give a control an id that stays the same, and focus stays on it when rows arrive.** (0.70, RFC-149.)
> **Or make the rows a `snora::list`, and every row keeps its own state, with no id on any of them.** (RFC-149 part 2.)

iced keeps a widget's state, and so which control has focus, by its place in the tree. Put rows in above
the focused control without a press (a feed, a background load, a filter, a re-sort) and focus stays in
its place, which is now another row: the next Enter presses something the reader did not choose. **If the
focused control has an id that stays the same, snora puts focus back on it, wherever its row went.**

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_keyboard.rs:rows_id}}
```

- **Which ids count.** An id you gave: `.id(..)` on `snora::control`, `text_input` or `text_editor`. It
  must be the same on every build, so name the row, not its place: its own key, not its index. **An id
  made in `view` (`Id::unique()`) is new on every build, so it counts as none**, and focus is where iced
  leaves it, as before. Make an input's id once, in your state. **An id on two controls cannot say which
  was chosen:** nothing is focused, rather than another control.
- **Your own choice wins.** A `focus(id)` of yours, a click and Tab all say where focus is, and snora
  follows from there. A reader who pressed Escape in an input has let go of it, and
  rows arriving do not give it back.
- **Following never scrolls.** Rows arriving never move the page; a control pushed out of view keeps focus
  there, and the next Tab scrolls to where it goes, as it does today.
- **The caret of a followed input goes to its end.** The caret lives in the widget state iced paired by
  place, and snora cannot read it. The text is yours and stays.
- **A closing dialog** gives focus back to a control with such an id even where the page now has another
  number of controls; without one, the rule of the table above holds.

**The limit, plainly:** a control without an id that stays the same, **in rows that are not a
[`snora::list`](#a-snoralist-every-row-keeps-its-own-state)**, above all one of several with the same
words (a "Delete" on every row), can keep focus on another row when rows arrive. snora cannot read anything
that tells those controls apart, so it does not guess. **In a debug build snora says so:** once per control, on
standard error, when focus is on a control without a stable id and the controls before it changed, naming the
fix. A release build says nothing. **Every control of snora's that an application can name takes an id:** a
`design::button` (every variant), a chip (`chip::filter`, and `chip::removable` with one for the label and one,
`remove_id`, for the ×), the form controls, `snora::control` and `snora::design::control`. **A toast's close mark stays on its
own toast, because the stack keeps each toast by its id. It is also named from that id (`snora-toast-{id}-close`), so
the warning never asks it for one and your `focus(id)` can reach it.** **The ones it is never asked of are snora's own,
and the warning is never about them:**

- **A notice's action and dismiss buttons** are not followed by an id. A notice that arrives above a focused one
  can leave focus on another notice's button. snora holds no identity for a notice; an id per notice is built when
  a report shows it matters.
- **A menu's items** live in an overlay, which the follow does not reach. **A `render_menu` of your own in your
  own tree**: its trigger is one control with no id, and it is not followed.
- **The tab and side bar items** follow their own rule (a place by name). **A breadcrumb's crumbs** change on a
  press, not under the reader, and a crumb that goes away cannot also keep its place.

#### A `snora::list`: every row keeps its own state

**Each row keeps its own state (focus, caret, scroll, open or shut) at every change. `keyed_column` keeps it only when rows are put in at the start or taken out.** `snora::list(items, key, view)` is a column that names each row by a key you give, and pairs the row's
state with that key, so the state goes where the row goes: rows put in above, taken out, re-sorted, swapped or filtered, with
no id on any control and in every kind of control, including the ones that cannot take an id.

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_keyboard.rs:rows_list}}
```

- **The key is `Hash + Eq + Clone + 'static`,** and it comes from the item with the row, so a row cannot be given another's
  key. A row that no item gives (a header, an input as the last row) is added with `.push(key, element)`, of the same key
  type: an enum with a variant for it, as above.
- **Build the list always; an empty list is fine.** A list that appears together with its first row cannot keep that
  row's state: the row is new, and so is the list. A chat whose list is made when the first message arrives loses the first key
  typed in an input without an id, exactly as a plain column does.
- **A row that moves between two lists starts afresh.** A key belongs to one list; in the other it is new, and **nothing is
  focused, never another row.** An id follows it, as above.
- **Give every row its own key.** Two rows with one key cannot be told apart, so both start afresh at every change, and
  nothing is focused rather than the wrong row. **A debug build says so, once per list,** naming the rows by position.
- **A closing dialog gives focus back to the row by its key,** wherever the row went; a row whose key two rows share gets none.
- **`keyed_column` gets an append wrong.** It keeps a row's state when rows are put in at the start or taken out, and gets
  rows put in in the middle or at the end, a re-sort and a swap wrong; a plain `column` gets every one of those wrong but an
  append. (Measured with an input's caret and selection, a scroll offset and an open row.)
  Use the list for rows that change.
- **A list is not a focus target and takes no key of its own.** Tab moves through its rows' controls in row order, as through a
  column's.

Details: [Accessibility](accessibility.md), and the
[overlay interaction semantics](../reference/overlay-interaction-semantics.md).

## Focus is scrolled into view

**Focus that moves without the pointer is scrolled into view.** (0.69.) Tab and Shift+Tab, F6, a
removal, a closing dialog or menu, a menu's arrows, and your own `focus(id)`, `focus_next` and
`focus_previous`: there is nothing to call. Every scrollable around the focused control moves by the
least distance that shows the control and its focus ring. A control already in view moves nothing. One
too large for its scrollable shows its top and its start side (the right under right-to-left).

- **A pointer press never scrolls.** You pressed what you could see.
- **Closing a dialog or a menu is a move,** even when you closed it with the pointer. Focus goes back
  to the control that had it, and the page scrolls to show it, though you had scrolled away meanwhile.
- **Rows added around the focused control never move the page. The one exception: a `keeps_focus`
  control you press from the keyboard is in view afterwards.** Putting focus back on a control with an
  id that stays the same ([Rows that arrive](#rows-that-arrive)) scrolls nothing either.
- **After a removal from the keyboard,** the control focus goes to is in view. **Unless the same press
  puts as many controls back as it took** (a control that replaces itself, a row removed as another is
  appended): snora cannot see that anything went, so focus stays at its place and nothing scrolls.
- **An `on_scroll` handler of yours** hears snora's scroll as it hears the reader's: it cannot tell
  them apart.
- **An input of yours (`text_input`, `text_editor`) is told from another by its `id`,** and by where
  iced keeps it. Another id at the focused place means another input once the old id is nowhere on the
  page. So moving focus to another input shows it, even one that takes a removed input's place in the
  same `update`; and rows added above a focused input move nothing, because its id is still there.
  **Make an input's id once, in your state, not in `view`:** an id made anew on every `view` makes the
  focused input another one each time, and it is pulled back into view after each message though you
  had scrolled away. (A fixed name, `Id::new("search")`, is the same id each time.) An input with no
  `.id(..)` is told by its place, so another with none that takes its place can go unnoticed;
  `focus(id)` cannot reach it either. snora's own controls carry a number of their own, and their ids
  change none of this. A focus target of your own widget is like an input here.

The limits:

- **A focus task of yours that completes later, with no message in front of it, is not drawn until
  the next event:** no ring, and no scroll. iced asks for no redraw after an operation.
  (`focus_zone` asks for one.) It is in the ROADMAP's "Wanted, not scheduled", for when iced does.
- **`focus(id)` on an input that has taken the focused one's place does not scroll, where the inputs
  have no id that stays the same:** you swapped or re-sorted inputs and named the one now where focus
  already was, and the old one is still on the page. snora cannot tell that from rows added. Inputs with
  no id count as one id here. With ids that stay the same (0.70, RFC-149) the old input is followed to
  where it went first, so the new focus is a move and is shown.
- **A widget of your own that moves focus between its own states in `update`, with no operation and no
  press, may be moved back** by the follow, if the control it moved focus from has an id that stays the same
  (0.70, RFC-149). snora cannot tell that move from rows arriving. Move focus with `focus(id)`, which wins.
- **A menu can still cover a focused control,** so WCAG 2.4.11 is not claimed in full. Toasts stand aside from it (0.77), with
  [three exceptions](../getting-started/04-toasts.md#a-toast-does-not-cover-what-the-keyboard-is-on).
- **A widget that is not snora's reports no ring,** so a ring it draws outside its bounds is cut at
  the edge of the scrollable. A control flush with the edge of the scrolled content cannot show that
  side of its ring either: give the content some padding. snora's own
  dropdown insets its items by the ring's reach for this reason.
- **A control too wide for its scrollable shows the page's start side,** even inside a part of your
  own laid out the other way (a `row_dir` section). Tell us if that matters to you.
- **Focus inside an overlay of your own widget** is not seen.
- **A widget of yours that registers a temporary value as its focus target** would be scrolled to
  again at every frame. iced's and snora's do not; tell us if one you use does.
- **Every widget's `operate` runs once per frame,** your own included, to see where focus is. It must
  have no side effects.
- **Not measured:** Wayland, Windows, macOS, the web, touch.

## Your own content

`snora::control(content, direction)` (engine path) and `snora::design::control(&tokens, content, direction)`
(design path) make any content of yours a control: Tab reaches it, Enter and Space press it,
it draws the ring, it meets the target floor, and an open overlay puts it out of reach, as
every snora control is. **While it has focus, your shortcuts still work** (rule 2: it uses
Enter and Space only). Rule 1 is about snora's own shortcut targets, so it does not apply to
yours. *(Corrected in 0.68: this said "under every rule above".)* They take iced
`button`'s builder, so a `button` moves over by changing one name (0.58, RFC-122). An iced
`button` left as it is takes no keyboard input.

**A control that shows or hides others after it** (a disclosure such as "Advanced settings", a
tree node, a "show details" row) **says so with `keeps_focus(id)`** (0.66, RFC-137). After a press
from the keyboard, focus stays on it:

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_keyboard.rs:keeps_focus}}
```

- **Name the item, not its place.** The control is found again by its id, wherever it now is,
  so controls added or removed before it do not matter. A row number would name a different node
  once a folder above it opens.
- **Without it, nothing is focused** after a press that changes how many controls follow. snora
  cannot tell a disclosure, which stays, from a control that went. **That includes a press that
  disables only *other* controls and leaves the pressed one enabled** (a form that disables its
  fields while it saves, and not its Save button): snora counts the controls that can take focus,
  and fewer reads as gone. Declare `keeps_focus(id)` on that button and it keeps focus. (snora's own tab bar and side
  bar need no declaration: see [Where focus goes](#where-focus-goes). Navigation you build from
  `snora::control` does.)
- **If the declaration is wrong** (the control did go away), or two controls have the id,
  nothing is focused. Focus never goes to whichever control took its place.
- **It is `.id(id)` plus the declaration,** so `focus(id)` reaches the control too. A click is
  unchanged: it focuses nothing, and Tab carries on from the clicked control.
- **A control that replaces itself is not a disclosure.** "Show more" goes and leaves new items
  where it was. Do not declare it: focus the first new item by its id in the same `update`, and
  your focus wins.

## Form controls

**From 0.65, snora has a checkbox, a toggle, a radio group, a select and a slider the keyboard
can reach** (RFC-134), on both paths: `snora::{checkbox, toggler, radio_group, select, slider}`
(styled from your iced theme) and `snora::design::{…}` (from `Tokens`, which come first). Each is
one snora control, so Tab, the ring, Enter and Space, the 24 px target and "a disabled control is
no stop" are the ones every snora control has.

| Control | Constructor | Keys |
|---|---|---|
| Checkbox | `checkbox(is_checked, direction).label(..).on_toggle(Fn(bool) -> M)` | Enter or Space toggles |
| Toggle | `toggler(is_toggled, direction)`, the same builder | the same; the thumb at the start edge when off |
| Radio group | `radio_group(options, selected, on_select, direction)`, a column; `.horizontal(true)` for a row (0.66) | **one Tab stop**; ↑ ↓ ← → move **and select**, wrapping, past an option that cannot be chosen; ← → follow the screen. Space, Enter or a click on the option already selected publishes nothing. **The same keys in a row:** ↓ is the next option, not the one below it |
| Select | `select(options, selected, on_select, direction).opened(b).on_open_change(Fn(bool) -> M)` | Enter, Space or ↓ opens; inside, ↓ ↑ Home End move, Enter chooses, Escape closes and gives focus back |
| Slider | `slider(range, value, on_change, direction).step(..)` | ← → ↑ ↓ one step, Page Up / Page Down ten, Home End the ends; ← → follow the screen |

- **The shapes are iced's own, with `direction` last** (as every snora widget with a reading
  order has since 0.64). Moving from iced's control is a name and a direction.
- **Disabled when:**
  - a checkbox, a toggle or a select has no handler to publish with (`on_toggle`,
    `on_open_change`), as `snora::control` is;
  - a radio group or a slider is disabled with `.disabled(true)`, because its handler is a
    required argument, as in iced.
- **A disabled form control is drawn so that it can be read** (0.73, RFC-150; the radio group since 0.71). **Filled
  means on, empty means off, the slash means unavailable.** In all five: no accent (the marks are in the outline
  color), nothing is faded, the label is at least 4.5:1 and the marks at least 3:1, and the slash is one mark, at one size,
  always whole:

  | Control | Off, or not chosen | On, or chosen |
  |---|---|---|
  | Checkbox | an empty box, the slash across it | the box filled, the slash cut out of the fill in the page's color; no tick |
  | Toggle | the knob whole at the start, the slash in the empty end | the track filled, the knob at the end, the slash cut out in the empty start |
  | Radio option | the ring, the slash across it | the whole disc filled, the slash cut out of it; no dot |
  | Select | the slash where the chevron was | the same (the chosen text stays) |
  | Slider | the slash on the thumb | the same (the value is the thumb's place and the fill) |

  Nothing moves: a control's size, its label and its wrap are the same enabled and disabled. Right to left, the
  ends swap, and the slash stays in the end the knob is not at. **Over a disabled control of the five the pointer is
  the "not allowed" sign** (`NotAllowed`, 0.73); nothing else changes (no key, no click, no Tab stop).
  **A disabled button or chip is drawn the same way from 0.74** (RFC-151): no fill, a border edge (a ghost keeps none), a muted
  label at the preset's text level, and the slash beside the label, in room it keeps in every state, so nothing moves; the pointer over
  it is `NotAllowed` ([Buttons](../design/buttons.md#disabled-state)). **A disabled text input of snora's own is drawn the same way from 0.74** (RFC-151), the
  slash in its room ([The text input](#the-text-input-from-074)); iced's `text_input` used directly is not changed. Say why beside a disabled control, in words: see the recipe
  [An option that cannot be chosen yet](../design/recipes/unavailable-option.md).
- **One option can be unavailable** (0.71): `radio_group(..).disabled_options([..])`, by value. It is
  shown with a slash (and, if it is the chosen one, as a filled disc with the slash cut out of it), a click does nothing, the
  pointer over it is `NotAllowed` (0.73) and the arrows skip it. A group with no option left to
  choose is a disabled group. Say why beside it: see the recipe
  [An option that cannot be chosen yet](../design/recipes/unavailable-option.md).
- **A focused radio group or slider keeps its keys even where they have nothing to do** (0.71): an
  arrow in a group with nowhere to go, or an arrow, Page Up, Page Down, Home or End on a slider at
  its end, changes nothing and does not reach your application's shortcuts. Before, the same key
  moved the slider in the middle and ran your shortcut at the end. **With Shift, Ctrl, Alt or the
  logo key, the key is yours.**
- **A radio group in a row** (`.horizontal(true)`, 0.66, RFC-138) wraps when the options do not fit,
  keeps their order line by line, and mirrors each line under right-to-left. The column is the
  default, and the argument is a `bool`, so a layout that changes with the window's width can pass
  its own condition. A line breaks between options, never inside one, so an option that alone is
  wider than the room is laid out as the column lays it out: its label wraps.
- **Every form control's label wraps** to the room it has, and breaks inside a word only when the
  word cannot fit on a line of its own (0.67; RFC-105's rule for caller text). Before 0.67 such a
  word ran past the control and was cut at the window's edge.
- **A select's chevron keeps its width.** The label takes what is left, wraps, and the
  trigger grows taller (0.68). Before 0.68 a label wider than its room took the chevron's
  width too, and the chevron was not drawn. Reported by aaai.
- **The select's open state is yours,** as a header menu's is. Choosing publishes `on_select`
  only: close it there. **Its arrows, its cover and its click-outside-to-close work inside
  `snora::render`, with nothing to wire:** a click outside publishes `on_open_change(false)`, as Escape does (0.78). Where your
  application sets `on_close_menus`, that is published instead. In a dialog or a sheet, a click outside closes the list, and the dialog stays.
  Outside the engine, a select keeps Tab, Enter, Space and Escape.
- **Slider values are `f32`.** The step is a hundredth of the range unless you set one.
- **Their outline is darker than a chip's,** because a form control is drawn on a tinted row and
  the outline has to clear 3:1 against that tint, not only against the page.
- **Their labels take the page's one text size:** the host's `default_text_size` on the engine
  path, and `Typography::label` on the design path. There is no per-control size, so a page keeps
  one size. The 24 px target floor (`1.5 ×` the text, never under 24) follows it.
- **On the engine path, a selected mark takes your theme's accent (`primary.strong`) only where
  it holds 3:1** against the page and against the row's hover and press tints. Otherwise it is
  black or white, whichever reads. On iced's own Light and Dark it is black or white: there the
  accent reaches 3.7:1 against the page but only 2.0 to 2.8:1 against the tints.

## The text input (from 0.74)

**From 0.74, snora has a text input of its own** (RFC-151), on both paths: `snora::text_input(value, direction)` (styled from
your iced theme) and `snora::design::text_input(&tokens, value, direction)` (from `Tokens`). It is **one** iced `text_input`,
in the same shape in every state, with a look that shows its state: an edge that holds 3:1, a hint that holds the preset's text
level, a value that is legible when the field cannot be used, and a slash that says so by shape.

```text
snora::text_input(&query, direction)
    .hint("Search the library")
    .on_input(Message::QueryChanged)
    .on_submit(Message::Search)
```

| Method | What it does |
|---|---|
| `.on_input(Fn(String) -> M)` | the field can be used, and publishes what is typed. `.on_input_maybe(Option<..>)` is the same for a handler you may not have |
| `.hint("..")` | the text drawn while the value is empty (below) |
| `.on_submit(M)` | Enter publishes it; with none, Enter publishes nothing |
| `.id(Id)` | for `focus(id)`, as iced's |
| `.width(..)` | as iced's |
| `.secure(bool)` | the value is drawn as dots, and is not announced to a selector |

- **There is no `.disabled(bool)`:** a field with no `on_input` is disabled, as in iced and as a `snora::control` with no
  `on_press` is. **What iced's input has and this one leaves out** (use iced's `text_input` for them): `on_paste`, `font`, `icon`,
  `padding`, `size`, `line_height`, `align_x`, `style` and `class`. Its size is the page's one text size, as the five form
  controls' labels are.
- **Keys.** Tab and Shift+Tab reach an enabled field once; a disabled one is no stop. A focused field keeps typing and every arrow
  key, with any modifier, and Enter publishes `on_submit`. Inside a dialog, Tab stays in the dialog.
- **The look is one shape in every state, and nothing moves.** A 1 px edge in the outline color (held at 3:1 against the page
  and the field's fill), a stronger edge when the pointer is over it (1 px, in the accent), and **when it has focus, the focus ring's color and width** (`Tokens::focus` on the design path, the theme's text color at 2 px on the engine path; wider on the high-contrast presets, and growing with the text scale, as every control's ring does; from 0.74), and the
  page's color for the fill. **At its start edge the field keeps a room** the size of the slash's square, 1.25 em, and 2 px
  (about 22 px at 100 % text and 42 px at 200 %); it is empty except while the field cannot be used, so enabled and disabled
  take the same width and the text starts at the same place. A long value never draws in the room. Right to left, the room is at
  the right.
- **`.hint(..)` is not `select`'s `.placeholder(..)`.** `select(..).placeholder(..)` is what a select shows in its trigger while nothing
  is chosen: an option's place. `.hint(..)` is drawn in the field while its **value is empty**, in a muted color held at the
  preset's text level (4.5:1, or 7:1 on the AAA and high-contrast presets), and **leaning** (italic), so that it is told from a
  typed value by shape and not by color alone. **Where the lean cannot be drawn it is upright:**
  - a font with no italic face draws the hint upright, with no error;
  - **a hint in a script with no italic** (Arabic, Hebrew, Chinese, Japanese, Thai, Devanagari and the rest) **is upright**, and
    a hint that mixes scripts is upright too. Asked for an italic, iced 0.14 drew an Arabic hint **not at all** on the machine
    where this was measured, so the field looked empty. For these the muted color tells the hint from a value.
  - **The lean has a cost for some readers.** The British Dyslexia Association's *Dyslexia Style Guide* advises avoiding italics,
    because they make text appear to run together and cause crowding. Italic text can be harder to read in running text; a hint
    is a few words, and the lean is kept because the other way to tell a hint from a value is color alone (WCAG 1.4.1). Wanting
    neither, use a hint-less field and a label.
- **A hint is not a label.** It goes when the reader types, so what the reader must know (what the field is for, its format) goes
  in a label beside the field, always shown.
- **A disabled field is inert** (0.74): no Tab stop, a click does not focus it, nothing in it can be selected or copied, and the
  pointer over it is `NotAllowed`, as over the five. **A value people copy but cannot change is `text`, not a disabled field.** If
  the field is focused when it becomes disabled, it loses its focus, and made usable again it is not focused. Its value
  is drawn at 4.5:1 or more, with the slash in the room (`Filled means on, empty means off, the slash means unavailable`).
  iced's own disabled `text_input` is different: it is a Tab stop, a click focuses it and its value can be copied.
- **Not held, and named.** iced 0.14 places the caret and scrolls the value **as for left-to-right text**, so **editing Arabic or
  Hebrew may show the caret in the wrong place**; the field's layout follows `direction`, the text inside it does not (read from
  iced's source and not run: no right-to-left typing was done on a real keyboard). **Text being composed** (an input method's
  preedit): iced 0.14 does not draw it in the field (the system draws it); it only stops drawing the hint while one is composed.
  Whether that is right on each platform was not run. **A hint in a script with no italic is told from a value by color alone**
  (from 0.74): the muted color still holds the preset's text level, but four of the presets ask for shape as well (RFC-151 R-6),
  and for Arabic, Hebrew, Chinese, Japanese and the other scripts above the hint has none. A label beside the field is what says
  what the field is for.
- **iced's own inputs stay iced's, with their fixes.** `text_input`, `combo_box`, `text_editor` and `pick_list` used directly are
  **not** changed by 0.74: iced draws a `text_input`'s hint, edge and disabled value as [Theme § Not held, and named](../design/theme.md)
  says, a `combo_box` holds an iced `text_input`, **iced 0.14.2 never draws a `text_editor` as disabled**, and a `pick_list`'s hint
  is as that page says. snora's theme cannot fix iced's widgets (it hands iced colors, not styles); the fixes there are the
  ones that page gives, or snora's own input instead.

**iced 0.14's own form controls still cannot be reached by the keyboard** (measured, and a test
reads iced's source, so an iced release that adds focus to one of them is noticed):

| iced 0.14 control | A Tab stop? | Keys it answers |
|---|---|---|
| `text_input` | **yes** | typing, and every arrow key |
| `checkbox`, `toggler`, `radio` | no | none |
| `pick_list` | no | none |
| `combo_box` | no (its text input is not exposed to focus) | none by Tab |
| `slider` | no | ↑ ↓, **only while the pointer is over it** |

**Do not wrap an iced `checkbox` in a snora control.** A click then publishes the checkbox's
message, and Enter or Space the control's: two messages for one action.

## Keys snora's own controls use

So that you can predict rule 2: a focused snora control, `snora::control` included, uses
**Enter and Space**, without Ctrl, Alt or the logo key, and nothing else, **except the form
controls**, which also take the keys in their table above: a radio group's arrows, a slider's
arrows, Page Up, Page Down, Home and End, and an open select's arrows, Home, End and Escape
(0.65, RFC-134). *(Corrected 2026-11-30, from the 0.68 coverage triage: this said "nothing else"
without that exception.)* **So `Ctrl+Enter` is yours even while a snora control has focus** (0.62, RFC-130; before, the control took it and
pressed itself). Shift does not count: `Shift+Enter` presses. None of the shortcuts above is used
by a snora control. A `text_input` or
`text_editor` of yours, and snora's own text input (0.74), use what iced gives them, plus every arrow key, with any modifier.
