//! Bounded, non-blocking filesystem reading helpers for sysfs, procfs, and fixture trees.

#![forbid(unsafe_code)]

use std::fs::{File, OpenOptions};
use std::io::Read;
use std::path::Path;

/// Maximum bytes read from a single sysfs/procfs/telemetry file (1 MiB).
pub(crate) const MAX_TELEMETRY_FILE_BYTES: usize = 1024 * 1024;

/// Reads up to `max_bytes` from `path` without blocking on special files and without panicking
/// on missing or unreadable entries (`ENOENT`, `EACCES`, `ENODEV`, `EISDIR`, etc.).
pub(crate) fn read_bytes_bounded(path: &Path, max_bytes: usize) -> Option<Vec<u8>> {
    let mut opts = OpenOptions::new();
    opts.read(true);

    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(libc::O_NONBLOCK);
    }

    let file = opts.open(path).ok()?;
    let metadata = file.metadata().ok()?;
    if metadata.is_dir() {
        return None;
    }

    read_from_file(file, max_bytes)
}

fn read_from_file(file: File, max_bytes: usize) -> Option<Vec<u8>> {
    let mut buf = Vec::new();
    let mut handle = file.take(max_bytes as u64);
    if handle.read_to_end(&mut buf).is_err() {
        return None;
    }
    Some(buf)
}

/// Reads a UTF-8 (lossy) text file bounded by [`MAX_TELEMETRY_FILE_BYTES`].
pub(crate) fn read_text(path: &Path) -> Option<String> {
    let bytes = read_bytes_bounded(path, MAX_TELEMETRY_FILE_BYTES)?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// Reads a trimmed non-empty single-value text file (stripping NUL bytes and whitespace).
pub(crate) fn read_trimmed(path: &Path) -> Option<String> {
    let text = read_text(path)?;
    let cleaned = text.trim_matches(|c: char| c.is_whitespace() || c == '\0');
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned.to_owned())
    }
}

/// Reads a decimal `u64` from a sysfs/procfs file.
pub(crate) fn read_u64(path: &Path) -> Option<u64> {
    read_trimmed(path)?.parse::<u64>().ok()
}

/// Reads a decimal `i64` from a sysfs/procfs file.
pub(crate) fn read_i64(path: &Path) -> Option<i64> {
    read_trimmed(path)?.parse::<i64>().ok()
}

/// Reads a decimal `u32` from a sysfs/procfs file.
pub(crate) fn read_u32(path: &Path) -> Option<u32> {
    read_trimmed(path)?.parse::<u32>().ok()
}

/// Reads a hexadecimal `u32` (with or without `0x` prefix) from a sysfs file.
pub(crate) fn read_hex_u32(path: &Path) -> Option<u32> {
    let raw = read_trimmed(path)?;
    let hex = raw
        .strip_prefix("0x")
        .or_else(|| raw.strip_prefix("0X"))
        .unwrap_or(&raw);
    u32::from_str_radix(hex, 16).ok()
}

/// Reads a hexadecimal `u16` (with or without `0x` prefix) from a sysfs file.
pub(crate) fn read_hex_u16(path: &Path) -> Option<u16> {
    let raw = read_trimmed(path)?;
    let hex = raw
        .strip_prefix("0x")
        .or_else(|| raw.strip_prefix("0X"))
        .unwrap_or(&raw);
    u16::from_str_radix(hex, 16).ok()
}

/// Lists sorted child entry names in a directory, returning an empty vector if unreadable.
pub(crate) fn read_dir_names(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    names.sort();
    names
}

/// Reads the basename of a symlink target (for example `driver` -> `amdgpu` or `iommu_group` -> `12`).
pub(crate) fn read_symlink_basename(path: &Path) -> Option<String> {
    let target = std::fs::read_link(path).ok()?;
    target
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_owned)
}
