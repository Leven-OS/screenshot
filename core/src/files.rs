// SPDX-FileCopyrightText: 2026 Leven OS contributors
// SPDX-License-Identifier: GPL-3.0-or-later
use rustix::fs::{renameat_with, RenameFlags, CWD};
use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

/// Partial file next to the target, removed if writing fails
struct AsidePath { path: PathBuf, done: bool }
impl Drop for AsidePath { fn drop(&mut self) { if !self.done { let _ = fs::remove_file(&self.path); } } }

fn aside_path(folder: &Path, data: &[u8]) -> io::Result<AsidePath> {
    for i in 0..1000 {
        let path = folder.join(format!(".shot-{}-{i}.cast", std::process::id()));
        let mut f: File = match OpenOptions::new().write(true).create_new(true).open(&path) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            other => other?,
        };
        let s = AsidePath { path, done: false };
        f.write_all(data)?;
        f.sync_all()?;
        return Ok(s);
    }
    Err(io::Error::from(io::ErrorKind::AlreadyExists))
}

pub fn with_number(label: &str, ordinal: u32) -> String {
    if ordinal < 2 { return label.into(); }
    match label.rsplit_once('.') {
        Some((z, p)) if !z.is_empty() => format!("{z} ({ordinal}).{p}"),
        _ => format!("{label} ({ordinal})"),
    }
}

pub fn save_new(folder: &[u8], label: &str, data: &[u8]) -> Result<Vec<u8>, String> {
    fresh(Path::new(OsStr::from_bytes(folder)), label, data).map(|c| c.into_os_string().into_vec()).map_err(|e| e.to_string())
}

fn fresh(folder: &Path, label: &str, data: &[u8]) -> io::Result<PathBuf> {
    fs::create_dir_all(folder)?;
    let label = label.replace(['/', '\0'], "-");
    let mut s = aside_path(folder, data)?;
    for i in 1..10_000 {
        let goal = folder.join(with_number(&label, i));
        match renameat_with(CWD, &s.path, CWD, &goal, RenameFlags::NOREPLACE) {
            Ok(()) => { s.done = true; return Ok(goal); }
            Err(rustix::io::Errno::EXIST) => {}
            // Some disks (network, old FAT) lack this rename; a hard link also overwrites nothing
            Err(rustix::io::Errno::INVAL | rustix::io::Errno::NOSYS | rustix::io::Errno::OPNOTSUPP) => match fs::hard_link(&s.path, &goal) {
                Ok(()) => return Ok(goal),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                Err(_) => {
                    let mut f = match OpenOptions::new().write(true).create_new(true).open(&goal) { Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue, other => other? };
                    if let Err(e) = f.write_all(data).and_then(|()| f.sync_all()) { let _ = fs::remove_file(&goal); return Err(e); }
                    return Ok(goal);
                }
            },
            Err(e) => return Err(e.into()),
        }
    }
    Err(io::Error::from(io::ErrorKind::AlreadyExists))
}

pub fn replace(path: &[u8], data: &[u8]) -> Result<(), String> {
    overwrite(Path::new(OsStr::from_bytes(path)), data).map_err(|e| e.to_string())
}

fn overwrite(path: &Path, data: &[u8]) -> io::Result<()> {
    // A symlink stays; the file it points to is rewritten
    let goal = fs::canonicalize(path).unwrap_or_else(|_| path.into());
    let folder = goal.parent().filter(|s| !s.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let mut s = aside_path(folder, data)?;
    if let Ok(m) = fs::metadata(&goal) { fs::set_permissions(&s.path, m.permissions())?; }
    fs::rename(&s.path, &goal)?;
    s.done = true;
    Ok(())
}
