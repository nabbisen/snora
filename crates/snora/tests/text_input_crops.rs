//! RFC-151 Unit 1b: **the text input's pictures**, for the review request. Not a guard: it asserts nothing about the look (the drawn
//! tests in `text_input.rs` and the sweeps do), it **draws** it, so that a person can see what the numbers say.
//!
//! One sheet per theme and text size, rows the states (enabled with its hint, filled, hovered, focused, disabled filled, disabled
//! empty, a long focused value), columns the scripts (Latin, Arabic and Hebrew in a left-to-right layout and in a right-to-left one,
//! and Latin right to left). Each sheet is drawn in color, in grey, and blurred (σ 2.3 physical px, as Unit 0's). The headless
//! renderer only: no window.
//!
//! Run: `TEXT_INPUT_CROPS=<directory> cargo test -p snora --all-features --test text_input_crops -- --ignored`.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::field::{Img, Spec, cell};
use iced::Theme;
use snora::design::TextScale;

struct Script {
    rtl: bool,
    value: &'static str,
    hint: &'static str,
}

const SCRIPTS: [Script; 5] = [
    Script {
        rtl: false,
        value: "Hello world",
        hint: "holiday",
    },
    Script {
        rtl: false,
        value: "مرحبا بالعالم",
        hint: "عطلة",
    },
    Script {
        rtl: true,
        value: "مرحبا بالعالم",
        hint: "عطلة",
    },
    Script {
        rtl: true,
        value: "שלום עולם",
        hint: "חג",
    },
    Script {
        rtl: true,
        value: "Hello world",
        hint: "holiday",
    },
];

const STATES: [&str; 7] = [
    "enabled, hint",
    "enabled, filled",
    "hovered",
    "focused",
    "disabled, filled",
    "disabled, hint",
    "long, focused",
];

fn field_image(base: &Spec, script: &Script, state: &str) -> Img {
    let long = [script.value; 4].join(" ");
    let spec = base.clone().rtl(script.rtl);
    let spec = match state {
        "enabled, hint" => spec,
        "disabled, hint" => spec.disabled(),
        "disabled, filled" => spec.value(script.value).disabled(),
        "long, focused" => spec.value(&long),
        _ => spec.value(script.value),
    };
    let spec = spec.hint(script.hint);
    let mut c = cell(&spec);
    match state {
        "hovered" => c.hover(),
        "focused" | "long, focused" => c.focus(),
        _ => {}
    }
    let b = c.bounds();
    c.image(2.0).crop(b, 6.0)
}

/// Cells in a grid, on a white sheet, `gap` physical pixels apart.
fn sheet(cells: &[Vec<Img>], gap: usize) -> Img {
    let cw = cells.iter().flatten().map(|i| i.w).max().unwrap_or(0);
    let rh: Vec<usize> = cells
        .iter()
        .map(|r| r.iter().map(|i| i.h).max().unwrap_or(0))
        .collect();
    let cols = cells.iter().map(Vec::len).max().unwrap_or(0);
    let (w, h) = (
        cols * (cw + gap) + gap,
        rh.iter().sum::<usize>() + (rh.len() + 1) * gap,
    );
    let mut rgba = vec![255u8; w * h * 4];
    let mut y0 = gap;
    for (r, row) in cells.iter().enumerate() {
        for (c, img) in row.iter().enumerate() {
            let x0 = gap + c * (cw + gap);
            for y in 0..img.h {
                for x in 0..img.w {
                    let (s, d) = ((y * img.w + x) * 4, ((y0 + y) * w + x0 + x) * 4);
                    rgba[d..d + 4].copy_from_slice(&img.rgba[s..s + 4]);
                }
            }
        }
        y0 += rh[r] + gap;
    }
    Img {
        w,
        h,
        scale: 2.0,
        rgba,
    }
}

fn grey(img: &Img) -> Img {
    let mut out = img.clone();
    for p in out.rgba.chunks_mut(4) {
        let y = (0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32).round() as u8;
        p[0] = y;
        p[1] = y;
        p[2] = y;
    }
    out
}

/// A separable Gaussian blur of `sigma` physical pixels.
fn blur(img: &Img, sigma: f32) -> Img {
    let r = (sigma * 3.0).ceil() as i32;
    let k: Vec<f32> = (-r..=r)
        .map(|i| (-(i * i) as f32 / (2.0 * sigma * sigma)).exp())
        .collect();
    let sum: f32 = k.iter().sum();
    let pass = |src: &Img, horizontal: bool| {
        let mut out = src.clone();
        for y in 0..src.h as i32 {
            for x in 0..src.w as i32 {
                for ch in 0..3 {
                    let mut acc = 0.0;
                    for (j, w) in k.iter().enumerate() {
                        let d = j as i32 - r;
                        let (sx, sy) = if horizontal { (x + d, y) } else { (x, y + d) };
                        let (sx, sy) =
                            (sx.clamp(0, src.w as i32 - 1), sy.clamp(0, src.h as i32 - 1));
                        acc += w * src.rgba[(sy as usize * src.w + sx as usize) * 4 + ch] as f32;
                    }
                    out.rgba[(y as usize * src.w + x as usize) * 4 + ch] =
                        (acc / sum).round() as u8;
                }
            }
        }
        out
    };
    pass(&pass(img, true), false)
}

type Make = Box<dyn Fn(TextScale) -> Spec>;

fn themes() -> Vec<(String, bool, Make)> {
    let mut v: Vec<(String, bool, Make)> = Vec::new();
    for (name, tokens) in common::par::presets() {
        v.push((
            format!("design-{name}"),
            true,
            Box::new(move |s| Spec::design(tokens.clone().with_text_scale(s))),
        ));
    }
    for (name, theme) in [("stock-light", Theme::Light), ("stock-dark", Theme::Dark)] {
        v.push((
            name.to_string(),
            false,
            Box::new(move |s| {
                let px = if s == TextScale::Percent200 {
                    32.0
                } else {
                    16.0
                };
                Spec::engine(px, theme.clone())
            }),
        ));
    }
    v
}

#[test]
#[ignore = "draws the review request's crops; run with --ignored and TEXT_INPUT_CROPS=<directory>"]
fn draw_the_sheets() {
    let Ok(dir) = std::env::var("TEXT_INPUT_CROPS") else {
        panic!("TEXT_INPUT_CROPS names the directory the sheets go in");
    };
    let dir = std::path::PathBuf::from(dir);
    for (name, _, make) in themes() {
        for (tag, scale) in [
            ("100", TextScale::Percent100),
            ("200", TextScale::Percent200),
        ] {
            let mut base = make(scale);
            base.width = 220.0
                * if scale == TextScale::Percent200 {
                    1.6
                } else {
                    1.0
                };
            let rows: Vec<Vec<Img>> = STATES
                .iter()
                .map(|state| {
                    SCRIPTS
                        .iter()
                        .map(|s| field_image(&base, s, state))
                        .collect()
                })
                .collect();
            let color = sheet(&rows, 10);
            color.save(&dir.join(format!("{name}-{tag}-color.png")));
            let g = grey(&color);
            g.save(&dir.join(format!("{name}-{tag}-grey.png")));
            blur(&color, 2.3).save(&dir.join(format!("{name}-{tag}-blur.png")));
        }
    }
}
