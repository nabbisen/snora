//! What a reader sees of each control (RFC-159): the laid-out bounds less the scroll offsets of every scroll area around it, clipped
//! by their viewports and by the window.
//!
//! **Why it is here:** "Tab reached a control" proves nothing if the control is 0 px tall, or scrolled out of sight (RFC-159 F-1:
//! the dialog's buttons were 0 px tall, Tab stopped on them and nothing changed on screen). A test of "whole when Tab reaches it"
//! reads this, not the layout bounds. The clip is computed from the scroll areas' own translations, so a control scrolled into view
//! reads as shown and one that is not reads as `None`.

use std::sync::{Arc, Mutex};

use iced::{Point, Rectangle, Size, Vector};
use iced_runtime::core::widget::Id;
use iced_runtime::core::widget::operation::{self, Operation};

use super::removal::Rig;

/// One focusable control, as laid out and as seen.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    /// The laid-out bounds.
    pub layout: Rectangle,
    /// Whether it has focus.
    pub focused: bool,
    /// What a reader sees of it, or `None` when nothing.
    pub shown: Option<Rectangle>,
}

impl Seen {
    /// Laid out less than 1 px wide or tall.
    pub fn no_size(&self) -> bool {
        self.layout.width < 1.0 || self.layout.height < 1.0
    }

    /// Less than 2 px of it is in sight.
    pub fn unseen(&self) -> bool {
        self.shown.is_none_or(|s| s.width < 2.0 || s.height < 2.0)
    }

    /// All of it is in sight.
    pub fn whole(&self) -> bool {
        !self.no_size()
            && self.shown.is_some_and(|s| {
                s.width >= self.layout.width - 0.5 && s.height >= self.layout.height - 0.5
            })
    }
}

struct Read {
    out: Arc<Mutex<Vec<Seen>>>,
    stack: Vec<(Rectangle, Vector)>,
    pending: Option<(Rectangle, Vector)>,
    window: Rectangle,
}

impl Operation for Read {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        if let Some(p) = self.pending.take() {
            self.stack.push(p);
            operate(self);
            self.stack.pop();
        } else {
            operate(self);
        }
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        _content: Rectangle,
        translation: Vector,
        _state: &mut dyn operation::Scrollable,
    ) {
        self.pending = Some((bounds, translation));
    }

    fn focusable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        state: &mut dyn operation::Focusable,
    ) {
        let mut shift = Vector::new(0.0, 0.0);
        let mut clip = self.window;
        for (viewport, translation) in &self.stack {
            let vp = Rectangle {
                x: viewport.x - shift.x,
                y: viewport.y - shift.y,
                ..*viewport
            };
            clip = clip
                .intersection(&vp)
                .unwrap_or(Rectangle::new(Point::ORIGIN, Size::ZERO));
            shift += *translation;
        }
        let at = Rectangle {
            x: bounds.x - shift.x,
            y: bounds.y - shift.y,
            ..bounds
        };
        self.out.lock().unwrap().push(Seen {
            layout: bounds,
            focused: state.is_focused(),
            shown: at.intersection(&clip),
        });
    }
}

/// Every focusable control of the tree in the order Tab visits them, as laid out and as seen in a window of `window`.
pub fn seen<M: Clone + 'static>(rig: &mut Rig<M>, window: Size) -> Vec<Seen> {
    let out = Arc::new(Mutex::new(Vec::new()));
    rig.run(Box::new(Read {
        out: out.clone(),
        stack: Vec::new(),
        pending: None,
        window: Rectangle::with_size(window),
    }));
    std::mem::take(&mut *out.lock().unwrap())
}
