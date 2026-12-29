//! Platform dispatch and normalization from native OS telemetry into [`crate::common`] models.

#![forbid(unsafe_code)]

use crate::common::{
    CpuInfo, DiskInfo, DisplayInfo, GpuInfo, HardwareSnapshot, MemoryInfo, NetworkInterfaceInfo,
    PeripheralsInfo, PlatformInfo, PowerInfo, SensorsInfo, SystemInfo,
};
use crate::ext::PlatformExt;

/// Returns target platform metadata and available subsystem names.
pub(crate) fn collect_platform() -> PlatformInfo {
    let os = if cfg!(target_family = "wasm") {
        "web"
    } else {
        std::env::consts::OS
    };
    let family = if cfg!(target_family = "wasm") {
        "wasm"
    } else {
        std::env::consts::FAMILY
    };
    let pointer_width = if cfg!(target_pointer_width = "64") { 64 } else { 32 };
    let endianness = if cfg!(target_endian = "big") {
        "big"
    } else {
        "little"
    };

    let subsystems: Vec<String> = if cfg!(target_os = "linux") {
        vec![
            "system",
            "cpu",
            "memory",
            "disks",
            "gpus",
            "displays",
            "network",
            "power",
            "sensors",
            "peripherals",
            "ext",
        ]
    } else if cfg!(target_os = "macos") {
        vec![
            "system", "cpu", "memory", "disks", "gpus", "displays", "network", "power", "ext",
        ]
    } else if cfg!(windows) {
        vec![
            "system", "cpu", "memory", "disks", "gpus", "displays", "power", "ext",
        ]
    } else if cfg!(any(target_os = "ios", target_os = "android")) {
        vec!["system", "cpu", "memory", "network", "ext"]
    } else {
        vec!["system", "cpu", "ext"]
    }
    .into_iter()
    .map(str::to_owned)
    .collect();

    PlatformInfo {
        os: os.to_owned(),
        family: family.to_owned(),
        arch: std::env::consts::ARCH.to_owned(),
        pointer_width,
        endianness: endianness.to_owned(),
        subsystems,
    }
}

/// Collects the active platform-specific extension payload.
pub(crate) fn collect_ext() -> PlatformExt {
    #[cfg(target_os = "linux")]
    {
        PlatformExt::Linux(crate::ext::linux::collect_live())
    }
    #[cfg(target_os = "macos")]
    {
        PlatformExt::Macos(crate::ext::macos::collect_live().unwrap_or_default())
    }
    #[cfg(windows)]
    {
        PlatformExt::Windows(crate::ext::windows::collect_live().unwrap_or_default())
    }
    #[cfg(target_os = "ios")]
    {
        PlatformExt::Ios(crate::ext::ios::collect_live().unwrap_or_default())
    }
    #[cfg(target_os = "android")]
    {
        PlatformExt::Android(crate::ext::android::collect_live().unwrap_or_default())
    }
    #[cfg(target_family = "wasm")]
    {
        PlatformExt::Web(crate::ext::web::collect_live().unwrap_or_default())
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "macos",
        windows,
        target_os = "ios",
        target_os = "android",
        target_family = "wasm"
    )))]
    {
        PlatformExt::Other(crate::ext::OtherExtInfo {
            os: std::env::consts::OS.to_owned(),
            arch: std::env::consts::ARCH.to_owned(),
            family: std::env::consts::FAMILY.to_owned(),
        })
    }
}

/// Collects normalized system information.
pub(crate) fn collect_system() -> SystemInfo {
    #[cfg(target_os = "linux")]
    {
        linux_impl::collect_system()
    }
    #[cfg(target_os = "macos")]
    {
        macos_impl::collect_system()
    }
    #[cfg(windows)]
    {
        windows_impl::collect_system()
    }
    #[cfg(target_os = "ios")]
    {
        ios_impl::collect_system()
    }
    #[cfg(target_os = "android")]
    {
        android_impl::collect_system()
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "macos",
        windows,
        target_os = "ios",
        target_os = "android"
    )))]
    {
        fallback_system()
    }
}

/// Collects normalized CPU information.
pub(crate) fn collect_cpu() -> CpuInfo {
    #[cfg(target_os = "linux")]
    {
        linux_impl::collect_cpu()
    }
    #[cfg(target_os = "macos")]
    {
        macos_impl::collect_cpu()
    }
    #[cfg(windows)]
    {
        windows_impl::collect_cpu()
    }
    #[cfg(target_os = "ios")]
    {
        ios_impl::collect_cpu()
    }
    #[cfg(target_os = "android")]
    {
        android_impl::collect_cpu()
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "macos",
        windows,
        target_os = "ios",
        target_os = "android"
    )))]
    {
        fallback_cpu()
    }
}

/// Collects normalized memory information.
pub(crate) fn collect_memory() -> MemoryInfo {
    #[cfg(target_os = "linux")]
    {
        linux_impl::collect_memory()
    }
    #[cfg(target_os = "macos")]
    {
        macos_impl::collect_memory()
    }
    #[cfg(windows)]
    {
        windows_impl::collect_memory()
    }
    #[cfg(target_os = "ios")]
    {
        ios_impl::collect_memory()
    }
    #[cfg(target_os = "android")]
    {
        android_impl::collect_memory()
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "macos",
        windows,
        target_os = "ios",
        target_os = "android"
    )))]
    {
        MemoryInfo::default()
    }
}

/// Collects normalized mounted disks and block storage volumes.
pub(crate) fn collect_disks() -> Vec<DiskInfo> {
    #[cfg(target_os = "linux")]
    {
        linux_impl::collect_disks()
    }
    #[cfg(target_os = "macos")]
    {
        macos_impl::collect_disks()
    }
    #[cfg(windows)]
    {
        windows_impl::collect_disks()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        Vec::new()
    }
}

/// Collects normalized GPU adapters.
pub(crate) fn collect_gpus() -> Vec<GpuInfo> {
    #[cfg(target_os = "linux")]
    {
        linux_impl::collect_gpus()
    }
    #[cfg(target_os = "macos")]
    {
        macos_impl::collect_gpus()
    }
    #[cfg(windows)]
    {
        windows_impl::collect_gpus()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        Vec::new()
    }
}

/// Collects normalized connected displays.
pub(crate) fn collect_displays() -> Vec<DisplayInfo> {
    #[cfg(target_os = "linux")]
    {
        linux_impl::collect_displays()
    }
    #[cfg(target_os = "macos")]
    {
        macos_impl::collect_displays()
    }
    #[cfg(windows)]
    {
        windows_impl::collect_displays()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        Vec::new()
    }
}

/// Collects normalized network interfaces.
pub(crate) fn collect_network() -> Vec<NetworkInterfaceInfo> {
    #[cfg(target_os = "linux")]
    {
        linux_impl::collect_network()
    }
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
    {
        unix_network_impl::collect_network()
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "macos",
        target_os = "ios",
        target_os = "android"
    )))]
    {
        Vec::new()
    }
}

/// Collects normalized power source and battery status.
pub(crate) fn collect_power() -> PowerInfo {
    #[cfg(target_os = "linux")]
    {
        linux_impl::collect_power()
    }
    #[cfg(target_os = "macos")]
    {
        macos_impl::collect_power()
    }
    #[cfg(windows)]
    {
        windows_impl::collect_power()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        PowerInfo::default()
    }
}

/// Collects normalized thermal, fan, and electrical sensors.
pub(crate) fn collect_sensors() -> SensorsInfo {
    #[cfg(target_os = "linux")]
    {
        linux_impl::collect_sensors()
    }
    #[cfg(not(target_os = "linux"))]
    {
        SensorsInfo::default()
    }
}

/// Collects normalized peripheral device summaries.
pub(crate) fn collect_peripherals() -> PeripheralsInfo {
    #[cfg(target_os = "linux")]
    {
        linux_impl::collect_peripherals()
    }
    #[cfg(not(target_os = "linux"))]
    {
        PeripheralsInfo::default()
    }
}

/// Collects a full combined hardware snapshot including active platform extension data.
pub(crate) fn collect_snapshot() -> HardwareSnapshot {
    #[cfg(target_os = "linux")]
    {
        linux_impl::collect_snapshot()
    }
    #[cfg(target_os = "macos")]
    {
        macos_impl::collect_snapshot()
    }
    #[cfg(windows)]
    {
        windows_impl::collect_snapshot()
    }
    #[cfg(target_os = "ios")]
    {
        ios_impl::collect_snapshot()
    }
    #[cfg(target_os = "android")]
    {
        android_impl::collect_snapshot()
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "macos",
        windows,
        target_os = "ios",
        target_os = "android"
    )))]
    {
        HardwareSnapshot {
            platform: collect_platform(),
            system: collect_system(),
            cpu: collect_cpu(),
            memory: collect_memory(),
            disks: collect_disks(),
            gpus: collect_gpus(),
            displays: collect_displays(),
            network: collect_network(),
            power: collect_power(),
            sensors: collect_sensors(),
            peripherals: collect_peripherals(),
            ext: collect_ext(),
        }
    }
}

#[allow(dead_code)]
fn fallback_system() -> SystemInfo {
    SystemInfo {
        os_name: if cfg!(target_family = "wasm") {
            "Web".to_owned()
        } else {
            std::env::consts::OS.to_owned()
        },
        arch: std::env::consts::ARCH.to_owned(),
        ..Default::default()
    }
}

#[allow(dead_code)]
fn fallback_cpu() -> CpuInfo {
    let logical = std::thread::available_parallelism()
        .map(|n| n.get() as u32)
        .unwrap_or(1);
    CpuInfo {
        logical_cores: logical,
        ..Default::default()
    }
}

#[allow(dead_code)]
fn classify_interface_kind(
    name: &str,
    is_loopback: bool,
    is_wifi: bool,
) -> crate::common::NetworkInterfaceKind {
    use crate::common::NetworkInterfaceKind;
    if is_loopback || name == "lo" || name == "lo0" {
        return NetworkInterfaceKind::Loopback;
    }
    if is_wifi || name.starts_with("wl") || name.starts_with("wlan") {
        return NetworkInterfaceKind::Wifi;
    }
    if name.starts_with("tun")
        || name.starts_with("tap")
        || name.starts_with("utun")
        || name.starts_with("wg")
        || name.starts_with("tailscale")
        || name.starts_with("ppp")
        || name.starts_with("ipsec")
    {
        return NetworkInterfaceKind::Vpn;
    }
    if name.starts_with("wwan") || name.starts_with("rmnet") || name.starts_with("pdp_ip") {
        return NetworkInterfaceKind::Cellular;
    }
    if name.starts_with("docker")
        || name.starts_with("br-")
        || name.starts_with("veth")
        || name.starts_with("virbr")
        || name.starts_with("vmnet")
        || name.starts_with("bridge")
        || name.starts_with("awdl")
        || name.starts_with("llw")
        || name.starts_with("anpi")
        || name.starts_with("dummy")
    {
        return NetworkInterfaceKind::Virtual;
    }
    if !cfg!(any(target_os = "macos", target_os = "ios"))
        && (name.starts_with("en") || name.starts_with("eth") || name.starts_with("em"))
    {
        return NetworkInterfaceKind::Ethernet;
    }
    if cfg!(any(target_os = "macos", target_os = "ios")) && name.starts_with("eth") {
        return NetworkInterfaceKind::Ethernet;
    }
    NetworkInterfaceKind::Other
}

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
mod unix_network_impl {
    use super::classify_interface_kind;
    use crate::common::NetworkInterfaceInfo;

    pub(super) fn collect_network() -> Vec<NetworkInterfaceInfo> {
        crate::unix_ffi::interface_addresses()
            .into_iter()
            .map(|(name, summary)| {
                let kind = classify_interface_kind(&name, summary.is_loopback, false);
                NetworkInterfaceInfo {
                    name,
                    kind,
                    mac: summary.mac,
                    ipv4: summary.ipv4,
                    ipv6: summary.ipv6,
                    mtu: summary.mtu,
                    speed_mbps: summary.speed_mbps,
                    is_up: summary.is_up,
                    is_running: summary.is_running,
                    rx_bytes: summary.rx_bytes,
                    tx_bytes: summary.tx_bytes,
                    rx_packets: summary.rx_packets,
                    tx_packets: summary.tx_packets,
                }
            })
            .collect()
    }
}

#[cfg(target_os = "linux")]
mod linux_impl {
    use std::collections::BTreeMap;
    use std::path::Path;
    use std::thread;
    use std::time::Duration;

    use super::{classify_interface_kind, collect_platform};
    use crate::common::{
        BatteryInfo, BatteryState, CpuInfo, DiskInfo, DiskKind, DisplayInfo, GpuInfo, HardwareSnapshot,
        MemoryInfo, NetworkInterfaceInfo, PciDeviceSummary, PeripheralDeviceInfo, PeripheralsInfo, PowerInfo,
        PowerSource, SensorsInfo, SystemInfo, ThermalSensorInfo, UsbDeviceSummary, pci_class_description,
        pci_vendor_name,
    };
    use crate::ext::PlatformExt;
    use crate::ext::linux::{
        LinuxBlockDevice, LinuxDmiInfo, LinuxDrmCard, LinuxEnvSnapshot, LinuxHwmonDevice, LinuxMeminfoExt,
        LinuxOsReleaseInfo, LinuxPciDevice, LinuxPowerSupply, LinuxRuntimeInfo, LinuxThermalZone,
        LinuxUsbDevice, collect_block_devices_at, collect_cpu_caches_at, collect_cpu_ext_at, collect_dmi_at,
        collect_drm_at, collect_hwmon_at, collect_live_with_meminfo_flag, collect_pci_at,
        collect_power_supplies_at, collect_runtime_at, collect_thermal_zones_at, collect_usb_at,
        parse_cpuinfo, parse_meminfo, parse_os_release, parse_proc_mounts_raw, parse_proc_stat,
        parse_proc_stat_by_cpu_id,
    };
    use crate::fs_util::{
        MAX_TELEMETRY_FILE_BYTES, read_bytes_bounded, read_dir_names, read_i64, read_text, read_trimmed,
        read_u32, read_u64,
    };
    use crate::smbios::parse_smbios_table;
    use crate::unix_ffi;

    const LOCAL_VIRTUAL_FS_TYPES: &[&str] = &["virtiofs", "9p"];

    const IGNORED_FS_TYPES: &[&str] = &[
        "autofs",
        "binfmt_misc",
        "bpf",
        "ceph",
        "cgroup",
        "cgroup2",
        "cifs",
        "configfs",
        "debugfs",
        "devpts",
        "devtmpfs",
        "efivarfs",
        "fuse.sshfs",
        "fusectl",
        "glusterfs",
        "hugetlbfs",
        "lustre",
        "mqueue",
        "nfs",
        "nfs4",
        "nsfs",
        "overlay",
        "proc",
        "pstore",
        "ramfs",
        "rpc_pipefs",
        "securityfs",
        "selinuxfs",
        "smb3",
        "squashfs",
        "sshfs",
        "sysfs",
        "tmpfs",
        "tracefs",
    ];

    pub(super) fn collect_snapshot() -> HardwareSnapshot {
        let (ext, has_mem_available) = collect_live_with_meminfo_flag();
        let root = Path::new("/");
        HardwareSnapshot {
            platform: collect_platform(),
            system: build_system(root, &ext.dmi, &ext.os_release, &ext.runtime),
            cpu: build_cpu(root, &ext.cpu, &ext.hwmon, &ext.thermal_zones),
            memory: build_memory(root, &ext.meminfo, has_mem_available),
            disks: build_disks(root, &ext.block_devices),
            gpus: build_gpus(&ext.drm_cards, &ext.pci_devices),
            displays: build_displays(&ext.drm_cards),
            network: collect_network(),
            power: build_power(&ext.power_supplies),
            sensors: build_sensors(root, &ext.hwmon, &ext.thermal_zones),
            peripherals: build_peripherals(root, &ext.pci_devices, &ext.usb_devices),
            ext: PlatformExt::Linux(ext),
        }
    }

    pub(super) fn collect_system() -> SystemInfo {
        let root = Path::new("/");
        let env = LinuxEnvSnapshot::from_process_env();
        let dmi = collect_dmi_at(&root.join("sys/class/dmi/id"));
        let os_release = read_text(&root.join("etc/os-release"))
            .or_else(|| read_text(&root.join("usr/lib/os-release")))
            .map(|raw| parse_os_release(&raw))
            .unwrap_or_default();
        let runtime = collect_runtime_at(root, &env);
        build_system(root, &dmi, &os_release, &runtime)
    }

    fn build_system(
        root: &Path,
        dmi: &LinuxDmiInfo,
        os_release: &LinuxOsReleaseInfo,
        runtime: &LinuxRuntimeInfo,
    ) -> SystemInfo {
        let uname = unix_ffi::uname();

        let hostname = read_trimmed(&root.join("proc/sys/kernel/hostname")).or_else(|| {
            uname
                .as_ref()
                .map(|u| u.nodename.clone())
                .filter(|s| !s.is_empty())
        });
        let kernel_version = read_trimmed(&root.join("proc/sys/kernel/osrelease")).or_else(|| {
            uname
                .as_ref()
                .map(|u| u.release.clone())
                .filter(|s| !s.is_empty())
        });
        let uptime_secs = read_text(&root.join("proc/uptime"))
            .and_then(|raw| raw.split_whitespace().next()?.parse::<f64>().ok())
            .filter(|v| v.is_finite() && *v >= 0.0)
            .map(|v| v as u64);
        let boot_timestamp_secs =
            read_text(&root.join("proc/stat")).and_then(|raw| parse_proc_stat(&raw).boot_time_secs);

        SystemInfo {
            hostname,
            os_name: os_release.name.clone().unwrap_or_else(|| "Linux".to_owned()),
            os_pretty_name: os_release.pretty_name.clone(),
            os_version: os_release
                .version
                .clone()
                .or_else(|| os_release.version_id.clone()),
            kernel_version,
            build_version: os_release.build_id.clone(),
            arch: std::env::consts::ARCH.to_owned(),
            uptime_secs,
            boot_timestamp_secs,
            chassis_type: dmi.chassis_type.clone(),
            vendor: dmi.sys_vendor.clone(),
            product_name: dmi.product_name.clone(),
            product_version: dmi.product_version.clone(),
            board_vendor: dmi.board_vendor.clone(),
            board_name: dmi.board_name.clone(),
            bios_vendor: dmi.bios_vendor.clone(),
            bios_version: dmi.bios_version.clone(),
            bios_date: dmi.bios_date.clone(),
            virtualization: runtime.container.clone(),
        }
    }

    pub(super) fn collect_cpu() -> CpuInfo {
        let root = Path::new("/");
        let cpu_ext = collect_cpu_ext_at(root);
        let hwmon = collect_hwmon_at(&root.join("sys/class/hwmon"));
        let thermal_zones = collect_thermal_zones_at(&root.join("sys/class/thermal"));
        build_cpu(root, &cpu_ext, &hwmon, &thermal_zones)
    }

    fn build_cpu(
        root: &Path,
        cpu_ext: &crate::ext::linux::LinuxCpuExtInfo,
        hwmon: &[LinuxHwmonDevice],
        zones: &[LinuxThermalZone],
    ) -> CpuInfo {
        let cpuinfo = read_text(&root.join("proc/cpuinfo"))
            .map(|raw| parse_cpuinfo(&raw))
            .unwrap_or_default();
        let (l1i, l1d, l2, l3_sysfs) = collect_cpu_caches_at(&root.join("sys/devices/system/cpu/cpu0/cache"));
        let has_sysfs_cache = l1i.is_some() || l1d.is_some() || l2.is_some() || l3_sysfs.is_some();
        let l3 = if has_sysfs_cache {
            l3_sysfs
        } else {
            cpuinfo.cache_size_bytes
        };

        let logical_cores = if cpuinfo.logical_cores > 0 {
            cpuinfo.logical_cores
        } else {
            thread::available_parallelism()
                .map(|n| n.get() as u32)
                .unwrap_or(1)
        };

        let cur_mhz_values: Vec<f64> = cpu_ext
            .cores
            .iter()
            .filter_map(|c| c.cur_khz.map(|khz| khz as f64 / 1000.0))
            .collect();
        let current_mhz = if !cur_mhz_values.is_empty() {
            Some(cur_mhz_values.iter().sum::<f64>() / cur_mhz_values.len() as f64)
        } else {
            cpuinfo.avg_mhz
        };

        let base_mhz = cpu_ext
            .cores
            .iter()
            .filter_map(|c| c.base_khz)
            .next()
            .map(|khz| khz as f64 / 1000.0);
        let max_mhz = cpu_ext
            .cores
            .iter()
            .filter_map(|c| c.max_khz)
            .max()
            .map(|khz| khz as f64 / 1000.0);

        let (load1, load5, load15) = parse_proc_loadavg(&root.join("proc/loadavg"))
            .or_else(unix_ffi::load_averages)
            .map(|(a, b, c)| (Some(a), Some(b), Some(c)))
            .unwrap_or((None, None, None));

        let (usage_percent, per_core_usage_percent) = sample_cpu_usage(&root.join("proc/stat"));
        let temperature_c = primary_cpu_temp(hwmon, zones);

        CpuInfo {
            vendor: cpuinfo.vendor,
            brand: cpuinfo.model_name.clone(),
            model_name: cpuinfo.model_name,
            physical_cores: cpuinfo.physical_cores,
            logical_cores,
            base_mhz,
            current_mhz,
            max_mhz,
            l1_instruction_cache_bytes: l1i,
            l1_data_cache_bytes: l1d,
            l2_cache_bytes: l2,
            l3_cache_bytes: l3,
            features: cpuinfo.features,
            load_average_1m: load1,
            load_average_5m: load5,
            load_average_15m: load15,
            usage_percent,
            per_core_usage_percent,
            temperature_c,
        }
    }

    fn parse_proc_loadavg(path: &Path) -> Option<(f64, f64, f64)> {
        let raw = read_text(path)?;
        let mut parts = raw.split_whitespace();
        let a = parts.next()?.parse::<f64>().ok()?;
        let b = parts.next()?.parse::<f64>().ok()?;
        let c = parts.next()?.parse::<f64>().ok()?;
        Some((a, b, c))
    }

    fn sample_cpu_usage(proc_stat: &Path) -> (Option<f64>, Vec<f64>) {
        let Some(first_raw) = read_text(proc_stat) else {
            return (None, Vec::new());
        };
        let (first_total, first_by_id) = parse_proc_stat_by_cpu_id(&first_raw);
        thread::sleep(Duration::from_millis(50));
        let Some(second_raw) = read_text(proc_stat) else {
            return (None, Vec::new());
        };
        let (second_total, second_by_id) = parse_proc_stat_by_cpu_id(&second_raw);

        let pct = |a: (u64, u64), b: (u64, u64)| -> Option<f64> {
            let d_busy = b.0.saturating_sub(a.0);
            let d_total = b.1.saturating_sub(a.1);
            if d_total == 0 {
                return Some(0.0);
            }
            Some(((d_busy as f64 / d_total as f64) * 100.0).clamp(0.0, 100.0))
        };

        let overall = first_total.zip(second_total).and_then(|(a, b)| pct(a, b));
        let per_core = first_by_id
            .iter()
            .filter_map(|(cpu_id, &a)| second_by_id.get(cpu_id).and_then(|&b| pct(a, b)))
            .collect();
        (overall, per_core)
    }

    fn primary_cpu_temp(hwmon: &[LinuxHwmonDevice], zones: &[LinuxThermalZone]) -> Option<f64> {
        for dev in hwmon {
            for temp in &dev.temps {
                if temp.category.as_deref() == Some("cpu") {
                    return Some(temp.current_c);
                }
            }
        }
        zones
            .iter()
            .find(|z| {
                let lower = z.zone_type.to_ascii_lowercase();
                lower.contains("cpu") || lower.contains("pkg_temp") || lower.contains("tctl")
            })
            .map(|z| z.temp_c)
    }

    pub(super) fn collect_memory() -> MemoryInfo {
        let root = Path::new("/");
        let raw_meminfo = read_text(&root.join("proc/meminfo"));
        let has_mem_available = raw_meminfo
            .as_deref()
            .is_some_and(|raw| raw.lines().any(|l| l.trim_start().starts_with("MemAvailable:")));
        let meminfo = raw_meminfo.as_deref().map(parse_meminfo).unwrap_or_default();
        build_memory(root, &meminfo, has_mem_available)
    }

    fn build_memory(root: &Path, meminfo: &LinuxMeminfoExt, has_mem_available: bool) -> MemoryInfo {
        let total_bytes = meminfo.mem_total_kb.saturating_mul(1024);
        let free_bytes = meminfo.mem_free_kb.saturating_mul(1024);
        let available_bytes = if has_mem_available {
            meminfo.mem_available_kb.saturating_mul(1024)
        } else {
            meminfo
                .mem_free_kb
                .saturating_add(meminfo.buffers_kb)
                .saturating_add(meminfo.cached_kb)
                .saturating_mul(1024)
        };
        let used_bytes = total_bytes.saturating_sub(available_bytes);

        let swap_total_bytes = meminfo.swap_total_kb.saturating_mul(1024);
        let swap_free_bytes = meminfo.swap_free_kb.saturating_mul(1024);
        let swap_used_bytes = swap_total_bytes.saturating_sub(swap_free_bytes);

        let modules = read_bytes_bounded(&root.join("sys/firmware/dmi/tables/DMI"), MAX_TELEMETRY_FILE_BYTES)
            .map(|raw| parse_smbios_table(&raw).memory_devices)
            .unwrap_or_default();

        MemoryInfo {
            total_bytes,
            available_bytes,
            used_bytes,
            free_bytes,
            swap_total_bytes,
            swap_used_bytes,
            swap_free_bytes,
            page_size_bytes: unix_ffi::page_size_bytes(),
            modules,
        }
    }

    pub(super) fn collect_disks() -> Vec<DiskInfo> {
        let root = Path::new("/");
        let block_devs = collect_block_devices_at(&root.join("sys/block"));
        build_disks(root, &block_devs)
    }

    fn build_disks(root: &Path, block_devs: &[LinuxBlockDevice]) -> Vec<DiskInfo> {
        let block_map: BTreeMap<&str, &LinuxBlockDevice> =
            block_devs.iter().map(|b| (b.name.as_str(), b)).collect();

        let Some(mounts_raw) = read_bytes_bounded(&root.join("proc/mounts"), MAX_TELEMETRY_FILE_BYTES) else {
            return Vec::new();
        };

        // Keep the last (top-most visible) mount entries before filtering ignored filesystem types
        // so an over-mount hides both an exact-path mount and any shadowed earlier child mounts.
        let mut visible_mounts: BTreeMap<Vec<u8>, (Vec<u8>, String, String)> = BTreeMap::new();
        let mut mount_order: Vec<Vec<u8>> = Vec::new();
        for (source_bytes, target_bytes, fs_type, options) in parse_proc_mounts_raw(&mounts_raw) {
            visible_mounts.retain(|existing, _| !mount_is_shadowed_by(existing, &target_bytes));
            mount_order.retain(|existing| !mount_is_shadowed_by(existing, &target_bytes));
            mount_order.push(target_bytes.clone());
            visible_mounts.insert(target_bytes, (source_bytes, fs_type, options));
        }

        let mut disks = Vec::new();
        for target_bytes in mount_order {
            let Some((source_bytes, fs_type, options)) = visible_mounts.remove(&target_bytes) else {
                continue;
            };
            if IGNORED_FS_TYPES.contains(&fs_type.as_str()) {
                continue;
            }
            if fs_type == "9p" && !options.split(',').any(|opt| opt == "trans=virtio") {
                continue;
            }
            let source = String::from_utf8_lossy(&source_bytes).into_owned();
            let is_local_virtual_fs = LOCAL_VIRTUAL_FS_TYPES.contains(&fs_type.as_str());
            if !source.starts_with('/') && !fs_type.starts_with("zfs") && !is_local_virtual_fs {
                continue;
            }
            let Some(stat) = unix_ffi::statvfs_bytes(&target_bytes) else {
                continue;
            };
            if stat.total_bytes == 0 {
                continue;
            }

            let target = String::from_utf8_lossy(&target_bytes).into_owned();
            let base_name = resolve_block_parent(&source, &block_map);
            let block_meta = base_name.as_deref().and_then(|n| block_map.get(n).copied());

            let kind = if is_local_virtual_fs {
                DiskKind::Virtual
            } else {
                classify_linux_disk_kind(&source, block_meta)
            };
            let removable = block_meta.is_some_and(|b| b.removable);
            let read_only = stat.read_only
                || options.split(',').any(|opt| opt == "ro")
                || block_meta.is_some_and(|b| b.read_only);

            let display_name = source
                .rsplit('/')
                .next()
                .filter(|s| !s.is_empty())
                .unwrap_or(&target)
                .to_owned();

            disks.push(DiskInfo {
                name: display_name,
                device_path: Some(source),
                mount_point: Some(target),
                fs_type: Some(fs_type),
                total_bytes: stat.total_bytes,
                available_bytes: stat.available_bytes,
                used_bytes: stat.used_bytes,
                removable,
                kind,
                read_only,
                model: block_meta.and_then(|b| b.model.clone()),
                serial: block_meta.and_then(|b| b.serial.clone()),
            });
        }

        disks
    }

    fn mount_is_shadowed_by(existing: &[u8], covering: &[u8]) -> bool {
        if existing == covering {
            return true;
        }
        if covering == b"/" {
            return existing.starts_with(b"/");
        }
        existing.starts_with(covering) && existing.get(covering.len()) == Some(&b'/')
    }

    fn resolve_block_parent(source: &str, block_map: &BTreeMap<&str, &LinuxBlockDevice>) -> Option<String> {
        let dev_name = source.strip_prefix("/dev/")?;
        if block_map.contains_key(dev_name) {
            return Some(dev_name.to_owned());
        }
        // Match partition names like `nvme0n1p2` -> `nvme0n1`, `mmcblk0p1` -> `mmcblk0`, `sda1` -> `sda`,
        // rejecting false prefix collisions such as `nvme0n10p1` vs `nvme0n1` or `sdaa1` vs `sda`.
        let mut best: Option<&str> = None;
        for &candidate in block_map.keys() {
            let Some(suffix) = dev_name.strip_prefix(candidate) else {
                continue;
            };
            let ends_with_digit = candidate.as_bytes().last().is_some_and(u8::is_ascii_digit);
            let valid_partition_suffix = if ends_with_digit {
                suffix
                    .strip_prefix('p')
                    .is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()))
            } else {
                !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit())
            };
            if valid_partition_suffix && best.is_none_or(|prev| candidate.len() > prev.len()) {
                best = Some(candidate);
            }
        }
        best.map(str::to_owned)
    }

    fn classify_linux_disk_kind(source: &str, block_meta: Option<&LinuxBlockDevice>) -> DiskKind {
        let dev_name = source.rsplit('/').next().unwrap_or(source);
        if dev_name.starts_with("nvme") {
            return DiskKind::Nvme;
        }
        if dev_name.starts_with("loop")
            || dev_name.starts_with("zram")
            || dev_name.starts_with("ram")
            || dev_name.starts_with("dm-")
        {
            return DiskKind::Virtual;
        }
        match block_meta.and_then(|b| b.rotational) {
            Some(true) => DiskKind::Hdd,
            Some(false) => DiskKind::Ssd,
            None => DiskKind::Unknown,
        }
    }

    pub(super) fn collect_gpus() -> Vec<GpuInfo> {
        let root = Path::new("/");
        let cards = collect_drm_at(&root.join("sys/class/drm"));
        let pci = collect_pci_at(&root.join("sys/bus/pci/devices"));
        build_gpus(&cards, &pci)
    }

    fn build_gpus(cards: &[LinuxDrmCard], pci_devices: &[LinuxPciDevice]) -> Vec<GpuInfo> {
        let mut gpus = Vec::new();
        let mut seen_slots = std::collections::BTreeSet::new();

        for card in cards {
            let vendor = card.vendor_id.and_then(pci_vendor_name).map(str::to_owned);
            let name = match (&vendor, &card.driver) {
                (Some(v), Some(d)) => format!("{v} ({d})"),
                (Some(v), None) => format!("{v} {}", card.card),
                (None, Some(d)) => format!("{} ({d})", card.card),
                (None, None) => card.card.clone(),
            };
            if let Some(slot) = &card.pci_slot {
                seen_slots.insert(slot.clone());
            }
            gpus.push(GpuInfo {
                name,
                vendor,
                vendor_id: card.vendor_id,
                device_id: card.device_id,
                driver: card.driver.clone(),
                vram_bytes: card.vram_total_bytes,
                bus_slot: card.pci_slot.clone(),
            });
        }

        // Supplement with PCI display controllers (base class 0x03) not represented by DRM cards.
        for pci in pci_devices {
            if ((pci.class_code >> 16) & 0xFF) != 0x03 || seen_slots.contains(&pci.address) {
                continue;
            }
            let vendor = pci_vendor_name(pci.vendor_id).map(str::to_owned);
            let name = match (&vendor, &pci.driver) {
                (Some(v), Some(d)) => format!("{v} ({d})"),
                (Some(v), None) => format!("{v} GPU {:04x}:{:04x}", pci.vendor_id, pci.device_id),
                (None, Some(d)) => format!("PCI Display ({d})"),
                (None, None) => format!("PCI Display {:04x}:{:04x}", pci.vendor_id, pci.device_id),
            };
            gpus.push(GpuInfo {
                name,
                vendor,
                vendor_id: Some(pci.vendor_id),
                device_id: Some(pci.device_id),
                driver: pci.driver.clone(),
                vram_bytes: None,
                bus_slot: Some(pci.address.clone()),
            });
        }

        gpus
    }

    pub(super) fn collect_displays() -> Vec<DisplayInfo> {
        let cards = collect_drm_at(Path::new("/sys/class/drm"));
        build_displays(&cards)
    }

    fn build_displays(cards: &[LinuxDrmCard]) -> Vec<DisplayInfo> {
        let mut displays = Vec::new();
        for card in cards {
            for conn in &card.connectors {
                if !conn.status.eq_ignore_ascii_case("connected") {
                    continue;
                }
                let (width_px, height_px) = conn
                    .modes
                    .first()
                    .and_then(|m| parse_drm_mode(m))
                    .map(|(w, h)| (Some(w), Some(h)))
                    .unwrap_or((None, None));
                let primary = displays.is_empty();
                displays.push(DisplayInfo {
                    name: conn.name.clone(),
                    width_px,
                    height_px,
                    scale_factor: None,
                    dpi: None,
                    refresh_rate_hz: None,
                    primary,
                    bit_depth: None,
                });
            }
        }
        displays
    }

    fn parse_drm_mode(mode: &str) -> Option<(u32, u32)> {
        let (w_str, rest) = mode.split_once('x')?;
        let h_str: String = rest.chars().take_while(char::is_ascii_digit).collect();
        Some((w_str.parse().ok()?, h_str.parse().ok()?))
    }

    pub(super) fn collect_network() -> Vec<NetworkInterfaceInfo> {
        let net_dir = Path::new("/sys/class/net");
        let addrs = unix_ffi::interface_addresses();
        let mut interfaces = Vec::new();

        for name in read_dir_names(net_dir) {
            let dir = net_dir.join(&name);
            let is_wifi = dir.join("wireless").exists() || dir.join("phy80211").exists();
            let addr_info = addrs.get(&name);
            let is_loopback = addr_info.is_some_and(|a| a.is_loopback) || name == "lo";
            let kind = classify_interface_kind(&name, is_loopback, is_wifi);

            let mac = read_trimmed(&dir.join("address"))
                .filter(|m| m != "00:00:00:00:00:00")
                .map(|m| m.to_ascii_lowercase());
            let mtu = read_u32(&dir.join("mtu"));
            let speed_mbps = read_trimmed(&dir.join("speed"))
                .and_then(|s| s.parse::<i64>().ok())
                .filter(|&v| v > 0)
                .map(|v| v as u64);

            let operstate = read_trimmed(&dir.join("operstate")).unwrap_or_default();
            // Trust `IFF_UP` from `getifaddrs` when present; do not let `operstate == "unknown"` override DOWN.
            let is_up = match addr_info {
                Some(a) => a.is_up,
                None => operstate == "up",
            };
            let is_running = match addr_info {
                Some(a) => a.is_running,
                None => operstate == "up",
            };

            let stats = dir.join("statistics");
            interfaces.push(NetworkInterfaceInfo {
                name,
                kind,
                mac,
                ipv4: addr_info.map(|a| a.ipv4.clone()).unwrap_or_default(),
                ipv6: addr_info.map(|a| a.ipv6.clone()).unwrap_or_default(),
                mtu,
                speed_mbps,
                is_up,
                is_running,
                rx_bytes: read_u64(&stats.join("rx_bytes")).unwrap_or(0),
                tx_bytes: read_u64(&stats.join("tx_bytes")).unwrap_or(0),
                rx_packets: read_u64(&stats.join("rx_packets")).unwrap_or(0),
                tx_packets: read_u64(&stats.join("tx_packets")).unwrap_or(0),
            });
        }

        interfaces
    }

    pub(super) fn collect_power() -> PowerInfo {
        let supplies = collect_power_supplies_at(Path::new("/sys/class/power_supply"));
        build_power(&supplies)
    }

    fn build_power(supplies: &[LinuxPowerSupply]) -> PowerInfo {
        let mut on_ac_power: Option<bool> = None;
        let mut has_ups = false;
        let mut batteries = Vec::new();

        for supply in supplies {
            match supply.supply_type.as_deref() {
                Some(t) if t == "Mains" || t == "USB" || t.starts_with("USB_") => {
                    if let Some(online) = supply.online {
                        on_ac_power = Some(on_ac_power.unwrap_or(false) || online);
                    }
                },
                Some("UPS") => {
                    has_ups = true;
                },
                Some("Battery") => {
                    if supply.present == Some(false) {
                        continue;
                    }
                    let state = match supply.status.as_deref() {
                        Some("Charging") => BatteryState::Charging,
                        Some("Discharging") => BatteryState::Discharging,
                        Some("Full") => BatteryState::Full,
                        Some("Not charging") => BatteryState::NotCharging,
                        Some("Empty") => BatteryState::Empty,
                        _ => BatteryState::Unknown,
                    };
                    let voltage_mv = supply.voltage_now_uv.map(|uv| uv as f64 / 1000.0);
                    let power_mw = supply.power_now_uw.map(|uw| uw as f64 / 1000.0).or_else(|| {
                        let v_v = supply.voltage_now_uv? as f64 / 1_000_000.0;
                        let c_ma = supply.current_now_ua?.unsigned_abs() as f64 / 1000.0;
                        Some(v_v * c_ma)
                    });

                    let energy_now_mwh = supply.energy_now_uwh.map(|u| u as f64 / 1000.0).or_else(|| {
                        let v_v = supply.voltage_now_uv? as f64 / 1_000_000.0;
                        Some((supply.charge_now_uah? as f64 / 1000.0) * v_v)
                    });
                    let energy_full_mwh = supply.energy_full_uwh.map(|u| u as f64 / 1000.0).or_else(|| {
                        let v_v = supply.voltage_now_uv? as f64 / 1_000_000.0;
                        Some((supply.charge_full_uah? as f64 / 1000.0) * v_v)
                    });
                    let energy_design_mwh =
                        supply
                            .energy_full_design_uwh
                            .map(|u| u as f64 / 1000.0)
                            .or_else(|| {
                                let v_v = supply.voltage_now_uv? as f64 / 1_000_000.0;
                                Some((supply.charge_full_design_uah? as f64 / 1000.0) * v_v)
                            });

                    let health_percent = energy_full_mwh
                        .zip(energy_design_mwh)
                        .filter(|&(_, design)| design > 0.0)
                        .map(|(full, design)| (full / design * 100.0).clamp(0.0, 100.0));

                    let percentage = supply.capacity_percent.map(f64::from).or_else(|| {
                        energy_now_mwh
                            .zip(energy_full_mwh)
                            .filter(|&(_, full)| full > 0.0)
                            .map(|(now, full)| (now / full * 100.0).clamp(0.0, 100.0))
                    });

                    let (time_to_empty_secs, time_to_full_secs) =
                        match (state, power_mw, energy_now_mwh, energy_full_mwh) {
                            (BatteryState::Discharging, Some(p), Some(now), _) if p > 0.0 => {
                                let secs = (now / p) * 3600.0;
                                (
                                    (secs.is_finite() && (0.0..=365.0 * 86400.0).contains(&secs))
                                        .then_some(secs as u64),
                                    None,
                                )
                            },
                            (BatteryState::Charging, Some(p), Some(now), Some(full))
                                if p > 0.0 && full >= now =>
                            {
                                let secs = ((full - now) / p) * 3600.0;
                                (
                                    None,
                                    (secs.is_finite() && (0.0..=365.0 * 86400.0).contains(&secs))
                                        .then_some(secs as u64),
                                )
                            },
                            _ => (None, None),
                        };

                    batteries.push(BatteryInfo {
                        name: supply.name.clone(),
                        state,
                        percentage,
                        voltage_mv,
                        power_mw,
                        energy_now_mwh,
                        energy_full_mwh,
                        energy_design_mwh,
                        health_percent,
                        cycle_count: supply.cycle_count,
                        temperature_c: supply.temp_tenth_c.map(|t| t as f64 / 10.0),
                        time_to_empty_secs,
                        time_to_full_secs,
                        manufacturer: supply.manufacturer.clone(),
                        model: supply.model_name.clone(),
                    });
                },
                _ => {},
            }
        }

        let source = if has_ups {
            PowerSource::Ups
        } else if on_ac_power == Some(true) {
            PowerSource::Ac
        } else if batteries.iter().any(|b| b.state == BatteryState::Discharging) || on_ac_power == Some(false)
        {
            PowerSource::Battery
        } else if batteries.is_empty() {
            PowerSource::Ac
        } else {
            PowerSource::Unknown
        };

        PowerInfo {
            source,
            on_ac_power,
            batteries,
        }
    }

    pub(super) fn collect_sensors() -> SensorsInfo {
        let root = Path::new("/");
        let hwmon = collect_hwmon_at(&root.join("sys/class/hwmon"));
        let zones = collect_thermal_zones_at(&root.join("sys/class/thermal"));
        build_sensors(root, &hwmon, &zones)
    }

    fn thermal_zone_thresholds(zone_dir: &Path) -> (Option<f64>, Option<f64>) {
        let mut max_c: Option<f64> = None;
        let mut critical_c: Option<f64> = None;
        for file in read_dir_names(zone_dir) {
            let Some(idx) = file
                .strip_prefix("trip_point_")
                .and_then(|s| s.strip_suffix("_temp"))
            else {
                continue;
            };
            let Some(tp_mc) = read_i64(&zone_dir.join(&file)) else {
                continue;
            };
            let temp_c = tp_mc as f64 / 1000.0;
            let tp_type = read_trimmed(&zone_dir.join(format!("trip_point_{idx}_type")))
                .unwrap_or_default()
                .to_ascii_lowercase();
            match tp_type.as_str() {
                "critical" => {
                    critical_c = Some(critical_c.map_or(temp_c, |prev| prev.min(temp_c)));
                },
                "hot" | "passive" => {
                    max_c = Some(max_c.map_or(temp_c, |prev| prev.max(temp_c)));
                },
                _ => {},
            }
        }
        (max_c, critical_c)
    }

    fn build_sensors(root: &Path, hwmon: &[LinuxHwmonDevice], zones: &[LinuxThermalZone]) -> SensorsInfo {
        let mut thermals = Vec::new();
        let mut fans = Vec::new();
        let mut electrical = Vec::new();

        for dev in hwmon {
            thermals.extend(dev.temps.iter().cloned());
            fans.extend(dev.fans.iter().cloned());
            electrical.extend(dev.electrical.iter().cloned());
        }

        let thermal_dir = root.join("sys/class/thermal");
        for zone in zones {
            let (max_c, critical_c) = thermal_zone_thresholds(&thermal_dir.join(&zone.zone));
            thermals.push(ThermalSensorInfo {
                label: format!("{} ({})", zone.zone_type, zone.zone),
                category: Some("thermal_zone".to_owned()),
                current_c: zone.temp_c,
                max_c,
                critical_c,
            });
        }

        SensorsInfo {
            thermals,
            fans,
            electrical,
        }
    }

    pub(super) fn collect_peripherals() -> PeripheralsInfo {
        let root = Path::new("/");
        let pci_devices = collect_pci_at(&root.join("sys/bus/pci/devices"));
        let usb_devices = collect_usb_at(&root.join("sys/bus/usb/devices"));
        build_peripherals(root, &pci_devices, &usb_devices)
    }

    fn build_peripherals(
        root: &Path,
        pci_devices: &[LinuxPciDevice],
        usb_devices: &[LinuxUsbDevice],
    ) -> PeripheralsInfo {
        let pci = pci_devices
            .iter()
            .map(|dev| PciDeviceSummary {
                address: dev.address.clone(),
                vendor_id: dev.vendor_id,
                device_id: dev.device_id,
                class_code: dev.class_code,
                driver: dev.driver.clone(),
                description: Some(pci_class_description(dev.class_code).to_owned()),
            })
            .collect();

        let usb = usb_devices
            .iter()
            .map(|dev| UsbDeviceSummary {
                bus: dev.bus_num,
                device: dev.dev_num,
                vendor_id: dev.vendor_id,
                product_id: dev.product_id,
                manufacturer: dev.manufacturer.clone(),
                product: dev.product.clone(),
                speed: dev.speed_mbps.clone(),
                device_class: dev.device_class,
            })
            .collect();

        let input_dir = root.join("sys/class/input");
        let input = read_dir_names(&input_dir)
            .into_iter()
            .filter(|name| name.starts_with("input"))
            .filter_map(|entry| {
                let dir = input_dir.join(&entry);
                let name = read_trimmed(&dir.join("name"))?;
                Some(PeripheralDeviceInfo {
                    name,
                    category: "input".to_owned(),
                    bus: Some("input".to_owned()),
                    path: Some(format!("/sys/class/input/{entry}")),
                })
            })
            .collect();

        let sound_dir = root.join("sys/class/sound");
        let audio = read_dir_names(&sound_dir)
            .into_iter()
            .filter(|name| name.starts_with("card") && !name.contains('-'))
            .map(|entry| {
                let dir = sound_dir.join(&entry);
                let name = read_trimmed(&dir.join("id")).unwrap_or_else(|| entry.clone());
                PeripheralDeviceInfo {
                    name,
                    category: "audio".to_owned(),
                    bus: Some("alsa".to_owned()),
                    path: Some(format!("/sys/class/sound/{entry}")),
                }
            })
            .collect();

        let bt_dir = root.join("sys/class/bluetooth");
        let bluetooth = read_dir_names(&bt_dir)
            .into_iter()
            .filter(|name| name.starts_with("hci"))
            .map(|entry| {
                let dir = bt_dir.join(&entry);
                let name = read_trimmed(&dir.join("name")).unwrap_or_else(|| entry.clone());
                PeripheralDeviceInfo {
                    name,
                    category: "bluetooth".to_owned(),
                    bus: Some("bluetooth".to_owned()),
                    path: Some(format!("/sys/class/bluetooth/{entry}")),
                }
            })
            .collect();

        let v4l_dir = root.join("sys/class/video4linux");
        let cameras = read_dir_names(&v4l_dir)
            .into_iter()
            .filter(|name| name.starts_with("video"))
            .map(|entry| {
                let dir = v4l_dir.join(&entry);
                let name = read_trimmed(&dir.join("name")).unwrap_or_else(|| entry.clone());
                PeripheralDeviceInfo {
                    name,
                    category: "camera".to_owned(),
                    bus: Some("v4l2".to_owned()),
                    path: Some(format!("/dev/{entry}")),
                }
            })
            .collect();

        PeripheralsInfo {
            pci,
            usb,
            input,
            audio,
            bluetooth,
            cameras,
        }
    }
}

#[cfg(target_os = "macos")]
mod macos_impl {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::{collect_network, collect_peripherals, collect_platform, collect_sensors};
    use crate::common::{
        BatteryInfo, BatteryState, CpuInfo, DiskInfo, DiskKind, DisplayInfo, GpuInfo, HardwareSnapshot,
        MemoryInfo, PowerInfo, PowerSource, SystemInfo,
    };
    use crate::ext::PlatformExt;
    use crate::ext::macos::{self, MacosExtInfo};
    use crate::unix_ffi;

    pub(super) fn collect_snapshot() -> HardwareSnapshot {
        let ext = macos::collect_live().unwrap_or_default();
        HardwareSnapshot {
            platform: collect_platform(),
            system: build_system(&ext),
            cpu: build_cpu(&ext),
            memory: build_memory(&ext),
            disks: collect_disks(),
            gpus: build_gpus(&ext),
            displays: build_displays(&ext),
            network: collect_network(),
            power: build_power(&ext),
            sensors: collect_sensors(),
            peripherals: collect_peripherals(),
            ext: PlatformExt::Macos(ext),
        }
    }

    pub(super) fn collect_system() -> SystemInfo {
        let ext = macos::collect_live().unwrap_or_default();
        build_system(&ext)
    }

    fn build_system(ext: &MacosExtInfo) -> SystemInfo {
        let uname = unix_ffi::uname();
        let now_secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .ok();
        let uptime_secs = now_secs
            .zip(ext.boot_timestamp_secs)
            .map(|(now, boot)| now.saturating_sub(boot));

        let os_pretty_name = ext.os_product_version.as_ref().map(|v| format!("macOS {v}"));
        let virtualization = if ext.rosetta_translated == Some(true) {
            Some("rosetta2".to_owned())
        } else {
            None
        };

        SystemInfo {
            hostname: uname
                .as_ref()
                .map(|u| u.nodename.clone())
                .filter(|s| !s.is_empty()),
            os_name: "macOS".to_owned(),
            os_pretty_name,
            os_version: ext.os_product_version.clone(),
            kernel_version: ext.kernel_release.clone().or_else(|| {
                uname
                    .as_ref()
                    .map(|u| u.release.clone())
                    .filter(|s| !s.is_empty())
            }),
            build_version: ext.os_build_version.clone(),
            arch: std::env::consts::ARCH.to_owned(),
            uptime_secs,
            boot_timestamp_secs: ext.boot_timestamp_secs,
            chassis_type: None,
            vendor: Some("Apple Inc.".to_owned()),
            product_name: ext.hw_model.clone(),
            product_version: None,
            board_vendor: Some("Apple Inc.".to_owned()),
            board_name: None,
            bios_vendor: Some("Apple Inc.".to_owned()),
            bios_version: None,
            bios_date: None,
            virtualization,
        }
    }

    pub(super) fn collect_cpu() -> CpuInfo {
        let ext = macos::collect_live().unwrap_or_default();
        build_cpu(&ext)
    }

    fn build_cpu(ext: &MacosExtInfo) -> CpuInfo {
        let logical_cores = ext.logical_cpu.unwrap_or_else(|| {
            std::thread::available_parallelism()
                .map(|n| n.get() as u32)
                .unwrap_or(1)
        });
        let (load1, load5, load15) = unix_ffi::load_averages()
            .map(|(a, b, c)| (Some(a), Some(b), Some(c)))
            .unwrap_or((None, None, None));

        CpuInfo {
            vendor: if ext.is_apple_silicon {
                Some("Apple".to_owned())
            } else {
                Some("Intel".to_owned())
            },
            brand: ext.cpu_brand.clone(),
            model_name: ext.cpu_brand.clone(),
            physical_cores: ext.physical_cpu,
            logical_cores,
            base_mhz: None,
            current_mhz: None,
            max_mhz: None,
            l1_instruction_cache_bytes: ext.l1i_cache_bytes,
            l1_data_cache_bytes: ext.l1d_cache_bytes,
            l2_cache_bytes: ext.l2_cache_bytes,
            l3_cache_bytes: ext.l3_cache_bytes,
            features: Vec::new(),
            load_average_1m: load1,
            load_average_5m: load5,
            load_average_15m: load15,
            usage_percent: None,
            per_core_usage_percent: Vec::new(),
            temperature_c: None,
        }
    }

    pub(super) fn collect_memory() -> MemoryInfo {
        let ext = macos::collect_live().unwrap_or_default();
        build_memory(&ext)
    }

    fn build_memory(ext: &MacosExtInfo) -> MemoryInfo {
        let total = ext.memsize_bytes.unwrap_or(0);
        let vm = unix_ffi::darwin_vm_memory_stats(total).unwrap_or_default();
        MemoryInfo {
            total_bytes: total,
            available_bytes: vm.available_bytes,
            used_bytes: vm.used_bytes,
            free_bytes: vm.free_bytes,
            swap_total_bytes: vm.swap_total_bytes,
            swap_used_bytes: vm.swap_used_bytes,
            swap_free_bytes: vm.swap_free_bytes,
            page_size_bytes: unix_ffi::page_size_bytes(),
            modules: Vec::new(),
        }
    }

    pub(super) fn collect_disks() -> Vec<DiskInfo> {
        let mut disks = Vec::new();
        if let Some(root_stat) = unix_ffi::statvfs("/") {
            disks.push(DiskInfo {
                name: "/".to_owned(),
                device_path: None,
                mount_point: Some("/".to_owned()),
                fs_type: None,
                total_bytes: root_stat.total_bytes,
                available_bytes: root_stat.available_bytes,
                used_bytes: root_stat.used_bytes,
                removable: false,
                kind: DiskKind::Unknown,
                read_only: root_stat.read_only,
                model: None,
                serial: None,
            });
        }
        disks
    }

    pub(super) fn collect_gpus() -> Vec<GpuInfo> {
        let ext = macos::collect_live().unwrap_or_default();
        build_gpus(&ext)
    }

    fn build_gpus(ext: &MacosExtInfo) -> Vec<GpuInfo> {
        ext.gpus
            .iter()
            .map(|g| GpuInfo {
                name: g.name.clone(),
                vendor: g.vendor.clone(),
                vendor_id: None,
                device_id: None,
                driver: g.metal_support.clone(),
                vram_bytes: g.vram_bytes,
                bus_slot: None,
            })
            .collect()
    }

    pub(super) fn collect_displays() -> Vec<DisplayInfo> {
        let ext = macos::collect_live().unwrap_or_default();
        build_displays(&ext)
    }

    fn build_displays(ext: &MacosExtInfo) -> Vec<DisplayInfo> {
        ext.displays
            .iter()
            .map(|d| DisplayInfo {
                name: d.name.clone(),
                width_px: d.width_px,
                height_px: d.height_px,
                scale_factor: d.scale_factor,
                dpi: None,
                refresh_rate_hz: d.refresh_rate_hz,
                primary: d.main_display,
                bit_depth: None,
            })
            .collect()
    }

    pub(super) fn collect_power() -> PowerInfo {
        let ext = macos::collect_live().unwrap_or_default();
        build_power(&ext)
    }

    fn build_power(ext: &MacosExtInfo) -> PowerInfo {
        let on_ac_power = ext.power_source.as_deref().map(|s| s.contains("AC"));
        let source = match on_ac_power {
            Some(true) => PowerSource::Ac,
            Some(false) => PowerSource::Battery,
            None => PowerSource::Unknown,
        };
        let mut batteries = Vec::new();
        if ext.battery_percent.is_some() || ext.battery_state.is_some() {
            let state = match ext.battery_state.as_deref() {
                Some(s) if s.contains("discharging") => BatteryState::Discharging,
                Some(s) if s.contains("not charging") || s.contains("ac attached") => {
                    BatteryState::NotCharging
                },
                Some(s) if s.contains("charging") || s.contains("finishing charge") => BatteryState::Charging,
                Some(s) if s.contains("charged") => BatteryState::Full,
                _ => BatteryState::Unknown,
            };
            let rem_secs = ext.battery_remaining_mins.map(|m| u64::from(m) * 60);
            let (time_to_empty_secs, time_to_full_secs) = match state {
                BatteryState::Discharging => (rem_secs, None),
                BatteryState::Charging => (None, rem_secs),
                _ => (None, None),
            };
            batteries.push(BatteryInfo {
                name: "InternalBattery-0".to_owned(),
                state,
                percentage: ext.battery_percent,
                time_to_empty_secs,
                time_to_full_secs,
                ..Default::default()
            });
        }
        PowerInfo {
            source,
            on_ac_power,
            batteries,
        }
    }
}

#[cfg(windows)]
mod windows_impl {
    use std::collections::BTreeMap;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::{collect_network, collect_peripherals, collect_platform, collect_sensors};
    use crate::common::{
        BatteryInfo, BatteryState, CpuInfo, DiskInfo, DiskKind, DisplayInfo, GpuInfo, HardwareSnapshot,
        MemoryInfo, PowerInfo, PowerSource, SystemInfo, pci_vendor_name,
    };
    use crate::ext::PlatformExt;
    use crate::ext::windows::{self, WindowsExtInfo, parse_pnp_pci_ids};

    pub(super) fn collect_snapshot() -> HardwareSnapshot {
        let (ext, drive_ro) = windows::collect_live_with_drive_flags();
        HardwareSnapshot {
            platform: collect_platform(),
            system: build_system(&ext),
            cpu: build_cpu(&ext),
            memory: build_memory(&ext),
            disks: build_disks(&ext, &drive_ro),
            gpus: build_gpus(&ext),
            displays: build_displays(&ext),
            network: collect_network(),
            power: build_power(&ext),
            sensors: collect_sensors(),
            peripherals: collect_peripherals(),
            ext: PlatformExt::Windows(ext),
        }
    }

    pub(super) fn collect_system() -> SystemInfo {
        let ext = windows::collect_live().unwrap_or_default();
        build_system(&ext)
    }

    fn normalized_windows_product_name(ext: &WindowsExtInfo) -> Option<String> {
        let raw = ext.product_name.as_deref()?;
        let build_num = ext
            .current_build
            .as_deref()
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0);
        if build_num >= 22000
            && !raw.contains("Server")
            && let Some(suffix) = raw.strip_prefix("Windows 10")
        {
            return Some(format!("Windows 11{suffix}"));
        }
        Some(raw.to_owned())
    }

    fn build_system(ext: &WindowsExtInfo) -> SystemInfo {
        let uptime_secs = ext.uptime_ms.map(|ms| ms / 1000);
        let boot_timestamp_secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .zip(uptime_secs)
            .map(|(now, up)| now.as_secs().saturating_sub(up));

        let smbios = ext.smbios.as_ref();
        let build_version = match (&ext.current_build, ext.ubr) {
            (Some(b), Some(ubr)) => Some(format!("{b}.{ubr}")),
            (Some(b), None) => Some(b.clone()),
            _ => None,
        };
        let normalized_product = normalized_windows_product_name(ext);
        let os_pretty_name = match (normalized_product.as_deref(), ext.display_version.as_deref()) {
            (Some(p), Some(v)) => Some(format!("{p} ({v})")),
            (Some(p), None) => Some(p.to_owned()),
            _ => Some("Windows".to_owned()),
        };

        SystemInfo {
            hostname: ext.computer_name.clone(),
            os_name: "Windows".to_owned(),
            os_pretty_name,
            os_version: ext.display_version.clone(),
            kernel_version: ext.current_build.clone(),
            build_version,
            arch: std::env::consts::ARCH.to_owned(),
            uptime_secs,
            boot_timestamp_secs,
            chassis_type: smbios.and_then(|s| s.chassis_type.clone()),
            vendor: smbios
                .and_then(|s| s.system_manufacturer.clone())
                .or_else(|| ext.system_manufacturer_registry.clone()),
            product_name: smbios
                .and_then(|s| s.system_product_name.clone())
                .or_else(|| ext.system_product_name_registry.clone()),
            product_version: smbios.and_then(|s| s.system_version.clone()),
            board_vendor: smbios.and_then(|s| s.board_manufacturer.clone()),
            board_name: smbios.and_then(|s| s.board_product.clone()),
            bios_vendor: smbios
                .and_then(|s| s.bios_vendor.clone())
                .or_else(|| ext.bios_vendor_registry.clone()),
            bios_version: smbios
                .and_then(|s| s.bios_version.clone())
                .or_else(|| ext.bios_version_registry.clone()),
            bios_date: smbios
                .and_then(|s| s.bios_release_date.clone())
                .or_else(|| ext.bios_release_date_registry.clone()),
            virtualization: None,
        }
    }

    pub(super) fn collect_cpu() -> CpuInfo {
        let ext = windows::collect_live().unwrap_or_default();
        build_cpu(&ext)
    }

    fn build_cpu(ext: &WindowsExtInfo) -> CpuInfo {
        let logical_cores = ext.logical_processors.unwrap_or_else(|| {
            std::thread::available_parallelism()
                .map(|n| n.get() as u32)
                .unwrap_or(1)
        });
        let base_mhz = ext.cpu_mhz_registry.map(f64::from);

        CpuInfo {
            vendor: ext.cpu_vendor_registry.clone(),
            brand: ext.cpu_name_registry.clone(),
            model_name: ext.cpu_name_registry.clone(),
            physical_cores: None,
            logical_cores,
            base_mhz,
            current_mhz: base_mhz,
            max_mhz: None,
            l1_instruction_cache_bytes: None,
            l1_data_cache_bytes: None,
            l2_cache_bytes: None,
            l3_cache_bytes: None,
            features: Vec::new(),
            load_average_1m: None,
            load_average_5m: None,
            load_average_15m: None,
            usage_percent: None,
            per_core_usage_percent: Vec::new(),
            temperature_c: None,
        }
    }

    pub(super) fn collect_memory() -> MemoryInfo {
        let ext = windows::collect_live().unwrap_or_default();
        build_memory(&ext)
    }

    fn build_memory(ext: &WindowsExtInfo) -> MemoryInfo {
        let used_bytes = ext.total_phys_bytes.saturating_sub(ext.avail_phys_bytes);
        let swap_total_bytes = ext.total_pagefile_bytes.saturating_sub(ext.total_phys_bytes);
        let commit_used_bytes = ext.total_pagefile_bytes.saturating_sub(ext.avail_pagefile_bytes);
        let swap_used_bytes = commit_used_bytes.saturating_sub(used_bytes).min(swap_total_bytes);
        let swap_free_bytes = swap_total_bytes.saturating_sub(swap_used_bytes);
        let modules = ext
            .smbios
            .as_ref()
            .map(|s| s.memory_devices.clone())
            .unwrap_or_default();

        MemoryInfo {
            total_bytes: ext.total_phys_bytes,
            available_bytes: ext.avail_phys_bytes,
            used_bytes,
            free_bytes: ext.avail_phys_bytes,
            swap_total_bytes,
            swap_used_bytes,
            swap_free_bytes,
            page_size_bytes: ext.page_size_bytes,
            modules,
        }
    }

    pub(super) fn collect_disks() -> Vec<DiskInfo> {
        let (ext, drive_ro) = windows::collect_live_with_drive_flags();
        build_disks(&ext, &drive_ro)
    }

    fn build_disks(ext: &WindowsExtInfo, drive_ro: &BTreeMap<String, bool>) -> Vec<DiskInfo> {
        ext.logical_drives
            .iter()
            .map(|drive| {
                let kind = match drive.drive_type.as_str() {
                    "remote" | "ramdisk" => DiskKind::Virtual,
                    _ => DiskKind::Unknown,
                };
                let removable = drive.drive_type == "removable" || drive.drive_type == "cdrom";
                // Both `total_bytes` and `available_bytes` come from caller-scoped `GetDiskFreeSpaceExW`
                // outputs, keeping `used_bytes` coherent even when NTFS disk quotas are enabled.
                let used_bytes = drive.total_bytes.saturating_sub(drive.available_bytes);
                let name = drive
                    .volume_label
                    .clone()
                    .unwrap_or_else(|| drive.root_path.clone());
                let read_only =
                    drive.drive_type == "cdrom" || drive_ro.get(&drive.root_path).copied().unwrap_or(false);
                DiskInfo {
                    name,
                    device_path: Some(drive.root_path.clone()),
                    mount_point: Some(drive.root_path.clone()),
                    fs_type: drive.fs_name.clone(),
                    total_bytes: drive.total_bytes,
                    available_bytes: drive.available_bytes,
                    used_bytes,
                    removable,
                    kind,
                    read_only,
                    model: None,
                    serial: drive.serial_number.map(|s| format!("{s:08X}")),
                }
            })
            .collect()
    }

    pub(super) fn collect_gpus() -> Vec<GpuInfo> {
        let ext = windows::collect_live().unwrap_or_default();
        build_gpus(&ext)
    }

    fn build_gpus(ext: &WindowsExtInfo) -> Vec<GpuInfo> {
        let mut gpus = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for adapter in &ext.display_adapters {
            let dedup_key = (adapter.device_id.clone(), adapter.adapter_string.clone());
            if !seen.insert(dedup_key) {
                continue;
            }
            let (vendor_id, device_id) = adapter
                .device_id
                .as_deref()
                .map(parse_pnp_pci_ids)
                .unwrap_or((None, None));
            let vendor = vendor_id.and_then(pci_vendor_name).map(str::to_owned);
            gpus.push(GpuInfo {
                name: adapter.adapter_string.clone(),
                vendor,
                vendor_id,
                device_id,
                driver: None,
                vram_bytes: None,
                bus_slot: adapter.device_id.clone(),
            });
        }
        gpus
    }

    pub(super) fn collect_displays() -> Vec<DisplayInfo> {
        let ext = windows::collect_live().unwrap_or_default();
        build_displays(&ext)
    }

    fn build_displays(ext: &WindowsExtInfo) -> Vec<DisplayInfo> {
        ext.display_adapters
            .iter()
            .map(|a| DisplayInfo {
                name: a.device_name.clone(),
                width_px: a.width_px,
                height_px: a.height_px,
                scale_factor: None,
                dpi: None,
                refresh_rate_hz: a.refresh_rate_hz.map(f64::from),
                primary: a.primary,
                bit_depth: a.bits_per_pel,
            })
            .collect()
    }

    pub(super) fn collect_power() -> PowerInfo {
        let ext = windows::collect_live().unwrap_or_default();
        build_power(&ext)
    }

    fn build_power(ext: &WindowsExtInfo) -> PowerInfo {
        let on_ac_power = match ext.ac_line_status {
            Some(1) => Some(true),
            Some(0) => Some(false),
            _ => None,
        };
        let source = match on_ac_power {
            Some(true) => PowerSource::Ac,
            Some(false) => PowerSource::Battery,
            None => PowerSource::Unknown,
        };

        let mut batteries = Vec::new();
        let has_battery = ext
            .battery_flag
            .is_some_and(|flag| (flag & 128) == 0 && flag != 255);
        if has_battery {
            let charging = ext.battery_flag.is_some_and(|flag| (flag & 8) != 0);
            let state = if charging {
                BatteryState::Charging
            } else if on_ac_power == Some(true) && ext.battery_life_percent == Some(100) {
                BatteryState::Full
            } else if on_ac_power == Some(false) {
                BatteryState::Discharging
            } else {
                BatteryState::NotCharging
            };
            batteries.push(BatteryInfo {
                name: "SystemBattery".to_owned(),
                state,
                percentage: ext.battery_life_percent.map(f64::from),
                time_to_empty_secs: if state == BatteryState::Discharging {
                    ext.battery_life_time_secs
                } else {
                    None
                },
                ..Default::default()
            });
        }

        PowerInfo {
            source,
            on_ac_power,
            batteries,
        }
    }
}

#[cfg(target_os = "ios")]
mod ios_impl {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::{
        collect_disks, collect_displays, collect_gpus, collect_network, collect_peripherals,
        collect_platform, collect_power, collect_sensors,
    };
    use crate::common::{CpuInfo, HardwareSnapshot, MemoryInfo, SystemInfo};
    use crate::ext::PlatformExt;
    use crate::ext::ios::{self, IosExtInfo};
    use crate::unix_ffi;

    pub(super) fn collect_snapshot() -> HardwareSnapshot {
        let ext = ios::collect_live().unwrap_or_default();
        HardwareSnapshot {
            platform: collect_platform(),
            system: build_system(&ext),
            cpu: build_cpu(&ext),
            memory: build_memory(&ext),
            disks: collect_disks(),
            gpus: collect_gpus(),
            displays: collect_displays(),
            network: collect_network(),
            power: collect_power(),
            sensors: collect_sensors(),
            peripherals: collect_peripherals(),
            ext: PlatformExt::Ios(ext),
        }
    }

    pub(super) fn collect_system() -> SystemInfo {
        let ext = ios::collect_live().unwrap_or_default();
        build_system(&ext)
    }

    fn build_system(ext: &IosExtInfo) -> SystemInfo {
        let now_secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .ok();
        let uptime_secs = now_secs
            .zip(ext.boot_timestamp_secs)
            .map(|(now, boot)| now.saturating_sub(boot));
        SystemInfo {
            hostname: unix_ffi::uname().map(|u| u.nodename).filter(|s| !s.is_empty()),
            os_name: "iOS".to_owned(),
            os_pretty_name: ext.os_product_version.as_ref().map(|v| format!("iOS {v}")),
            os_version: ext.os_product_version.clone(),
            kernel_version: ext.kernel_release.clone(),
            build_version: ext.os_build_version.clone(),
            arch: std::env::consts::ARCH.to_owned(),
            uptime_secs,
            boot_timestamp_secs: ext.boot_timestamp_secs,
            vendor: Some("Apple Inc.".to_owned()),
            product_name: ext.hw_machine.clone(),
            product_version: ext.hw_model.clone(),
            virtualization: ext.is_simulator.then(|| "ios-simulator".to_owned()),
            ..Default::default()
        }
    }

    pub(super) fn collect_cpu() -> CpuInfo {
        let ext = ios::collect_live().unwrap_or_default();
        build_cpu(&ext)
    }

    fn build_cpu(ext: &IosExtInfo) -> CpuInfo {
        CpuInfo {
            vendor: Some("Apple".to_owned()),
            physical_cores: ext.physical_cpu,
            logical_cores: ext.ncpu.unwrap_or(1),
            ..Default::default()
        }
    }

    pub(super) fn collect_memory() -> MemoryInfo {
        let ext = ios::collect_live().unwrap_or_default();
        build_memory(&ext)
    }

    fn build_memory(ext: &IosExtInfo) -> MemoryInfo {
        let total = ext.memsize_bytes.unwrap_or(0);
        let vm = unix_ffi::darwin_vm_memory_stats(total).unwrap_or_default();
        MemoryInfo {
            total_bytes: total,
            available_bytes: vm.available_bytes,
            used_bytes: vm.used_bytes,
            free_bytes: vm.free_bytes,
            swap_total_bytes: vm.swap_total_bytes,
            swap_used_bytes: vm.swap_used_bytes,
            swap_free_bytes: vm.swap_free_bytes,
            page_size_bytes: unix_ffi::page_size_bytes(),
            modules: Vec::new(),
        }
    }
}

#[cfg(target_os = "android")]
mod android_impl {
    use std::path::Path;

    use super::{
        collect_disks, collect_displays, collect_gpus, collect_network, collect_peripherals,
        collect_platform, collect_power, collect_sensors,
    };
    use crate::common::{CpuInfo, HardwareSnapshot, MemoryInfo, SystemInfo};
    use crate::ext::PlatformExt;
    use crate::ext::android::{self, AndroidExtInfo};
    use crate::ext::linux::parse_cpuinfo;
    use crate::fs_util::read_text;
    use crate::unix_ffi;

    pub(super) fn collect_snapshot() -> HardwareSnapshot {
        let ext = android::collect_live().unwrap_or_default();
        HardwareSnapshot {
            platform: collect_platform(),
            system: build_system(&ext),
            cpu: build_cpu(&ext),
            memory: build_memory(&ext),
            disks: collect_disks(),
            gpus: collect_gpus(),
            displays: collect_displays(),
            network: collect_network(),
            power: collect_power(),
            sensors: collect_sensors(),
            peripherals: collect_peripherals(),
            ext: PlatformExt::Android(ext),
        }
    }

    pub(super) fn collect_system() -> SystemInfo {
        let ext = android::collect_live().unwrap_or_default();
        build_system(&ext)
    }

    fn build_system(ext: &AndroidExtInfo) -> SystemInfo {
        let uname = unix_ffi::uname();
        SystemInfo {
            hostname: uname
                .as_ref()
                .map(|u| u.nodename.clone())
                .filter(|s| !s.is_empty()),
            os_name: "Android".to_owned(),
            os_pretty_name: ext.android_release.as_ref().map(|v| format!("Android {v}")),
            os_version: ext.android_release.clone(),
            kernel_version: uname.map(|u| u.release).filter(|s| !s.is_empty()),
            build_version: ext.build_fingerprint.clone(),
            arch: std::env::consts::ARCH.to_owned(),
            vendor: ext.product_manufacturer.clone(),
            product_name: ext.product_model.clone(),
            board_name: ext.board_platform.clone(),
            ..Default::default()
        }
    }

    pub(super) fn collect_cpu() -> CpuInfo {
        let ext = android::collect_live().unwrap_or_default();
        build_cpu(&ext)
    }

    fn build_cpu(ext: &AndroidExtInfo) -> CpuInfo {
        let cpuinfo = read_text(Path::new("/proc/cpuinfo"))
            .map(|raw| parse_cpuinfo(&raw))
            .unwrap_or_default();
        CpuInfo {
            vendor: ext.soc_manufacturer.clone().or(cpuinfo.vendor),
            brand: ext.soc_model.clone().or_else(|| cpuinfo.model_name.clone()),
            model_name: ext.soc_model.clone().or(cpuinfo.model_name),
            physical_cores: cpuinfo.physical_cores,
            logical_cores: if cpuinfo.logical_cores > 0 {
                cpuinfo.logical_cores
            } else {
                std::thread::available_parallelism()
                    .map(|n| n.get() as u32)
                    .unwrap_or(1)
            },
            features: cpuinfo.features,
            ..Default::default()
        }
    }

    pub(super) fn collect_memory() -> MemoryInfo {
        let ext = android::collect_live().unwrap_or_default();
        build_memory(&ext)
    }

    fn build_memory(ext: &AndroidExtInfo) -> MemoryInfo {
        let total = ext.meminfo.mem_total_kb.saturating_mul(1024);
        let avail = ext.meminfo.mem_available_kb.saturating_mul(1024);
        let free = ext.meminfo.mem_free_kb.saturating_mul(1024);
        let swap_total = ext.meminfo.swap_total_kb.saturating_mul(1024);
        let swap_free = ext.meminfo.swap_free_kb.saturating_mul(1024);
        MemoryInfo {
            total_bytes: total,
            available_bytes: avail,
            used_bytes: total.saturating_sub(avail),
            free_bytes: free,
            swap_total_bytes: swap_total,
            swap_used_bytes: swap_total.saturating_sub(swap_free),
            swap_free_bytes: swap_free,
            page_size_bytes: unix_ffi::page_size_bytes(),
            modules: Vec::new(),
        }
    }
}
