# Migration 0.78 → 0.79

> **`context_menu` and `header_menu` take the message that closes the menu** (§1). **If you put an empty `Space` in `header_menu` while a
> menu is open, delete that line:** it now hides the menu (§2). `on_close_menus` is deprecated (§3). **A dialog is now above a sheet** (§4).
> **`dialog` and `sheet` say how they close,** and `on_close_modals` and `escape` are gone (§5).
> **On Linux, run `cargo update -p zbus -p zvariant`,** also if you did it for 0.78 (§6).

## Who is affected

| You use… | What changes | Do |
|---|---|---|
| **`AppLayout::context_menu` or `header_menu`** | **It does not compile:** each takes a second argument (§1) | **Pass the message that closes the menu** |
| **`header_menu` with an empty element, for `app_header`'s menus** | It covers the page, so **the open dropdown is not drawn** (§2) | **Delete the line** |
| A menu in one of those slots, without `on_close_menus` | The page beneath is covered, and the menu closes on a click outside and on Escape (§1) | Answer the message |
| The fields `context_menu` or `header_menu` | Each is `Option<(Node, Message)>` | Read the first part for the menu |
| `on_close_menus` | Deprecated: the compiler warns (§3) | See §3 |
| A dialog and a sheet open together | **The dialog is above the sheet, and covers it.** It was the other way round (§4) | If a dialog's button opens a sheet, close the dialog first |
| **`AppLayout::dialog` or `sheet`** | **It does not compile:** each takes a second argument (§5) | **Say how it closes** |
| **`on_close_modals` or `escape`** | **Removed** (§5) | Move the message into that argument |
| **Linux, with iced's defaults or `system-appearance`** | Two dependencies have security fixes (§6) | **`cargo update -p zbus -p zvariant`** |
| `app_header`'s menus or a `select` only | Nothing | Nothing |

## 1. The slot takes the message

Before, a menu in one of these slots closed on a click outside only if you had set `on_close_menus`, and nothing told you so (RFC-165).

<!-- not compiled: the same line before and after; the 0.78 one no longer compiles -->
```rust,ignore
// 0.78
.context_menu(menu)
.on_close_menus(Message::CloseMenus)

// 0.79
.context_menu(menu, Message::CloseMenus)
```

A click outside the menu publishes the message, and so does Escape.

**What a filled slot does now:**

- **The page beneath is covered:** no click, no key, no hover, no wheel. With `on_close_menus` set it was so already.
- **A dropdown or a select left open in the page is not drawn,** and is drawn again when the slot is emptied.
- **A select open inside the slot closes first.** That click or Escape closes the list only; the next one closes the menu.
- **With both slots filled, the context menu is the upper one.** A click outside closes it alone; the next one closes the header's.

## 2. An empty element in `header_menu`

Up to 0.58 the guide told you to set `header_menu(space())` while a menu of `app_header` was open. It has not been needed since 0.59.
**Do not give it a message: delete it.** A filled slot covers the page, and the dropdown with it.

## 3. `on_close_menus` is deprecated

It is removed in 0.82.0. Until then it does what it did for a dropdown or a select that is open in the page, and nothing for the two slots.

- **A menu in a slot:** its message goes with it (§1).
- **`app_header`'s menus:** answer `MenuAction::MenuCloseRequested` ([0.77 → 0.78, §1](migration-0.77-to-0.78.md#1-an-open-list-asks-to-be-closed)).
- **A `select`:** answer `on_open_change(false)`.

Then delete the line.

## 4. A dialog is above a sheet

Before, the sheet was drawn above the dialog. A question such as "Discard your changes?" could lie under the sheet that it was about, more of
it the larger the text was, and Tab and Enter still answered it (RFC-166).

- **The dialog covers the sheet as it covers the page:** no click, no key, no hover, no wheel, and a list left open in the sheet is not drawn.
- **When the dialog goes, the sheet is as the reader left it:** focus and scroll position. A text input's caret comes back at the end of its text.
- **A sheet that a dialog's button opens is covered by that dialog.** Close the dialog in the same update.
- **A test that looks for `snora-modal-dim`** finds two with both open, each the window's size.

A dialog alone and a sheet alone are drawn as before.

## 5. A dialog and a sheet say how they close

<!-- not compiled: the same lines before and after; the 0.78 ones no longer compile -->
```rust,ignore
// 0.78
.dialog(Dialog::new(card))
.on_close_modals(Message::CloseDialog)

// 0.79
.dialog(Dialog::new(card), Closes::OutsideOrEscape(Message::CloseDialog))
```

| You had | Write |
|---|---|
| `on_close_modals(m)` | `Closes::OutsideOrEscape(m)` |
| `escape(Escape { modal: Some(m), .. })` alone | `Closes::EscapeOnly(m)` |
| neither | `Closes::FromInside`. Look once whether it was on purpose: **only a control inside closes it** |
| both, with different messages | Choose one message. They can no longer differ |
| `escape(Escape { menu: Some(m), .. })` | Delete it: Escape publishes the message given with the menu (§1) |

- **One message for both used to close both.** With a dialog over a sheet, the dialog's message is the only one published. Give each its
  own, so that the sheet stays when the question goes.
- **The fields** are `Option<(Dialog, Closes)>` and `Option<(Sheet, Closes)>`.
- **`snora_interaction::Inert::beneath_menus`,** if you build a layer of your own with it, takes the close message only.

## 6. On Linux: update `zbus` and `zvariant`

Three advisories were published after 0.78: `RUSTSEC-2026-0740`, `-0741` and `-0752`. With `zbus` before 5.19.3 and `zvariant` before 5.15.2, a
program that may send to yours over D-Bus can cut it off, make it use up memory or make it panic. (The third concerns only a program that offers a D-Bus
service.) They are in your application on Linux through iced's default `linux-theme-detection`, or snora's `system-appearance`; both read the
desktop's color scheme with them. **They are not new in 0.79, and upgrading snora does not change your lockfile:**

```sh
cargo update -p zbus -p zvariant
```

**Do it again if you did it for 0.78:** that fix was 5.19.1.

## Fixed

**A header menu is open with focus on its title, and a dialog opens and closes:** the title has its focus back at once. Before, nothing was
focused until the menu closed.
