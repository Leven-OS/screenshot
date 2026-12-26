// SPDX-FileCopyrightText: 2026 Leven OS contributors
// SPDX-License-Identifier: GPL-3.0-or-later
//! Edited screenshot: edits change pixels at once, history lives only in memory
use crate::drawing_renderer::{reach, draw};
use crate::most::{Tile, Tool, Tah};
use crate::image::{without_padding, Area, Picture};
use crate::blurring::{random_number, blur};
use std::os::unix::ffi::OsStrExt;

enum Change {
    Piece { x: u32, y: u32, image: Picture },
    Entire(Picture),
}
struct Step { change: Change, blurring: bool, look: u64 }

pub struct Doc {
    image: Picture,
    back: Vec<Step>,
    again: Vec<Step>,
    /// Version number: new for each edit, restored by undo and redo
    look: u64,
    latest: u64,
    saved_look: u64,
    random_number: u64,
}

pub fn new_document(image: Box<Picture>) -> Box<Doc> {
    Box::new(Doc { image: *image, back: vec![], again: vec![], look: 0, latest: 0, saved_look: 0, random_number: random_number() })
}

pub fn open_up(path: &[u8]) -> Result<Box<Doc>, String> {
    Ok(new_document(Box::new(Picture::read(std::path::Path::new(std::ffi::OsStr::from_bytes(path)))?)))
}

impl Doc {
    pub fn image(&self) -> &Picture { &self.image }
    pub fn duplicate(&self) -> Box<Picture> { Box::new(self.image.clone()) }

    fn piece(&self, stroke: &Tah) -> Option<(Area, Picture)> {
        let o = reach(stroke, self.image.breadth, self.image.tallness)?;
        let mut piece = self.image.piece(o);
        match stroke.tool {
            Tool::Blurring => blur(&mut piece, Area { x: 0, y: 0, ..o }, self.random_number),
            Tool::Crop => {}
            _ => draw(&mut piece, o, stroke),
        }
        Some((o, piece))
    }

    fn write(&mut self, change: Change, blurring: bool) {
        self.back.push(Step { change, blurring, look: self.look });
        self.again.clear();
        self.latest += 1;
        self.look = self.latest;
    }

    pub fn proved(&mut self, stroke: &Tah) -> bool {
        let Some((o, piece)) = self.piece(stroke) else { return false };
        if stroke.tool == Tool::Crop {
            if o == self.image.entire() { return false; }
            let old = std::mem::replace(&mut self.image, piece);
            self.write(Change::Entire(old), false);
            return true;
        }
        let old = self.image.piece(o);
        if old == piece { return false; }
        self.image.insert(o.x, o.y, &piece);
        self.write(Change::Piece { x: o.x, y: o.y, image: old }, stroke.tool == Tool::Blurring);
        if stroke.tool == Tool::Blurring { self.random_number = random_number(); }
        true
    }

    pub fn preview(&self, stroke: &Tah) -> Tile {
        match self.piece(stroke) {
            Some((o, k)) => Tile { x: o.x, y: o.y, breadth: o.w, tallness: o.h, data: k.data },
            None => Tile { x: 0, y: 0, breadth: 0, tallness: 0, data: vec![] },
        }
    }

    pub fn stamp(&mut self, x: i32, y: i32, breadth: u32, tallness: u32, data: &[u8]) -> bool {
        let Ok(data) = without_padding(breadth, tallness, breadth as usize * 4, data) else { return false };
        let (l, t) = (i64::from(x).max(0), i64::from(y).max(0));
        let (p, d) = ((i64::from(x) + i64::from(breadth)).min(self.image.breadth.into()), (i64::from(y) + i64::from(tallness)).min(self.image.tallness.into()));
        if p <= l || d <= t { return false; }
        let o = Area { x: l as u32, y: t as u32, w: (p - l) as u32, h: (d - t) as u32 };
        let old = self.image.piece(o);
        let mut piece = old.clone();
        for r in 0..o.h as usize {
            for s in 0..o.w as usize {
                let z = ((r + (t - i64::from(y)) as usize) * breadth as usize + s + (l - i64::from(x)) as usize) * 4;
                let c = (r * o.w as usize + s) * 4;
                let remaining = 255 - u32::from(data[z + 3]);
                for k in 0..4 { piece.data[c + k] = (u32::from(data[z + k]) + (u32::from(piece.data[c + k]) * remaining + 127) / 255).min(255) as u8; }
            }
        }
        if old == piece { return false; }
        self.image.insert(o.x, o.y, &piece);
        self.write(Change::Piece { x: o.x, y: o.y, image: old }, false);
        true
    }

    fn swap_contents(&mut self, k: Step) -> Step {
        let change = match k.change {
            Change::Piece { x, y, image } => {
                let ted = self.image.piece(Area { x, y, w: image.breadth, h: image.tallness });
                self.image.insert(x, y, &image);
                Change::Piece { x, y, image: ted }
            }
            Change::Entire(o) => Change::Entire(std::mem::replace(&mut self.image, o)),
        };
        Step { change, blurring: k.blurring, look: std::mem::replace(&mut self.look, k.look) }
    }
    pub fn back(&mut self) { if let Some(k) = self.back.pop() { let k = self.swap_contents(k); self.again.push(k); } }
    pub fn again(&mut self) { if let Some(k) = self.again.pop() { let k = self.swap_contents(k); self.back.push(k); } }
    pub fn can_undo(&self) -> bool { !self.back.is_empty() }
    pub fn can_redo(&self) -> bool { !self.again.is_empty() }
    pub fn changed(&self) -> bool { self.look != self.saved_look }
    pub fn look(&self) -> u64 { self.look }
    pub fn saved(&mut self, look: u64) { self.saved_look = look; }
    pub fn blurred(&self) -> bool { self.back.iter().any(|k| k.blurring) }
}
