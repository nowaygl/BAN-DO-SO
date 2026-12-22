// An cua so Command Prompt khi chay ban phat hanh tren Windows
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

fn read_u16_be(buf: &[u8], off: usize) -> Option<u16> {
    let s = buf.get(off..off.checked_add(2)?)?;
    Some(u16::from_be_bytes([s[0], s[1]]))
}

fn read_u32_be(buf: &[u8], off: usize) -> Option<u32> {
    let s = buf.get(off..off.checked_add(4)?)?;
    Some(u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

fn read_exact_at(file: &mut File, pos: u64, len: usize) -> Option<Vec<u8>> {
    file.seek(SeekFrom::Start(pos)).ok()?;
    let mut buf = vec![0u8; len];
    let mut total = 0usize;
    while total < len {
        match file.read(&mut buf[total..]) {
            Ok(0) => break,
            Ok(n) => total += n,
            Err(_) => return None,
        }
    }
    buf.truncate(total);
    Some(buf)
}

fn parse_name_table(buf: &[u8]) -> Option<String> {
    if buf.len() < 6 {
        return None;
    }
    let count = read_u16_be(buf, 2)? as usize;
    let str_offset = read_u16_be(buf, 4)? as usize;
    let max_records = count.min(buf.len().saturating_sub(6) / 12);

    let mut best_prio: u8 = 0;
    let mut best_name: Option<String> = None;

    for i in 0..max_records {
        let rec = 6 + i * 12;
        let pid = match read_u16_be(buf, rec) {
            Some(v) => v,
            None => continue,
        };
        let eid = match read_u16_be(buf, rec + 2) {
            Some(v) => v,
            None => continue,
        };
        let lid = match read_u16_be(buf, rec + 4) {
            Some(v) => v,
            None => continue,
        };
        let nid = match read_u16_be(buf, rec + 6) {
            Some(v) => v,
            None => continue,
        };
        let len = match read_u16_be(buf, rec + 8) {
            Some(v) => v as usize,
            None => continue,
        };
        let off = match read_u16_be(buf, rec + 10) {
            Some(v) => v as usize,
            None => continue,
        };

        // 16 = Typographic Family Name (Word/DirectWrite), 1 = Font Family Name
        if (nid != 1 && nid != 16) || len == 0 {
            continue;
        }
        let start = match str_offset.checked_add(off) {
            Some(v) => v,
            None => continue,
        };
        let end = match start.checked_add(len) {
            Some(v) => v,
            None => continue,
        };
        if end > buf.len() {
            continue;
        }

        let (prio, decoded): (u8, String) = if pid == 3 || pid == 0 {
            let slice = &buf[start..end];
            let mut units = Vec::with_capacity(slice.len() / 2);
            let mut j = 0usize;
            while j + 1 < slice.len() {
                units.push(u16::from_be_bytes([slice[j], slice[j + 1]]));
                j += 2;
            }
            let p = match (nid, pid, lid) {
                (16, 3, 0x0409) => 100,
                (16, 3, _) => 90,
                (16, 0, _) => 85,
                (1, 3, 0x0409) => 80,
                (1, 3, _) => 70,
                _ => 65,
            };
            (p, String::from_utf16_lossy(&units))
        } else if pid == 1 && eid == 0 {
            let p = if nid == 16 { 50 } else { 40 };
            let s: String = buf[start..end].iter().map(|&b| b as char).collect();
            (p, s)
        } else {
            continue;
        };

        let cleaned = decoded.replace('\0', "").trim().to_string();
        if cleaned.is_empty() || cleaned.starts_with('@') {
            continue;
        }
        if prio > best_prio {
            best_prio = prio;
            best_name = Some(cleaned);
        }
    }

    best_name
}

fn parse_sfnt(file: &mut File, sfnt_offset: u64, out: &mut BTreeSet<String>) {
    let header = match read_exact_at(file, sfnt_offset, 12) {
        Some(h) if h.len() >= 12 => h,
        _ => return,
    };
    let num_tables = match read_u16_be(&header, 4) {
        Some(n) => (n as usize).min(128),
        None => return,
    };
    let dir_off = match sfnt_offset.checked_add(12) {
        Some(v) => v,
        None => return,
    };
    let dir = match read_exact_at(file, dir_off, num_tables * 16) {
        Some(d) => d,
        None => return,
    };
    for i in 0..num_tables {
        let o = i * 16;
        if o + 16 > dir.len() {
            break;
        }
        if &dir[o..o + 4] == b"name" {
            let name_off = match read_u32_be(&dir, o + 8) {
                Some(v) => v as u64,
                None => break,
            };
            let name_len = match read_u32_be(&dir, o + 12) {
                Some(v) => (v as usize).min(262_144),
                None => break,
            };
            if let Some(name_buf) = read_exact_at(file, name_off, name_len) {
                if let Some(fam) = parse_name_table(&name_buf) {
                    out.insert(fam);
                }
            }
            break;
        }
    }
}

fn scan_font_file(path: &Path, out: &mut BTreeSet<String>) {
    let ext = match path.extension().and_then(|e| e.to_str()) {
        Some(s) => s.to_ascii_lowercase(),
        None => return,
    };
    if !matches!(ext.as_str(), "ttf" | "otf" | "ttc" | "otc") {
        return;
    }
    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(_) => return,
    };
    let head = match read_exact_at(&mut file, 0, 12) {
        Some(h) if h.len() >= 12 => h,
        _ => return,
    };
    if &head[0..4] == b"ttcf" {
        let num_fonts = match read_u32_be(&head, 8) {
            Some(n) => (n as usize).min(64),
            None => return,
        };
        if let Some(offs) = read_exact_at(&mut file, 12, num_fonts * 4) {
            for k in 0..num_fonts {
                if let Some(sfnt_off) = read_u32_be(&offs, k * 4) {
                    parse_sfnt(&mut file, sfnt_off as u64, out);
                }
            }
        }
    } else {
        parse_sfnt(&mut file, 0, out);
    }
}

fn scan_font_dir(dir: &Path, depth: u8, out: &mut BTreeSet<String>) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file() {
            scan_font_file(&p, out);
        } else if depth > 0 && p.is_dir() {
            scan_font_dir(&p, depth - 1, out);
        }
    }
}

#[tauri::command]
fn list_system_fonts() -> Vec<String> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string());
    dirs.push(PathBuf::from(windir).join("Fonts"));
    if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
        dirs.push(
            PathBuf::from(local_app)
                .join("Microsoft")
                .join("Windows")
                .join("Fonts"),
        );
    }
    let mut fonts = BTreeSet::new();
    for d in dirs {
        if d.exists() {
            scan_font_dir(&d, 1, &mut fonts);
        }
    }
    let mut list: Vec<String> = fonts.into_iter().collect();
    list.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
    list
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![list_system_fonts])
        .run(tauri::generate_context!())
        .expect("Loi khi khoi chay ung dung Yeu Do & Sa Ban So Pro");
}
