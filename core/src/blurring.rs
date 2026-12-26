// SPDX-FileCopyrightText: 2026 Leven OS contributors
// SPDX-License-Identifier: GPL-3.0-or-later
//! Irreversible redaction: mosaic from random numbers and coarse area average and contrast
use crate::image::{Area, Picture};

/// Smaller areas are never split, so a text line has a single average
const PIECE: u32 = 160;
const ROUNDING: f64 = 16.0;

pub fn random_number() -> u64 {
    use std::hash::{BuildHasher, Hasher};
    std::collections::hash_map::RandomState::new().build_hasher().finish()
}

struct Dice(u64);
impl Dice {
    fn hod(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    }
}

fn overview(o: &Picture, d: Area) -> [f64; 6] {
    let (mut sum, mut squares) = ([0u64; 3], [0u64; 3]);
    for y in d.y..d.y + d.h {
        for x in d.x..d.x + d.w {
            let i = (y as usize * o.breadth as usize + x as usize) * 4;
            for k in 0..3 { let v = u64::from(o.data[i + k]); sum[k] += v; squares[k] += v * v; }
        }
    }
    let n = f64::from(d.w) * f64::from(d.h);
    let coarse = |v: f64| (v / ROUNDING).round() * ROUNDING;
    std::array::from_fn(|i| {
        let k = i % 3;
        let average = sum[k] as f64 / n;
        coarse(if i < 3 { average } else { (squares[k] as f64 / n - average * average).max(0.0).sqrt() })
    })
}

/// Value between the centers of grid cells
fn between<const N: usize>(m: &[[f64; N]], column_count: usize, line_count: usize, fx: f64, fy: f64) -> [f64; N] {
    let (fx, fy) = ((fx - 0.5).clamp(0.0, (column_count - 1) as f64), (fy - 0.5).clamp(0.0, (line_count - 1) as f64));
    let (x0, y0) = (fx as usize, fy as usize);
    let (x1, y1) = ((x0 + 1).min(column_count - 1), (y0 + 1).min(line_count - 1));
    let (tx, ty) = (fx - x0 as f64, fy - y0 as f64);
    std::array::from_fn(|k| {
        let (a, b, c, d) = (m[y0 * column_count + x0][k], m[y0 * column_count + x1][k], m[y1 * column_count + x0][k], m[y1 * column_count + x1][k]);
        (a * (1.0 - tx) + b * tx) * (1.0 - ty) + (c * (1.0 - tx) + d * tx) * ty
    })
}

pub fn blur(o: &mut Picture, d: Area, random_number: u64) {
    let splits = d.w.min(d.h) >= PIECE;
    let (sl, ra) = if splits { (d.w / PIECE, d.h / PIECE) } else { (1, 1) };
    let mut overviews = Vec::with_capacity((sl * ra) as usize);
    for r in 0..ra {
        for s in 0..sl {
            let (x, y) = (d.w * s / sl, d.h * r / ra);
            overviews.push(overview(o, Area { x: d.x + x, y: d.y + y, w: d.w * (s + 1) / sl - x, h: d.h * (r + 1) / ra - y }));
        }
    }
    let cell = (d.w.min(d.h) / 3).clamp(6, 28);
    let (ms, mr) = (d.w.div_ceil(cell) as usize, d.h.div_ceil(cell) as usize);
    let mut dice = Dice(random_number);
    let sum: Vec<[f64; 1]> = (0..ms * mr).map(|_| [dice.hod()]).collect();
    for y in 0..d.h {
        for x in 0..d.w {
            let p = between(&overviews, sl as usize, ra as usize, f64::from(x) / f64::from(d.w) * f64::from(sl), f64::from(y) / f64::from(d.h) * f64::from(ra));
            let [s] = between(&sum, ms, mr, f64::from(x) / f64::from(cell), f64::from(y) / f64::from(cell));
            let i = ((d.y + y) as usize * o.breadth as usize + (d.x + x) as usize) * 4;
            for k in 0..3 { o.data[i + k] = (p[k] + s * p[k + 3]).round().clamp(0.0, 255.0) as u8; }
            o.data[i + 3] = 255;
        }
    }
}
