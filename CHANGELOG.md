# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

While the crate version is below 1.0, breaking changes are signaled by a
**minor** bump (e.g. `0.7.0` → `0.8.0`); patch releases (`0.7.0` → `0.7.1`)
are bug fixes and additive changes only.

**This file holds the current series, 0.70 onward.** Each closed series of
ten minors has its own file, which does not change (RFC-107):

| Series | File |
|---|---|
| 0.60 – 0.69 | [`changelog/0.6x.md`](changelog/0.6x.md) |
| 0.50 – 0.59 | [`changelog/0.5x.md`](changelog/0.5x.md) |
| 0.40 – 0.49 | [`changelog/0.4x.md`](changelog/0.4x.md) |
| 0.30 – 0.39 | [`changelog/0.3x.md`](changelog/0.3x.md) |
| 0.20 – 0.29 | [`changelog/0.2x.md`](changelog/0.2x.md) |
| 0.10 – 0.19 | [`changelog/0.1x.md`](changelog/0.1x.md) |
| 0.7 – 0.9 | [`changelog/0.0x.md`](changelog/0.0x.md) |

History begins at 0.7.0. Earlier release notes are recorded in the
per-version migration guides under [`docs/src/guides/`](docs/src/guides/).

## [Unreleased]

### Added

- **`snora::widget::context_menu` and `snora::design::widget::context_menu` (RFC-167): a control has its context menu, as a select has
  its list.** `context_menu(content, id, menu, &Message::Menu, direction)`: a right-click on `content`, and Shift+F10 or the Menu key with
  focus in it, publish `MenuAction::MenuPressed(id)`; the application answers by giving `menu` (`Some(items)` is open, `None` is closed);
  a press outside and Escape publish `MenuAction::MenuCloseRequested(id)`; an item publishes `MenuItemPressed` with the `id` given here.
  snora draws the card, **places it whole in the window** beside the press (beside the content for a key), by the rule of a header's menu,
  and scrolls it where it fits on neither side. **The keyboard has its way in with nothing to write:** there is no key to listen for, no
  `operation::is_focused` to ask and no point to place the menu at. **A right-click asks only where a key can:** content with nothing that
  can take focus (plain text, a disabled control) asks for nothing. A press is forgotten by any act on the content, when its menu has
  closed, and when the place is given another `id`, so a late answer never opens at a stale press. A finger has no right-click: give
  touch readers a "…" button that publishes `MenuPressed(id)` too. **While the menu is open, the control is beneath it:** Enter does not press
  it, and focus is on it again when the menu closes. The `context_menu` example and the workbench use it.

### Changed

- **Text that scrolls is read with the keyboard (RFC-169).** Where `render` (or `keyboard::answer_tab`) answers Tab it answers **Page Up,
  Page Down, Home and End** for an application's own `scrollable`: they scroll the innermost one around the control that has focus, else the
  only one on the page that has more to show; with several and none chosen they do nothing and the key is the application's. **An
  application that answers these four keys itself (from `iced::keyboard::listen()`) no longer hears them where an area takes them.** A
  `scrollable` with more to show and no control in it is a **Tab stop**, drawn with the ring of a control, in the order of the page; one
  with a control in it is not. A click or a touch in such an area, on no control, chooses it for the four keys and for where Tab goes on
  from; the press draws no ring, the first key does. Nothing beneath a dialog, a sheet or a menu scrolls. **A dialog or a sheet that scrolls is an
  area like the others** (read by the keys, and a Tab stop when it holds no control); a menu and a select's list scroll as
  they did, and so do a side bar and a toast, except that **at its end each keeps the key** and no longer hands it to the page. Page Down in a
  toast shows a line again at larger text sizes too. A page with no such `scrollable` is answered exactly as before.

### Removed

- **`snora::keyboard::traverse`,** deprecated in 0.77.0. `render` answers Tab and Shift+Tab itself, and `snora::keyboard::answer_tab` does
  the same for a window that holds more than `render`. **If your `update` calls `traverse`:** delete the call if `render` is the whole
  window; wrap the whole view in `snora::keyboard::answer_tab` if it holds more, and delete the subscription that fed `traverse`. Nothing
  drawn changes, and neither does the move: `answer_tab`, `focus_zone` and `snora_interaction::sequential_focus` stay.

## [0.79.0] — 2027-01-01

**Upgrading from 0.78:** read the [0.78 → 0.79 migration guide](docs/src/guides/migration-0.78-to-0.79.md).

> **In short:** **A dialog is above a sheet, and covers it,** so that a question is never hidden under what it is about (RFC-166). A dialog, a sheet
> and a menu in a slot each say how they close in the call that shows them (RFC-165, RFC-166).
>
> **Code:** **`AppLayout::dialog`, `sheet`, `context_menu` and `header_menu` take a second argument,** and the compiler names each place.
> `on_close_modals`, `escape` and the type `Escape` are removed. `on_close_menus` is deprecated.
>
> **Appearance:** a dialog over a sheet is drawn on top of it, and the sheet is dimmed. A dialog alone and a sheet alone are unchanged.
>
> **Security:** **on Linux, run `cargo update -p zbus -p zvariant` in your application, again if you did it for 0.78** (see Security).

### Changed

- **A dialog is above a sheet, and covers it as it covers the page (RFC-166).** The order is page, sheet, dialog, toasts, and the dialog has a
  dim of its own, so that what is on top is seen. Before, the sheet was drawn above the dialog: a question asked in a dialog while a sheet was
  open could lie under it, and Tab then Enter still pressed its first button (the larger the text, the less of the
  dialog showed, since a sheet grows with it). The sheet beneath a dialog takes no press, no touch, no hover, no wheel and no key, and a list left open in it is not
  drawn until the dialog goes. With both open, the dialog's message alone answers a press outside and Escape. **A sheet that your dialog's
  button opens is covered by that dialog:** close the dialog first. A dialog alone, and a sheet alone, are drawn as before.
- **`AppLayout::dialog` and `AppLayout::sheet` say how they close (RFC-166).** Write
  `.dialog(dialog, Closes::OutsideOrEscape(Message::CloseDialog))` where you wrote `.dialog(dialog)` and `.on_close_modals(Message::CloseDialog)`,
  and the same for `.sheet`. There are three names, and no call without one, so the choice is always written where the overlay is shown:
  `OutsideOrEscape(message)`, a click outside and Escape publish it; `EscapeOnly(message)`, Escape publishes it and a click outside does
  nothing, for a question that a stray click must not answer; `FromInside`, neither does anything, for a dialog that must be answered with a
  control in it. **The upper one answers alone:** with a dialog over a sheet, Escape and a click outside publish the dialog's message, or
  nothing where it is `FromInside`, and never the sheet's; the next Escape, once you have closed the dialog, is the sheet's. The two public
  fields are `Option<(Dialog, Closes)>` and `Option<(Sheet, Closes)>`. `Closes` is in `snora` and `snora-core`.
- **`AppLayout::context_menu` and `AppLayout::header_menu` take the message that closes the menu (RFC-165).** Write
  `.context_menu(menu, Message::CloseMenu)` where you wrote `.context_menu(menu)` and `.on_close_menus(Message::CloseMenu)`. A press or a
  touch outside the menu publishes it, and so does Escape. Before, without `on_close_menus` a press
  outside went to the page and the menu stayed, and nothing told you so. The two public fields are `Option<(Node, Message)>`.
- **A filled slot always covers the page:** no press, no key, no hover, no wheel. Before, it did so only with `on_close_menus` set. With both
  slots filled the context menu is the upper one: a press outside it, or Escape, publishes its message alone, and the header's slot is
  out of reach until it is closed.
- **A list left open in the page is not drawn beneath a filled slot,** takes no key and asks nothing, as under a dialog. It is drawn again,
  with focus where it was, when the slot is emptied. **If you set an empty `Space` in `header_menu` while a menu of `app_header` is open,
  delete that line:** it now hides the menu. It has not been needed since 0.59.

### Deprecated

- **`AppLayout::on_close_menus`, the setter and the field;** removed in 0.82.0. A menu in a slot has its message as a parameter. For
  `app_header`'s menus answer `MenuAction::MenuCloseRequested`, and for a select `on_open_change(false)`. Until it is removed it does what
  it did for a list that is open in the page, and nothing for the slots.

### Removed

- **`AppLayout::on_close_modals` and `AppLayout::escape`, the setters and the fields, and the type `Escape`** (`snora::keyboard::Escape`,
  `snora_core::Escape`), with no deprecation first (RFC-166): a setting that is kept and does nothing is a silent drop, and the calls beside
  them stop compiling anyway. What each did is said by the call that shows the overlay: `Closes` for a dialog and a sheet, and the message
  of `header_menu` and `context_menu` for a menu, which Escape publishes too. **A different message for Escape and for a click outside can no
  longer be given.** `Inert::beneath_menus` in `snora-interaction` no longer takes an Escape message: it takes the one close message.

### Fixed

- **A layer keeps what the reader left in it when another layer comes or goes (RFC-166).** Before, a layer's place in the stack depended on
  which others were open, and iced keeps a widget's focus, its scroll and its caret by that place: a dialog that opened over a sheet took the
  sheet's focus, caret and scroll position away and did not give them back when it closed, and a dialog or a sheet lost its focus when a menu
  slot beneath it was emptied. Every layer now has its place whether or not it is open. A text input's caret comes back at the end of its
  text, as it does in the page.
- **A select open inside a menu slot closes first.** A press elsewhere, a touch or Escape closes the list and does nothing else; the next is
  the slot's. Before, a press on another control of the menu pressed that control and left the list open.
- **The title or trigger of an open list has its focus back when a dialog or a sheet over it closes.** Before, nothing was focused until the
  list closed.

### Security

- **On Linux, run `cargo update -p zbus -p zvariant` in your application,** also if you did it for 0.78: three advisories have been published
  since, `RUSTSEC-2026-0740`, `-0741` and `-0752`. With `zbus` before 5.19.3 and `zvariant` before 5.15.2, a program that may send to yours over
  D-Bus can cut it off, make it use up memory or make it panic; the third concerns only programs that offer a D-Bus service. They come with iced's default
  `linux-theme-detection` and with snora's `system-appearance`. Upgrading snora does not change your lockfile; snora's own has the fixed versions.

## [0.78.0] — 2026-12-29

**Upgrading from 0.77:** read the [0.77 → 0.78 migration guide](docs/src/guides/migration-0.77-to-0.78.md).

> **In short:** **An open menu or select closes on a click outside and on Escape, with nothing to wire** (RFC-164). Tab goes round at both ends
> (RFC-163). In an open list, a click beside a short label chooses that item, and no longer goes to the page beneath (RFC-162).
>
> **Code:** **a `match` on `MenuAction` with no wildcard needs one more arm,** `MenuCloseRequested`. `FocusTokens::ring_color` and
> `FocusTokens::new` are removed, as announced in 0.75, and `keeps_place` from `snora-interaction`.
>
> **Appearance:** a list's rows are as wide as the list, and a menu's row is highlighted under the pointer. An open menu's title and an open
> select keep their focus ring.
>
> **Security:** **on Linux, run `cargo update -p zbus` in your application** (`RUSTSEC-2026-0724`; see Security).

### Added

- **`MenuAction::MenuCloseRequested(MenuId)` (RFC-164).** An open header menu asks its application to close it when the reader presses
  outside it, touches outside it or presses Escape. **If you `match` on `MenuAction` without a wildcard, add one line,** and the menu
  closes: `MenuAction::MenuCloseRequested(_) => state.active_menu = None,`. The enum is exhaustive on purpose, so a `match` that
  misses the new variant stops compiling and tells you. A `match` with a wildcard compiles, ignores the ask, and loses nothing a reader
  could do before (see Changed). It can arrive more than once. A menu in a layer of its own (`render_menu` in `AppLayout::header_menu` or
  `context_menu`) does not send it: it is closed as before.

### Changed

- **An open list asks its application to be closed, and covers the page until it has asked (RFC-164).** A select's list is closed by its own
  `on_open_change(false)`, with no `on_close_menus` set; a header's menu by `MenuCloseRequested`. A press outside, a touch outside or
  Escape is the ask, and nothing under it is pressed. Where `on_close_menus` is set nothing changes: that message, once, and the list says
  nothing. **A list that asked and is still open in the next view lets the page go:** the page is as live as it was, the pointer and the
  keyboard reach it, and Escape goes on asking until the list closes. So an application that ignores the ask is not locked in, and one
  that answers loses nothing. **Two things a reader loses, where `on_close_menus` was not set** (they are what `on_close_menus` has
  always done): a press on another menu's title closes the open menu, and a second press opens the other (it was one press); and the
  page takes no press while the list is open, and does not scroll. **A gain:** in a dialog or a sheet, a press outside an open select closes the list
  and the dialog stays, where `on_close_menus` is set too (it closed the dialog before, or both).

- **The title or trigger of an open list stays in the keyboard's reach (RFC-164).** A select's trigger and a header menu's title keep their
  focus and their ring while their list is open, and Enter or Space on them publishes what it publishes today (it closes the list). Everything
  else beneath stays covered: no other control is focused or pressed, F6 does nothing, and a press on the trigger is a press outside the
  list. **Where `on_close_menus` is set, the trigger now keeps both too** (an open menu's cover took both from it). **It is one
  more stop for Tab while its list is open:** Tab goes round the trigger, the items and the toasts, and when the application opens a list by
  itself, the first Tab goes to the trigger and the first item comes next. ↓ still goes to the first item. Under a dialog or a sheet, the
  trigger of a list left open in the page is out of reach, as before.

- **Tab goes round (RFC-163).** On the last control, Tab used to take focus away and give it to nothing: no ring was drawn anywhere, Enter
  pressed nothing, and the next Tab started again at the first control; Shift+Tab on the first did the same the other way. **Now after
  the last control comes the first, and Shift+Tab on the first goes to the last,** whether focus is on a control, the reader clicked
  one, or a control was disabled while it had focus. While anything in the window can take focus, a press leaves something focused.
  With one control it stays on it; with none, nothing moves. In a dialog or a sheet it goes round within what covers the page. The order
  and the starting points do not change, and there is no setting. **If your application has its own Tab to wrap at the ends, delete
  it.** `snora::keyboard::traverse` (deprecated) goes round too until it is removed. iced's own `focus_next` is iced's, and still lets
  focus go at the ends.

  **A toast that is alone in its window** keeps focus on its × when Tab is pressed again, and waits until it is closed or the reader clicks
  elsewhere (before, a second Tab let go of it, and the toast then ran out). With any other control in the window, Tab moves on as before.

- **In an open list, an item is the whole row (RFC-162).** A select's list, a header's dropdown and a menu in a layer of its own drew each
  item as wide as its own label, so beside a short label there was no item. **Every row is now as wide as the list, and the list is
  no wider than before:** it is as wide as its longest label's row, and no label moves (but one under RTL, see Fixed). Nothing is set and nothing is called: the
  rows are different.
- **A menu's row shows a highlight under the pointer and while it is pressed, as a select's row does (RFC-162).** A header's dropdown and a
  menu in a layer of its own drew an item the same at rest, under the pointer and pressed, so the pointer on a row showed nothing. The
  item now takes the look of a select's row, from one function that both lists use: the theme's own tiers on the engine path, the tokens'
  tint (`snora_style::form::row`) on the design path. The row with keyboard focus keeps its ring, and a pointer on another row shows
  its highlight at the same time. The public `menu_button_style` is unchanged, and a menu's title still uses it.

### Removed

- **`FocusTokens::ring_color`, `FocusTokens::new` and `snora_interaction::keeps_place`,** deprecated in 0.75.0 and announced for this release
  (RFC-153, RFC-157). Nothing drawn changes: the focus ring has been drawn from `palette.focus` since 0.75, and no snora crate has called
  `keeps_place` since then.
  - **`FocusTokens`** is now its width and offset, `ring_width` and `ring_offset`. It is still built by a struct literal, and still not
    `#[non_exhaustive]`. **If you built one with `FocusTokens::new(width, offset, color)` or named `ring_color`:** set `palette.focus` for the
    ring's color, and build the group by copying a preset's `focus` and setting its fields: `let mut focus = Tokens::light().focus;`.
  - **`keeps_place`** was for `snora-interaction`'s direct users only, and was not in `snora`'s facade. Take the places of a bar's items
    once with `Places::new(&names)`, and give each item its own with `ItemPlace::keep(control)`.

### Fixed

- **An open list keeps every press on it (RFC-162).** A press on a select's list, a header's dropdown or a menu's card that was not on an item
  (the card's edge, the rim around the rows, the gap beside a short label) went through to the page beneath: it pressed a button there, or,
  where the application had set `on_close_menus`, it closed the list and chose nothing. The same went for a touch and for a turn of the
  wheel, and the page beneath showed its hover and its pointer shape and opened its tooltip through the card. **The card now takes them
  all:** what is on it is the list's, and what is outside it is the page's, as before.
- **Under right-to-left, a header menu's labels and icons stand at the start edge, which is the right (RFC-162).** A menu in a layer of its
  own and a select's list already did; the header's dropdown had kept its items at the left of a card placed at the right. **This is the
  one place where a label moves.**

### Security

- **`zbus` is 5.19.1 in snora's lockfile (`RUSTSEC-2026-0724`, published 2026-12-26).** With an older one, a single D-Bus message with a header
  field that `zbus` does not know cuts the program off from D-Bus. Any program that may send to it can do that. snora reaches `zbus` on Linux only, through iced's default
  `linux-theme-detection` and snora's opt-in `system-appearance`, to read the desktop's color scheme. **Your application has its own lockfile: run
  `cargo update -p zbus`.** The version snora asks for did not change, and no other platform is affected.

## [0.77.0] — 2026-12-27

**Upgrading from 0.76:** read the [0.76 → 0.77 migration guide](docs/src/guides/migration-0.76-to-0.77.md).

> **In short:** **Tab works with nothing to wire** (RFC-161). Toasts grow with the text, scroll what does not fit, and no longer cover the
> control the keyboard is on (RFC-160).
>
> **Code:** nothing breaks at compile time. **If you stack a layer of your own over `render`, wrap your view in
> `snora::keyboard::answer_tab`,** or Tab does not reach it. `snora::keyboard::traverse` is deprecated.
>
> **Appearance:** a toast is wider at text sizes above 100 %, and moves aside while the control beneath it has focus.
>
> **Security:** unchanged. No new dependency, and no advisory is new; the same ones are accepted.

### Added

- **`snora::keyboard::answer_tab(view)`: Tab for a window that holds more than `render` (RFC-161).** Wrap the window's whole view in it, and Tab
  and Shift+Tab move focus through every control in the view, and through the menus and lists it has open, in the order `traverse` moved
  them. **You need it only if the window holds more than `render`, or no `render`:** a layer of your own stacked over `render`, controls
  beside it, `render` with padding around it, or a window with no `render` at all. A window that is only `render` needs nothing. Around a
  window that is only `render` it changes nothing, so wrapping by habit is harmless.

### Changed

- **`render`, `design::render` and `responsive_render` answer Tab and Shift+Tab themselves (RFC-161).** Until now the key moved nothing
  unless the application listened for it and called `snora::keyboard::traverse`; a window that did not had controls no keyboard could reach.
  **Now Tab works with no wiring.** The move is the one `traverse` made: the same stops in the same order, through an open header menu, a
  context menu and a select's list, under a dialog or a sheet, and on to the toasts; the focused control is drawn, ringed and scrolled into
  view by the press. Only plain Tab and Shift+Tab are taken: `Ctrl+Tab` is still the shortcut router's, and a widget that takes Tab (an
  iced `text_editor` with a binding for it) keeps it. F6 and shortcuts are unchanged: they are the application's to ask for.

  **If you stack a layer of your own over `render`, wrap the view in `answer_tab`.** `render` fills the window there and takes Tab, and it
  cannot see your layer: without the wrapper Tab does not reach the layer's controls, and nothing warns you when it runs. Where `render`
  does not fill the window (controls beside it, padding around it), the key is left to the application, as before, and a debug build says
  so once, naming `answer_tab`.

  **An application that used Tab for something else, heard through `iced::keyboard::listen()`, no longer hears it,** also in a window with
  nothing to focus: `render` takes the key. A widget that takes the key keeps it.

  **An application that still calls `traverse` on every key keeps working.** From `iced::keyboard::listen()` it moves focus once per
  press: the key is taken before that listener hears it. **From `iced::event::listen_with`, ignoring the event's status, it moves focus
  twice: delete the call.** Its listener and message can be deleted. The examples no longer have them.

- **A toast grows with the text (RFC-160).** A toast was 340 px wide (360 with its mark) at every text size, so larger text made it taller and
  narrower, until a long message did not fit. **Its width is now the width it has at 100 % text in proportion to the body text**, up to
  the window less its margins, as a sheet's is. At 100 % text nothing changes by a pixel.

### Deprecated

- **`snora::keyboard::traverse`, since 0.77.0; it is removed in 0.80.0 (RFC-161).** Delete the call if `render` is the whole window; wrap the
  view in `snora::keyboard::answer_tab` if it holds more. Until it is removed it works as it did wherever the key is not taken.

### Fixed

- **A toast no longer covers the control the keyboard is on (RFC-160).** Tab onto a button under a toast, and the button and its focus ring
  were hidden behind it. **The toasts now stand aside**: they move down (a stack at the top) or up (a stack at the bottom) by the least
  distance that clears the control and its ring, **at once** with the key. If no move clears it, the stack
  is made no taller than the larger of the two spaces beside the control, its text scrolls, a toast that no longer fits waits, and all
  of it comes back when focus leaves. **A space is room only if a toast can be read in it** (its title and two lines of the message, or
  the whole toast if that is less). **If neither space is, as beside a text editor that fills the page, the stack stays at its own place,
  no taller than half the window:** it covers some of the control and never all of it, and what does not fit scrolls or waits. **While a key is held** (Tab held down) the stack stays where it is and moves when the key is
  let go. **The pointer holds the stack where it is, and as tall as it is,** from when it moves on the stack until it leaves it or a key is
  pressed, and while a button is down on the stack nothing moves it, so that a press lands on what the pointer was on. With focus on a
  toast's own close control the stack is at its own place. **There is nothing to do for an application.**
- **A long toast message is no longer cut off at its last line (RFC-160).** A message too tall for the window used to be cut at the bottom of
  its box, with nothing to say that there was more. **What still does not fit now scrolls**, the title and the message together, with the
  mark and the close control where they were. The wheel scrolls it (over a toast the page beneath does not move, at the ends too), and with
  focus on a toast so do Page Up, Page Down, Home and End: the key goes to the toast that has focus when it has more to show, and to the
  page when it has not. **A scroll bar is drawn whenever a toast scrolls**, in a color that holds 3:1 against each of the five fills. A toast
  that the pointer or the keyboard is on does not run out while it is being read, as before.

## [0.76.0] — 2026-12-24

**Upgrading from 0.75:** read the [0.75 → 0.76 migration guide](docs/src/guides/migration-0.75-to-0.76.md).

> **In short:** **what does not fit is no longer lost** (RFC-158, RFC-159). A dialog, a side bar and a menu drawn inline scroll; a header, a
> breadcrumb and a notice wrap; a long name is shown whole. A control with no visible size can no longer be pressed.
>
> **Code:** nothing breaks. For a direct user of `snora-interaction`: `ToastReport`, `ToastStack::report` and
> `Control::on_focus_change` are removed.
>
> **Appearance:** what fits is unchanged. What did not fit is taller, or scrolls.
>
> **Security:** unchanged. No new dependency, and no advisory is new; the same ones are accepted.

### Changed

- **A long name is shown whole, and it no longer takes the room of what comes after it (RFC-158).** A file name, a path or a long
  title with no spaces in it used to be cut at the edge of its line with no sign that anything was missing, and a long title could push a
  header's menus and end controls, or a notice's buttons, out of the window. **From this release** every name snora draws breaks
  between words, and inside a word only when the word is wider than its line, and **the name no longer takes the room of what comes
  after it**:
  - **A header that does not fit continues on a second line.** The title, then the menus, then the end controls; each line starts at the
    start edge, the end controls sit at the end edge of the line they land on, and an open menu is still under its own title.
  - **A breadcrumb trail that does not fit continues on a further line**, breaking between crumbs, and the current page lines up with
    the crumbs above it.
  - **A notice's buttons go below its message** when a word of the message would otherwise be broken to make room for them, or when the
    notice is shorter that way: a wider window never makes a notice taller. A Japanese message, which has no spaces but wraps, is not
    taken for one long word.
  - **Where everything fits nothing moves**: a header, a trail, a tab bar or a notice that fits on one line has the pixels it had.

  **There is nothing to do for an application**, and no new setting: no signature changes. `snora::control` takes the content the
  application gives it; a long label there is the application's to shape.

### Removed

- **In `snora-interaction`, for its direct users only:** `Control::on_focus_change`, `ToastStack::report` and `ToastReport`, deprecated in 0.73.0
  and announced for this release. Nothing in `snora` or `snora-widgets` has used them since 0.73, when the toast relay they served was removed.
  A toast is still held while the pointer or the keyboard is on it: the stack does that itself, without telling the application. **There is nothing
  to do for an application.** A direct user of `snora-interaction` who needs a control's focus messages is asked to tell us.

### Fixed

- **A dialog that does not fit now scrolls, and no button is lost for want of room (RFC-159).** With a long message or large text, the
  buttons at the end of a dialog were squeezed to nothing: not drawn, yet Tab stopped on them and Enter pressed them. The dialog is now
  at most as tall as the window and scrolls what does not fit, as a sheet does: Tab brings the focused control into view, and Page Up,
  Page Down, Home and End scroll it. A click outside still closes it and the wheel over the dim still does nothing. A dialog that
  fits is where and as big as it was, and so is one whose content has a scroll area of its own.
- **A side bar and a menu drawn inline now scroll what does not fit (RFC-159).** A side bar with more items than the window is tall (10
  items at 100 % text in a 600 px window, or fewer at a larger text size) used to squeeze the last of them to nothing: not drawn, yet
  Tab stopped on them and Enter pressed them. The same happened to a context menu of many items near the bottom of the window. Now the
  bar, and a menu drawn by `render_menu` in a layer of its own, scroll: Tab brings the focused item into view, the wheel scrolls them,
  and Page Up, Page Down, Home and End scroll the bar while one of its items has focus (and not otherwise: the key may be meant for the
  page). **The bar shows its active item when it first appears and when the active item changes**, and leaves a bar the reader scrolled
  where it is otherwise. A bar that fits is where it was. The header's dropdowns scrolled already and are unchanged.
- **A control that is given no room is no longer a Tab stop (RFC-159).** When a row, a column or a strip had less room than its
  controls, iced squeezed the last of them to nothing: not drawn, yet Tab stopped on it and Enter pressed it.
  **A control (and a `snora::text_input`) laid out less than 1 px wide or high is now not a Tab stop and cannot be pressed**, as if it
  were disabled: if it had focus, focus is let go and Tab carries on from it. When there is room again it is back. **A debug build says
  so once for each control** (by its `id`, or by its words), so that the layout can be fixed: give the row room, let it wrap
  (`Row::wrap`), or put it in a scroll area. A release build says nothing. `snora::design::control` and `snora::control` are the
  same. **Nothing a layout that fits does changes.** If a screen of yours lost a Tab stop, it was already lost to the eye: a row
  that wraps, or a scroll area, gives it back. The examples that did this (`sheet`, `toast`, `workbench`, `breadcrumb`) wrap or scroll now.

## [0.75.0] — 2026-12-23

**Upgrading from 0.74:** read the [0.74 → 0.75 migration guide](docs/src/guides/migration-0.74-to-0.75.md).

> **In short:** **a press shows on every control** (RFC-151), by pointer, finger or key, as a ring inside its edge. **A control that is
> disabled lets go of focus** (RFC-157), so one more Enter after a *Save* that disables itself presses nothing.
>
> **Code:** nothing breaks. `FocusTokens::ring_color` and `FocusTokens::new` are deprecated, and the ring is drawn from
> `palette.focus`. For a direct user of `snora-interaction`: `keeps_place` is deprecated.
>
> **Appearance:** a pressed control has a ring; nothing changes at rest, unless you set a focus color of your own.
>
> **Security:** unchanged. No new dependency, and no advisory is new; the same seven are accepted.

### Added

- **`snora_interaction::StartMark` (RFC-157).** It is for snora's own crates, not for applications: the state `snora::text_input` keeps so
  that Tab carries on from it when it is disabled. Nothing for an application to do.

### Changed

- **A pressed control draws a ring inside its edge, and a key press shows as pressed until its key is let go (RFC-151).** A press by the
  pointer, a finger or Enter and Space was invisible on many controls (a toast's ×, the select, a side bar item, a chip) and on
  `light_aaa` and `dark_aaa` a pressed `primary` or `danger` was the color of a hovered one; a key press showed no pressed look at all. **From 0.75** the pressed control draws a
  ring 2 px wide, in the label's color, 3 px inside its edge (1 px inside where its padding is under 4.5 px on any side), after its
  content and in a layer of its own, and a key press shows it from the key's down to its up. Nothing moves, and the ring takes no room.
  A text input, a radio group and a slider draw none. **Your own `Control` follows the same rule**, by its `padding`. **There is nothing to do, but a screenshot test of a pressed control will
  differ: regenerate it.** Two limits: a device that
  sends a key's down and up at once may show nothing; on a control whose edge is in the label's color the pressed ring and the focus
  ring are the same color and told apart by place alone.

- **After a press that disables its own control, focus is nowhere and Tab carries on from it, and one more Enter presses nothing
  (RFC-157).** *Save* that disables itself while it saves used to leave focus on the control after it, *Cancel* or *Delete*, and one
  more Enter pressed that. A control that is disabled now lets go of focus, whoever disabled it: nothing is focused, the next Tab
  goes to the control after it, Shift+Tab to the one before, and F6 counts from its zone, as after a click on it. Enabling it again
  gives focus back to nobody. The same holds for `snora::text_input`, for a control with an `id` or `keeps_focus`, and for a control
  that had focus when a dialog opened and is disabled while the dialog is open or as it closes (under the dialog it still gives
  none). There is one Tab starting point at a time, **the latest** (before, the first marked control in the page won). **If you
  relied on focus moving to the next control after a press that disables its own,** focus it yourself in `update`. A press that
  disables only *other* controls and leaves the pressed one enabled still leaves nothing focused (RFC-120's count of controls):
  declare `keeps_focus(id)` on the pressed control.
- **The focus ring's color is `palette.focus`, and `Palette::check` holds it at 4.5:1 (RFC-153).** One color was held in two fields and
  judged by two floors: the ring (every snora control's, and the text input's focused edge) was drawn from `FocusTokens::ring_color`,
  which `check` never measured, while `palette.focus`, which `check` measured at 3:1, was read only by the presets to fill it. So a focus
  color set in the palette was approved and not drawn, one set in `ring_color` was drawn and not checked, and one between 3:1 and 4.5:1
  was approved and replaced by black or white when drawn. **From 0.75 the ring is `palette.focus`, and `check` reports a focus color
  under 4.5:1** (`ThresholdClass::Focus`, the floor the ring has always been drawn to). **No preset and no stock theme changes a
  pixel** (every preset holds 5.33:1 or more on its three surfaces). **If you set `focus.ring_color`, set `palette.focus` instead and run
  `check`:** your `ring_color` is no longer drawn. If `check` now reports `focus` on your palette, that color was never drawn: snora
  drew black or white in its place; choose 4.5:1 or more.

### Deprecated

- **`FocusTokens::ring_color` and `FocusTokens::new` are deprecated since 0.75 and removed in 0.78 (RFC-153).** The ring's color is
  `palette.focus`; `FocusTokens` keeps the ring's `ring_width` and `ring_offset`. The presets keep filling `ring_color` with
  `palette.focus` until it is removed, so a read of it on a preset returns the color drawn; setting it changes nothing. Build your own
  by copying a preset's `focus` and setting its fields (`let mut focus = Tokens::light().focus;`), and put the color in `palette.focus`.
  A struct literal of `FocusTokens` still has to name `ring_color` until 0.78, and the compiler warns at it.
- **`snora_interaction::keeps_place` is deprecated since 0.75 and removed in 0.78 (RFC-157).** It is for snora's own bars, not for
  applications. It names every other item of the bar for each control it is given, so a bar of n items costs n times n; it keeps its
  signature and its result until it is removed. Use `Places::new(&names)` once per bar and `ItemPlace::keep(control)` for each item
  (below, under Fixed).

### Fixed

- **A disabled control could show focus, and two controls could show it at once (RFC-157).** A control rebuilt with no handler let go
  of focus only when an event or an operation next reached it, so for as long as none came the old ring was drawn on a control
  nobody can use, and after the application focused another control meanwhile, two rings. Enabling it again could give the focus
  back. The control now lets go at the rebuild, so none of this depends on an event's timing.
- **The side bar, the tab bar and the header's menu titles no longer take time that grows with the square of their items (RFC-157).**
  Since 0.69 each item named every other item of its bar, so 10 times the items took 68 to 76 times as long (about 10 ms to build 1,000
  items, 0.55 to 0.75 s for 10,000); a bar now names its items once, and 10 times the items takes about 10 times as long. Nothing
  changes in what is drawn or in where focus goes after a press. For a direct user of `snora-interaction` (it is for snora's own
  crates): `Places::new(&names)` makes the places of a bar's items in one pass, and each item takes the next place and keeps its
  control with `ItemPlace::keep(control)`; there is no bar and no index to give. The three bars join `bounded_work.rs` under its bound
  of 20 times.

## [0.74.0] — 2026-12-22

**Upgrading from 0.73:** read the [0.73 → 0.74 migration guide](docs/src/guides/migration-0.73-to-0.74.md).

> **In short:** **a disabled button, chip or control can be read** (RFC-151): no longer faded, with a slash beside its
> words. **snora has a text input of its own,** whose edge, hint and disabled value are legible with no styling.
>
> **Code:** a break if you call `design::button`'s `_maybe` variants, `design::chip::filter`, `snora::control` or
> `snora::design::control`: add the direction as the last argument. For a direct user of `snora-interaction`:
> `Control::on_key`, deprecated in 0.71, is removed.
>
> **Appearance:** buttons, chips and controls with words are wider in every state, by 44 px at 100 % text, and disabled
> ones look different; so do screenshots of them.
>
> **Security:** no change to the code's boundary, and no advisory is new; the same seven are accepted. The threat model's
> "no IPC" is corrected (Fixed): it holds for snora's own code, not for iced's D-Bus read of the color scheme on Linux.

### Added

- **`snora::Control::mark_alone()`** says a control's content is a mark alone (an icon, a ×), not words (RFC-151). A disabled control
  has the slash **beside** its content, in room it keeps on both sides, unless it says so: then it keeps its own size and the slash
  lies across the mark. It changes only where the slash goes, never whether it is drawn.
- **A recipe**, *Say what is missing, instead of disabling*, and the book's guidance: a button that stays enabled and names
  what is missing, when pressed, is usually better than a disabled one.
- **In `snora-interaction`, for its direct users only** (`snora` and `snora-widgets` use them, applications need not):
  `slash_room(text_size)` and `SlashRoom`, the room a control keeps for the slash (a square of 1.25 times the text size and a
  2 px gap), written once; `SlashFace` and `slash_colors`, which draw the slash; and `engine_unavailable_label`, `engine_outline`,
  `engine_behind` and `held_against`, the engine path's colors for a control that cannot be used (RFC-150, RFC-151).
- **A text input of snora's own** (RFC-151 Unit 1b): `snora::text_input(value, direction)` and
  `snora::design::text_input(&tokens, value, direction)`, with the type `snora::TextInput` (and `snora_widgets::TextInput`,
  `snora_widgets::text_input`, `snora_widgets::design::form::text_input`). It shows its state: an edge that holds 3:1 in every
  state, stronger when the pointer is over it, and at focus the focus ring's own color and width (wider on the high-contrast presets); a hint at the preset's text level, leaning where the font and script
  have an italic; and, while it cannot be used, a legible value and the slash in a room at its start edge that every field
  keeps (1.25 em and 2 px), so nothing moves between states. Methods: `.on_input`, `.on_input_maybe`, `.hint`, `.on_submit`,
  `.id`, `.width`, `.secure`; no `on_input` means disabled. **Keyboard:** Tab reaches an enabled field and not a disabled one,
  a focused field keeps typing and every arrow key, and Enter publishes `on_submit` if you gave one. **A disabled field is
  inert:** no Tab stop, no pointer focus, nothing to select or copy, and the `NotAllowed` pointer. iced's own `text_input` is not
  changed. See [Keyboard § The text input](docs/src/guides/keyboard.md#the-text-input-from-074).
- **In `snora-interaction`, for its direct users only** (`snora` and `snora-widgets` use them, applications need not):
  `marks_font()`, which loads the marks font once and returns its `Font`; `SLASH_ADVANCE_EM`, the slash's advance in ems
  (1.0); and `MarkGlyph::code_point()`.

### Changed

- **Breaking: a `LayoutDirection` is a required last argument, with no default (RFC-151, RFC-133 Q-1).** A control that can be
  drawn disabled draws a slash at the start of its content, and which edge that is depends on the writing direction, so each
  constructor that can make one takes it, as `checkbox`, `toggler`, `radio_group`, `select` and `removable` do. **Add the
  application's direction as the last argument** to:
  - `snora::design::button::primary_maybe`, `secondary_maybe`, `ghost_maybe` and `danger_maybe`;
  - `snora::design::chip::filter`;
  - `snora::control`, and `snora::design::control` (a control with no `on_press` is disabled).

  `primary`, `secondary`, `ghost`, `danger`, `link` and `chip::tag` take none: they are never disabled. `removable` and
  `removable_with_tooltip` already took one.
- **Disabled buttons and chips can be read** (RFC-151). `design::button::{primary, secondary, ghost, danger}_maybe(.., None)`, a
  `chip::filter`, `removable` and `removable_with_tooltip` with no handler, and `snora::design::control` with none (and any
  `snora::control` given one of snora's styles), are no longer faded to about 45 %: **no fill** (a selected chip keeps a muted one: filled means on), **the palette's `border`
  as the edge** (a ghost keeps none, so it is never louder than an enabled one), **a `text_muted` label** of at least 4.5:1, and **a
  slash** beside the label that says "unavailable" by shape. The pointer over one is `NotAllowed`. `snora_style::button::*` and
  `snora_style::chip::*` draw this for `button::Status::Disabled`.
- **Buttons and chips with words are wider in every state, enabled too: by 44 px at 100 % text and 84 px at 200 %.** They keep
  the slash's room on both sides of the label, so the label is centered and nothing moves when a button is enabled or disabled.
  **Screenshots and tight layouts change.** This includes every `snora::control` and `snora::design::control`, which keep the room by
  default; a control that is only a mark (the removable chip's ×) keeps its size, and says so with `.mark_alone()`. A `snora::control`
  with no style of its own is still drawn in iced's `button::primary` (enabled, hovered and pressed), **but its disabled look is now
  snora's** (below).
- **A disabled `snora::control` with no `style` of yours is drawn to be read, not in iced's half-strength fade** (RFC-151). iced's fade
  read 1.41:1 on iced's `Light` and 3.22:1 on `Dark`. It is now **no fill, a 1 px edge, the theme's text faded toward the page only
  while the label holds 4.5:1, and the slash**: the label and the edge are derived from the theme **by the rule the five form controls
  use on the engine path**, and not by a second one (`snora-interaction` holds it, and `snora-widgets` reads it too). Only the disabled
  look changed. Held at 4.5:1 (label) and 3:1 (edge) on iced's `Light` and `Dark`, at 100 % and 200 % text, and the edge at 3:1 on all
  22 stock themes. A control with a `style` of yours, iced's own included, draws the disabled look that style says.
- **Disabled buttons and chips are held to the contrast floors** by the drawn sweeps: the label at 4.5:1 and the edge at 3:1, in every
  preset, at 100 % and 200 % text. (A disabled text input of snora's own is held too (Added, above); iced's `text_input` used directly stays exempt.)
- **The book and two examples use snora's text input** where they used iced's: `multi_view`'s search field and the keyboard
  guide's list snippet. The keyboard guide has a new section, [The text input](docs/src/guides/keyboard.md#the-text-input-from-074);
  the pages that said "text fields are iced's" or that a disabled text input is exempt from contrast (the accessibility guide,
  "When to use snora", the architecture page, the high-contrast and theme pages) now say what holds from 0.74 and what stays
  iced's.
- **Two pages of the book moved.** The Feature flags page is now in Reference, with one table that says what each flag adds
  and when to turn it on, and names the eight features iced turns on by default; the install page keeps the default set
  and links to it. The "v0.21 Primitives" page is gone: what only it said (no role is exposed for a notice or a chip; the
  focus ring is at least 3:1; the progress bar's visual-fit checklist) is on the Notices, Chips and Progress pages. Both
  old addresses redirect.
- **snora keeps iced's `tokio` executor, on purpose, and the install page now says why** (RFC-154). Under `tokio` a task
  that panics does not stop an application's other tasks and subscriptions; on iced's `thread-pool` each panicking task
  kills a worker thread for good, until the application stops updating with no message (measured). Nothing changes for
  an application. The quick start no longer names `tokio` on its `iced` line, because snora supplies it.

### Fixed

- **Two claims of the book were wider than the truth; the migration guide says what to re-check:**
  - "caller text wraps and is never clipped": one word wider than its room is cut on seven controls (RFC-155);
  - the threat model's "no IPC": iced's `linux-theme-detection`, on in snora's default build, and the opt-in
    `system-appearance` read the desktop's color scheme over D-Bus on Linux.
- **The performance page names a fault it did not:** since 0.69 the side bar and the tab bar take time that grows with the square
  of their item count, about 10 ms at 1,000 items and 0.55 s at 10,000. **The fault itself is not fixed in this release**
  (RFC-155).
- **What a window's first frame shows is measured, and the accessibility guide and `snora::system`'s documentation say it**
  (RFC-156): when the system answers at once, that frame already shows its answer; when it does not, your default stands and
  nothing waits. No code changed.
- **Three sentences of the book were false** (found by RFC-152's inventory of every page; no team was told them):
  - the README, which is every crate's crates.io page, said Snora Design has four built-in presets: it has eight;
  - the accessibility checklist said the pointer-target test covers "all four presets": it covers all eight;
  - it also said following the system's contrast setting is not implemented: the opt-in `system-appearance` feature
    has done it since 0.72. Reduced motion is still not followed.
- **Seventeen more sentences of the book were false**, on pages an application reads (found by RFC-152's second pass,
  which read every page against the source; no team was told them):
  - **Counts and versions:** the AAA presets arrived in 0.54, not 0.53; there are eight presets, not six or four, in the
    accessibility and readability guides; Standard text on `light` and `dark` is 16.4 to 17.8:1 and 14.0 to 16.9:1;
    `snora-interaction` also depends on `iced_graphics`; the starter has six sections, not five; the overlays guide said three surfaces
    and lists four; the testing guide's count of `render_semantics.rs` tests was wrong (it is no longer given); the
    vocabulary page covers the enums of `snora-core` only.
  - **Behavior:** `snora::lucide` also needs the `widgets` feature, so `lucide-icons` alone (an engine-only build) gives
    `Icon::Lucide` and not the re-exports; a radio group and a slider answer ← and →; a selected card's border is also
    thicker (2 px against 1 px).
  - **Numbers in the budgets:** `design_diff_bytes` was negative at 0.66.0 and 0.67.0 only; the largest move of the
    build-cost ratio was 22.9% (0.69.0); the threshold is 150 KiB; the six performance scenarios are checked by hand,
    not at each release.
  - **The migration index** now lists 0.72 in its table of releases that can stop your code compiling
    (`snora_interaction::Keyed` was removed).

### Removed

- **In `snora-interaction`, for its direct users only:** `Control::on_key`, deprecated in 0.71.0, as announced. Use
  `Control::answer_keys`: `Some(message)` there is `KeyAnswer::Publish(message)`, and `None` is `KeyAnswer::Ignore`.
  `snora::Control` never had it.

## [0.73.0] — 2026-12-16

**Upgrading from 0.72:** read the [0.72 → 0.73 migration guide](docs/src/guides/migration-0.72-to-0.73.md).

> **In short:** **a disabled form control can be read** (RFC-150): the checkbox, toggle, radio group, select and slider
> are no longer faded, and say "unavailable" with a slash. **The toast relay is removed**, as announced in 0.70
> (RFC-148). **A build that draws in software only** is supported, and CI checks it.
>
> **Code:** a break only for code that still names the toast relay, tick or `Holds`, deprecated in 0.70: delete them
> (see Removed). Nothing else changes for an application. For a direct user of `snora-interaction`: `ToastReport`,
> `ToastStack::report` and `Control::on_focus_change` are deprecated, and removed in 0.76.
>
> **Appearance:** disabled checkboxes, toggles, radio groups, selects and sliders change, and so do screenshots of them;
> the pointer over one is `NotAllowed`. Disabled buttons, chips and text inputs are unchanged until 0.74.
>
> **Security:** unchanged. No advisory is new, and the same seven are accepted; `lru`'s fix is still out of reach (its
> parent, `cryoglyph`, has one release). Nothing new reads a file, the network or a system setting.

### Added

- **A build that draws in software only is supported, and CI checks it.** With `default-features = false` on snora and
  iced's `tiny-skia` without `wgpu`, no graphics driver can stop an application from starting. CI checks that this
  build resolves with no `wgpu` and links; its drawing is tested on `tiny-skia` by every drawn test. See *Feature flags*,
  "Drawing in software only".

### Changed

- **A disabled form control can be read** (RFC-150). The checkbox, toggle, radio group, select
  and slider are no longer faded to about 45 % when disabled: they have no accent, a label of at least 4.5:1, marks of at least
  3:1, and **a slash** that says "unavailable" by shape. **Filled means on, empty means off, the slash means unavailable:** an
  empty box or ring with the slash across it, or a filled one with the slash cut out of the fill in the page's color (no tick,
  no dot); a toggle's knob stays whole and the slash is in the end it is not at; the slash replaces a select's chevron and sits
  on a slider's thumb. Nothing moves: size, label and wrap are the same as when enabled. **Screenshots of disabled controls
  change.** The 0.71 radio look (an accent dot with a slash over the ring) is replaced by this one, so a chosen option that
  cannot be chosen is a filled disc with the slash cut out. `snora_style::form::row` no longer fades its disabled label. **Over a disabled control of the five, and over a radio option
  that cannot be chosen, the pointer is now `NotAllowed`** (it was none); nothing else about them changes. Disabled
  buttons, chips and text inputs are still faded, and are exempt from the contrast floors, until 0.74. **For text inputs,
  that comes through snora's own text input, new in 0.74;** iced's `text_input` used directly is not changed, because
  snora's theme hands iced colors, not styles, and the colors that would fix it break other widgets (RFC-151, amended
  2026-12-15). The book names it, with the style that fixes it.
- **The text scale's rustdoc says plainly** that a size or padding you set by hand does not follow the scale, and how to
  scale it: multiply it by `tokens.text_scale().factor()` (`Tokens::with_text_scale`, `TextScale`). Nothing in the code
  changed.

### Deprecated

- **In `snora-interaction`, for its direct users only:** `ToastReport`, `ToastStack::report` and
  `Control::on_focus_change` (not `snora::Control`), which only the toast relay used. They work as before, and are
  removed in 0.76.0. `snora` and `snora-widgets` do not use them.

### Removed

**A break:** code that still names one of these does not compile. All were deprecated in 0.70, when the toast stack
began to keep each toast's time itself (RFC-148); [Migration 0.69 → 0.70](docs/src/guides/migration-0.69-to-0.70.md)
has the lines.

- `AppLayout::on_toast_attention`, the method **and the public field** of the same name: delete the call.
- `ToastAttention`: delete the message arm that took it.
- `snora::toast::subscription`: delete it from your `subscription`, with the tick message.
- `snora::toast::Holds`, with `Holds::attend` and `Holds::sweep`: delete the value and the calls, and remove a toast
  on its `on_dismiss`.
- `Toast::with_created_at`: delete the call; the stack keeps each toast's time, from when it is first shown. Code of
  your own that reads `Toast::created_at` can assign that public field.
- `Toast::is_expired`: test your `update` on the toast's `on_dismiss` message instead. `Toast::created_at` stays;
  snora does not read it.

## [0.72.0] — 2026-12-14

**Upgrading from 0.71:** read the [0.71 → 0.72 migration guide](docs/src/guides/migration-0.71-to-0.72.md).

> **In short:** **rows that keep their own state** (RFC-149 part 2): `snora::list` pairs each row with a key you give, so
> focus, a caret, a scroll offset and an open row stay with their row through every insert, removal, move and swap.
> **Following the system** (RFC-144 step 3): the opt-in `system-appearance` feature reports the person's color scheme and
> "more contrast". **A bad number no longer panics** `snora`'s own controls.
>
> **Code:** no change for an application. For a direct user of `snora-interaction`: `Keyed`, deprecated in 0.69.0, is
> removed, as announced.
>
> **Appearance:** unchanged. (Disabled form controls change in 0.73: see the [ROADMAP](ROADMAP.md).)
>
> **Security:** no advisory is new, and the same advisories are accepted. `system-appearance` adds, on Linux, the same
> D-Bus crates as iced's `linux-theme-detection`, with the three advisories already accepted for them.

### Added

- **`snora::list`: rows that keep their own state at every change** (RFC-149 part 2). `snora::list(items, |item| key,
  |item| row)` names each row by a key you give, and pairs the row's state with its key: focus, a caret, a selection, a
  scroll offset and an open or shut state follow their row through an insert, a removal, a move and a swap, in every
  kind of control, with no id on any of them. A dialog that closes gives focus back to its row by key, wherever the row
  went. Give every row its own key; a debug build says so once per list if two share one. `.push(key, element)` adds a
  row no item gives. See [Rows that arrive](https://nabbisen.github.io/snora/guides/keyboard.html#rows-that-arrive).
- **`system-appearance`: an application can follow what the person chose in their system** (RFC-144 step 3), an
  opt-in feature that only adds an API. `snora::system::appearance_changes()` reports the color scheme and whether
  "more contrast" is on. `SystemAppearance::resolve` turns that into an `Appearance` from your default: "more" is
  `High`, and never lowers contrast. Until the system answers, your default stands. What each platform was seen to report
  is in the [accessibility guide](docs/src/guides/accessibility.md#what-each-platform-reports). **On Linux it adds the
  same D-Bus crates as iced's `linux-theme-detection`,** with the three advisories already accepted for them.

### Removed

- `snora_interaction::Keyed`, deprecated in 0.69.0, as announced. Nothing in snora used it; the toast stack is
  `ToastStack`. **It was for snora's own crates, not for applications.**

### Fixed

- **A bad number handed to `snora` no longer panics or stalls a window.** `Control::padding` takes a NaN as 0 and
  holds a huge value. `icon_element_sized` draws a size that is not finite, 0 or below as `icon_element` does, and
  holds it to 1000 px. `snora-interaction`'s widgets do the same for their sizes.

## [0.71.0] — 2026-12-12

**Upgrading from 0.70:** read the [0.70 → 0.71 migration guide](docs/src/guides/migration-0.70-to-0.71.md).

> **In short:** **larger text and larger targets, on the design path** (RFC-144 step 2): `Tokens::with_text_scale`, to
> 200 %, with sheets that grow and scroll and tab bars that wrap, so nothing is cut. **A radio option that cannot be
> chosen yet** (RFC-146, asked for by orbok): `disabled_options`. And **a focused slider or radio group keeps its keys**
> where they have nothing to do.
>
> **Code:** no change for an application. For a direct user of `snora-interaction`, `cargo-semver-checks` against
> 0.70.0 found two things and nothing else: `MarkGlyph` is `#[non_exhaustive]`, and `Control::on_key` is deprecated
> (removed in 0.74.0). **Re-check `AppLayout::header_menu`** if you set it with no menu open: its rustdoc was wrong
> ([guide §6](docs/src/guides/migration-0.70-to-0.71.md)).
>
> **Appearance:** a disabled radio group is drawn legibly, with a slash, and no longer dimmed. With `default_text_size`
> above 16, sheets are larger. A tab bar that did not fit wraps. Everything else is unchanged.
>
> **Security:** no advisory is new, and the same advisories are accepted. Two locked crates
> moved, `owned_ttf_parser` 0.25.1 → 0.25.3 and `ab_glyph` 0.2.32 → 0.2.33 (window title bars on Linux), because
> 0.25.1 was yanked on 2026-12-11. If your own gate names it, see [guide §9](docs/src/guides/migration-0.70-to-0.71.md).

### Added

- **`RadioGroup::disabled_options`: an option that cannot be chosen yet** (RFC-146, asked for by orbok), on both
  paths, by value. The option is shown in its place with a slash across its ring and a label of at least 4.5:1; a
  click does nothing, the arrows skip it, and nothing moves when it becomes available. A selected option that becomes
  unavailable stays selected and is drawn as both. Say why beside it: the book's new recipe,
  [An option that cannot be chosen yet](https://nabbisen.github.io/snora/design/recipes/unavailable-option.html).
- **Larger text, on the design path (RFC-144 step 2):** `Tokens::with_text_scale(TextScale)`, in five steps from
  100 % to 200 %, and `Tokens::text_scale()`. It sets the six text roles, every target floor, icons and the focus
  ring's width. Spacing, radii and `targets.min` are not scaled. **Text you draw with no size, and iced's own
  widgets, do not follow it:** size your text from the tokens. See [Text size and target size](https://nabbisen.github.io/snora/design/text-and-target-size.html).
- **The starter's Settings tab** offers text size (Ctrl+Plus, Ctrl+Minus, Ctrl+0) and target size (24 or 44 px),
  and the starter now uses `design::render`.
- **A sheet scrolls what does not fit**, with Page Up, Page Down, Home and End when nothing in the sheet uses them.
- **`snora::design::surfaces`** (`DIM_ALPHA`, `modal_dim`), the modal dim, re-exported like `snora::design::contrast`.
  The facade's own pages pointed at `snora_design::surfaces`, a crate an application need not depend on.
- **`snora::design::style::form`**, the form rows' style, re-exported like the other style modules. It needed a
  direct `snora-style` dependency before.
- `snora-interaction` gains `sheet_layer`, `SheetSide`, `SheetLength`, `SheetMeasure`, `scrollbar_style`,
  `Control::answer_keys`, `KeyAnswer`, `MarkGlyph::Slash` and `MarkGlyph::SlashGap`. **They are for snora's own crates,
  not for applications.**

### Changed

- **A disabled radio group is drawn legibly, no longer dimmed** (RFC-146): every option carries the slash, its label is
  at least 4.5:1 (it was 2.4 to 4.4:1), and the selected one still shows. `disabled(true)`, every option listed in
  `disabled_options`, and a group with no options are one state: the same look, no Tab stop. The other disabled form
  controls (checkbox, toggle, select, slider) are dimmed until 0.73.
- **A focused slider or radio group keeps its keys where they have nothing to do.** An arrow, Page Up, Page Down, Home
  or End on a slider at its end, and an arrow in a radio group with nowhere to go, reached your application's
  shortcuts; now they change nothing and go nowhere. With Shift, Ctrl, Alt or the logo key they are still yours.
- **The hand shows only where a click does something.** Over a radio group it shows on an option a click would choose,
  not on the selected one or the gaps. A slider shows the grab hand at rest and the grabbing hand while dragged,
  also when the drag leaves the bar; it showed the pointing hand.
- `snora_interaction::MarkGlyph` is `#[non_exhaustive]` and has two more variants: match it with a `_` arm.
- **A sheet grows with the text. Its `SheetSize` is its size at 16 px body text. With larger body text it grows
  in proportion, up to the window less one target; a top or bottom sheet also grows to its content. **An
  application that sets `default_text_size` above 16 sees its sheets grow** (by 12.5 % at 18 px). At 16 px or
  below nothing changes.
- **A tab bar whose tabs do not fit wraps onto more rows**, starting at the right under right-to-left. Before, the
  last tabs were cut. A bar that fits is unchanged.
- **The focus ring's width follows the text scale**, and its offset moves with it, so the 2 px band between a
  control and its ring is kept at every size.
- **Under `render` and `design::render`, a key press with Ctrl (Cmd on macOS) and without Alt carries no `text`.**
  iced's text fields typed the character a chord carries, and on X11 `Ctrl+0`, `1`, `9`, `-`, `=` and `+` carry
  one. `key` and `modifiers` are unchanged, so copy, cut, paste and select-all still work, and AltGr (Ctrl+Alt) still
  types. **Anything that read `text` from such a chord now gets `None`:** a custom widget, or a `text_editor`'s
  `key_binding` closure (`KeyPress::text`). A field placed outside the element `render` returns is not affected.

### Deprecated

- `snora_interaction::Control::on_key`: use `Control::answer_keys`, whose answer can also keep a key and send nothing.
  Removed in 0.74.0. `snora`'s own `Control` never had it.

### Fixed

- **A bad number in `Tokens` no longer crashes or hangs a draw.** In 0.70.0 and earlier, on the software renderer
  (tiny-skia, which iced uses with no usable GPU), a colour channel outside 0 to 1 or NaN panicked, and so did a
  NaN spacing, a NaN, infinite or huge focus-ring offset or text size, a corner radius of −∞, and an infinite or huge
  shadow alpha. **On both renderers** a text size or line height of 0 panicked, and a negative one hung the window.
  Snora now draws every value: a colour channel is held to 0 to 1 (NaN as 0), a length that is NaN is drawn as 0 and
  held to a million pixels, an alpha to 0 to 1, and a text size that is not finite and above 0 is drawn at 16 px **at
  any text scale** (a line height at 1.3). **These keep the frame drawing; they are not a promise to look right.**
  `Palette::check` reports a bad palette colour, and `Color::is_valid` any colour, including `focus.ring_color`,
  which `check` does not cover. Frames for valid tokens are unchanged.
- **A select's open list was cut by a scroll area around the select**, and **a slider stopped following a drag
  that left a scroll area.** Both are fixed, on both paths.
- **A sheet's buttons could be cut off by the window at large text** (the "Apply" button in a form sheet). They
  are reached now, by growing the sheet or by scrolling.
- **`Ctrl+1` and `Ctrl+9` from a focused text field typed a digit and did not change tab** (X11; `Ctrl+2` to `Ctrl+8`
  worked). They now change tab and type nothing. An application's own chords beside a focused field
  (`iced::keyboard::listen`) are now heard too.
- **Seven false sentences in the `snora` crate's rustdoc** (the 0.69 audit, request A). `snora::design::button`'s
  functions return a snora `control`, not an `iced::widget::button`; the five form controls do not all take Enter and
  Space (each one's page lists its keys); `snora::design`'s primitives (`button`, `card`, `notice`, `chip`,
  `progress`) need `widgets` as well as `design`, and its list now names everything it exports; `snora::widget`'s
  list names the tab bar and the breadcrumb too; the crate's lead
  names all its entry points; `snora-interaction` also depends on `iced_graphics`; `snora-core` has dependencies
  (no iced, no other snora crate); `Tokens` has an elevation scale. "Engine-only builds" now says that
  `default-features = false` also turns off iced's own default features, and the deprecated toast items say they
  are removed in 0.73.
- **Twelve false sentences in the `snora-widgets` crate's rustdoc** (the 0.69 audit, request B). The design buttons,
  chips and notice actions are snora `control`s, not wrapped iced widgets, and not every control takes Enter and
  Space; there are five button variants (`link`); progress is drawn by snora; after an ancestor crumb is pressed,
  focus lands on the same crumb in either direction; the toast does not repeat `icon_element_sized`; the tooltip rail
  is 64 px only at default sizes; no preset's ring is wider than its offset; a raised card has no shadow in the
  high-contrast presets; the notice's ring is measured against its own fill; and "everything here" is not all under
  `snora::widget`. `design::widget`'s mapping table gains the side bar's name size and tooltip spacing, public pages
  no longer point at private paths, and the crate's crates.io description names everything it holds.
  `app_tab_bar` takes its `TabBar` by value (it said "cloned by the widget"), and `Select`'s page now says itself
  what needs `snora::render`, instead of pointing at a module page that does not render.
- **Eighteen false sentences in the rustdoc of `snora-interaction` and `snora-core`** (the 0.69 audit, request C).
  - **`AppLayout::header_menu()` said that setting any value, "typically an empty `Space`", opts into the
    click-outside backdrop.** Set while no menu is open, it covers the page: a click closes a menu that is not there,
    and the page takes no focus. The setter and the field now say to set it only while the application's own menu is
    open.
  - **`ToastPosition` contradicted itself:** the newest toast nearest the top edge appears *above* the older ones.
  - `ToastLifetime::Transient` described the countdown before 0.70: the stack counts from first showing, pauses while
    the reader is on the toast, and does not read `created_at`.
  - `Control::id`'s page began with `clip`'s description, and `clip` had none.
  - **Six pages (`Control`, `StatusMark`, `SliderBar`, `ChordText`, `MenuKeys`, `Inert::beneath_menus`) pointed at
    module documentation that docs.rs does not show;** that text is now on the pages themselves.
  - Also corrected: `snora_core::shortcuts`' page carried the sidebar's sentence; the `Icon` page's link to the icons
    guide was broken; `SheetEdge` said a sheet slides in (none is animated); `readable_text` quoted figures that do
    not reproduce; a menu opens above its trigger when it fits only there; the menu ids' required traits; the crumb
    leaf is told apart by the missing rule, not by colour; `on_focus_change` and `ToastStack::report` serve only the
    deprecated relay; the crate pages' lists and their "single channel" for closing; a sheet's backdrop at any edge;
    and `Underlined::reach` now says what a unit is.
- **Twelve false sentences in the rustdoc of `snora-design` and `snora-style`** (the 0.69 audit, request D).
  - **`snora::design::theme`** said it carries every colour role. It reads 11 of the 18; the seven it does not
    (`surface_raised`, `text_secondary`, `text_muted`, `border`, `info`, `info_text`, `focus`) are named.
  - `DIM_ALPHA` said the two paths' dims differ on purpose; both are 0.44.
  - The old `snora_widgets::design::style` import fails with a plain "unresolved import", not an error naming
    `snora-style`.
  - Also corrected: `snora-design` puts iced style types in `snora-style`, not `snora-widgets`; `FocusTokens` says
    snora's controls draw their own ring; a raised card has no shadow in the high-contrast presets; the soft presets
    set `Aa`; a focus ring's floor is WCAG 1.4.11; `button.rs` in iced reads `background.strong` as a fill; and
    four figures (`light`'s range, the `check` example, the tab's 6.07:1, the dim's 1.2 %).
  - Repository paths on these pages are now links to the book.
- **The nine deprecation notes now name the release that removes the item,** as the versioning policy says they
  do: 0.73.0 for the toast relay and its parts, 0.72.0 for `snora_interaction::Keyed`. The book no longer says
  `Tokens` has no elevation scale, and "in v0.20" is gone from present-tense rustdoc and book pages.
- **The book now shows `Palette::check()`** where it says how to customize a palette. It was only in the 0.68 → 0.69
  guide, and the page told readers to compare one pair by hand with a crate (`snora-design`) an application need not
  depend on. `chip::removable_with_tooltip` is now named on the chips page.

## [0.70.0] — 2026-12-08

**Upgrading from 0.69:** read the [0.69 → 0.70 migration guide](docs/src/guides/migration-0.69-to-0.70.md).

> **In short:** **the toast stack keeps each toast's time itself** (RFC-148) and sends `on_dismiss` when it runs out:
> nothing needs wiring, and a toast waiting for room no longer expires unseen. **Focus stays on a control whose id
> stays the same when rows arrive** (RFC-149): in an application whose lists update, the next Enter presses what the
> reader chose, not whatever row took its place. A debug build names, once, a control snora cannot follow.
>
> **Code:** **one compile change.** `design::button`'s variants, `chip::filter` and `chip::removable` return `Button`,
> `Chip` and `Removable`, which take an `.id(..)`: add `.into()` where you returned, stored or collected one as an
> `Element` ([guide §5](docs/src/guides/migration-0.69-to-0.70.md)). Deprecated, removed in 0.73: the toast relay
> (`on_toast_attention`, `ToastAttention`, `subscription`, `Holds`, `Toast::with_created_at`, `Toast::is_expired`);
> `Holds::sweep` and `Holds::attend` now do nothing. **If you remove toasts only by sweeping, handle `on_dismiss`**, or
> they stay. `cargo-semver-checks` against 0.69.0 found those deprecations and nothing else. It does not see a changed
> return type, so the break above is declared here, not found by it.
>
> **Appearance:** unchanged. Where focus lands after rows arrive changes; re-check a test that pinned it.
>
> **Security:** no third-party crate changed since 0.69.0. The advisory gate is clean, with the same accepted
> advisories.

### Changed

- **The toast stack keeps each toast's time, and publishes its `on_dismiss` when it runs out** (RFC-148). Nothing needs
  wiring: no subscription, no attention message, no sweep. A toast's time runs only while it is shown and nobody is on
  it, by pointer or keyboard, and then starts again in full, so **a toast waiting for room no longer expires unseen**.
  `on_dismiss` is now sent for expiry as well as for the ×. A toast replaced under its id by another title, message or
  lifetime gets its whole time; a rebuilt stack gives every toast its whole time. Nothing stops compiling. See the
  [migration guide](docs/src/guides/migration-0.69-to-0.70.md). The examples drop their wiring.
- **`snora::toast::Holds::sweep` and `Holds::attend` do nothing:** they remove nothing and change nothing, so upgrading
  alone is enough. A test that expires toasts through `sweep` now fails, and an application that removes toasts only
  by sweeping, with nothing on `on_dismiss`, keeps them.
- **The `workbench`, `breadcrumb` and `responsive_body` examples give their controls an id that stays the same**
  (RFC-149): focus stays on a button when the page changes around it, and a debug build says nothing about them. **If
  your application began as a copy of one of them,** give your rows' controls ids the same way: name the row, not its
  place.

### Deprecated

- `AppLayout::on_toast_attention`, `ToastAttention`, `snora::toast::subscription`, `snora::toast::Holds` (`sweep`,
  `attend`), `Toast::with_created_at` and `Toast::is_expired`. Each still compiles; the two `Holds` methods do
  nothing, and the others work as before. Removed in 0.73, the third minor after this one (the versioning policy).

### Fixed

- **Focus stays on a control with the same id, wherever its row went** (RFC-149). Before, rows arriving above the
  focused control with no press (a feed, a background load, a filter, a re-sort) left focus on another row, because
  iced keeps widget state by place, and the next Enter pressed what the reader had not chosen. A `snora::control`,
  `text_input` or `text_editor` **with an id that stays the same** now keeps focus. Nothing scrolls, and your own
  `focus(id)`, a click, Tab and Escape win. A followed input's caret goes to its end. **A control without such an id
  behaves as before**, above all one of several with the same words: give it an id (one made in `view` counts as
  none). **In a debug build** snora says so on standard error, once per control; a release build says nothing. The
  book's [limit](docs/src/guides/keyboard.md#rows-that-arrive) says it plainly, and a list of snora's that needs no id
  is planned (RFC-149 part 2). This changes where focus lands in any application whose lists update. See the
  [migration guide](docs/src/guides/migration-0.69-to-0.70.md).
- **`design::button`'s variants and the chips take an id, so the warning's fix can always be made** (RFC-149).
  **Breaking, one line per site:** they return `Button`, `Chip` and `Removable` instead of an `Element`, each with
  `.id(..)` (and `.remove_id(..)` for a removable chip's ×) and nothing else; add `.into()` where you returned,
  stored or collected one. The warning is never about a control an application cannot name: breadcrumb crumbs,
  menu items and a notice's buttons. `snora-interaction` gains `unwarned` (for snora's own crates). **A toast's close
  mark stays on its own toast, because the stack keeps each toast by its id; it is also named from that id**
  (`snora-toast-{id}-close`, on the rendered-surface identifiers page), so the warning never asks it for one and
  your `focus(id)` can reach it.

[Unreleased]: https://github.com/nabbisen/snora/compare/0.79.0...HEAD
[0.79.0]: https://github.com/nabbisen/snora/compare/0.78.0...0.79.0
[0.78.0]: https://github.com/nabbisen/snora/compare/0.77.0...0.78.0
[0.77.0]: https://github.com/nabbisen/snora/compare/0.76.0...0.77.0
[0.76.0]: https://github.com/nabbisen/snora/compare/0.75.0...0.76.0
[0.75.0]: https://github.com/nabbisen/snora/compare/0.74.0...0.75.0
[0.74.0]: https://github.com/nabbisen/snora/compare/0.73.0...0.74.0
[0.73.0]: https://github.com/nabbisen/snora/compare/0.72.0...0.73.0
[0.72.0]: https://github.com/nabbisen/snora/compare/0.71.0...0.72.0
[0.71.0]: https://github.com/nabbisen/snora/compare/0.70.0...0.71.0
[0.70.0]: https://github.com/nabbisen/snora/compare/0.69.0...0.70.0
