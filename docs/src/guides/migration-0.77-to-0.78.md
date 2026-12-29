# Migration 0.77 → 0.78

> **An open menu or select closes on a click outside and on Escape, with nothing to wire** (§1). **If you `match` on `MenuAction`
> without a wildcard, add one line** (§1). **Tab goes round** (§2). **A list's rows are as wide as the list** (§3).
> `FocusTokens::ring_color` and `FocusTokens::new` are removed (§4). **On Linux, run `cargo update -p zbus`** (§5).

## Who is affected

| You use… | What changes | Do |
|---|---|---|
| **A `match` on `MenuAction` with no wildcard** | **It does not compile** (§1) | **Add the arm in §1** |
| A `match` on `MenuAction` with a wildcard | It compiles, and your menu does not close on a click outside (§1) | Add the arm in §1 |
| `app_header` menus or a `select`, without `on_close_menus` | They ask to be closed, and cover the page while open (§1) | Answer them (§1) |
| `on_close_menus` | It is published as before | Nothing. If your menus are all in `app_header`, you may delete it |
| A `render_menu` in `context_menu` or `header_menu` | It does not ask by itself | Keep `on_close_menus` |
| A Tab of your own that wraps at the ends | It is no longer needed (§2) | Delete it |
| `FocusTokens::ring_color` or `FocusTokens::new` | Removed (§4) | See §4 |
| `snora-interaction` directly | `keeps_place` is removed (§4) | See §4 |
| **Linux, with iced's defaults or `system-appearance`** | A dependency has a security fix (§5) | **`cargo update -p zbus`** |

## 1. An open list asks to be closed

Before, a header menu closed on a click outside or on Escape only if you had set `on_close_menus`, and nothing told you so (RFC-164).

**A header menu sends `MenuAction::MenuCloseRequested(menu_id)`.** Answer it:

<!-- not compiled: one arm of an application's own `match` -->
```rust,ignore
MenuAction::MenuCloseRequested(_) => state.active_menu = None,
```

**A select publishes `on_open_change(false)`,** as it already did for Escape. If you store the `bool`, there is nothing to do.

Either message can arrive more than once. **If you do not answer,** the page is live again from the next view, and nobody is locked in.

**Without `on_close_menus`, this is new while a list is open** (with it, it was so already):

- the page beneath takes no click and does not scroll;
- a click on another menu's title closes the open menu, and a second click opens the other.

**In every application:**

- **The open list's own title or trigger keeps its focus and its ring,** and Enter on it closes the list. It is one more Tab stop while
  the list is open.
- **In a dialog or a sheet, a click outside an open select closes the list, and the dialog stays.**

## 2. Tab goes round

After the last control comes the first, and Shift+Tab on the first goes to the last. Before, one press at each end left nothing focused.
In a dialog or a sheet it goes round within it. **If a test of yours counts Tab presses, or expects no focus after the last control, change it.**

A toast that is alone in its window keeps focus on its × when Tab is pressed again, and waits until it is closed.

## 3. Lists

- **A row is as wide as its list,** in a select, a header menu and a `render_menu`. A click beside a short label chooses that item; before, it
  went to the page beneath.
- **A menu's row is highlighted under the pointer,** as a select's is.
- **Under right-to-left, a header menu's labels stand at the right.** No other label moves.

**Re-check:** screenshot tests that show an open menu or select.

## 4. Removed, as announced in 0.75

- **`FocusTokens::ring_color` and `FocusTokens::new`.** The ring's color is `palette.focus`. To change the width or the offset, copy a
  preset's group: `let mut focus = Tokens::light().focus;`, and set `ring_width` or `ring_offset`.
- **`snora_interaction::keeps_place`,** only if you depend on that crate directly: use `Places::new(&names)` and `ItemPlace::keep(control)`.

## 5. On Linux: update `zbus`

`zbus` before 5.19.1 can be cut off from D-Bus by a single message (`RUSTSEC-2026-0724`, 2026-12-26). It is in your application on Linux
through iced's default `linux-theme-detection`, or snora's `system-appearance`; both read the desktop's color scheme with it. **It is not
new in 0.78, and upgrading snora does not change your lockfile:**

```sh
cargo update -p zbus
```
