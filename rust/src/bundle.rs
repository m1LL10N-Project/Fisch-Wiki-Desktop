use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

const FOOTER_MAGIC: &[u8; 8] = b"FWRSBND1";
const FOOTER_SIZE: u64 = 32;

#[derive(Clone, Debug)]
pub struct BundleInfo {
    pub data_offset: u64,
    pub hash64: u64,
    pub exe_path: PathBuf,
}

impl BundleInfo {
    pub fn tag(&self) -> String {
        format!("r_{:08x}", (self.hash64 >> 32) ^ (self.hash64 & 0xFFFF_FFFF))
    }

    pub fn hash_hex(&self) -> String {
        format!("{:016x}", self.hash64)
    }
}

/// Checks if the current executable has an appended FWRSBND1 offline resource bundle.
pub fn detect_embedded_bundle() -> Option<BundleInfo> {
    let exe_path = std::env::current_exe().ok()?;
    let mut f = File::open(&exe_path).ok()?;
    let file_len = f.metadata().ok()?.len();
    if file_len < FOOTER_SIZE {
        return None;
    }
    f.seek(SeekFrom::End(-(FOOTER_SIZE as i64))).ok()?;
    let mut footer = [0u8; 32];
    f.read_exact(&mut footer).ok()?;
    if &footer[24..32] != FOOTER_MAGIC {
        return None;
    }
    let data_offset = u64::from_le_bytes(footer[0..8].try_into().ok()?);
    let data_len = u64::from_le_bytes(footer[8..16].try_into().ok()?);
    let hash64 = u64::from_le_bytes(footer[16..24].try_into().ok()?);
    if data_offset + data_len + FOOTER_SIZE != file_len || data_len < 4 {
        return None;
    }
    Some(BundleInfo {
        data_offset,
        hash64,
        exe_path,
    })
}

/// Returns true if `target_dir` already has a complete extraction matching `info`.
pub fn is_cache_ready(target_dir: &Path, info: &BundleInfo) -> bool {
    let marker = target_dir.join(".ready");
    let idx = target_dir.join("index.html");
    let dll = target_dir.join("WebView2Loader.dll");
    if !idx.is_file() || !dll.is_file() {
        return false;
    }
    match fs::read_to_string(&marker) {
        Ok(s) => s.lines().next().map(|l| l.trim() == info.hash_hex()).unwrap_or(false),
        Err(_) => false,
    }
}

/// Safely extracts the embedded FWRSBND1 bundle into `target_dir`, updating `progress_pct` (0..=100).
pub fn extract_bundle(info: &BundleInfo, target_dir: &Path, progress_pct: &Arc<AtomicU32>) -> io::Result<()> {
    fs::create_dir_all(target_dir)?;

    let mut f = File::open(&info.exe_path)?;
    f.seek(SeekFrom::Start(info.data_offset))?;

    let mut count_buf = [0u8; 4];
    f.read_exact(&mut count_buf)?;
    let file_count = u32::from_le_bytes(count_buf);

    let mut copy_buf = vec![0u8; 256 * 1024];
    let mut created_dirs = std::collections::HashSet::<PathBuf>::new();
    created_dirs.insert(target_dir.to_path_buf());

    for i in 0..file_count {
        let mut hdr = [0u8; 6];
        f.read_exact(&mut hdr)?;
        let path_len = u16::from_le_bytes([hdr[0], hdr[1]]) as usize;
        let data_len = u32::from_le_bytes([hdr[2], hdr[3], hdr[4], hdr[5]]) as u64;

        let mut path_bytes = vec![0u8; path_len];
        f.read_exact(&mut path_bytes)?;
        let rel = String::from_utf8(path_bytes)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid utf8 path in bundle"))?;

        // Reject path traversal
        if rel.is_empty() || rel.contains("..") || rel.starts_with('/') || rel.starts_with('\\') || rel.contains(':') {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "unsafe path in bundle"));
        }

        let norm = rel.replace('/', "\\");
        let out_path = target_dir.join(&norm);
        if let Some(parent) = out_path.parent() {
            if created_dirs.insert(parent.to_path_buf()) {
                fs::create_dir_all(parent)?;
            }
        }

        let mut out = File::create(&out_path)?;
        let mut rem = data_len;
        while rem > 0 {
            let chunk = (rem as usize).min(copy_buf.len());
            f.read_exact(&mut copy_buf[..chunk])?;
            out.write_all(&copy_buf[..chunk])?;
            rem -= chunk as u64;
        }

        if file_count > 0 && (i % 8 == 0 || i + 1 == file_count) {
            let pct = (((i + 1) as u64 * 100) / file_count as u64) as u32;
            progress_pct.store(pct.min(100), Ordering::Relaxed);
        }
    }

    let marker_path = target_dir.join(".ready");
    let mut marker = File::create(marker_path)?;
    writeln!(marker, "{}\n{}", info.hash_hex(), file_count)?;
    progress_pct.store(100, Ordering::Relaxed);
    Ok(())
}

/// Automatically deletes stale old cache directories inside `%LOCALAPPDATA%\FischWikiDesktop`.
/// NEVER touches `Profile`, `instant`, `bv`, `bw`, `bx`, or the active `active_tag`.
pub fn cleanup_old_caches(root: &Path, active_tag: Option<&str>) {
    let entries = match fs::read_dir(root) {
        Ok(e) => e,
        Err(_) => return,
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = match entry.file_name().into_string() {
            Ok(n) => n,
            Err(_) => continue,
        };
        if matches!(name.as_str(), "Profile" | "instant" | "bv" | "bw" | "bx") {
            continue;
        }
        if let Some(active) = active_tag {
            if name == active {
                continue;
            }
        }

        let is_old_rust_cache = name.starts_with("r_")
            && name.len() == 10
            && name[2..].chars().all(|c| c.is_ascii_hexdigit());

        let is_legacy_short_cache = name.len() == 2
            && name.chars().all(|c| c.is_ascii_alphanumeric());

        if is_old_rust_cache || is_legacy_short_cache {
            let _ = fs::remove_dir_all(&path);
        }
    }
}
