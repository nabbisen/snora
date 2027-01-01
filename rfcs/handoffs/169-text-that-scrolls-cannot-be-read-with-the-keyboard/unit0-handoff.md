# Developer handoff — RFC-169 Unit 0: a text that scrolls, read with the keyboard; a prototype and its measurement

**Governing RFC.** [RFC-169](../../accepted/169-text-that-scrolls-cannot-be-read-with-the-keyboard.md), accepted by the owner 2027-01-01.
**Scheduled.** 0.80 if it is ready. It does not hold the cut (ROADMAP, "Now").
**You can start now.** RFC-167's build comes first if you cannot do both. **Nothing lands from this unit:** no push, no commit on `main`.

**Read first:** R-1 to R-6 in the RFC. The architect's trial is in `.git-exclude/tasks/architect/rfc169-evidence/`: `zz_v080.rs` (the rules, run from a test) and `rules.txt`. It is a trial of the rules and not a design: it has no ring, keeps its state
outside `render`, and does not know a disabled control's or a click's starting point.

## 1. First, the two questions that may stop it

1. **Can a plain iced `scrollable` be a Tab stop (R-3)?** It has no focus state of its own. Show where "this area has focus" is kept, and that it stays with the same area when the view is rebuilt, when rows arrive above it, and when another area comes
   or goes. **If it can move to an area the reader did not choose, and nothing can prevent it, stop and send that.** Letting go of focus is a clean answer. Focus on the wrong area is not.
2. **Can a covered area be hidden from the root (R-4)?** Today `Inert` hides focus targets from an operation and not scroll areas. **Look for what else relies on that:** an application's own `scroll_to` under a dialog, and
   focus that is scrolled into view, must go on as they do.

Send word at once if either has no clean answer. The rest is then not needed.

## 2. Prototype

Where Tab is answered (`tab_keys.rs`), by R-1 to R-6. **One order of Tab stops, not two:** the area takes its place among the controls, in reading order, going round, both ways.

- **In a window with no such area, nothing changes.** Every keyboard test passes unedited. Name each one that does not, and why.
- **snora's own surfaces** (a dialog's or sheet's own scrolling, the side bar, a menu, a select's list, a toast) get no new stop and scroll as today. An area of the application's **inside** one of them follows R-3.
- **R-5 at the end:** the keys stay the area's. snora's sheet and toast let the key go at their end today. Say what changes if they are brought into line.

## 3. Measure

| | What |
|---|---|
| **Reach** | the trial's eight scenes by real key events, at 800 × 600 and 480 × 640, the five text steps, both paths: the share of each area ever on the screen. 100 % in each |
| **The ring** | whole, and 3:1 or more, on every preset and the engine path; in an area partly out of view; in one that fills the window to its edge; at 200 % |
| **Starting points** | a click in the text, then Tab; a control disabled while it had focus, then Tab; F6 from an area; Shift+Tab into and out of one |
| **Covers** | a dialog, a sheet, both, each menu slot, an open header menu, an open select: nothing beneath moves, by any of the four keys. Focus that was on an area comes back to it when the cover goes |
| **Change under the reader** | the area with focus stops scrolling (the window grows, the text shrinks), gets a control, or goes: what has focus then |
| **Who hears the key** | `keyboard::listen()` and `event::listen_with`, in the middle and at the end. A slider keeps all four, a text field Home and End, an iced `text_editor` what it takes. With Ctrl, Alt, Shift or the logo key: never snora's |
| **A focused control scrolled out of view** | what Enter does after Page Down, against after the wheel today. Report it only. Do not mend it here |
| **Cost** | a key, a Tab and a frame, with 3,000 rows, against `main` |
| **Sideways** | a table of 12 columns in a `scrollable` that scrolls both ways: what the keyboard can and cannot see. Report it only |

On tiny-skia and wgpu (one thread for wgpu), left to right and right to left, and in Japanese. **Show that each test can fail:** put the fault in, and keep the output.

**Pictures for the owner, in one file:** the ring on a page of text, on a text beside a list, and on the text in a dialog, at 100 and 200 %, on `light`, `dark` and the engine path. **It is a new thing on the screen, and the look is the owner's to rule on.**

## Not to do

- No new public name and no setting. If the prototype seems to need one, stop and say so.
- The book and the examples are not touched. List the lines that Unit 1 will change.
- The arrows and Space do not scroll. They are not in the RFC.
- No real windows. **Never touch the owner's settings** (D-Bus, dconf, portals). Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak.

Send `.git-exclude/review-request/rfc169-unit0/README.md`, with `evidence/`.
