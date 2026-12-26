// SPDX-FileCopyrightText: 2026 Leven OS contributors
// SPDX-License-Identifier: GPL-3.0-or-later
//! Screenshot core without Qt; images are premultiplied RGBA bytes everywhere

mod doc;
mod drawing_renderer;
mod image;
mod blurring;
mod files;
#[cfg(test)]
mod tests;
mod freeze;

use doc::{new_document, open_up, Doc};
use image::{window_image, Picture};
use files::{replace, save_new};
use freeze::{freeze_screen, Freeze};

#[cxx::bridge(namespace = "core")]
pub(crate) mod most {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Tool { Crop, Pen, Highlighter, Arrow, Rectangle, Blurring }

    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Pt { x: f32, y: f32 }

    /// One mouse stroke; Crop, rectangle and blur use first and last point as corners
    #[derive(Debug, Clone)]
    struct Tah { tool: Tool, body: Vec<Pt>, r: u8, g: u8, b: u8, thickness: f32 }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct Size { breadth: u32, tallness: u32 }

    struct Tile { x: u32, y: u32, breadth: u32, tallness: u32, data: Vec<u8> }

    extern "Rust" {
        type Freeze;
        fn freeze_screen() -> Box<Freeze>;
        /// Screen: position and size on the desktop, then physical pixels; line = bytes per row
        #[allow(clippy::too_many_arguments)]
        fn add(self: &mut Freeze, x: f64, y: f64, w: f64, h: f64, breadth: u32, tallness: u32, line: usize, data: &[u8]) -> bool;
        /// Physical pixel size of a desktop region, 0 × 0 = off screen
        fn size(self: &Freeze, x: f64, y: f64, w: f64, h: f64) -> Size;
        fn cutout(self: &Freeze, x: f64, y: f64, w: f64, h: f64) -> Result<Box<Picture>>;

        type Picture;
        /// Single captured window; translucent areas get a backing color, clear corners stay
        fn window_image(breadth: u32, tallness: u32, line: usize, data: &[u8], r: u8, g: u8, b: u8) -> Result<Box<Picture>>;
        fn breadth(self: &Picture) -> u32;
        fn tallness(self: &Picture) -> u32;
        fn data(self: &Picture) -> &[u8];
        fn png(self: &Picture) -> Result<Vec<u8>>;
        fn jpeg(self: &Picture) -> Result<Vec<u8>>;

        type Doc;
        fn new_document(image: Box<Picture>) -> Box<Doc>;
        fn open_up(path: &[u8]) -> Result<Box<Doc>>;
        fn image(self: &Doc) -> &Picture;
        fn duplicate(self: &Doc) -> Box<Picture>;
        /// false = the stroke changed nothing
        fn proved(self: &mut Doc, stroke: &Tah) -> bool;
        fn preview(self: &Doc, stroke: &Tah) -> Tile;
        fn stamp(self: &mut Doc, x: i32, y: i32, breadth: u32, tallness: u32, data: &[u8]) -> bool;
        fn back(self: &mut Doc);
        fn again(self: &mut Doc);
        fn can_undo(self: &Doc) -> bool;
        fn can_redo(self: &Doc) -> bool;
        fn changed(self: &Doc) -> bool;
        /// Remember the version being saved; returns its number
        fn look(self: &Doc) -> u64;
        fn saved(self: &mut Doc, look: u64);
        fn blurred(self: &Doc) -> bool;

        fn save_new(folder: &[u8], label: &str, data: &[u8]) -> Result<Vec<u8>>;
        fn replace(path: &[u8], data: &[u8]) -> Result<()>;
    }
}
