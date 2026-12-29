//! Web / WebAssembly environment metadata with graceful degradation on `wasm32` targets.

#![forbid(unsafe_code)]

#[cfg(feature = "nsh")]
use nsh_core::element::JsObject;
use serde::{Deserialize, Serialize};

/// Web / WASM-specific native extension payload.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct WebExtInfo {
    /// Target architecture (`"wasm32"` or `"wasm64"`).
    pub arch: String,
    /// Native pointer width in bits (`32` or `64`).
    pub pointer_width: u16,
    /// Target byte order (`"little"` or `"big"`).
    pub endianness: String,
    /// Whether compiled for a WebAssembly target (`cfg!(target_family = "wasm")`).
    pub is_wasm: bool,
    /// Optional host-injected `navigator.userAgent` string.
    pub user_agent: Option<String>,
    /// Optional host-injected `navigator.platform` string.
    pub navigator_platform: Option<String>,
    /// Optional host-injected `navigator.hardwareConcurrency` thread count.
    pub hardware_concurrency: Option<u32>,
    /// Optional host-injected `navigator.deviceMemory` estimate in GiB.
    pub device_memory_gb: Option<f64>,
    /// Optional host-injected WebGL `UNMASKED_VENDOR_WEBGL` string.
    pub webgl_vendor: Option<String>,
    /// Optional host-injected WebGL `UNMASKED_RENDERER_WEBGL` string.
    pub webgl_renderer: Option<String>,
}

/// Builds a [`WebExtInfo`] descriptor for the current build target.
pub fn current_target_info() -> WebExtInfo {
    WebExtInfo {
        arch: std::env::consts::ARCH.to_owned(),
        pointer_width: if cfg!(target_pointer_width = "64") { 64 } else { 32 },
        endianness: if cfg!(target_endian = "big") {
            "big".to_owned()
        } else {
            "little".to_owned()
        },
        is_wasm: cfg!(target_family = "wasm"),
        user_agent: None,
        navigator_platform: None,
        hardware_concurrency: None,
        device_memory_gb: None,
        webgl_vendor: None,
        webgl_renderer: None,
    }
}

/// Collects Web/WASM metadata when compiled for `target_family = "wasm"`; returns `None` elsewhere.
#[cfg(target_family = "wasm")]
pub fn collect_live() -> Option<WebExtInfo> {
    Some(current_target_info())
}

/// Returns `None` on non-WASM targets.
#[cfg(not(target_family = "wasm"))]
pub fn collect_live() -> Option<WebExtInfo> {
    None
}
