# Migration 0.69 → 0.70

> **Nothing stops compiling, and upgrading is enough.** The toast stack keeps each toast's time itself
> (RFC-148), and `Holds::sweep` and `Holds::attend` now **do nothing**. Delete them when you like.

## Who is affected

| You use… | What changes | Do |
|---|---|---|
| Transient toasts, removed on `on_dismiss` | The stack sends `on_dismiss` when a toast's time is up (§1) | Make sure that arm removes the toast: it already does, for the × |
| `snora::toast::subscription`, `Holds`, `on_toast_attention` | Deprecated; `Holds` does nothing (§2) | Delete them |
| Transient toasts removed by `Holds::sweep` alone, with no `on_dismiss` handling | They **stay**: the sweep does nothing, as the × of such a toast already did | Remove the toast on `on_dismiss` |
| `Holds::sweep` for toasts that snora does not draw (your own widgets, or a queue you do not give the layout) | Nothing expires them | Keep your own time for them |
| A test that expires toasts through `Holds::sweep` | **It fails:** the sweep removes nothing (§3) | Test your `update` on the dismiss message |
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

**Until you delete them, they do no harm.** `Holds::sweep` removes nothing and `Holds::attend` changes
nothing, so the toast being read and the toast waiting for room are kept whatever your code still calls. The
subscription still ticks twice a second while a transient toast is present, and `on_toast_attention` still
reports.

Deprecated in 0.70, and removed in 0.73 (the third minor after it, by the versioning policy): `AppLayout::on_toast_attention`,
`ToastAttention`, `snora::toast::{subscription, Holds}`, `Toast::with_created_at` and `Toast::is_expired`.

## 3. A test that expired toasts through the sweep

Such a test now fails. The time is snora's to keep; what is yours is what your `update` does when it hears
that a toast is over:

```diff
-    let mut holds = snora::toast::Holds::default();
-    holds.sweep(&mut app.toasts, start + Duration::from_secs(60));
+    app.update(Message::Dismiss(1));
     assert!(app.toasts.iter().all(|t| t.id != 1));
```

The [testing guide](testing.md) has a whole example.
