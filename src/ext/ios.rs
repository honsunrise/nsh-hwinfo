//! iOS-specific hardware and OS telemetry (`sysctlbyname` device/SoC/memory/OS version and
//! sandbox metadata).

#[cfg(feature = "nsh")]
use nsh_core::element::JsObject;
use serde::{Deserialize, Serialize};

/// iOS-specific native extension payload.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct IosExtInfo {
    /// Device hardware machine identifier (`hw.machine`, for example `"iPhone17,1"`).
    pub hw_machine: Option<String>,
    /// Device hardware board model (`hw.model`).
    pub hw_model: Option<String>,
    /// Logical CPU count (`hw.ncpu`).
    pub ncpu: Option<u32>,
    /// Physical CPU count (`hw.physicalcpu`).
    pub physical_cpu: Option<u32>,
    /// Performance-core count (`hw.perflevel0.physicalcpu`), where exposed.
    pub perf_level0_physical_cpu: Option<u32>,
    /// Efficiency-core count (`hw.perflevel1.physicalcpu`), where exposed.
    pub perf_level1_physical_cpu: Option<u32>,
    /// Total physical RAM in bytes (`hw.memsize`).
    pub memsize_bytes: Option<u64>,
    /// iOS marketing version (`kern.osproductversion`).
    pub os_product_version: Option<String>,
    /// iOS build version (`kern.osversion`).
    pub os_build_version: Option<String>,
    /// Darwin kernel release (`kern.osrelease`).
    pub kernel_release: Option<String>,
    /// Boot timestamp in Unix epoch seconds (`kern.boottime`).
    pub boot_timestamp_secs: Option<u64>,
    /// App sandbox home directory (`HOME`), when set.
    pub sandbox_home: Option<String>,
    /// Whether running inside the iOS Simulator (`SIMULATOR_DEVICE_NAME` present).
    pub is_simulator: bool,
}

/// Collects iOS-specific hardware metadata when compiled for iOS; returns `None` elsewhere.
#[cfg(target_os = "ios")]
pub fn collect_live() -> Option<IosExtInfo> {
    Some(ios_native::collect())
}

/// Returns `None` on non-iOS targets.
#[cfg(not(target_os = "ios"))]
pub fn collect_live() -> Option<IosExtInfo> {
    None
}

#[cfg(target_os = "ios")]
mod ios_native {
    use std::ffi::CString;

    use super::IosExtInfo;

    fn sysctl_string(name: &str) -> Option<String> {
        let cname = CString::new(name).ok()?;
        let mut size: libc::size_t = 0;
        // SAFETY: Querying buffer size with null output pointer is standard `sysctlbyname` usage.
        let rc = unsafe {
            libc::sysctlbyname(cname.as_ptr(), std::ptr::null_mut(), &mut size, std::ptr::null_mut(), 0)
        };
        if rc != 0 || size == 0 || size > 64 * 1024 {
            return None;
        }
        let mut buf = vec![0u8; size];
        // SAFETY: `buf` holds `size` writable bytes matching the queried length.
        let rc = unsafe {
            libc::sysctlbyname(cname.as_ptr(), buf.as_mut_ptr().cast(), &mut size, std::ptr::null_mut(), 0)
        };
        if rc != 0 {
            return None;
        }
        buf.truncate(size);
        while buf.last() == Some(&0) {
            buf.pop();
        }
        let text = String::from_utf8_lossy(&buf).trim().to_owned();
        if text.is_empty() { None } else { Some(text) }
    }

    fn sysctl_u64(name: &str) -> Option<u64> {
        let cname = CString::new(name).ok()?;
        let mut val: u64 = 0;
        let mut size = std::mem::size_of::<u64>();
        // SAFETY: `val` is a valid `u64` buffer of `size` bytes.
        let rc = unsafe {
            libc::sysctlbyname(
                cname.as_ptr(),
                (&mut val as *mut u64).cast(),
                &mut size,
                std::ptr::null_mut(),
                0,
            )
        };
        if rc == 0 && size == std::mem::size_of::<u64>() {
            return Some(val);
        }
        let mut val32: u32 = 0;
        let mut size32 = std::mem::size_of::<u32>();
        // SAFETY: `val32` is a valid `u32` buffer of `size32` bytes.
        let rc32 = unsafe {
            libc::sysctlbyname(
                cname.as_ptr(),
                (&mut val32 as *mut u32).cast(),
                &mut size32,
                std::ptr::null_mut(),
                0,
            )
        };
        if rc32 == 0 && size32 == std::mem::size_of::<u32>() {
            Some(u64::from(val32))
        } else {
            None
        }
    }

    fn sysctl_boottime_secs() -> Option<u64> {
        let cname = CString::new("kern.boottime").ok()?;
        let mut tv: libc::timeval = unsafe { std::mem::zeroed() };
        let mut size = std::mem::size_of::<libc::timeval>();
        // SAFETY: `tv` is a valid `libc::timeval` buffer of `size` bytes.
        let rc = unsafe {
            libc::sysctlbyname(
                cname.as_ptr(),
                (&mut tv as *mut libc::timeval).cast(),
                &mut size,
                std::ptr::null_mut(),
                0,
            )
        };
        if rc == 0 && tv.tv_sec > 0 {
            u64::try_from(tv.tv_sec).ok()
        } else {
            None
        }
    }

    pub(super) fn collect() -> IosExtInfo {
        IosExtInfo {
            hw_machine: sysctl_string("hw.machine"),
            hw_model: sysctl_string("hw.model"),
            ncpu: sysctl_u64("hw.ncpu").and_then(|v| u32::try_from(v).ok()),
            physical_cpu: sysctl_u64("hw.physicalcpu").and_then(|v| u32::try_from(v).ok()),
            perf_level0_physical_cpu: sysctl_u64("hw.perflevel0.physicalcpu")
                .and_then(|v| u32::try_from(v).ok()),
            perf_level1_physical_cpu: sysctl_u64("hw.perflevel1.physicalcpu")
                .and_then(|v| u32::try_from(v).ok()),
            memsize_bytes: sysctl_u64("hw.memsize"),
            os_product_version: sysctl_string("kern.osproductversion"),
            os_build_version: sysctl_string("kern.osversion"),
            kernel_release: sysctl_string("kern.osrelease"),
            boot_timestamp_secs: sysctl_boottime_secs(),
            sandbox_home: std::env::var("HOME").ok().filter(|v| !v.is_empty()),
            is_simulator: std::env::var_os("SIMULATOR_DEVICE_NAME").is_some(),
        }
    }
}
