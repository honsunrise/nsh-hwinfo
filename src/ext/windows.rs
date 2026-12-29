//! Windows-specific hardware and OS telemetry (Win32 `GetNativeSystemInfo`,
//! `GlobalMemoryStatusEx`, `GetSystemPowerStatus`, `GetComputerNameExW`, `GetTickCount64`,
//! logical volumes, GDI display enumeration, Registry hardware/OS metadata, and raw SMBIOS
//! (`RSMB`) firmware table decoding).

#[cfg(feature = "nsh")]
use nsh_core::element::JsObject;
use serde::{Deserialize, Serialize};

use crate::smbios::SmbiosData;

/// Logical drive volume queried via Win32 storage APIs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct WindowsLogicalDrive {
    /// Root path (for example `"C:\\"`).
    pub root_path: String,
    /// Drive type string (`"fixed"`, `"removable"`, `"remote"`, `"cdrom"`, `"ramdisk"`, `"unknown"`).
    pub drive_type: String,
    /// Volume label, if set.
    pub volume_label: Option<String>,
    /// Filesystem name (for example `"NTFS"`, `"FAT32"`, `"ReFS"`).
    pub fs_name: Option<String>,
    /// Volume serial number.
    pub serial_number: Option<u32>,
    /// Total capacity in bytes.
    pub total_bytes: u64,
    /// Free bytes available to the caller.
    pub available_bytes: u64,
    /// Total free bytes on the volume.
    pub free_bytes: u64,
}

/// Active GDI display adapter and current video mode entry.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct WindowsDisplayAdapter {
    /// GDI device name (for example `"\\\\.\\DISPLAY1"`).
    pub device_name: String,
    /// Adapter description string (for example `"NVIDIA GeForce RTX 4090"`).
    pub adapter_string: String,
    /// PnP device ID string (often contains `PCI\VEN_XXXX&DEV_YYYY`).
    pub device_id: Option<String>,
    /// Whether this adapter is the primary desktop display.
    pub primary: bool,
    /// Active mode horizontal pixels.
    pub width_px: Option<u32>,
    /// Active mode vertical pixels.
    pub height_px: Option<u32>,
    /// Active mode vertical refresh frequency in Hz.
    pub refresh_rate_hz: Option<u32>,
    /// Active mode bits per pixel.
    pub bits_per_pel: Option<u16>,
}

/// Windows-specific native extension payload.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct WindowsExtInfo {
    /// DNS hostname (`GetComputerNameExW(ComputerNameDnsHostname)`).
    pub computer_name: Option<String>,
    /// Windows product name from `CurrentVersion\ProductName`.
    pub product_name: Option<String>,
    /// Windows display version (for example `"24H2"`) from `CurrentVersion\DisplayVersion`.
    pub display_version: Option<String>,
    /// Windows current build number string from `CurrentVersion\CurrentBuildNumber`.
    pub current_build: Option<String>,
    /// Windows Update Build Revision (`CurrentVersion\UBR`).
    pub ubr: Option<u32>,
    /// Processor architecture label from `SYSTEM_INFO`.
    pub processor_architecture: Option<String>,
    /// System memory page size in bytes (`dwPageSize`).
    pub page_size_bytes: Option<u64>,
    /// Virtual memory allocation granularity in bytes (`dwAllocationGranularity`).
    pub allocation_granularity: Option<u64>,
    /// Number of logical processors (`dwNumberOfProcessors`).
    pub logical_processors: Option<u32>,
    /// Architecture-dependent processor level (`wProcessorLevel`).
    pub processor_level: Option<u16>,
    /// Architecture-dependent processor revision (`wProcessorRevision`).
    pub processor_revision: Option<u16>,
    /// CPU brand string from `HKLM\HARDWARE\DESCRIPTION\System\CentralProcessor\0\ProcessorNameString`.
    pub cpu_name_registry: Option<String>,
    /// CPU identifier from `CentralProcessor\0\Identifier`.
    pub cpu_identifier_registry: Option<String>,
    /// CPU vendor string from `CentralProcessor\0\VendorIdentifier`.
    pub cpu_vendor_registry: Option<String>,
    /// Nominal CPU clock speed in MHz from `CentralProcessor\0\~MHz`.
    pub cpu_mhz_registry: Option<u32>,
    /// BIOS vendor from `HKLM\HARDWARE\DESCRIPTION\System\BIOS\BIOSVendor`.
    pub bios_vendor_registry: Option<String>,
    /// BIOS version from `BIOS\BIOSVersion`.
    pub bios_version_registry: Option<String>,
    /// BIOS release date from `BIOS\BIOSReleaseDate`.
    pub bios_release_date_registry: Option<String>,
    /// System manufacturer from `BIOS\SystemManufacturer`.
    pub system_manufacturer_registry: Option<String>,
    /// System product name from `BIOS\SystemProductName`.
    pub system_product_name_registry: Option<String>,
    /// Memory utilization percentage (`MEMORYSTATUSEX.dwMemoryLoad`).
    pub memory_load_percent: Option<u32>,
    /// Total physical RAM in bytes (`ullTotalPhys`).
    pub total_phys_bytes: u64,
    /// Available physical RAM in bytes (`ullAvailPhys`).
    pub avail_phys_bytes: u64,
    /// Total commit / pagefile limit in bytes (`ullTotalPageFile`).
    pub total_pagefile_bytes: u64,
    /// Available commit / pagefile bytes (`ullAvailPageFile`).
    pub avail_pagefile_bytes: u64,
    /// System uptime in milliseconds (`GetTickCount64`).
    pub uptime_ms: Option<u64>,
    /// Raw Win32 `ACLineStatus` (`0` = offline, `1` = online, `255` = unknown).
    pub ac_line_status: Option<u16>,
    /// Raw Win32 `BatteryFlag` bitmask (`128` = no system battery, `8` = charging).
    pub battery_flag: Option<u16>,
    /// Battery charge percentage (`0..=100`, `None` when `255` / unknown).
    pub battery_life_percent: Option<u16>,
    /// Remaining battery lifetime in seconds (`None` when `u32::MAX` / unknown).
    pub battery_life_time_secs: Option<u64>,
    /// Decoded SMBIOS firmware tables from `GetSystemFirmwareTable('RSMB', 0, ...)`.
    pub smbios: Option<SmbiosData>,
    /// Enumerated logical drives (`A:\`..`Z:\`).
    pub logical_drives: Vec<WindowsLogicalDrive>,
    /// Enumerated active display adapters and video modes.
    pub display_adapters: Vec<WindowsDisplayAdapter>,
}

/// Parses PCI `VEN_XXXX` and `DEV_YYYY` hex IDs out of a Windows PnP device ID string.
pub fn parse_pnp_pci_ids(device_id: &str) -> (Option<u32>, Option<u32>) {
    let upper = device_id.to_ascii_uppercase();
    let extract = |marker: &str| -> Option<u32> {
        let start = upper.find(marker)? + marker.len();
        let slice = upper.get(start..start + 4)?;
        u32::from_str_radix(slice, 16).ok()
    };
    (extract("VEN_"), extract("DEV_"))
}

/// Collects Windows-specific hardware metadata when compiled for Windows; returns `None` elsewhere.
#[cfg(windows)]
pub fn collect_live() -> Option<WindowsExtInfo> {
    Some(win32_native::collect_with_drive_flags().0)
}

/// Collects Windows extension metadata alongside per-drive read-only volume flags (`FILE_READ_ONLY_VOLUME`).
#[cfg(windows)]
pub(crate) fn collect_live_with_drive_flags() -> (WindowsExtInfo, std::collections::BTreeMap<String, bool>) {
    win32_native::collect_with_drive_flags()
}

/// Returns `None` on non-Windows targets.
#[cfg(not(windows))]
pub fn collect_live() -> Option<WindowsExtInfo> {
    None
}

#[cfg(windows)]
mod win32_native {
    use std::collections::BTreeMap;

    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::Graphics::Gdi::{
        DEVMODEW, DISPLAY_DEVICE_ACTIVE, DISPLAY_DEVICE_PRIMARY_DEVICE, DISPLAY_DEVICEW,
        ENUM_CURRENT_SETTINGS, EnumDisplayDevicesW, EnumDisplaySettingsW,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
    };
    use windows_sys::Win32::System::Diagnostics::Debug::{
        SEM_FAILCRITICALERRORS, SetThreadErrorMode, THREAD_ERROR_MODE,
    };
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_LOCAL_MACHINE, KEY_READ, REG_DWORD, REG_EXPAND_SZ, REG_SZ, REG_VALUE_TYPE, RegCloseKey,
        RegOpenKeyExW, RegQueryValueExW,
    };
    use windows_sys::Win32::System::SystemInformation::{
        ComputerNameDnsHostname, GetComputerNameExW, GetNativeSystemInfo, GetSystemFirmwareTable,
        GetTickCount64, GlobalMemoryStatusEx, MEMORYSTATUSEX, RSMB, SYSTEM_INFO,
    };
    use windows_sys::Win32::System::SystemServices::FILE_READ_ONLY_VOLUME;
    use windows_sys::Win32::System::Threading::{ALL_PROCESSOR_GROUPS, GetActiveProcessorCount};
    use windows_sys::Win32::System::WindowsProgramming::{
        DRIVE_CDROM, DRIVE_FIXED, DRIVE_RAMDISK, DRIVE_REMOTE, DRIVE_REMOVABLE,
    };

    struct ThreadErrorModeGuard {
        prev: THREAD_ERROR_MODE,
        active: bool,
    }

    impl ThreadErrorModeGuard {
        fn suppress_critical_errors() -> Self {
            let mut prev: THREAD_ERROR_MODE = 0;
            // SAFETY: Suppresses OS modal "insert disk" popups on empty optical/removable drives
            // for the current thread only; restored in `Drop`.
            let ok = unsafe { SetThreadErrorMode(SEM_FAILCRITICALERRORS, &mut prev) };
            Self {
                prev,
                active: ok != 0,
            }
        }
    }

    impl Drop for ThreadErrorModeGuard {
        fn drop(&mut self) {
            if self.active {
                let mut ignored: THREAD_ERROR_MODE = 0;
                // SAFETY: Restores the previous thread error mode saved in `suppress_critical_errors`.
                unsafe {
                    SetThreadErrorMode(self.prev, &mut ignored);
                }
            }
        }
    }

    use super::{WindowsDisplayAdapter, WindowsExtInfo, WindowsLogicalDrive};
    use crate::smbios::{SmbiosData, parse_windows_raw_smbios};

    fn to_wide_null(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn from_wide_slice(buf: &[u16]) -> String {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..len]).trim().to_owned()
    }

    fn reg_read_string(subkey: &str, value_name: &str) -> Option<String> {
        let subkey_w = to_wide_null(subkey);
        let value_w = to_wide_null(value_name);
        let mut hkey: HKEY = std::ptr::null_mut();

        // SAFETY: Valid NUL-terminated UTF-16 subkey pointer and writable `hkey` output.
        let status = unsafe { RegOpenKeyExW(HKEY_LOCAL_MACHINE, subkey_w.as_ptr(), 0, KEY_READ, &mut hkey) };
        if status != ERROR_SUCCESS {
            return None;
        }

        let mut value_type: REG_VALUE_TYPE = 0;
        let mut byte_len: u32 = 0;
        // SAFETY: Querying required byte length with null data pointer.
        let q1 = unsafe {
            RegQueryValueExW(
                hkey,
                value_w.as_ptr(),
                std::ptr::null(),
                &mut value_type,
                std::ptr::null_mut(),
                &mut byte_len,
            )
        };
        if q1 != ERROR_SUCCESS
            || byte_len == 0
            || byte_len > 64 * 1024
            || (value_type != REG_SZ && value_type != REG_EXPAND_SZ)
        {
            // SAFETY: `hkey` was opened by `RegOpenKeyExW`.
            unsafe { RegCloseKey(hkey) };
            return None;
        }

        let mut raw = vec![0u8; byte_len as usize];
        // SAFETY: `raw` holds `byte_len` writable bytes for the value query.
        let q2 = unsafe {
            RegQueryValueExW(
                hkey,
                value_w.as_ptr(),
                std::ptr::null(),
                &mut value_type,
                raw.as_mut_ptr(),
                &mut byte_len,
            )
        };
        // SAFETY: `hkey` was opened by `RegOpenKeyExW`.
        unsafe { RegCloseKey(hkey) };

        if q2 != ERROR_SUCCESS {
            return None;
        }
        raw.truncate(byte_len as usize);
        let units: Vec<u16> = raw
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .collect();
        let text = from_wide_slice(&units);
        if text.is_empty() { None } else { Some(text) }
    }

    fn reg_read_u32(subkey: &str, value_name: &str) -> Option<u32> {
        let subkey_w = to_wide_null(subkey);
        let value_w = to_wide_null(value_name);
        let mut hkey: HKEY = std::ptr::null_mut();

        // SAFETY: Valid NUL-terminated UTF-16 subkey pointer and writable `hkey` output.
        let status = unsafe { RegOpenKeyExW(HKEY_LOCAL_MACHINE, subkey_w.as_ptr(), 0, KEY_READ, &mut hkey) };
        if status != ERROR_SUCCESS {
            return None;
        }

        let mut value_type: REG_VALUE_TYPE = 0;
        let mut out: u32 = 0;
        let mut byte_len = std::mem::size_of::<u32>() as u32;
        // SAFETY: `out` has `byte_len` writable bytes.
        let q = unsafe {
            RegQueryValueExW(
                hkey,
                value_w.as_ptr(),
                std::ptr::null(),
                &mut value_type,
                (&mut out as *mut u32).cast(),
                &mut byte_len,
            )
        };
        // SAFETY: `hkey` was opened by `RegOpenKeyExW`.
        unsafe { RegCloseKey(hkey) };

        if q == ERROR_SUCCESS && value_type == REG_DWORD {
            Some(out)
        } else {
            None
        }
    }

    fn query_computer_name() -> Option<String> {
        let mut len: u32 = 256;
        let mut buf = vec![0u16; len as usize];
        // SAFETY: `buf` has `len` writable UTF-16 units.
        let ok = unsafe { GetComputerNameExW(ComputerNameDnsHostname, buf.as_mut_ptr(), &mut len) };
        if ok != 0 {
            let text = from_wide_slice(&buf[..len as usize]);
            if !text.is_empty() {
                return Some(text);
            }
        }
        None
    }

    fn query_smbios() -> Option<SmbiosData> {
        // SAFETY: Querying required SMBIOS buffer size with null buffer.
        let required = unsafe { GetSystemFirmwareTable(RSMB, 0, std::ptr::null_mut(), 0) };
        if !(8..=4 * 1024 * 1024).contains(&required) {
            return None;
        }
        let mut buf = vec![0u8; required as usize];
        // SAFETY: `buf` has `required` writable bytes.
        let written = unsafe { GetSystemFirmwareTable(RSMB, 0, buf.as_mut_ptr(), required) };
        if written == 0 || written > required {
            return None;
        }
        buf.truncate(written as usize);
        parse_windows_raw_smbios(&buf)
    }

    fn query_logical_drives() -> (Vec<WindowsLogicalDrive>, BTreeMap<String, bool>) {
        let _err_guard = ThreadErrorModeGuard::suppress_critical_errors();
        let mut drives = Vec::new();
        let mut read_only_flags = BTreeMap::new();
        // SAFETY: `GetLogicalDrives` takes no arguments.
        let mask = unsafe { GetLogicalDrives() };
        for bit in 0u8..26 {
            if (mask & (1u32 << bit)) == 0 {
                continue;
            }
            let letter = (b'A' + bit) as char;
            let root = format!("{letter}:\\");
            let root_w = to_wide_null(&root);

            // SAFETY: `root_w` is NUL-terminated UTF-16.
            let raw_type = unsafe { GetDriveTypeW(root_w.as_ptr()) };
            let drive_type = match raw_type {
                DRIVE_FIXED => "fixed",
                DRIVE_REMOVABLE => "removable",
                DRIVE_REMOTE => "remote",
                DRIVE_CDROM => "cdrom",
                DRIVE_RAMDISK => "ramdisk",
                _ => "unknown",
            }
            .to_owned();

            let mut label_buf = [0u16; 261];
            let mut fs_buf = [0u16; 261];
            let mut serial: u32 = 0;
            let mut max_comp: u32 = 0;
            let mut fs_flags: u32 = 0;
            // SAFETY: All output buffers are valid writable arrays with matching lengths.
            let vol_ok = unsafe {
                GetVolumeInformationW(
                    root_w.as_ptr(),
                    label_buf.as_mut_ptr(),
                    label_buf.len() as u32,
                    &mut serial,
                    &mut max_comp,
                    &mut fs_flags,
                    fs_buf.as_mut_ptr(),
                    fs_buf.len() as u32,
                )
            };

            let (volume_label, fs_name, serial_number, is_read_only_vol) = if vol_ok != 0 {
                let lbl = from_wide_slice(&label_buf);
                let fs = from_wide_slice(&fs_buf);
                (
                    (!lbl.is_empty()).then_some(lbl),
                    (!fs.is_empty()).then_some(fs),
                    Some(serial),
                    (fs_flags & FILE_READ_ONLY_VOLUME) != 0,
                )
            } else {
                (None, None, None, false)
            };
            read_only_flags.insert(root.clone(), is_read_only_vol);

            let mut avail: u64 = 0;
            let mut total: u64 = 0;
            let mut free: u64 = 0;
            // SAFETY: Valid NUL-terminated root path and writable `u64` output pointers.
            let space_ok = unsafe { GetDiskFreeSpaceExW(root_w.as_ptr(), &mut avail, &mut total, &mut free) };
            if space_ok == 0 {
                avail = 0;
                total = 0;
                free = 0;
            }

            drives.push(WindowsLogicalDrive {
                root_path: root,
                drive_type,
                volume_label,
                fs_name,
                serial_number,
                total_bytes: total,
                available_bytes: avail,
                free_bytes: free,
            });
        }
        (drives, read_only_flags)
    }

    fn query_display_adapters() -> Vec<WindowsDisplayAdapter> {
        let mut adapters = Vec::new();
        for idx in 0u32..64 {
            let mut dd = DISPLAY_DEVICEW {
                cb: std::mem::size_of::<DISPLAY_DEVICEW>() as u32,
                ..Default::default()
            };
            // SAFETY: `dd.cb` is initialized to the struct size and `dd` is writable.
            let ok = unsafe { EnumDisplayDevicesW(std::ptr::null(), idx, &mut dd, 0) };
            if ok == 0 {
                break;
            }
            if (dd.StateFlags & DISPLAY_DEVICE_ACTIVE) == 0 {
                continue;
            }
            let device_name = from_wide_slice(&dd.DeviceName);
            let adapter_string = from_wide_slice(&dd.DeviceString);
            let device_id_str = from_wide_slice(&dd.DeviceID);
            let primary = (dd.StateFlags & DISPLAY_DEVICE_PRIMARY_DEVICE) != 0;

            let mut dm = DEVMODEW {
                dmSize: std::mem::size_of::<DEVMODEW>() as u16,
                ..Default::default()
            };
            // SAFETY: `dd.DeviceName` is NUL-terminated and `dm.dmSize` is initialized.
            let mode_ok =
                unsafe { EnumDisplaySettingsW(dd.DeviceName.as_ptr(), ENUM_CURRENT_SETTINGS, &mut dm) };
            let (width_px, height_px, refresh_rate_hz, bits_per_pel) = if mode_ok != 0 {
                (
                    (dm.dmPelsWidth > 0).then_some(dm.dmPelsWidth),
                    (dm.dmPelsHeight > 0).then_some(dm.dmPelsHeight),
                    // Per Win32 DEVMODEW docs, both 0 and 1 indicate the hardware default frequency.
                    (dm.dmDisplayFrequency > 1).then_some(dm.dmDisplayFrequency),
                    u16::try_from(dm.dmBitsPerPel).ok().filter(|&v| v > 0),
                )
            } else {
                (None, None, None, None)
            };

            adapters.push(WindowsDisplayAdapter {
                device_name,
                adapter_string,
                device_id: (!device_id_str.is_empty()).then_some(device_id_str),
                primary,
                width_px,
                height_px,
                refresh_rate_hz,
                bits_per_pel,
            });
        }
        adapters
    }

    pub(super) fn collect_with_drive_flags() -> (WindowsExtInfo, BTreeMap<String, bool>) {
        let mut sys_info = SYSTEM_INFO::default();
        // SAFETY: `sys_info` is a valid writable `SYSTEM_INFO`.
        unsafe { GetNativeSystemInfo(&mut sys_info) };
        // SAFETY: Reading `wProcessorArchitecture` from the anonymous union of `SYSTEM_INFO`.
        let arch_code = unsafe { sys_info.Anonymous.Anonymous.wProcessorArchitecture };
        let processor_architecture = Some(
            match arch_code {
                0 => "x86",
                5 => "arm",
                6 => "ia64",
                9 => "x86_64",
                12 => "aarch64",
                _ => "unknown",
            }
            .to_owned(),
        );
        // SAFETY: `GetActiveProcessorCount(ALL_PROCESSOR_GROUPS)` spans all processor groups (>64 logical CPUs).
        let active_logical = unsafe { GetActiveProcessorCount(ALL_PROCESSOR_GROUPS) };
        let logical_processors = if active_logical > 0 {
            active_logical
        } else {
            sys_info.dwNumberOfProcessors
        };

        let mut mem_status = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        // SAFETY: `dwLength` is initialized to struct size.
        let mem_ok = unsafe { GlobalMemoryStatusEx(&mut mem_status) } != 0;

        let mut power_status = SYSTEM_POWER_STATUS::default();
        // SAFETY: `power_status` is writable.
        let power_ok = unsafe { GetSystemPowerStatus(&mut power_status) } != 0;

        // SAFETY: `GetTickCount64` takes no parameters.
        let uptime_ms = Some(unsafe { GetTickCount64() });

        let cpu_key = r"HARDWARE\DESCRIPTION\System\CentralProcessor\0";
        let bios_key = r"HARDWARE\DESCRIPTION\System\BIOS";
        let cv_key = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
        let (logical_drives, drive_read_only_flags) = query_logical_drives();

        let ext = WindowsExtInfo {
            computer_name: query_computer_name(),
            product_name: reg_read_string(cv_key, "ProductName"),
            display_version: reg_read_string(cv_key, "DisplayVersion")
                .or_else(|| reg_read_string(cv_key, "ReleaseId")),
            current_build: reg_read_string(cv_key, "CurrentBuildNumber"),
            ubr: reg_read_u32(cv_key, "UBR"),
            processor_architecture,
            page_size_bytes: Some(u64::from(sys_info.dwPageSize)),
            allocation_granularity: Some(u64::from(sys_info.dwAllocationGranularity)),
            logical_processors: Some(logical_processors),
            processor_level: Some(sys_info.wProcessorLevel),
            processor_revision: Some(sys_info.wProcessorRevision),
            cpu_name_registry: reg_read_string(cpu_key, "ProcessorNameString"),
            cpu_identifier_registry: reg_read_string(cpu_key, "Identifier"),
            cpu_vendor_registry: reg_read_string(cpu_key, "VendorIdentifier"),
            cpu_mhz_registry: reg_read_u32(cpu_key, "~MHz"),
            bios_vendor_registry: reg_read_string(bios_key, "BIOSVendor"),
            bios_version_registry: reg_read_string(bios_key, "BIOSVersion"),
            bios_release_date_registry: reg_read_string(bios_key, "BIOSReleaseDate"),
            system_manufacturer_registry: reg_read_string(bios_key, "SystemManufacturer"),
            system_product_name_registry: reg_read_string(bios_key, "SystemProductName"),
            memory_load_percent: mem_ok.then_some(mem_status.dwMemoryLoad),
            total_phys_bytes: if mem_ok { mem_status.ullTotalPhys } else { 0 },
            avail_phys_bytes: if mem_ok { mem_status.ullAvailPhys } else { 0 },
            total_pagefile_bytes: if mem_ok { mem_status.ullTotalPageFile } else { 0 },
            avail_pagefile_bytes: if mem_ok { mem_status.ullAvailPageFile } else { 0 },
            uptime_ms,
            ac_line_status: power_ok.then_some(u16::from(power_status.ACLineStatus)),
            battery_flag: power_ok.then_some(u16::from(power_status.BatteryFlag)),
            battery_life_percent: power_ok
                .then_some(power_status.BatteryLifePercent)
                .filter(|&p| p <= 100)
                .map(u16::from),
            battery_life_time_secs: power_ok
                .then_some(power_status.BatteryLifeTime)
                .filter(|&s| s != u32::MAX)
                .map(u64::from),
            smbios: query_smbios(),
            logical_drives,
            display_adapters: query_display_adapters(),
        };
        (ext, drive_read_only_flags)
    }
}
