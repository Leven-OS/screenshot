// SPDX-FileCopyrightText: 2026 Leven OS contributors
// SPDX-License-Identifier: GPL-3.0-or-later
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ExtendedColorType, ImageEncoder};

#[derive(Clone, PartialEq, Eq)]
pub struct Picture { pub(crate) breadth: u32, pub(crate) tallness: u32, pub(crate) data: Vec<u8> }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area { pub x: u32, pub y: u32, pub w: u32, pub h: u32 }

/// Maximum pixels, so a broken file cannot exhaust memory
const MAX_PIXELS: u64 = 400_000_000;

pub fn check_now(breadth: u32, tallness: u32) -> Result<usize, String> {
    let per_point = u64::from(breadth) * u64::from(tallness);
    if per_point == 0 { return Err("empty image".into()); }
    if per_point > MAX_PIXELS { return Err("image is too large".into()); }
    Ok(per_point as usize * 4)
}

pub fn without_padding(breadth: u32, tallness: u32, line: usize, data: &[u8]) -> Result<Vec<u8>, String> {
    let byte_count = check_now(breadth, tallness)?;
    let useful_bytes = breadth as usize * 4;
    if line < useful_bytes || data.len() < line * (tallness as usize - 1) + useful_bytes { return Err("image is shorter than it should be".into()); }
    let mut ven = Vec::with_capacity(byte_count);
    for y in 0..tallness as usize { ven.extend_from_slice(&data[y * line..y * line + useful_bytes]); }
    Ok(ven)
}

pub fn window_image(breadth: u32, tallness: u32, line: usize, data: &[u8], r: u8, g: u8, b: u8) -> Result<Box<Picture>, String> {
    let mut data = without_padding(breadth, tallness, line, data)?;
    for p in data.chunks_exact_mut(4) {
        let a = u32::from(p[3]);
        if a == 255 { continue; }
        // From half opacity it is window area, not a rounded corner or shadow
        let goal = (a * 2).min(255);
        for (channel, tint) in p.iter_mut().zip([r, g, b]) {
            *channel = (u32::from(*channel) + (u32::from(tint) * (goal - a) + 127) / 255).min(goal) as u8;
        }
        p[3] = goal as u8;
    }
    Ok(Box::new(Picture { breadth, tallness, data }))
}

impl Picture {
    pub fn breadth(&self) -> u32 { self.breadth }
    pub fn tallness(&self) -> u32 { self.tallness }
    pub fn data(&self) -> &[u8] { &self.data }

    pub fn entire(&self) -> Area { Area { x: 0, y: 0, w: self.breadth, h: self.tallness } }

    pub fn piece(&self, o: Area) -> Picture {
        let mut data = Vec::with_capacity(o.w as usize * o.h as usize * 4);
        for y in o.y..o.y + o.h {
            let z = (y as usize * self.breadth as usize + o.x as usize) * 4;
            data.extend_from_slice(&self.data[z..z + o.w as usize * 4]);
        }
        Picture { breadth: o.w, tallness: o.h, data }
    }

    pub fn insert(&mut self, x: u32, y: u32, piece: &Picture) {
        let s = piece.breadth as usize * 4;
        for r in 0..piece.tallness as usize {
            let z = ((y as usize + r) * self.breadth as usize + x as usize) * 4;
            self.data[z..z + s].copy_from_slice(&piece.data[r * s..(r + 1) * s]);
        }
    }

    fn transparent(&self) -> bool { self.data.chunks_exact(4).any(|p| p[3] != 255) }

    /// Color back to unpremultiplied, as files want it
    fn split_pixels(&self) -> Vec<u8> {
        let mut d = self.data.clone();
        for p in d.chunks_exact_mut(4) {
            let a = u32::from(p[3]);
            if a != 0 && a != 255 { for k in &mut p[..3] { *k = ((u32::from(*k) * 255 + a / 2) / a).min(255) as u8; } }
        }
        d
    }

    pub fn png(&self) -> Result<Vec<u8>, String> {
        let mut ven = Vec::new();
        let k = PngEncoder::new_with_quality(&mut ven, CompressionType::Fast, FilterType::Adaptive);
        if self.transparent() {
            k.write_image(&self.split_pixels(), self.breadth, self.tallness, ExtendedColorType::Rgba8)
        } else {
            let rgb: Vec<u8> = self.data.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
            k.write_image(&rgb, self.breadth, self.tallness, ExtendedColorType::Rgb8)
        }.map_err(|e| e.to_string())?;
        Ok(ven)
    }

    pub fn jpeg(&self) -> Result<Vec<u8>, String> {
        let rgb: Vec<u8> = self.data.chunks_exact(4).flat_map(|p| { let b = 255 - p[3]; [p[0].saturating_add(b), p[1].saturating_add(b), p[2].saturating_add(b)] }).collect();
        let mut ven = Vec::new();
        JpegEncoder::new_with_quality(&mut ven, 92).write_image(&rgb, self.breadth, self.tallness, ExtendedColorType::Rgb8).map_err(|e| e.to_string())?;
        Ok(ven)
    }

    pub fn read(path: &std::path::Path) -> Result<Picture, String> {
        let image_reader = image::ImageReader::open(path).and_then(|c| c.with_guessed_format()).map_err(|e| e.to_string())?;
        let mut decoder = image_reader.into_decoder().map_err(|e| e.to_string())?;
        use image::ImageDecoder;
        let (w, h) = decoder.dimensions();
        check_now(w, h)?;
        let turn_angle = decoder.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
        let mut o = image::DynamicImage::from_decoder(decoder).map_err(|e| e.to_string())?;
        o.apply_orientation(turn_angle);
        let o = o.into_rgba8();
        let (breadth, tallness) = o.dimensions();
        let mut data = o.into_raw();
        for p in data.chunks_exact_mut(4) {
            let a = u32::from(p[3]);
            if a != 255 { for k in &mut p[..3] { *k = ((u32::from(*k) * a + 127) / 255) as u8; } }
        }
        Ok(Picture { breadth, tallness, data })
    }
}
