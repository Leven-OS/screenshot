// SPDX-FileCopyrightText: 2026 Leven OS contributors
// SPDX-License-Identifier: GPL-3.0-or-later
use crate::most::{Pt, Tool, Tah};
use crate::image::{Area, Picture};
use tiny_skia::{BlendMode, FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, PixmapMut, Stroke, Transform};

/// Rectangle between first and last point, clipped; a touched pixel counts fully
pub fn rectangle(t: &Tah, breadth: u32, tallness: u32) -> Option<Area> {
    let (a, b) = (t.body.first()?, t.body.last()?);
    let clamp = |v: f32, m: u32| v.clamp(0.0, m as f32) as u32;
    let (l, h) = (clamp(a.x.min(b.x).floor(), breadth), clamp(a.y.min(b.y).floor(), tallness));
    let (p, d) = (clamp(a.x.max(b.x).ceil(), breadth), clamp(a.y.max(b.y).ceil(), tallness));
    (p > l && d > h).then(|| Area { x: l, y: h, w: p - l, h: d - h })
}

pub fn reach(t: &Tah, breadth: u32, tallness: u32) -> Option<Area> {
    if matches!(t.tool, Tool::Crop | Tool::Blurring) { return rectangle(t, breadth, tallness); }
    if t.body.is_empty() || t.body.iter().any(|b| !b.x.is_finite() || !b.y.is_finite()) { return None; }
    let margin = 2.0 + if t.tool == Tool::Arrow { head(t) } else { t.thickness };
    let m = |f: fn(f32, f32) -> f32, k: fn(&Pt) -> f32| t.body.iter().map(k).reduce(f).unwrap_or(0.0);
    let corner = |x, y| Pt { x, y };
    let wrapper = Tah { body: vec![corner(m(f32::min, |b| b.x) - margin, m(f32::min, |b| b.y) - margin), corner(m(f32::max, |b| b.x) + margin, m(f32::max, |b| b.y) + margin)], ..t.clone() };
    rectangle(&wrapper, breadth, tallness)
}

/// Arrowhead length, smaller for short arrows
fn head(t: &Tah) -> f32 {
    let (Some(a), Some(b)) = (t.body.first(), t.body.last()) else { return 0.0 };
    (t.thickness * 4.5).min((b.x - a.x).hypot(b.y - a.y) * 0.7)
}

/// Smooth line through midpoints between points
fn path_line(body: &[Pt]) -> Option<Path> {
    let mut c = PathBuilder::new();
    let (first, latest) = (body.first()?, body.last()?);
    c.move_to(first.x, first.y);
    for d in body.windows(2).skip(1) { c.quad_to(d[0].x, d[0].y, (d[0].x + d[1].x) / 2.0, (d[0].y + d[1].y) / 2.0); }
    c.line_to(latest.x + if body.iter().all(|b| b == first) { 0.01 } else { 0.0 }, latest.y);
    c.finish()
}

fn light(o: &Picture) -> bool {
    let brightness: u64 = o.data.chunks_exact(4).map(|p| 2 * u64::from(p[0]) + 5 * u64::from(p[1]) + u64::from(p[2])).sum();
    brightness / 8 > o.data.len() as u64 / 4 * 110
}

pub fn draw(piece: &mut Picture, o: Area, t: &Tah) {
    let on_light = t.tool == Tool::Highlighter && light(piece);
    let (w, h) = (piece.breadth, piece.tallness);
    let Some(mut canvas) = PixmapMut::from_bytes(&mut piece.data, w, h) else { return };
    let offset = Transform::from_translate(-(o.x as f32), -(o.y as f32));
    let mut tint = Paint::default();
    tint.set_color_rgba8(t.r, t.g, t.b, 255);
    tint.anti_alias = true;
    let mut stroke = Stroke { width: t.thickness.max(1.0), line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
    let (Some(a), Some(b)) = (t.body.first(), t.body.last()) else { return };
    match t.tool {
        Tool::Pen => if let Some(c) = path_line(&t.body) { canvas.stroke_path(&c, &tint, &stroke, offset, None); },
        Tool::Highlighter => {
            // Multiply like a real highlighter on light; on dark it would be invisible
            if on_light { tint.blend_mode = BlendMode::Multiply; } else { tint.set_color_rgba8(t.r, t.g, t.b, 90); }
            stroke.line_cap = LineCap::Butt;
            if let Some(c) = path_line(&t.body) { canvas.stroke_path(&c, &tint, &stroke, offset, None); }
        }
        Tool::Rectangle => {
            let mut c = PathBuilder::new();
            c.move_to(a.x, a.y); c.line_to(b.x, a.y); c.line_to(b.x, b.y); c.line_to(a.x, b.y); c.close();
            if let Some(c) = c.finish() { canvas.stroke_path(&c, &tint, &stroke, offset, None); }
        }
        Tool::Arrow => {
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let len = dx.hypot(dy);
            if len < 1.0 { return; }
            let (ux, uy, hl) = (dx / len, dy / len, head(t));
            // The line ends inside the arrowhead so it does not stick out
            let (kx, ky) = (b.x - ux * hl * 0.8, b.y - uy * hl * 0.8);
            let mut c = PathBuilder::new();
            c.move_to(a.x, a.y); c.line_to(kx, ky);
            if let Some(c) = c.finish() { canvas.stroke_path(&c, &tint, &stroke, offset, None); }
            let (px, py, s) = (b.x - ux * hl, b.y - uy * hl, hl * 0.48);
            let mut c = PathBuilder::new();
            c.move_to(b.x, b.y); c.line_to(px - uy * s, py + ux * s); c.line_to(px + uy * s, py - ux * s); c.close();
            if let Some(c) = c.finish() { canvas.fill_path(&c, &tint, FillRule::Winding, offset, None); }
        }
        _ => {}
    }
}
