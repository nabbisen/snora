//! RFC-145: reading snora's three marks from a frame.
//!
//! **The shapes here are this file's own description** of a tick, a down-pointing filled triangle and an ×. Nothing is
//! read from the font or from `make-marks-font.py`, so a wrong outline there fails here. Coordinates are fractions of the
//! ink's own tight box, `(0, 0)` at its top left, so the reading does not depend on the size, the scale or the box the
//! mark sits in.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// A short stroke down to the right, then a long one up to the right.
    Tick,
    /// A filled triangle pointing down.
    Chevron,
    /// The two diagonals.
    Cross,
    /// One diagonal, top left to bottom right, as on a "no entry" sign (RFC-145, RFC-150). **Not in [`SHAPES`]**: it is read
    /// where a form control that cannot be used draws it (`mark_sites.rs`), not alone at three sizes.
    Slash,
}

pub const SHAPES: [Shape; 3] = [Shape::Tick, Shape::Chevron, Shape::Cross];

/// A pixel is ink for a **shape** when it differs from the background by more than this (channel differences, summed).
pub const SOLID: i32 = 90;
/// A pixel is ink for an **extent** when it differs at all: a pointed tip is drawn faint.
pub const ANY: i32 = 6;

/// The ink inside one rectangle of a frame: its tight box, in frame pixels, and the pixels of that box.
pub struct Ink {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
    on: Vec<bool>,
}

impl Ink {
    /// The ink in the `w` x `h` rectangle at `(x0, y0)` of an RGBA frame `stride` pixels wide: the pixels that differ
    /// from the rectangle's own corner by more than `over`. `None` if nothing is drawn there.
    pub fn read(
        frame: &[u8],
        stride: usize,
        rect: (usize, usize, usize, usize),
        over: i32,
    ) -> Option<Ink> {
        Ink::read_against(frame, stride, rect, over, false)
    }

    /// As [`read`](Ink::read), with the background taken from the rectangle's **top right** corner when `top_right`:
    /// for a slash, which runs through the top left corner of its square.
    pub fn read_against(
        frame: &[u8],
        stride: usize,
        (x0, y0, w, h): (usize, usize, usize, usize),
        over: i32,
        top_right: bool,
    ) -> Option<Ink> {
        let at = |x: usize, y: usize| {
            let i = (y * stride + x) * 4;
            [frame[i], frame[i + 1], frame[i + 2]]
        };
        let background = if top_right {
            at(x0 + w - 1, y0)
        } else {
            at(x0, y0)
        };
        let ink = |x: usize, y: usize| {
            let p = at(x0 + x, y0 + y);
            (0..3)
                .map(|c| (i32::from(p[c]) - i32::from(background[c])).abs())
                .sum::<i32>()
                > over
        };
        let (mut left, mut top, mut right, mut bottom) = (usize::MAX, usize::MAX, 0, 0);
        for y in 0..h {
            for x in 0..w {
                if ink(x, y) {
                    (left, top) = (left.min(x), top.min(y));
                    (right, bottom) = (right.max(x + 1), bottom.max(y + 1));
                }
            }
        }
        if left == usize::MAX {
            return None;
        }
        let (width, height) = (right - left, bottom - top);
        let on = (0..width * height)
            .map(|i| ink(left + i % width, top + i / width))
            .collect();
        Some(Ink {
            x: x0 + left,
            y: y0 + top,
            width,
            height,
            on,
        })
    }

    /// The middle of the ink, in frame pixels.
    pub fn centre(&self) -> (f32, f32) {
        (
            self.x as f32 + self.width as f32 / 2.0,
            self.y as f32 + self.height as f32 / 2.0,
        )
    }

    /// Is this ink `shape`? **Ink inside the shape and none outside it:** every inked pixel lies on the shape, and the
    /// shape's own points are all inked. A missing-glyph box fails both halves.
    pub fn is(&self, shape: Shape) -> Result<(), String> {
        let (w, h) = (self.width as f32, self.height as f32);
        let (mut inked, mut outside) = (0usize, 0usize);
        for y in 0..self.height {
            for x in 0..self.width {
                if self.on[y * self.width + x] {
                    inked += 1;
                    let (u, v) = ((x as f32 + 0.5) / w, (y as f32 + 0.5) / h);
                    outside += usize::from(!covers(shape, u, v));
                }
            }
        }
        // A pixel in fifty, for anti-aliasing on an edge.
        if outside * 50 > inked {
            return Err(format!(
                "not a {shape:?}: {outside} of {inked} inked pixels lie outside it ({} x {})",
                self.width, self.height
            ));
        }
        let missing: Vec<(f32, f32)> = skeleton(shape)
            .iter()
            .copied()
            .filter(|(u, v)| !self.near(*u, *v))
            .collect();
        if !missing.is_empty() {
            return Err(format!(
                "not a {shape:?}: nothing is drawn at {missing:?} of its box ({} x {})",
                self.width, self.height
            ));
        }
        Ok(())
    }

    /// Is there ink within a pixel of `(u, v)`?
    fn near(&self, u: f32, v: f32) -> bool {
        let x = (u * self.width as f32) as isize;
        let y = (v * self.height as f32) as isize;
        (-1..=1).any(|dy| {
            (-1..=1).any(|dx| {
                let (x, y) = (x + dx, y + dy);
                x >= 0
                    && y >= 0
                    && (x as usize) < self.width
                    && (y as usize) < self.height
                    && self.on[y as usize * self.width + x as usize]
            })
        })
    }
}

fn to_segment((u, v): (f32, f32), (ax, ay): (f32, f32), (bx, by): (f32, f32)) -> f32 {
    let (dx, dy) = (bx - ax, by - ay);
    let t = (((u - ax) * dx + (v - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    ((u - ax - t * dx).powi(2) + (v - ay - t * dy).powi(2)).sqrt()
}

/// The tick's two strokes.
const TICK: [(f32, f32); 3] = [(0.05, 0.55), (0.36, 0.88), (0.95, 0.08)];

/// May ink be at `(u, v)`?
fn covers(shape: Shape, u: f32, v: f32) -> bool {
    match shape {
        Shape::Tick => {
            to_segment((u, v), TICK[0], TICK[1]).min(to_segment((u, v), TICK[1], TICK[2])) <= 0.19
        }
        Shape::Chevron => (u - 0.5).abs() <= 0.5 * (1.0 - v) + 0.12,
        Shape::Cross => {
            to_segment((u, v), (0.0, 0.0), (1.0, 1.0)).min(to_segment(
                (u, v),
                (1.0, 0.0),
                (0.0, 1.0),
            )) <= 0.19
        }
        // A heavy bar, wider than a stroke, and often read in a box only a few pixels wide: 0.24 of its box. A cross's other
        // arm, 0.2 of the way from its end, is 0.42 off the diagonal, and a slash drawn the other way or a box is further.
        Shape::Slash => to_segment((u, v), (0.0, 0.0), (1.0, 1.0)) <= 0.24,
    }
}

/// Where ink must be.
fn skeleton(shape: Shape) -> &'static [(f32, f32)] {
    match shape {
        Shape::Tick => &[
            (0.13, 0.64),
            (0.24, 0.75),
            (0.36, 0.83),
            (0.51, 0.67),
            (0.66, 0.47),
            (0.83, 0.24),
        ],
        Shape::Chevron => &[
            (0.5, 0.12),
            (0.5, 0.5),
            (0.5, 0.8),
            (0.2, 0.1),
            (0.8, 0.1),
            (0.35, 0.45),
            (0.65, 0.45),
        ],
        Shape::Cross => &[
            (0.5, 0.5),
            (0.2, 0.2),
            (0.8, 0.8),
            (0.2, 0.8),
            (0.8, 0.2),
            (0.35, 0.35),
            (0.65, 0.65),
        ],
        // Along the one diagonal. The other diagonal is not listed because nothing may be there: a cross, or a
        // slash drawn the other way, has ink off the shape.
        Shape::Slash => &[
            (0.5, 0.5),
            (0.2, 0.2),
            (0.8, 0.8),
            (0.35, 0.35),
            (0.65, 0.65),
        ],
    }
}
