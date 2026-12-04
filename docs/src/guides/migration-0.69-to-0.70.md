# Migration 0.69 → 0.70

> **Nothing stops compiling.** The toast stack keeps each toast's time itself (RFC-148). The lines that did
> it for the stack are deprecated: **delete them. Until you do, a toast waiting for room still expires unseen.**

## Who is affected

| You use… | What changes | Do |
|---|---|---|
| Transient toasts, removed on `on_dismiss` | The stack sends `on_dismiss` when a toast's time is up (§1) | Make sure that arm removes the toast: it already does, for the × |
| `snora::toast::subscription`, `Holds`, `on_toast_attention` | Deprecated; they still work (§2) | Delete them |
| Transient toasts with **no** `on_dismiss` handling | The message arrives when the time is up | Remove the toast on it |
| `on_dismiss` for something only a reader's click should do | It is also sent when the time is up (§1) | Separate the two: use `persistent()`, or do not treat it as a click |
| A test that expires toasts with `with_created_at` or `is_expired` | Both are deprecated; the stack does not read `created_at` | Test your `update` on the dismiss message ([Testing](testing.md)) |
| Anything else | Nothing | Nothing |

## 1. The stack sends `on_dismiss` when a toast's time is up

A toast's time runs only while it is on screen and nobody is on it, by pointer or by keyboard. When that ends,
the whole time starts again. Then the stack publishes the toast's `on_dismiss`, once: the message its × publishes.

**`on_dismiss` now means "this toast is over", not "the reader pressed ×".** If your arm does more than remove the
toast (marks a notice as read, say), it now does that on expiry too.

A toast waiting for room no longer runs out unseen. A toast your layout is not given has no time running. See
[While a toast is being read](../getting-started/04-toasts.md#while-a-toast-is-being-read).

## 2. The lines to delete

```diff
 struct App {
     toasts: Vec<Toast<Message>>,
-    holds: snora::toast::Holds,
 }

 enum Message {
     Dismiss(u64),
-    ToastTick,
-    ToastAttention(u64, ToastAttention),
 }

 // in update
-    Message::ToastTick => self.holds.sweep(&mut self.toasts, Instant::now()),
-    Message::ToastAttention(id, attention) => {
-        self.holds.attend(id, attention, &mut self.toasts, Instant::now());
-    }

 // in subscription
-    snora::toast::subscription(&self.toasts, || Message::ToastTick)

 // in view
     AppLayout::new(body)
         .toasts(self.toasts.clone())
-        .on_toast_attention(Message::ToastAttention)
```

**While the sweep is still there, it works as it did in 0.69.** It counts from when the toast was made and does not
ask the stack, so **a toast waiting for room is still removed unseen,** and without the relay so is one being read.
The stack counts as well, and whichever is first removes the toast, once.

Deprecated, and removed in a later release that breaks something anyway: `AppLayout::on_toast_attention`,
`ToastAttention`, `snora::toast::{subscription, Holds}`, `Toast::with_created_at` and `Toast::is_expired`.
