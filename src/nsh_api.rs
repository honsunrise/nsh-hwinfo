//! Native Shell (`nshm`) bindings exposing the `HwInfo` module to TSX.

#![forbid(unsafe_code)]

use nsh_core::element::{JsError, System, module};

use crate::common::{
    AcceleratorInfo, CpuInfo, DiskInfo, DiskIoStats, DisplayInfo, GpuInfo, HardwareSnapshot, MemoryInfo,
    NetworkConfigInfo, NetworkInterfaceInfo, PeripheralsInfo, PlatformInfo, PowerInfo,
    RuntimeEnvironmentInfo, SecurityInfo, SensorsInfo, SystemInfo,
};
use crate::error::HwInfoError;
use crate::ext::PlatformExt;
use crate::ext::android::AndroidExtInfo;
use crate::ext::ios::IosExtInfo;
use crate::ext::linux::LinuxExtInfo;
use crate::ext::macos::MacosExtInfo;
use crate::ext::web::WebExtInfo;
use crate::ext::windows::WindowsExtInfo;

/// Authorizes hardware telemetry access against `System` capabilities.
///
/// Permits unrestricted standalone sessions and apps declaring `"application": true`.
pub fn authorize_hwinfo_access(sys: &System, operation: &str) -> Result<(), HwInfoError> {
    if sys.access.is_unrestricted() || sys.access.allows_application() {
        return Ok(());
    }
    Err(HwInfoError::AccessDenied {
        message: format!(
            "nsh-hwinfo.{operation}() is not granted: add `\"application\": true` to capabilities in nsh.json"
        ),
        operation: operation.to_owned(),
    })
}

fn sanitize_ios_ext_for_access(sys: &System, ext: &mut IosExtInfo) {
    if !sys.access.is_unrestricted() && !sys.access.allows_home_dir() {
        ext.sandbox_home = None;
    }
}

fn sanitize_platform_ext_for_access(sys: &System, ext: &mut PlatformExt) {
    if let PlatformExt::Ios(ios) = ext {
        sanitize_ios_ext_for_access(sys, ios);
    }
}

/// Hardware and target device information module exposed to NSH JS/TSX applications.
#[module]
#[derive(Default)]
#[non_exhaustive]
pub struct HwInfo;

#[module]
impl HwInfo {
    /// Returns target OS, CPU architecture, pointer width, endianness, and available subsystems.
    pub fn platform(sys: System) -> Result<PlatformInfo, JsError> {
        authorize_hwinfo_access(&sys, "platform").map_err(JsError::from)?;
        Ok(crate::platform())
    }

    /// Returns normalized system, OS, kernel, uptime, firmware, and virtualization details.
    pub fn system(sys: System) -> Result<SystemInfo, JsError> {
        authorize_hwinfo_access(&sys, "system").map_err(JsError::from)?;
        Ok(crate::system())
    }

    /// Returns normalized CPU topology, frequencies, cache sizes, features, load, usage, and temperature.
    pub fn cpu(sys: System) -> Result<CpuInfo, JsError> {
        authorize_hwinfo_access(&sys, "cpu").map_err(JsError::from)?;
        Ok(crate::cpu())
    }

    /// Returns normalized RAM, swap, page size, and installed physical memory modules.
    pub fn memory(sys: System) -> Result<MemoryInfo, JsError> {
        authorize_hwinfo_access(&sys, "memory").map_err(JsError::from)?;
        Ok(crate::memory())
    }

    /// Returns mounted volumes and block storage devices.
    pub fn disks(sys: System) -> Result<Vec<DiskInfo>, JsError> {
        authorize_hwinfo_access(&sys, "disks").map_err(JsError::from)?;
        Ok(crate::disks())
    }

    /// Returns cumulative block-device I/O throughput and latency counters.
    pub fn disk_io(sys: System) -> Result<Vec<DiskIoStats>, JsError> {
        authorize_hwinfo_access(&sys, "diskIo").map_err(JsError::from)?;
        Ok(crate::disk_io())
    }

    /// Returns detected graphics adapters.
    pub fn gpus(sys: System) -> Result<Vec<GpuInfo>, JsError> {
        authorize_hwinfo_access(&sys, "gpus").map_err(JsError::from)?;
        Ok(crate::gpus())
    }

    /// Returns connected monitors and display metadata.
    pub fn displays(sys: System) -> Result<Vec<DisplayInfo>, JsError> {
        authorize_hwinfo_access(&sys, "displays").map_err(JsError::from)?;
        Ok(crate::displays())
    }

    /// Returns network interfaces, IP/MAC addresses, link state, and traffic counters.
    pub fn network(sys: System) -> Result<Vec<NetworkInterfaceInfo>, JsError> {
        authorize_hwinfo_access(&sys, "network").map_err(JsError::from)?;
        Ok(crate::network())
    }

    /// Returns host Layer-3 routing, default gateways, DNS resolvers, and Wi-Fi links.
    pub fn network_config(sys: System) -> Result<NetworkConfigInfo, JsError> {
        authorize_hwinfo_access(&sys, "networkConfig").map_err(JsError::from)?;
        Ok(crate::network_config())
    }

    /// Returns power source and battery telemetry.
    pub fn power(sys: System) -> Result<PowerInfo, JsError> {
        authorize_hwinfo_access(&sys, "power").map_err(JsError::from)?;
        Ok(crate::power())
    }

    /// Returns thermal, fan, electrical, and motion/environmental hardware sensors.
    pub fn sensors(sys: System) -> Result<SensorsInfo, JsError> {
        authorize_hwinfo_access(&sys, "sensors").map_err(JsError::from)?;
        Ok(crate::sensors())
    }

    /// Returns summarized PCI, USB, input, audio, Bluetooth, and camera peripherals.
    pub fn peripherals(sys: System) -> Result<PeripheralsInfo, JsError> {
        authorize_hwinfo_access(&sys, "peripherals").map_err(JsError::from)?;
        Ok(crate::peripherals())
    }

    /// Returns platform security, TPM, Secure Boot, disk encryption, and integrity posture.
    pub fn security(sys: System) -> Result<SecurityInfo, JsError> {
        authorize_hwinfo_access(&sys, "security").map_err(JsError::from)?;
        Ok(crate::security())
    }

    /// Returns detected AI, NPU, Neural Engine, and GPU compute accelerators.
    pub fn accelerators(sys: System) -> Result<Vec<AcceleratorInfo>, JsError> {
        authorize_hwinfo_access(&sys, "accelerators").map_err(JsError::from)?;
        Ok(crate::accelerators())
    }

    /// Returns host runtime environment, localization, thermal throttling, process RSS, and quotas.
    pub fn runtime_env(sys: System) -> Result<RuntimeEnvironmentInfo, JsError> {
        authorize_hwinfo_access(&sys, "runtimeEnv").map_err(JsError::from)?;
        Ok(crate::runtime_env())
    }

    /// Returns the active platform-discriminated native extension payload (`{ platform, data }`).
    pub fn ext(sys: System) -> Result<PlatformExt, JsError> {
        authorize_hwinfo_access(&sys, "ext").map_err(JsError::from)?;
        let mut ext = crate::ext();
        sanitize_platform_ext_for_access(&sys, &mut ext);
        Ok(ext)
    }

    /// Returns Linux-specific native extension telemetry on Linux, or `null` on other platforms.
    pub fn linux_ext(sys: System) -> Result<Option<LinuxExtInfo>, JsError> {
        authorize_hwinfo_access(&sys, "linuxExt").map_err(JsError::from)?;
        Ok(crate::linux_ext())
    }

    /// Returns macOS-specific native extension telemetry on macOS, or `null` on other platforms.
    pub fn macos_ext(sys: System) -> Result<Option<MacosExtInfo>, JsError> {
        authorize_hwinfo_access(&sys, "macosExt").map_err(JsError::from)?;
        Ok(crate::macos_ext())
    }

    /// Returns Windows-specific native extension telemetry on Windows, or `null` on other platforms.
    pub fn windows_ext(sys: System) -> Result<Option<WindowsExtInfo>, JsError> {
        authorize_hwinfo_access(&sys, "windowsExt").map_err(JsError::from)?;
        Ok(crate::windows_ext())
    }

    /// Returns iOS-specific native extension telemetry on iOS, or `null` on other platforms.
    pub fn ios_ext(sys: System) -> Result<Option<IosExtInfo>, JsError> {
        authorize_hwinfo_access(&sys, "iosExt").map_err(JsError::from)?;
        let mut ext = crate::ios_ext();
        if let Some(ios) = ext.as_mut() {
            sanitize_ios_ext_for_access(&sys, ios);
        }
        Ok(ext)
    }

    /// Returns Android-specific native extension telemetry on Android, or `null` on other platforms.
    pub fn android_ext(sys: System) -> Result<Option<AndroidExtInfo>, JsError> {
        authorize_hwinfo_access(&sys, "androidExt").map_err(JsError::from)?;
        Ok(crate::android_ext())
    }

    /// Returns Web/WASM-specific native extension telemetry on WASM, or `null` on other platforms.
    pub fn web_ext(sys: System) -> Result<Option<WebExtInfo>, JsError> {
        authorize_hwinfo_access(&sys, "webExt").map_err(JsError::from)?;
        Ok(crate::web_ext())
    }

    /// Returns a complete combined snapshot containing all common sections and the active platform `ext`.
    pub fn snapshot(sys: System) -> Result<HardwareSnapshot, JsError> {
        authorize_hwinfo_access(&sys, "snapshot").map_err(JsError::from)?;
        let mut snap = crate::snapshot();
        sanitize_platform_ext_for_access(&sys, &mut snap.ext);
        Ok(snap)
    }
}
