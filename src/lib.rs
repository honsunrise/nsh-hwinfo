//! Cross-platform hardware and target device information module (`nshm`) for Native Shell (`nsh`).
//!
//! `nsh-hwinfo` is structured into two layers:
//! - [`common`]: unified, normalized hardware and device telemetry models across platforms
//!   (`platform`, `system`, `cpu`, `memory`, `disks`, `gpus`, `displays`, `network`, `power`,
//!   `sensors`, `peripherals`, and `snapshot`).
//! - [`mod@ext`]: rich, platform-specific native extensions (`linux`, `macos`, `windows`, `ios`,
//!   `android`, and `web`) exposing OS-native details that do not fit into the common schema.
//!
//! From TSX, apps that declare `capabilities` in `nsh.json` must grant `"application": true`.

#![deny(missing_docs)]

mod collect;
pub mod common;
pub mod error;
pub mod ext;
mod fs_util;
#[cfg(feature = "nsh")]
pub mod nsh_api;
pub mod smbios;
#[cfg(unix)]
mod unix_ffi;

pub use common::{
    BatteryInfo, BatteryState, CpuInfo, DiskInfo, DiskKind, DisplayInfo, ElectricalSensorInfo, FanSensorInfo,
    GpuInfo, HardwareSnapshot, MemoryInfo, MemoryModuleInfo, NetworkInterfaceInfo, NetworkInterfaceKind,
    PciDeviceSummary, PeripheralDeviceInfo, PeripheralsInfo, PlatformInfo, PowerInfo, PowerSource,
    SensorsInfo, SystemInfo, ThermalSensorInfo, UsbDeviceSummary,
};
pub use error::HwInfoError;
pub use ext::{OtherExtInfo, PlatformExt};
#[cfg(feature = "nsh")]
pub use nsh_api::{HwInfo, authorize_hwinfo_access};
pub use smbios::{
    SmbiosData, chassis_type_name, memory_type_name, parse_smbios_table, parse_windows_raw_smbios,
};

/// Returns target OS, CPU architecture, pointer width, endianness, and available subsystems.
pub fn platform() -> PlatformInfo {
    collect::collect_platform()
}

/// Returns normalized system, OS, kernel, uptime, firmware, and virtualization details.
pub fn system() -> SystemInfo {
    collect::collect_system()
}

/// Returns normalized CPU topology, frequencies, cache sizes, features, load, usage, and temperature.
pub fn cpu() -> CpuInfo {
    collect::collect_cpu()
}

/// Returns normalized RAM, swap, page size, and physical memory module details.
pub fn memory() -> MemoryInfo {
    collect::collect_memory()
}

/// Returns mounted volumes and block storage devices.
pub fn disks() -> Vec<DiskInfo> {
    collect::collect_disks()
}

/// Returns detected graphics adapters.
pub fn gpus() -> Vec<GpuInfo> {
    collect::collect_gpus()
}

/// Returns connected monitors and displays.
pub fn displays() -> Vec<DisplayInfo> {
    collect::collect_displays()
}

/// Returns network interfaces, IP/MAC addresses, link state, and traffic statistics.
pub fn network() -> Vec<NetworkInterfaceInfo> {
    collect::collect_network()
}

/// Returns active power source and battery telemetry.
pub fn power() -> PowerInfo {
    collect::collect_power()
}

/// Returns thermal, fan, and electrical sensor readings.
pub fn sensors() -> SensorsInfo {
    collect::collect_sensors()
}

/// Returns summarized PCI, USB, input, audio, Bluetooth, and camera peripherals.
pub fn peripherals() -> PeripheralsInfo {
    collect::collect_peripherals()
}

/// Returns the active platform-discriminated native extension payload.
pub fn ext() -> PlatformExt {
    collect::collect_ext()
}

/// Returns Linux-specific native extension telemetry on Linux, or `None` elsewhere.
pub fn linux_ext() -> Option<ext::linux::LinuxExtInfo> {
    #[cfg(target_os = "linux")]
    {
        Some(ext::linux::collect_live())
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// Returns macOS-specific native extension telemetry on macOS, or `None` elsewhere.
pub fn macos_ext() -> Option<ext::macos::MacosExtInfo> {
    ext::macos::collect_live()
}

/// Returns Windows-specific native extension telemetry on Windows, or `None` elsewhere.
pub fn windows_ext() -> Option<ext::windows::WindowsExtInfo> {
    ext::windows::collect_live()
}

/// Returns iOS-specific native extension telemetry on iOS, or `None` elsewhere.
pub fn ios_ext() -> Option<ext::ios::IosExtInfo> {
    ext::ios::collect_live()
}

/// Returns Android-specific native extension telemetry on Android, or `None` elsewhere.
pub fn android_ext() -> Option<ext::android::AndroidExtInfo> {
    ext::android::collect_live()
}

/// Returns Web/WASM-specific native extension telemetry on WASM, or `None` elsewhere.
pub fn web_ext() -> Option<ext::web::WebExtInfo> {
    ext::web::collect_live()
}

/// Returns a complete combined snapshot containing all common sections and the active platform `ext`.
pub fn snapshot() -> HardwareSnapshot {
    collect::collect_snapshot()
}

/// Native Shell (`nshm`) entry point exporting `HwInfo` under `"nsh-hwinfo"`.
#[cfg(feature = "nsh")]
#[nsh_core::element::native_module("nsh-hwinfo")]
fn native(registry: &mut nsh_core::element::Registry) {
    registry.module::<nsh_api::HwInfo>();
}
