//! Android-specific hardware and OS telemetry (`__system_property_get` / `build.prop`, SoC/ABI
//! identity, and underlying Linux sysfs/procfs hardware details).

use std::collections::BTreeMap;

#[cfg(feature = "nsh")]
use nsh_core::element::JsObject;
use serde::{Deserialize, Serialize};

use crate::ext::linux::{LinuxDeviceTreeInfo, LinuxMeminfoExt};

/// Android-specific native extension payload.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct AndroidExtInfo {
    /// `ro.product.model`.
    pub product_model: Option<String>,
    /// `ro.product.manufacturer`.
    pub product_manufacturer: Option<String>,
    /// `ro.product.brand`.
    pub product_brand: Option<String>,
    /// `ro.product.device`.
    pub product_device: Option<String>,
    /// `ro.hardware`.
    pub hardware: Option<String>,
    /// `ro.board.platform`.
    pub board_platform: Option<String>,
    /// `ro.soc.manufacturer`.
    pub soc_manufacturer: Option<String>,
    /// `ro.soc.model`.
    pub soc_model: Option<String>,
    /// `ro.build.version.release` (for example `"15"`).
    pub android_release: Option<String>,
    /// `ro.build.version.sdk` parsed as integer (for example `35`).
    pub sdk_int: Option<u32>,
    /// Supported CPU ABIs parsed from `ro.product.cpu.abilist`.
    pub cpu_abilist: Vec<String>,
    /// `ro.build.fingerprint`.
    pub build_fingerprint: Option<String>,
    /// Underlying Linux `/proc/meminfo` breakdown.
    pub meminfo: LinuxMeminfoExt,
    /// Optional Device Tree identity (`/proc/device-tree`), when readable.
    pub device_tree: Option<LinuxDeviceTreeInfo>,
}

/// Parses an Android `/system/build.prop` file into a key-value map.
pub fn parse_build_prop(content: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let val = val.trim();
        if !key.is_empty() && !val.is_empty() {
            map.insert(key.to_owned(), val.to_owned());
        }
    }
    map
}

/// Builds [`AndroidExtInfo`] from a resolved property map, meminfo, and optional device tree.
pub fn from_properties(
    props: &BTreeMap<String, String>,
    meminfo: LinuxMeminfoExt,
    device_tree: Option<LinuxDeviceTreeInfo>,
) -> AndroidExtInfo {
    let get = |key: &str| props.get(key).cloned().filter(|v| !v.is_empty());
    let cpu_abilist = get("ro.product.cpu.abilist")
        .map(|raw| {
            raw.split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();

    AndroidExtInfo {
        product_model: get("ro.product.model"),
        product_manufacturer: get("ro.product.manufacturer"),
        product_brand: get("ro.product.brand"),
        product_device: get("ro.product.device"),
        hardware: get("ro.hardware"),
        board_platform: get("ro.board.platform"),
        soc_manufacturer: get("ro.soc.manufacturer"),
        soc_model: get("ro.soc.model"),
        android_release: get("ro.build.version.release"),
        sdk_int: get("ro.build.version.sdk").and_then(|s| s.parse::<u32>().ok()),
        cpu_abilist,
        build_fingerprint: get("ro.build.fingerprint"),
        meminfo,
        device_tree,
    }
}

/// Collects Android-specific hardware metadata when compiled for Android; returns `None` elsewhere.
#[cfg(target_os = "android")]
pub fn collect_live() -> Option<AndroidExtInfo> {
    Some(android_native::collect())
}

/// Returns `None` on non-Android targets.
#[cfg(not(target_os = "android"))]
pub fn collect_live() -> Option<AndroidExtInfo> {
    None
}

#[cfg(target_os = "android")]
mod android_native {
    use std::collections::BTreeMap;
    use std::ffi::CString;
    use std::path::Path;

    use super::{AndroidExtInfo, from_properties, parse_build_prop};
    use crate::ext::linux::{collect_device_tree_at, parse_meminfo};
    use crate::fs_util::read_text;

    const PROP_VALUE_MAX: usize = 92;

    const KEYS: &[&str] = &[
        "ro.product.model",
        "ro.product.manufacturer",
        "ro.product.brand",
        "ro.product.device",
        "ro.hardware",
        "ro.board.platform",
        "ro.soc.manufacturer",
        "ro.soc.model",
        "ro.build.version.release",
        "ro.build.version.sdk",
        "ro.product.cpu.abilist",
        "ro.build.fingerprint",
    ];

    unsafe extern "C" {
        fn __system_property_get(name: *const libc::c_char, value: *mut libc::c_char) -> libc::c_int;
    }

    fn get_system_property(key: &str) -> Option<String> {
        let ckey = CString::new(key).ok()?;
        let mut buf = [0u8; PROP_VALUE_MAX];
        // SAFETY: `ckey` is NUL-terminated and `buf` has `PROP_VALUE_MAX` writable bytes as required by bionic.
        let len = unsafe { __system_property_get(ckey.as_ptr(), buf.as_mut_ptr().cast()) };
        if len <= 0 {
            return None;
        }
        let slice_len = (len as usize).min(buf.len());
        let text = String::from_utf8_lossy(&buf[..slice_len]).trim().to_owned();
        if text.is_empty() { None } else { Some(text) }
    }

    pub(super) fn collect() -> AndroidExtInfo {
        let mut props: BTreeMap<String, String> = read_text(Path::new("/system/build.prop"))
            .map(|raw| parse_build_prop(&raw))
            .unwrap_or_default();

        for &key in KEYS {
            if let Some(val) = get_system_property(key) {
                props.insert(key.to_owned(), val);
            }
        }

        let meminfo = read_text(Path::new("/proc/meminfo"))
            .map(|raw| parse_meminfo(&raw))
            .unwrap_or_default();
        let device_tree = collect_device_tree_at(Path::new("/proc/device-tree"));

        from_properties(&props, meminfo, device_tree)
    }
}
