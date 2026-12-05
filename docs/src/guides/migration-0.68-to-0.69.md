# Migration 0.68 → 0.69

> **No code change is required.** Two things behave differently: **focus that moves without the pointer
> now scrolls into view,** and **the toast stack changed where the toasts do not all fit the window,**
> which happens first in short windows.

## Who is affected

| You use… | What changes | Do |
|---|---|---|
| More toasts than the window holds (seven one-line toasts at 600 px) | The newest that fit whole are shown; the older ones wait (§1) | Re-check screenshots of a full stack |
| `on_toast_attention` with `Holds::attend` | A stack just built releases holds that never were; `Holds::attend` changes nothing for them | Nothing |
| `on_toast_attention` with your own bookkeeping | The same releases reach your handler | Ignore a release you hold nothing for (§2) |
| `snora_interaction::Keyed` directly | Deprecated | It is not meant for applications |
| Controls inside a `scrollable` | Focus moved without the pointer scrolls them into view (§3) | Delete any scrolling of your own that did this; re-check screenshot tests |
| A `text_input` or `text_editor` whose id is made anew in `view` | Focused, it is pulled back into view after each message (§3) | Make the id once, in your state |
| An `on_scroll` handler that takes every call as the reader's | It also hears snora's scroll (§3) | Check what it does then |
| A test that runs `traverse`'s or `focus_zone`'s task by hand | The task has a second action, a redraw (§3) | Skip it |
| Anything else | Nothing | Nothing |

## 1. A stack that does not fit

Until 0.68 the toasts past the window's height were squeezed to nothing, and their × could still take
focus. At the bottom positions the newest were the ones squeezed. From 0.69 the stack shows the newest
that fit whole; the rest are not drawn, take no click and no focus, and come back as shown ones are
closed. **A waiting toast's time runs, as a squeezed toast's did:** use `persistent()` for anything the
reader must not miss (every error is persistent by default). See [When the stack does not fit](../getting-started/04-toasts.md#when-the-stack-does-not-fit).

Toasts also keep their state when a menu or a modal opens or closes: focus on a toast stays there.

## 2. Releases from a stack just built

**A stack just built reports, once, `FocusLost` and `PointerLeft` for every toast the reader is not
on.** That is your application's first frame, or a `view` that wraps `snora::render` differently from
the last one. It fixes a toast held for ever after such a rebuild.

So **a release can arrive for a hold that never was.** `Holds::attend` now changes nothing for one;
until 0.68 a `PointerLeft` or `FocusLost` with no hold before it restarted the toast's countdown. Your
own bookkeeping should ignore it too.

0.70 is planned to move the countdown into the stack (RFC-148), and to deprecate this wiring.

## 3. Focus is scrolled into view

**Focus that moves without the pointer is scrolled into view,** with nothing to call, your own
`focus(id)` included. A pointer press never scrolls. Closing a dialog or a menu shows the control
focus returns to, even if the reader had scrolled away. See
[Focus is scrolled into view](keyboard.md#focus-is-scrolled-into-view), with its limits.

**Make an input's id once, in your state, not in `view`.** snora tells one `text_input` or `text_editor`
from another by its id, so an id made anew on every `view` makes the focused input another one each
time, and it is pulled back into view after each message.

`traverse` and `focus_zone` now return a task of two actions: the focus operation, then a redraw.
