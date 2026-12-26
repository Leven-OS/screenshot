// SPDX-FileCopyrightText: 2026 Leven OS contributors
// SPDX-License-Identifier: GPL-3.0-or-later
//! Frozen desktop: screens with own scales; a selection is always in physical pixels
use crate::most::Size;
use crate::image::{without_padding, check_now, Area, Picture};

struct ScreenView { x: f64, y: f64, w: f64, h: f64, image: Picture }

#[derive(Default)]
pub struct Freeze { screens: Vec<ScreenView> }

pub fn freeze_screen() -> Box<Freeze> { Box::default() }

impl ScreenView {
    fn mx(&self) -> f64 { f64::from(self.image.breadth) / self.w }
    fn my(&self) -> f64 { f64::from(self.image.tallness) / self.h }
    fn intersects(&self, x: f64, y: f64, w: f64, h: f64) -> bool { x < self.x + self.w && x + w > self.x && y < self.y + self.h && y + h > self.y }
    fn area(&self, x: f64, y: f64, w: f64, h: f64) -> Area {
        let clamp = |v: f64, m: f64, to_: u32| (v * m).round().clamp(0.0, f64::from(to_)) as u32;
        let (sx, sy) = (self.image.breadth, self.image.tallness);
        let (l, t) = (clamp(x - self.x, self.mx(), sx).min(sx - 1), clamp(y - self.y, self.my(), sy).min(sy - 1));
        let (p, d) = (clamp(x + w - self.x, self.mx(), sx), clamp(y + h - self.y, self.my(), sy));
        Area { x: l, y: t, w: p.max(l + 1) - l, h: d.max(t + 1) - t }
    }
    /// Interpolated point, for a screen whose scale differs from the result
    fn between(&self, fx: f64, fy: f64) -> [u8; 4] {
        let o = &self.image;
        let (fx, fy) = ((fx - 0.5).clamp(0.0, f64::from(o.breadth - 1)), (fy - 0.5).clamp(0.0, f64::from(o.tallness - 1)));
        let (x0, y0) = (fx as usize, fy as usize);
        let (x1, y1) = ((x0 + 1).min(o.breadth as usize - 1), (y0 + 1).min(o.tallness as usize - 1));
        let (tx, ty) = (fx - x0 as f64, fy - y0 as f64);
        let b = |x: usize, y: usize, k: usize| f64::from(o.data[(y * o.breadth as usize + x) * 4 + k]);
        std::array::from_fn(|k| ((b(x0, y0, k) * (1.0 - tx) + b(x1, y0, k) * tx) * (1.0 - ty) + (b(x0, y1, k) * (1.0 - tx) + b(x1, y1, k) * tx) * ty).round() as u8)
    }
}

impl Freeze {
    #[allow(clippy::too_many_arguments)]
    pub fn add(&mut self, x: f64, y: f64, w: f64, h: f64, breadth: u32, tallness: u32, line: usize, data: &[u8]) -> bool {
        if w <= 0.0 || h <= 0.0 { return false; }
        let Ok(data) = without_padding(breadth, tallness, line, data) else { return false };
        self.screens.push(ScreenView { x, y, w, h, image: Picture { breadth, tallness, data } });
        true
    }

    fn intersecting(&self, x: f64, y: f64, w: f64, h: f64) -> Vec<&ScreenView> { self.screens.iter().filter(|o| o.intersects(x, y, w, h)).collect() }

    fn cropped_area(z: &[&ScreenView], x: f64, y: f64, w: f64, h: f64) -> (f64, f64, f64, f64) {
        let l = z.iter().map(|o| o.x).fold(f64::MAX, f64::min).max(x);
        let t = z.iter().map(|o| o.y).fold(f64::MAX, f64::min).max(y);
        let p = z.iter().map(|o| o.x + o.w).fold(f64::MIN, f64::max).min(x + w);
        let d = z.iter().map(|o| o.y + o.h).fold(f64::MIN, f64::max).min(y + h);
        (l, t, p - l, d - t)
    }

    pub fn size(&self, x: f64, y: f64, w: f64, h: f64) -> Size {
        let z = self.intersecting(x, y, w, h);
        match z.as_slice() {
            [] => Size { breadth: 0, tallness: 0 },
            [o] => { let o = o.area(x, y, w, h); Size { breadth: o.w, tallness: o.h } }
            _ => {
                let (_, _, w, h) = Self::cropped_area(&z, x, y, w, h);
                let m = z.iter().map(|o| o.mx()).fold(0.0, f64::max);
                Size { breadth: (w * m).round().max(1.0) as u32, tallness: (h * m).round().max(1.0) as u32 }
            }
        }
    }

    pub fn cutout(&self, x: f64, y: f64, w: f64, h: f64) -> Result<Box<Picture>, String> {
        let z = self.intersecting(x, y, w, h);
        match z.as_slice() {
            [] => Err("selection is outside the screen".into()),
            [o] => Ok(Box::new(o.image.piece(o.area(x, y, w, h)))),
            _ => {
                // Across screens the result uses the finest scale, others are resampled
                let r = self.size(x, y, w, h);
                let (x, y, w, h) = Self::cropped_area(&z, x, y, w, h);
                let mut data = vec![0; check_now(r.breadth, r.tallness)?];
                let (kx, ky) = (w / f64::from(r.breadth), h / f64::from(r.tallness));
                for (i, pt) in data.chunks_exact_mut(4).enumerate() {
                    let (px, py) = (x + ((i % r.breadth as usize) as f64 + 0.5) * kx, y + ((i / r.breadth as usize) as f64 + 0.5) * ky);
                    if let Some(o) = z.iter().find(|o| px >= o.x && px < o.x + o.w && py >= o.y && py < o.y + o.h) {
                        pt.copy_from_slice(&o.between((px - o.x) * o.mx(), (py - o.y) * o.my()));
                    }
                }
                Ok(Box::new(Picture { breadth: r.breadth, tallness: r.tallness, data }))
            }
        }
    }
}
