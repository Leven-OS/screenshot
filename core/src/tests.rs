// SPDX-FileCopyrightText: 2026 Leven OS contributors
// SPDX-License-Identifier: GPL-3.0-or-later
use crate::doc::new_document;
use crate::most::{Pt, Tool, Tah};
use crate::image::{window_image, Area, Picture};
use crate::blurring::blur;
use crate::files::{replace, with_number, save_new};
use crate::freeze::freeze_screen;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::PathBuf;

struct Folder(PathBuf);
impl Folder {
    fn fresh_one(name: &str) -> Self {
        let c = std::env::temp_dir().join(format!("snimek-test-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&c).unwrap();
        Folder(c)
    }
    fn save(&self, label: &str, data: &[u8]) -> PathBuf { std::ffi::OsString::from_vec(save_new(self.0.as_os_str().as_bytes(), label, data).unwrap()).into() }
}
impl Drop for Folder { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

fn sample(w: u32, h: u32) -> Picture { Picture { breadth: w, tallness: h, data: (0..h).flat_map(|y| (0..w).flat_map(move |x| [x as u8, y as u8, (x * 7 + y * 13) as u8, 255])).collect() } }
fn area(w: u32, h: u32, b: [u8; 4]) -> Picture { Picture { breadth: w, tallness: h, data: b.repeat((w * h) as usize) } }
fn stroke(tool: Tool, body: &[(f32, f32)]) -> Tah { Tah { tool, body: body.iter().map(|&(x, y)| Pt { x, y }).collect(), r: 200, g: 30, b: 30, thickness: 4.0 } }
fn pt(o: &Picture, x: u32, y: u32) -> [u8; 4] { let i = ((y * o.breadth + x) * 4) as usize; o.data[i..i + 4].try_into().unwrap() }

#[test]
fn taken_title_gets_number_and_overwrites_nothing() {
    let s = Folder::fresh_one("nazvy");
    let n = "Snímek 2026-12-23 v 21.52.10.png";
    let (a, b, c) = (s.save(n, b"1"), s.save(n, b"2"), s.save(n, b"3"));
    assert_eq!(a.file_name().unwrap(), n);
    assert_eq!(b.file_name().unwrap(), "Snímek 2026-12-23 v 21.52.10 (2).png");
    assert_eq!(c.file_name().unwrap(), "Snímek 2026-12-23 v 21.52.10 (3).png");
    assert_eq!([a, b, c].map(|x| std::fs::read(x).unwrap()), [b"1", b"2", b"3"]);
    assert_eq!(std::fs::read_dir(&s.0).unwrap().count(), 3, "nothing left over after writing");
}

#[test]
fn folder_is_created_and_slash_stays_inside() {
    let s = Folder::fresh_one("folder");
    let c = save_new(s.0.join("Obrázky/Snímky obrazovky").as_os_str().as_bytes(), "../a.png", b"x").unwrap();
    assert_eq!(PathBuf::from(std::ffi::OsString::from_vec(c)), s.0.join("Obrázky/Snímky obrazovky/..-a.png"));
    assert_eq!((with_number("bez", 2), with_number(".skryty", 2)), ("bez (2)".into(), ".skryty (2)".into()));
}

#[test]
fn overwrite_keeps_permissions_and_symlink() {
    use std::os::unix::fs::PermissionsExt;
    let s = Folder::fresh_one("prepsani");
    let (a, z) = (s.save("a.png", b"stary"), s.0.join("zastupce.png"));
    std::fs::set_permissions(&a, std::fs::Permissions::from_mode(0o600)).unwrap();
    std::os::unix::fs::symlink(&a, &z).unwrap();
    replace(z.as_os_str().as_bytes(), b"fresh").unwrap();
    assert_eq!(std::fs::read(&a).unwrap(), b"fresh");
    assert_eq!(std::fs::metadata(&a).unwrap().permissions().mode() & 0o777, 0o600);
    assert!(std::fs::symlink_metadata(&z).unwrap().is_symlink());
    assert!(replace(s.0.join("neni/a.png").as_os_str().as_bytes(), b"x").is_err());
}

#[test]
fn cutout_is_in_real_pixels() {
    let v = sample(150, 90);
    let mut z = freeze_screen();
    // Scale 150 %, rows with padding at the end
    let mut with_padding = vec![];
    for r in v.data.chunks_exact(600) { with_padding.extend_from_slice(r); with_padding.extend_from_slice(&[9; 8]); }
    assert!(z.add(0.0, 0.0, 100.0, 60.0, 150, 90, 608, &with_padding));
    let o = z.cutout(10.0, 20.0, 40.0, 20.0).unwrap();
    assert_eq!((o.breadth, o.tallness), (60, 30));
    assert!(*o == v.piece(Area { x: 15, y: 30, w: 60, h: 30 }), "points unchanged");
    let r = z.size(10.0, 20.0, 40.0, 20.0);
    assert_eq!((r.breadth, r.tallness), (60, 30));
    let o = z.cutout(90.0, 50.0, 40.0, 40.0).unwrap();
    assert_eq!((o.breadth, o.tallness), (15, 15));
    assert!(z.cutout(200.0, 0.0, 5.0, 5.0).is_err());
    assert!(!z.add(0.0, 0.0, 10.0, 10.0, 10, 10, 40, &[0; 399]), "short data");
}

#[test]
fn cutout_across_two_screens_with_different_scale() {
    let mut z = freeze_screen();
    assert!(z.add(0.0, 0.0, 100.0, 100.0, 100, 100, 400, &area(100, 100, [255, 0, 0, 255]).data));
    assert!(z.add(100.0, 0.0, 100.0, 50.0, 200, 100, 800, &area(200, 100, [0, 0, 255, 255]).data));
    let o = z.cutout(80.0, 40.0, 40.0, 20.0).unwrap();
    assert_eq!((o.breadth, o.tallness), (80, 40));
    assert_eq!((pt(&o, 10, 10), pt(&o, 60, 10)), ([255, 0, 0, 255], [0, 0, 255, 255]));
    assert_eq!(pt(&o, 60, 30), [0; 4], "where there is no screen it stays empty");
}

#[test]
fn translucent_window_gets_backing_and_corners_stay() {
    let data = [[0, 0, 0, 0], [100, 100, 100, 200], [10, 20, 30, 255]].concat();
    let o = window_image(3, 1, 12, &data, 50, 60, 70).unwrap();
    assert_eq!(pt(&o, 0, 0), [0; 4]);
    assert_eq!(pt(&o, 1, 0), [111, 113, 115, 255]);
    assert_eq!(pt(&o, 2, 0), [10, 20, 30, 255]);
}

#[test]
fn crop_takes_exact_pixels_and_can_undo() {
    let v = sample(80, 60);
    let mut d = new_document(Box::new(v.clone()));
    assert!(d.proved(&stroke(Tool::Crop, &[(50.0, 40.0), (10.0, 20.0)])));
    assert!(*d.image() == v.piece(Area { x: 10, y: 20, w: 40, h: 20 }));
    assert!(d.changed());
    d.back();
    assert!(*d.image() == v && !d.changed());
    d.again();
    assert_eq!((d.image().breadth, d.image().tallness), (40, 20));
    assert!(!d.proved(&stroke(Tool::Crop, &[(-5.0, -5.0), (900.0, 900.0)])), "the whole image is not a crop");
    assert!(!d.proved(&stroke(Tool::Crop, &[(5.0, 5.0), (5.0, 5.0)])));
}

/// Main test: two texts with equally many dark pixels give identical bytes after blur
#[test]
fn blurring_destroys_pixels() {
    let text = |key: u32| {
        let mut o = area(240, 24, [250, 250, 250, 255]);
        let mut n = 0;
        let mut i = key;
        while n < 1200 {
            i = i.wrapping_mul(1_103_515_245).wrapping_add(12345);
            let p = ((i >> 8) % (240 * 24)) as usize * 4;
            if o.data[p] == 250 { o.data[p..p + 3].copy_from_slice(&[20, 20, 20]); n += 1; }
        }
        o
    };
    let (mut a, mut b) = (text(1), text(77));
    assert!(a != b);
    let original = a.clone();
    blur(&mut a, Area { x: 0, y: 0, w: 240, h: 24 }, 5);
    blur(&mut b, Area { x: 0, y: 0, w: 240, h: 24 }, 5);
    assert!(a == b, "the result keeps a trace of the original text");
    let same_pixels = a.data.chunks_exact(4).zip(original.data.chunks_exact(4)).filter(|(x, y)| x == y).count();
    assert!(same_pixels < 240 * 24 / 50, "points not overwritten: {same_pixels}");
    let mut c = text(1);
    blur(&mut c, Area { x: 0, y: 0, w: 240, h: 24 }, 6);
    assert!(a != c);
}

#[test]
fn blurred_stays_in_saved_file() {
    let v = sample(120, 80);
    let mut d = new_document(Box::new(v.clone()));
    // Touched edge pixels count: 20.4 to 70.2 = 20 to 71
    assert!(d.proved(&stroke(Tool::Blurring, &[(20.4, 10.6), (70.2, 40.0)])));
    assert!(d.blurred());
    let s = Folder::fresh_one("blurring");
    let c = s.save("a.png", &d.duplicate().png().unwrap());
    let read_back = Picture::read(&c).unwrap();
    assert!(read_back == *d.image());
    for y in 0..80 { for x in 0..120 {
        let inside = (20..71).contains(&x) && (10..40).contains(&y);
        if !inside { assert_eq!(pt(&read_back, x, y), pt(&v, x, y), "{x} {y} should not have changed"); }
    } }
    assert!(read_back.piece(Area { x: 20, y: 10, w: 51, h: 30 }) != v.piece(Area { x: 20, y: 10, w: 51, h: 30 }));
    d.back();
    assert!(!d.blurred() && *d.image() == v);
}

#[test]
fn preview_is_exactly_what_results() {
    for n in [Tool::Pen, Tool::Highlighter, Tool::Arrow, Tool::Rectangle, Tool::Blurring] {
        // Not a uniform area: blur rightly leaves that as is
        let mut d = new_document(Box::new(sample(100, 80)));
        let t = stroke(n, &[(12.5, 15.0), (40.0, 30.0), (70.0, 60.0)]);
        let k = d.preview(&t);
        let original = d.duplicate();
        assert!(d.proved(&t), "{n:?}");
        assert!(d.image().piece(Area { x: k.x, y: k.y, w: k.breadth, h: k.tallness }).data == k.data, "{n:?}");
        let mut piece_only = *original.clone();
        piece_only.insert(k.x, k.y, &Picture { breadth: k.breadth, tallness: k.tallness, data: k.data });
        assert!(piece_only == *d.image());
        d.back();
        assert!(*d.image() == *original, "{n:?} undone");
    }
}

#[test]
fn draws_where_it_should() {
    let mut d = new_document(Box::new(area(100, 80, [240, 240, 240, 255])));
    d.proved(&stroke(Tool::Rectangle, &[(20.0, 20.0), (80.0, 60.0)]));
    assert_eq!((pt(d.image(), 50, 20), pt(d.image(), 50, 40)), ([200, 30, 30, 255], [240, 240, 240, 255]));
    d.proved(&stroke(Tool::Arrow, &[(30.0, 40.0), (70.0, 40.0)]));
    assert_eq!(pt(d.image(), 60, 40), [200, 30, 30, 255]);
    assert!(d.proved(&stroke(Tool::Pen, &[(10.0, 10.0)])));
    assert!(!d.proved(&stroke(Tool::Pen, &[(500.0, 500.0), (600.0, 500.0)])));
    // Highlighter keeps dark text dark on light and is visible on dark
    let mut s = new_document(Box::new(area(60, 20, [255; 4])));
    s.proved(&stroke(Tool::Highlighter, &[(0.0, 10.0), (60.0, 10.0)]));
    assert_eq!(pt(s.image(), 30, 10), [200, 30, 30, 255]);
    let mut t = new_document(Box::new(area(60, 20, [10, 10, 10, 255])));
    t.proved(&stroke(Tool::Highlighter, &[(0.0, 10.0), (60.0, 10.0)]));
    assert!(pt(t.image(), 30, 10)[0] > 60);
}

#[test]
fn stamp_over_edge_and_saved_look() {
    let mut d = new_document(Box::new(area(20, 20, [255; 4])));
    assert!(d.stamp(-5, 15, 10, 10, &area(10, 10, [0, 0, 0, 255]).data));
    assert_eq!((pt(d.image(), 4, 15), pt(d.image(), 5, 15), pt(d.image(), 0, 14)), ([0, 0, 0, 255], [255; 4], [255; 4]));
    assert!(!d.stamp(40, 40, 10, 10, &area(10, 10, [0, 0, 0, 255]).data));
    let p = d.look();
    // An edit made while saving stays unsaved
    d.proved(&stroke(Tool::Pen, &[(10.0, 10.0)]));
    d.saved(p);
    assert!(d.changed());
    d.back();
    assert!(!d.changed());
}

#[test]
fn transparency_survives_png_and_jpeg_backs_it() {
    let s = Folder::fresh_one("transparency");
    let o = Picture { breadth: 2, tallness: 1, data: vec![0, 0, 0, 0, 100, 50, 0, 128] };
    let z = Picture::read(&s.save("a.png", &o.png().unwrap())).unwrap();
    assert_eq!(pt(&z, 0, 0), [0; 4]);
    assert!(pt(&z, 1, 0).iter().zip([100, 50, 0, 128]).all(|(a, b)| a.abs_diff(b) <= 1));
    let j = Picture::read(&s.save("a.jpg", &area(16, 16, [0, 0, 0, 0]).jpeg().unwrap())).unwrap();
    assert!(pt(&j, 8, 8)[0] > 250);
    assert!(Picture::read(&s.save("rozbity.png", b"nothing")).is_err());
}
