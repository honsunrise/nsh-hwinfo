//! Native Shell (`nshm`) hardware and target device information module backed by [`hwif`].
//!
//! `nsh-hwinfo` re-exports the pure-Rust [`hwif`] telemetry API (`common`, `edid`, `smbios`, and
//! platform-specific `ext` modules) and wraps it with Native Shell capability authorization,
//! restricted-access path redaction, and the JS/TSX [`HwInfo`] module.
//!
//! From TSX, apps that declare `capabilities` in `nsh.json` must grant `"application": true`.

#![deny(missing_docs)]
#![forbid(unsafe_code)]

pub mod error;
#[cfg(feature = "nsh")]
pub mod nsh_api;

pub use error::HwInfoError;
pub use hwif::{
    AcceleratorInfo, BatteryInfo, BatteryState, CgroupLimitsInfo, CpuInfo, DeviceSensorInfo, DiskInfo,
    DiskIoStats, DiskKind, DisplayInfo, EdidInfo, ElectricalSensorInfo, FanSensorInfo, GpuInfo,
    HardwareSnapshot, MemoryInfo, MemoryModuleInfo, NetworkConfigInfo, NetworkInterfaceInfo,
    NetworkInterfaceKind, OtherExtInfo, PciDeviceSummary, PeripheralDeviceInfo, PeripheralsInfo, PlatformExt,
    PlatformInfo, PowerInfo, PowerSource, PressureStallInfo, RuntimeEnvironmentInfo, SecurityInfo,
    SensorsInfo, SmbiosData, SystemInfo, ThermalSensorInfo, UsbDeviceSummary, WifiLinkInfo, accelerators,
    android_ext, chassis_type_name, common, cpu, disk_io, disks, displays, edid, ext, gpus, ios_ext,
    linux_ext, macos_ext, memory, memory_type_name, network, network_config, parse_edid, parse_smbios_table,
    parse_windows_raw_smbios, peripherals, platform, power, runtime_env, security, sensors, smbios, snapshot,
    system, web_ext, windows_ext,
};
#[cfg(feature = "nsh")]
pub use nsh_api::{HwInfo, authorize_hwinfo_access};

/// Native Shell (`nshm`) entry point exporting `HwInfo` under `"nsh-hwinfo"`.
#[cfg(feature = "nsh")]
#[nsh_core::element::native_module("nsh-hwinfo")]
fn native(registry: &mut nsh_core::element::Registry) {
    registry.module::<nsh_api::HwInfo>();
}
