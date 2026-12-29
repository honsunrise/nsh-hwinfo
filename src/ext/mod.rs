//! Platform-specific hardware and OS extensions (`ext` layer).
//!
//! Exposes native platform telemetry that goes beyond the normalized [`crate::common`] schema.

pub mod android;
pub mod ios;
pub mod linux;
pub mod macos;
pub mod web;
pub mod windows;

#[cfg(feature = "nsh")]
use nsh_core::element::JsObject;
use serde::{Deserialize, Serialize};

/// Fallback platform extension payload for targets outside the primary six platforms.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct OtherExtInfo {
    /// Target operating system string (`std::env::consts::OS`).
    pub os: String,
    /// Target CPU architecture string (`std::env::consts::ARCH`).
    pub arch: String,
    /// Target family (`std::env::consts::FAMILY`).
    pub family: String,
}

/// Platform-discriminated native extension payload returned by `HwInfo.ext()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "platform", content = "data", rename_all = "lowercase")]
#[cfg_attr(feature = "nsh", derive(JsObject))]
#[cfg_attr(feature = "nsh", prop(tag = "platform", content = "data"))]
#[allow(clippy::large_enum_variant)]
pub enum PlatformExt {
    /// Linux sysfs / procfs / DMI / DRM / hwmon / Device Tree extension payload.
    Linux(linux::LinuxExtInfo),
    /// macOS sysctl / Apple Silicon / Metal / IOKit / power extension payload.
    Macos(macos::MacosExtInfo),
    /// Windows Win32 / SMBIOS (`RSMB`) / Registry / GDI extension payload.
    Windows(windows::WindowsExtInfo),
    /// iOS sysctl / device / sandbox extension payload.
    Ios(ios::IosExtInfo),
    /// Android system properties / SoC / ABI / Linux sysfs extension payload.
    Android(android::AndroidExtInfo),
    /// Web / WASM target environment metadata.
    Web(web::WebExtInfo),
    /// Generic fallback for other Unix/embedded targets (for example FreeBSD).
    Other(OtherExtInfo),
}
