//! Linux-specific hardware and OS telemetry (`sysfs`, `procfs`, DMI, PCI, USB, DRM, hwmon,
//! thermal zones, power supplies, block topology, and Device Tree).

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::path::Path;

#[cfg(feature = "nsh")]
use nsh_core::element::JsObject;
use serde::{Deserialize, Serialize};

use crate::common::{ElectricalSensorInfo, FanSensorInfo, ThermalSensorInfo};
use crate::fs_util::{
    read_dir_names, read_hex_u16, read_hex_u32, read_i64, read_symlink_basename, read_text, read_trimmed,
    read_u32, read_u64,
};
use crate::smbios::chassis_type_name;

/// Session and display environment snapshot passed explicitly into Linux runtime detection.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LinuxEnvSnapshot {
    /// Value of `WAYLAND_DISPLAY`.
    pub wayland_display: Option<String>,
    /// Value of `DISPLAY`.
    pub x11_display: Option<String>,
    /// Value of `XDG_SESSION_TYPE`.
    pub xdg_session_type: Option<String>,
    /// Value of `XDG_CURRENT_DESKTOP`.
    pub xdg_current_desktop: Option<String>,
    /// Value of `WSL_DISTRO_NAME` or `WSL_INTEROP`.
    pub wsl_distro_name: Option<String>,
    /// Value of `container` environment variable (set by systemd-nspawn, Podman, LXC).
    pub container_env: Option<String>,
}

impl LinuxEnvSnapshot {
    /// Captures the current process environment variables relevant to Linux session detection.
    pub fn from_process_env() -> Self {
        let non_empty = |key: &str| std::env::var(key).ok().filter(|v| !v.trim().is_empty());
        Self {
            wayland_display: non_empty("WAYLAND_DISPLAY"),
            x11_display: non_empty("DISPLAY"),
            xdg_session_type: non_empty("XDG_SESSION_TYPE"),
            xdg_current_desktop: non_empty("XDG_CURRENT_DESKTOP"),
            wsl_distro_name: non_empty("WSL_DISTRO_NAME").or_else(|| non_empty("WSL_INTEROP")),
            container_env: non_empty("container"),
        }
    }
}

/// Linux DMI / SMBIOS sysfs fields (`/sys/class/dmi/id/*`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct LinuxDmiInfo {
    /// `bios_vendor`.
    pub bios_vendor: Option<String>,
    /// `bios_version`.
    pub bios_version: Option<String>,
    /// `bios_date`.
    pub bios_date: Option<String>,
    /// `bios_release`.
    pub bios_release: Option<String>,
    /// `board_vendor`.
    pub board_vendor: Option<String>,
    /// `board_name`.
    pub board_name: Option<String>,
    /// `board_version`.
    pub board_version: Option<String>,
    /// `board_asset_tag`.
    pub board_asset_tag: Option<String>,
    /// `chassis_vendor`.
    pub chassis_vendor: Option<String>,
    /// Decoded chassis type string from `chassis_type`.
    pub chassis_type: Option<String>,
    /// Numeric chassis type code from `chassis_type`.
    pub chassis_type_code: Option<u16>,
    /// `chassis_version`.
    pub chassis_version: Option<String>,
    /// `product_name`.
    pub product_name: Option<String>,
    /// `product_version`.
    pub product_version: Option<String>,
    /// `product_family`.
    pub product_family: Option<String>,
    /// `product_sku`.
    pub product_sku: Option<String>,
    /// `sys_vendor`.
    pub sys_vendor: Option<String>,
}

/// Parsed `/etc/os-release` distribution metadata.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct LinuxOsReleaseInfo {
    /// `ID` (for example `"nixos"`, `"ubuntu"`, `"fedora"`).
    pub id: Option<String>,
    /// `NAME`.
    pub name: Option<String>,
    /// `PRETTY_NAME`.
    pub pretty_name: Option<String>,
    /// `VERSION`.
    pub version: Option<String>,
    /// `VERSION_ID`.
    pub version_id: Option<String>,
    /// `VERSION_CODENAME`.
    pub version_codename: Option<String>,
    /// `BUILD_ID`.
    pub build_id: Option<String>,
    /// `HOME_URL`.
    pub home_url: Option<String>,
    /// Full parsed key-value map from `/etc/os-release`.
    pub values: BTreeMap<String, String>,
}

/// Kernel, init, container, cgroup, and graphical session runtime metadata.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct LinuxRuntimeInfo {
    /// Contents of `/proc/cmdline`.
    pub kernel_cmdline: Option<String>,
    /// Contents of `/proc/version`.
    pub proc_version: Option<String>,
    /// Detected PID 1 / init system (for example `"systemd"`, `"openrc"`, `"init"`).
    pub init_system: Option<String>,
    /// Detected container or virtualization runtime hint (for example `"docker"`, `"podman"`, `"wsl"`).
    pub container: Option<String>,
    /// Active cgroup hierarchy version (`"v2"`, `"v1"`, or `"hybrid"`).
    pub cgroup_version: Option<String>,
    /// Active graphical display server (`"wayland"`, `"x11"`, `"tty"`, or `"headless"`).
    pub display_server: Option<String>,
    /// `WAYLAND_DISPLAY` environment value.
    pub wayland_display: Option<String>,
    /// `DISPLAY` environment value.
    pub x11_display: Option<String>,
    /// `XDG_SESSION_TYPE` environment value.
    pub xdg_session_type: Option<String>,
    /// `XDG_CURRENT_DESKTOP` environment value.
    pub xdg_current_desktop: Option<String>,
}

/// Per-CPU cpufreq scaling metadata from `/sys/devices/system/cpu/cpu*/cpufreq`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct LinuxCpuCoreFreq {
    /// Logical CPU index (`0`, `1`, ...).
    pub cpu_id: u32,
    /// Active scaling governor (for example `"schedutil"`, `"powersave"`, `"performance"`).
    pub scaling_governor: Option<String>,
    /// Active cpufreq driver (for example `"amd-pstate-epp"`, `"intel_pstate"`, `"acpi-cpufreq"`).
    pub scaling_driver: Option<String>,
    /// Current scaling frequency in kHz.
    pub cur_khz: Option<u64>,
    /// Minimum scaling frequency in kHz.
    pub min_khz: Option<u64>,
    /// Maximum scaling frequency in kHz.
    pub max_khz: Option<u64>,
    /// Base frequency in kHz, if exposed (`base_frequency`).
    pub base_khz: Option<u64>,
}

/// Detailed Linux CPU sysfs attributes (cpufreq, SMT, NUMA, mitigations).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct LinuxCpuExtInfo {
    /// Whether Simultaneous Multithreading (SMT) is active (`/sys/devices/system/cpu/smt/active`).
    pub smt_active: Option<bool>,
    /// SMT control state (`/sys/devices/system/cpu/smt/control`, e.g. `"on"`, `"off"`, `"notsupported"`).
    pub smt_control: Option<String>,
    /// Online NUMA node IDs under `/sys/devices/system/node/node*`.
    pub numa_nodes: Vec<u32>,
    /// Per-CPU frequency scaling telemetry.
    pub cores: Vec<LinuxCpuCoreFreq>,
    /// CPU hardware vulnerability mitigation states (`/sys/devices/system/cpu/vulnerabilities/*`).
    pub vulnerabilities: BTreeMap<String, String>,
}

/// Detailed Linux `/proc/meminfo` breakdown (values in KiB unless noted).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct LinuxMeminfoExt {
    /// `MemTotal` in KiB.
    pub mem_total_kb: u64,
    /// `MemFree` in KiB.
    pub mem_free_kb: u64,
    /// `MemAvailable` in KiB.
    pub mem_available_kb: u64,
    /// `Buffers` in KiB.
    pub buffers_kb: u64,
    /// `Cached` in KiB.
    pub cached_kb: u64,
    /// `Slab` in KiB.
    pub slab_kb: u64,
    /// `SReclaimable` in KiB.
    pub s_reclaimable_kb: u64,
    /// `Shmem` in KiB.
    pub shmem_kb: u64,
    /// `Active` in KiB.
    pub active_kb: u64,
    /// `Inactive` in KiB.
    pub inactive_kb: u64,
    /// `SwapTotal` in KiB.
    pub swap_total_kb: u64,
    /// `SwapFree` in KiB.
    pub swap_free_kb: u64,
    /// `HugePages_Total` count.
    pub hugepages_total: u64,
    /// `HugePages_Free` count.
    pub hugepages_free: u64,
    /// `Hugepagesize` in KiB.
    pub hugepagesize_kb: u64,
}

/// Detailed PCI device entry from `/sys/bus/pci/devices/*`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct LinuxPciDevice {
    /// PCI address (`domain:bus:slot.func`, e.g. `"0000:01:00.0"`).
    pub address: String,
    /// 16-bit PCI vendor ID.
    pub vendor_id: u32,
    /// 16-bit PCI device ID.
    pub device_id: u32,
    /// 16-bit PCI subsystem vendor ID.
    pub subsystem_vendor_id: Option<u32>,
    /// 16-bit PCI subsystem device ID.
    pub subsystem_device_id: Option<u32>,
    /// 24-bit PCI class/subclass/prog-if code.
    pub class_code: u32,
    /// PCI revision ID.
    pub revision: Option<u16>,
    /// Bound kernel driver name.
    pub driver: Option<String>,
    /// IOMMU group number, if IOMMU is active.
    pub iommu_group: Option<u32>,
}

/// Detailed USB device entry from `/sys/bus/usb/devices/*`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct LinuxUsbDevice {
    /// Sysfs device directory name (for example `"1-2.3"`).
    pub sys_name: String,
    /// USB bus number.
    pub bus_num: u16,
    /// USB device number on the bus.
    pub dev_num: u16,
    /// 16-bit USB vendor ID.
    pub vendor_id: u16,
    /// 16-bit USB product ID.
    pub product_id: u16,
    /// Manufacturer string descriptor.
    pub manufacturer: Option<String>,
    /// Product string descriptor.
    pub product: Option<String>,
    /// Serial string descriptor.
    pub serial: Option<String>,
    /// Negotiated link speed string (Mbps, e.g. `"480"`, `"5000"`, `"10000"`).
    pub speed_mbps: Option<String>,
    /// USB device class code (`bDeviceClass`).
    pub device_class: u16,
    /// Reported maximum bus power string (for example `"500mA"`).
    pub max_power: Option<String>,
}

/// DRM display connector status and advertised modes under `/sys/class/drm/card*-*`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct LinuxDrmConnector {
    /// Connector name (for example `"DP-1"`, `"HDMI-A-1"`, `"eDP-1"`).
    pub name: String,
    /// Connection status (`"connected"`, `"disconnected"`, `"unknown"`).
    pub status: String,
    /// Whether the connector is currently enabled (`"enabled"` / `"disabled"`).
    pub enabled: Option<String>,
    /// DPMS power state (`"On"`, `"Off"`, `"Standby"`, ...).
    pub dpms: Option<String>,
    /// Advertised display mode strings (for example `"3840x2160"`, `"2560x1440"`).
    pub modes: Vec<String>,
}

/// DRM graphics card entry under `/sys/class/drm/card*`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct LinuxDrmCard {
    /// DRM card directory name (for example `"card0"`, `"card1"`).
    pub card: String,
    /// Bound DRM kernel driver (for example `"amdgpu"`, `"i915"`, `"xe"`, `"nvidia"`, `"nouveau"`).
    pub driver: Option<String>,
    /// Backing PCI slot address, if PCI-attached.
    pub pci_slot: Option<String>,
    /// Backing PCI vendor ID.
    pub vendor_id: Option<u32>,
    /// Backing PCI device ID.
    pub device_id: Option<u32>,
    /// Dedicated VRAM total bytes (`mem_info_vram_total`), when exposed by driver.
    pub vram_total_bytes: Option<u64>,
    /// Dedicated VRAM used bytes (`mem_info_vram_used`), when exposed by driver.
    pub vram_used_bytes: Option<u64>,
    /// Connectors attached to this DRM card.
    pub connectors: Vec<LinuxDrmConnector>,
}

/// Hardware monitor device under `/sys/class/hwmon/hwmon*`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct LinuxHwmonDevice {
    /// Sysfs directory name (`"hwmon0"`, ...).
    pub id: String,
    /// Sensor chip driver name (for example `"k10temp"`, `"coretemp"`, `"amdgpu"`, `"nvme"`).
    pub name: String,
    /// Temperature channels reported by this hwmon chip.
    pub temps: Vec<ThermalSensorInfo>,
    /// Fan channels reported by this hwmon chip.
    pub fans: Vec<FanSensorInfo>,
    /// Voltage, power, and current channels reported by this hwmon chip.
    pub electrical: Vec<ElectricalSensorInfo>,
}

/// Linux ACPI/SoC thermal zone under `/sys/class/thermal/thermal_zone*`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct LinuxThermalZone {
    /// Sysfs directory name (`"thermal_zone0"`, ...).
    pub zone: String,
    /// Thermal zone type string (for example `"x86_pkg_temp"`, `"acpitz"`, `"cpu-thermal"`).
    pub zone_type: String,
    /// Current temperature in degrees Celsius.
    pub temp_c: f64,
    /// Configured trip point temperatures in degrees Celsius.
    pub trip_points_c: Vec<f64>,
}

/// Power supply entry under `/sys/class/power_supply/*` (AC, USB-C PD, Battery, UPS).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct LinuxPowerSupply {
    /// Supply directory name (`"AC"`, `"BAT0"`, `"ucsi-source-psy-..."`).
    pub name: String,
    /// Supply class (`"Mains"`, `"Battery"`, `"USB"`, `"UPS"`, ...).
    pub supply_type: Option<String>,
    /// Charge/operating status (`"Charging"`, `"Discharging"`, `"Full"`, `"Not charging"`).
    pub status: Option<String>,
    /// Whether an external power source is online (`online == 1`).
    pub online: Option<bool>,
    /// Whether the supply/battery is physically present (`present == 1`).
    pub present: Option<bool>,
    /// State of charge percentage (`0..=100`).
    pub capacity_percent: Option<u16>,
    /// USB-C Power Delivery / USB type attribute, if exposed (`usb_type`).
    pub usb_type: Option<String>,
    /// Manufacturer string.
    pub manufacturer: Option<String>,
    /// Model name string.
    pub model_name: Option<String>,
    /// Battery chemistry / technology (for example `"Li-ion"`, `"Li-poly"`).
    pub technology: Option<String>,
    /// Instantaneous voltage in microvolts (`voltage_now`).
    pub voltage_now_uv: Option<u64>,
    /// Instantaneous current in microamperes (`current_now`).
    pub current_now_ua: Option<i64>,
    /// Instantaneous power in microwatts (`power_now`).
    pub power_now_uw: Option<u64>,
    /// Current energy in microwatt-hours (`energy_now`).
    pub energy_now_uwh: Option<u64>,
    /// Last full energy in microwatt-hours (`energy_full`).
    pub energy_full_uwh: Option<u64>,
    /// Factory design energy in microwatt-hours (`energy_full_design`).
    pub energy_full_design_uwh: Option<u64>,
    /// Current charge in microampere-hours (`charge_now`).
    pub charge_now_uah: Option<u64>,
    /// Last full charge in microampere-hours (`charge_full`).
    pub charge_full_uah: Option<u64>,
    /// Factory design charge in microampere-hours (`charge_full_design`).
    pub charge_full_design_uah: Option<u64>,
    /// Charge cycle count.
    pub cycle_count: Option<u32>,
    /// Temperature in tenths of degrees Celsius (`temp`).
    pub temp_tenth_c: Option<i64>,
}

/// Block device topology entry under `/sys/block/*`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct LinuxBlockDevice {
    /// Block device name (`"nvme0n1"`, `"sda"`, `"mmcblk0"`, `"zram0"`).
    pub name: String,
    /// Total device capacity in bytes (`size * 512`).
    pub size_bytes: u64,
    /// `true` for rotational spinning disks (`queue/rotational == 1`).
    pub rotational: Option<bool>,
    /// `true` for removable block media (`removable == 1`).
    pub removable: bool,
    /// `true` if block device is read-only (`ro == 1`).
    pub read_only: bool,
    /// Active I/O scheduler name (for example `"none"`, `"mq-deadline"`, `"bfq"`).
    pub scheduler: Option<String>,
    /// Logical block size in bytes (`queue/logical_block_size`).
    pub logical_block_size: Option<u32>,
    /// Physical block size in bytes (`queue/physical_block_size`).
    pub physical_block_size: Option<u32>,
    /// Device model string (`device/model`).
    pub model: Option<String>,
    /// Device serial string (`device/serial`).
    pub serial: Option<String>,
    /// Device vendor string (`device/vendor`).
    pub vendor: Option<String>,
    /// Transport string (for example `"pcie"` for NVMe via `device/transport`).
    pub transport: Option<String>,
}

/// Device Tree hardware identity for ARM/RISC-V single-board computers (`/proc/device-tree/*`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct LinuxDeviceTreeInfo {
    /// Board model string (`/proc/device-tree/model`).
    pub model: Option<String>,
    /// NUL-separated compatible device-tree strings (`/proc/device-tree/compatible`).
    pub compatible: Vec<String>,
    /// Board serial number (`/proc/device-tree/serial-number`).
    pub serial_number: Option<String>,
}

/// Complete Linux-specific native extension payload.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct LinuxExtInfo {
    /// DMI / SMBIOS sysfs fields.
    pub dmi: LinuxDmiInfo,
    /// Parsed `/etc/os-release` metadata.
    pub os_release: LinuxOsReleaseInfo,
    /// Kernel, init, container, cgroup, and graphical session info.
    pub runtime: LinuxRuntimeInfo,
    /// Detailed CPU sysfs attributes (cpufreq, SMT, NUMA, vulnerabilities).
    pub cpu: LinuxCpuExtInfo,
    /// Detailed `/proc/meminfo` breakdown.
    pub meminfo: LinuxMeminfoExt,
    /// PCI bus devices.
    pub pci_devices: Vec<LinuxPciDevice>,
    /// USB bus devices.
    pub usb_devices: Vec<LinuxUsbDevice>,
    /// DRM graphics cards and connectors.
    pub drm_cards: Vec<LinuxDrmCard>,
    /// Hardware monitor (`hwmon`) chips and channels.
    pub hwmon: Vec<LinuxHwmonDevice>,
    /// Thermal zones (`/sys/class/thermal/thermal_zone*`).
    pub thermal_zones: Vec<LinuxThermalZone>,
    /// Power supplies (`/sys/class/power_supply/*`).
    pub power_supplies: Vec<LinuxPowerSupply>,
    /// Block device topology (`/sys/block/*`).
    pub block_devices: Vec<LinuxBlockDevice>,
    /// Device Tree identity (populated on ARM/RISC-V SBCs when `/proc/device-tree` exists).
    pub device_tree: Option<LinuxDeviceTreeInfo>,
}

/// Parsed summary of `/proc/cpuinfo`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParsedProcCpuinfo {
    /// CPU vendor ID (`vendor_id`).
    pub vendor: Option<String>,
    /// CPU model name (`model name` or `Hardware` / `Processor`).
    pub model_name: Option<String>,
    /// Count of processor entries.
    pub logical_cores: u32,
    /// Distinct `(physical_id, core_id)` pairs or reported `cpu cores`.
    pub physical_cores: Option<u32>,
    /// Average observed MHz across `cpu MHz` entries.
    pub avg_mhz: Option<f64>,
    /// Parsed cache size in bytes when present (`cache size`).
    pub cache_size_bytes: Option<u64>,
    /// Sorted unique CPU feature flags (`flags` / `Features`).
    pub features: Vec<String>,
}

/// Parsed single mount line from `/proc/mounts`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedProcMount {
    /// Source device or filesystem tag.
    pub source: String,
    /// Mount target path (with octal escapes decoded).
    pub target: String,
    /// Filesystem type (`ext4`, `btrfs`, `vfat`, `tmpfs`, ...).
    pub fs_type: String,
    /// Raw comma-separated mount options.
    pub options: String,
}

/// Parsed CPU jiffies counters from `/proc/stat`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedProcStat {
    /// Aggregate CPU line (`cpu ...`): `(busy_jiffies, total_jiffies)`.
    pub total: Option<(u64, u64)>,
    /// Per-logical-core lines (`cpu0 ...`): `(busy_jiffies, total_jiffies)`.
    pub per_core: Vec<(u64, u64)>,
    /// Boot timestamp (`btime`) as Unix epoch seconds.
    pub boot_time_secs: Option<u64>,
}

/// Collects full Linux extension telemetry from the live host root (`/`).
pub fn collect_live() -> LinuxExtInfo {
    collect_live_with_meminfo_flag().0
}

/// Collects full Linux extension telemetry from `/` alongside whether `MemAvailable:` was present
/// in `/proc/meminfo` (so `snapshot()` reuses the exact same sample without re-reading).
pub(crate) fn collect_live_with_meminfo_flag() -> (LinuxExtInfo, bool) {
    let env = LinuxEnvSnapshot::from_process_env();
    collect_from_root_with_meminfo_flag(Path::new("/"), &env)
}

/// Collects full Linux extension telemetry from an explicit filesystem `root` and environment snapshot.
pub fn collect_from_root(root: &Path, env: &LinuxEnvSnapshot) -> LinuxExtInfo {
    collect_from_root_with_meminfo_flag(root, env).0
}

fn collect_from_root_with_meminfo_flag(root: &Path, env: &LinuxEnvSnapshot) -> (LinuxExtInfo, bool) {
    let dmi = collect_dmi_at(&root.join("sys/class/dmi/id"));
    let os_release = read_text(&root.join("etc/os-release"))
        .or_else(|| read_text(&root.join("usr/lib/os-release")))
        .map(|raw| parse_os_release(&raw))
        .unwrap_or_default();
    let runtime = collect_runtime_at(root, env);
    let cpu = collect_cpu_ext_at(root);
    let meminfo_raw = read_text(&root.join("proc/meminfo"));
    let has_mem_available = meminfo_raw
        .as_deref()
        .is_some_and(|raw| raw.lines().any(|l| l.trim_start().starts_with("MemAvailable:")));
    let meminfo = meminfo_raw.as_deref().map(parse_meminfo).unwrap_or_default();
    let pci_devices = collect_pci_at(&root.join("sys/bus/pci/devices"));
    let usb_devices = collect_usb_at(&root.join("sys/bus/usb/devices"));
    let drm_cards = collect_drm_at(&root.join("sys/class/drm"));
    let hwmon = collect_hwmon_at(&root.join("sys/class/hwmon"));
    let thermal_zones = collect_thermal_zones_at(&root.join("sys/class/thermal"));
    let power_supplies = collect_power_supplies_at(&root.join("sys/class/power_supply"));
    let block_devices = collect_block_devices_at(&root.join("sys/block"));
    let device_tree = collect_device_tree_at(&root.join("proc/device-tree"));

    (
        LinuxExtInfo {
            dmi,
            os_release,
            runtime,
            cpu,
            meminfo,
            pci_devices,
            usb_devices,
            drm_cards,
            hwmon,
            thermal_zones,
            power_supplies,
            block_devices,
            device_tree,
        },
        has_mem_available,
    )
}

/// Reads DMI/SMBIOS sysfs attributes from `dmi_dir` (typically `/sys/class/dmi/id`).
pub fn collect_dmi_at(dmi_dir: &Path) -> LinuxDmiInfo {
    let clean = |file: &str| {
        read_trimmed(&dmi_dir.join(file)).filter(|v| {
            !v.eq_ignore_ascii_case("to be filled by o.e.m.")
                && !v.eq_ignore_ascii_case("default string")
                && !v.eq_ignore_ascii_case("none")
                && !v.eq_ignore_ascii_case("not specified")
        })
    };

    let chassis_type_code = read_u32(&dmi_dir.join("chassis_type"))
        .and_then(|v| u16::try_from(v).ok())
        .map(|v| v & 0x7F);
    let chassis_type = chassis_type_code.map(|code| chassis_type_name(code).to_owned());

    LinuxDmiInfo {
        bios_vendor: clean("bios_vendor"),
        bios_version: clean("bios_version"),
        bios_date: clean("bios_date"),
        bios_release: clean("bios_release"),
        board_vendor: clean("board_vendor"),
        board_name: clean("board_name"),
        board_version: clean("board_version"),
        board_asset_tag: clean("board_asset_tag"),
        chassis_vendor: clean("chassis_vendor"),
        chassis_type,
        chassis_type_code,
        chassis_version: clean("chassis_version"),
        product_name: clean("product_name"),
        product_version: clean("product_version"),
        product_family: clean("product_family"),
        product_sku: clean("product_sku"),
        sys_vendor: clean("sys_vendor"),
    }
}

/// Parses an `/etc/os-release` document into structured metadata and a key-value map.
pub fn parse_os_release(content: &str) -> LinuxOsReleaseInfo {
    let mut values = BTreeMap::new();
    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if key.is_empty() {
            continue;
        }
        let unquoted = unquote_shell_value(val.trim());
        values.insert(key.to_owned(), unquoted);
    }

    LinuxOsReleaseInfo {
        id: values.get("ID").cloned(),
        name: values.get("NAME").cloned(),
        pretty_name: values.get("PRETTY_NAME").cloned(),
        version: values.get("VERSION").cloned(),
        version_id: values.get("VERSION_ID").cloned(),
        version_codename: values.get("VERSION_CODENAME").cloned(),
        build_id: values.get("BUILD_ID").cloned(),
        home_url: values.get("HOME_URL").cloned(),
        values,
    }
}

fn unquote_shell_value(raw: &str) -> String {
    if raw.len() >= 2 && raw.starts_with('"') && raw.ends_with('"') {
        let inner = &raw[1..raw.len() - 1];
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                if let Some(escaped) = chars.next() {
                    out.push(escaped);
                }
            } else {
                out.push(ch);
            }
        }
        out
    } else if raw.len() >= 2 && raw.starts_with('\'') && raw.ends_with('\'') {
        raw[1..raw.len() - 1].to_owned()
    } else {
        raw.to_owned()
    }
}

/// Collects kernel cmdline, init system, container, cgroup, and graphical session details.
pub fn collect_runtime_at(root: &Path, env: &LinuxEnvSnapshot) -> LinuxRuntimeInfo {
    let kernel_cmdline = read_trimmed(&root.join("proc/cmdline"));
    let proc_version = read_trimmed(&root.join("proc/version"));

    let init_system = if root.join("run/systemd/system").exists() {
        Some("systemd".to_owned())
    } else {
        read_trimmed(&root.join("proc/1/comm"))
    };

    let cgroup_version = detect_cgroup_version(root);
    let container = detect_container_at(root, env, proc_version.as_deref());

    let display_server = if let Some(session_type) = &env.xdg_session_type {
        Some(session_type.to_ascii_lowercase())
    } else if env.wayland_display.is_some() {
        Some("wayland".to_owned())
    } else if env.x11_display.is_some() {
        Some("x11".to_owned())
    } else {
        Some("headless".to_owned())
    };

    LinuxRuntimeInfo {
        kernel_cmdline,
        proc_version,
        init_system,
        container,
        cgroup_version,
        display_server,
        wayland_display: env.wayland_display.clone(),
        x11_display: env.x11_display.clone(),
        xdg_session_type: env.xdg_session_type.clone(),
        xdg_current_desktop: env.xdg_current_desktop.clone(),
    }
}

fn detect_cgroup_version(root: &Path) -> Option<String> {
    let cgroup_root = root.join("sys/fs/cgroup");
    if !cgroup_root.exists() {
        return None;
    }
    let has_v2 = cgroup_root.join("cgroup.controllers").exists();
    let has_v1 = cgroup_root.join("memory").exists() || cgroup_root.join("cpu").exists();
    match (has_v2, has_v1) {
        (true, false) => Some("v2".to_owned()),
        (true, true) => Some("hybrid".to_owned()),
        (false, true) => Some("v1".to_owned()),
        (false, false) => None,
    }
}

fn detect_container_at(root: &Path, env: &LinuxEnvSnapshot, proc_version: Option<&str>) -> Option<String> {
    let kernel_release = proc_version.and_then(|v| v.split_whitespace().nth(2));
    if env.wsl_distro_name.is_some()
        || kernel_release.is_some_and(|rel| {
            let lower = rel.to_ascii_lowercase();
            lower.contains("wsl") || lower.contains("microsoft")
        })
    {
        return Some("wsl".to_owned());
    }
    if root.join(".dockerenv").exists() {
        return Some("docker".to_owned());
    }
    if root.join("run/.containerenv").exists() {
        return Some("podman".to_owned());
    }
    if let Some(c) = &env.container_env {
        return Some(c.to_ascii_lowercase());
    }
    if let Some(cgroup) = read_text(&root.join("proc/1/cgroup")) {
        let lower = cgroup.to_ascii_lowercase();
        if lower.contains("kubepods") {
            return Some("kubernetes".to_owned());
        }
        if lower.contains("docker") {
            return Some("docker".to_owned());
        }
        if lower.contains("libpod") || lower.contains("podman") {
            return Some("podman".to_owned());
        }
        if lower.contains("lxc") {
            return Some("lxc".to_owned());
        }
    }
    let sys_vendor = read_trimmed(&root.join("sys/class/dmi/id/sys_vendor"))
        .unwrap_or_default()
        .to_ascii_lowercase();
    let product_name = read_trimmed(&root.join("sys/class/dmi/id/product_name"))
        .unwrap_or_default()
        .to_ascii_lowercase();
    let combined = format!("{sys_vendor} {product_name}");
    if combined.contains("qemu") {
        return Some("qemu".to_owned());
    }
    if combined.contains("kvm") {
        return Some("kvm".to_owned());
    }
    if combined.contains("vmware") {
        return Some("vmware".to_owned());
    }
    if combined.contains("virtualbox") || combined.contains("innotek") {
        return Some("virtualbox".to_owned());
    }
    if sys_vendor.contains("microsoft corporation") && product_name.contains("virtual machine") {
        return Some("hyperv".to_owned());
    }
    if combined.contains("xen") {
        return Some("xen".to_owned());
    }
    None
}

/// Collects Linux CPU sysfs attributes (cpufreq per core, SMT state, NUMA nodes, vulnerabilities).
pub fn collect_cpu_ext_at(root: &Path) -> LinuxCpuExtInfo {
    let cpu_root = root.join("sys/devices/system/cpu");
    let smt_active = read_u32(&cpu_root.join("smt/active")).map(|v| v != 0);
    let smt_control = read_trimmed(&cpu_root.join("smt/control"));

    let mut cores = Vec::new();
    for entry in read_dir_names(&cpu_root) {
        let Some(suffix) = entry.strip_prefix("cpu") else {
            continue;
        };
        let Ok(cpu_id) = suffix.parse::<u32>() else {
            continue;
        };
        let cpufreq_dir = cpu_root.join(&entry).join("cpufreq");
        if !cpufreq_dir.exists() {
            continue;
        }
        cores.push(LinuxCpuCoreFreq {
            cpu_id,
            scaling_governor: read_trimmed(&cpufreq_dir.join("scaling_governor")),
            scaling_driver: read_trimmed(&cpufreq_dir.join("scaling_driver")),
            cur_khz: read_u64(&cpufreq_dir.join("scaling_cur_freq"))
                .or_else(|| read_u64(&cpufreq_dir.join("cpuinfo_cur_freq"))),
            min_khz: read_u64(&cpufreq_dir.join("scaling_min_freq"))
                .or_else(|| read_u64(&cpufreq_dir.join("cpuinfo_min_freq"))),
            max_khz: read_u64(&cpufreq_dir.join("scaling_max_freq"))
                .or_else(|| read_u64(&cpufreq_dir.join("cpuinfo_max_freq"))),
            base_khz: read_u64(&cpufreq_dir.join("base_frequency")),
        });
    }
    cores.sort_by_key(|c| c.cpu_id);

    let mut numa_nodes = Vec::new();
    let node_root = root.join("sys/devices/system/node");
    for entry in read_dir_names(&node_root) {
        if let Some(suffix) = entry.strip_prefix("node")
            && let Ok(node_id) = suffix.parse::<u32>()
        {
            numa_nodes.push(node_id);
        }
    }
    numa_nodes.sort();

    let mut vulnerabilities = BTreeMap::new();
    let vuln_dir = cpu_root.join("vulnerabilities");
    for name in read_dir_names(&vuln_dir) {
        if let Some(status) = read_trimmed(&vuln_dir.join(&name)) {
            vulnerabilities.insert(name, status);
        }
    }

    LinuxCpuExtInfo {
        smt_active,
        smt_control,
        numa_nodes,
        cores,
        vulnerabilities,
    }
}

/// Parses `/proc/meminfo` into [`LinuxMeminfoExt`].
pub fn parse_meminfo(content: &str) -> LinuxMeminfoExt {
    let mut info = LinuxMeminfoExt::default();
    for line in content.lines() {
        let Some((key, rest)) = line.split_once(':') else {
            continue;
        };
        let Some(num_str) = rest.split_whitespace().next() else {
            continue;
        };
        let Ok(val) = num_str.parse::<u64>() else {
            continue;
        };
        match key.trim() {
            "MemTotal" => info.mem_total_kb = val,
            "MemFree" => info.mem_free_kb = val,
            "MemAvailable" => info.mem_available_kb = val,
            "Buffers" => info.buffers_kb = val,
            "Cached" => info.cached_kb = val,
            "Slab" => info.slab_kb = val,
            "SReclaimable" => info.s_reclaimable_kb = val,
            "Shmem" => info.shmem_kb = val,
            "Active" => info.active_kb = val,
            "Inactive" => info.inactive_kb = val,
            "SwapTotal" => info.swap_total_kb = val,
            "SwapFree" => info.swap_free_kb = val,
            "HugePages_Total" => info.hugepages_total = val,
            "HugePages_Free" => info.hugepages_free = val,
            "Hugepagesize" => info.hugepagesize_kb = val,
            _ => {},
        }
    }
    info
}

/// Parses `/proc/cpuinfo` across x86_64, ARM64, and RISC-V formats.
pub fn parse_cpuinfo(content: &str) -> ParsedProcCpuinfo {
    let mut vendor: Option<String> = None;
    let mut model_name: Option<String> = None;
    let mut logical_cores = 0u32;
    let mut reported_cpu_cores: Option<u32> = None;
    let mut mhz_sum = 0.0f64;
    let mut mhz_count = 0u32;
    let mut cache_size_bytes: Option<u64> = None;
    let mut feature_set = std::collections::BTreeSet::new();

    let mut phys_core_pairs = std::collections::BTreeSet::new();
    let mut cur_phys_id: Option<u32> = None;
    let mut cur_core_id: Option<u32> = None;

    let flush_pair = |phys: &mut Option<u32>,
                      core: &mut Option<u32>,
                      pairs: &mut std::collections::BTreeSet<(u32, u32)>| {
        if let (Some(p), Some(c)) = (*phys, *core) {
            pairs.insert((p, c));
        }
        *phys = None;
        *core = None;
    };

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            flush_pair(&mut cur_phys_id, &mut cur_core_id, &mut phys_core_pairs);
            continue;
        }
        let Some((key, val)) = line.split_once(':') else {
            continue;
        };
        let key = key.trim();
        let val = val.trim();
        match key {
            "processor" => {
                logical_cores = logical_cores.saturating_add(1);
            },
            "vendor_id" | "CPU implementer" => {
                if vendor.is_none() && !val.is_empty() {
                    vendor = Some(val.to_owned());
                }
            },
            "model name" | "Model Name" | "Hardware" | "uarch" => {
                if model_name.is_none() && !val.is_empty() {
                    model_name = Some(val.to_owned());
                }
            },
            "cpu MHz" => {
                if let Ok(mhz) = val.parse::<f64>()
                    && mhz.is_finite()
                    && mhz > 0.0
                {
                    mhz_sum += mhz;
                    mhz_count += 1;
                }
            },
            "cache size" => {
                if cache_size_bytes.is_none() {
                    cache_size_bytes = parse_size_string_bytes(val);
                }
            },
            "cpu cores" => {
                if reported_cpu_cores.is_none() {
                    reported_cpu_cores = val.parse::<u32>().ok().filter(|&v| v > 0);
                }
            },
            "physical id" => {
                cur_phys_id = val.parse::<u32>().ok();
            },
            "core id" => {
                cur_core_id = val.parse::<u32>().ok();
            },
            "flags" | "Features" | "isa" => {
                for flag in val.split_whitespace() {
                    feature_set.insert(flag.to_owned());
                }
            },
            _ => {},
        }
    }
    flush_pair(&mut cur_phys_id, &mut cur_core_id, &mut phys_core_pairs);

    let physical_cores = if !phys_core_pairs.is_empty() {
        Some(phys_core_pairs.len() as u32)
    } else {
        reported_cpu_cores
    };

    let avg_mhz = if mhz_count > 0 {
        Some(mhz_sum / f64::from(mhz_count))
    } else {
        None
    };

    ParsedProcCpuinfo {
        vendor,
        model_name,
        logical_cores,
        physical_cores,
        avg_mhz,
        cache_size_bytes,
        features: feature_set.into_iter().collect(),
    }
}

/// Parses a human-readable cache size string such as `"32K"`, `"512 KB"`, `"64M"`, or `"1024"`.
pub(crate) fn parse_size_string_bytes(raw: &str) -> Option<u64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let digits_end = trimmed
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(trimmed.len());
    let num: u64 = trimmed[..digits_end].parse().ok()?;
    let unit = trimmed[digits_end..].trim().to_ascii_uppercase();
    let mult: u64 = match unit.as_str() {
        "" | "B" => 1,
        "K" | "KB" | "KIB" => 1024,
        "M" | "MB" | "MIB" => 1024 * 1024,
        "G" | "GB" | "GIB" => 1024 * 1024 * 1024,
        _ => return None,
    };
    num.checked_mul(mult)
}

/// Reads L1i, L1d, L2, and L3 cache sizes in bytes from `/sys/devices/system/cpu/cpu0/cache/index*`.
#[cfg(target_os = "linux")]
pub(crate) fn collect_cpu_caches_at(
    cpu0_cache_dir: &Path,
) -> (Option<u64>, Option<u64>, Option<u64>, Option<u64>) {
    let mut l1i = None;
    let mut l1d = None;
    let mut l2 = None;
    let mut l3 = None;

    for entry in read_dir_names(cpu0_cache_dir) {
        if !entry.starts_with("index") {
            continue;
        }
        let dir = cpu0_cache_dir.join(&entry);
        let Some(level) = read_u32(&dir.join("level")) else {
            continue;
        };
        let Some(size_raw) = read_trimmed(&dir.join("size")) else {
            continue;
        };
        let Some(bytes) = parse_size_string_bytes(&size_raw) else {
            continue;
        };
        let cache_type = read_trimmed(&dir.join("type")).unwrap_or_default();
        match (level, cache_type.as_str()) {
            (1, "Instruction") => l1i = Some(bytes),
            (1, "Data") => l1d = Some(bytes),
            (2, _) => l2 = Some(bytes),
            (3, _) => l3 = Some(bytes),
            _ => {},
        }
    }

    (l1i, l1d, l2, l3)
}

/// Strictly parses positional `/proc/stat` CPU counters without shifting columns on bad tokens.
/// Per Linux `proc_stat(5)`, `guest` (col 8) and `guest_nice` (col 9) are already included in
/// `user` (col 0) and `nice` (col 1), so only the first 8 independent columns form total CPU time.
fn parse_proc_stat_counters<'a>(parts: impl Iterator<Item = &'a str>) -> Option<(u64, u64)> {
    let mut cols = [0u64; 8];
    let mut count = 0usize;
    for tok in parts.take(8) {
        let val = tok.parse::<u64>().ok()?;
        cols[count] = val;
        count += 1;
    }
    if count < 4 {
        return None;
    }
    let idle = cols[3].checked_add(cols[4])?;
    let total = cols[..count].iter().copied().try_fold(0u64, u64::checked_add)?;
    let busy = total.saturating_sub(idle);
    Some((busy, total))
}

/// Parses `/proc/stat` into total/per-core CPU counters and `btime`.
pub fn parse_proc_stat(content: &str) -> ParsedProcStat {
    let mut out = ParsedProcStat::default();
    for line in content.lines() {
        let mut parts = line.split_whitespace();
        let Some(tag) = parts.next() else {
            continue;
        };
        if tag == "btime" {
            out.boot_time_secs = parts.next().and_then(|s| s.parse::<u64>().ok());
            continue;
        }
        if !tag.starts_with("cpu") {
            continue;
        }
        let Some(counters) = parse_proc_stat_counters(parts) else {
            continue;
        };
        if tag == "cpu" {
            out.total = Some(counters);
        } else if tag[3..].parse::<u32>().is_ok() {
            out.per_core.push(counters);
        }
    }
    out
}

/// Parses per-CPU `/proc/stat` counters keyed by explicit logical CPU ID.
#[cfg(target_os = "linux")]
pub(crate) fn parse_proc_stat_by_cpu_id(content: &str) -> (Option<(u64, u64)>, BTreeMap<u32, (u64, u64)>) {
    let mut total_all = None;
    let mut by_id = BTreeMap::new();
    for line in content.lines() {
        let mut parts = line.split_whitespace();
        let Some(tag) = parts.next() else {
            continue;
        };
        if !tag.starts_with("cpu") {
            continue;
        }
        let Some(counters) = parse_proc_stat_counters(parts) else {
            continue;
        };
        if tag == "cpu" {
            total_all = Some(counters);
        } else if let Ok(cpu_id) = tag[3..].parse::<u32>() {
            by_id.insert(cpu_id, counters);
        }
    }
    (total_all, by_id)
}

/// Parses `/proc/mounts` lines with octal path escapes decoded.
pub fn parse_proc_mounts(content: &str) -> Vec<ParsedProcMount> {
    parse_proc_mounts_raw(content.as_bytes())
        .into_iter()
        .map(|(source, target, fs_type, options)| ParsedProcMount {
            source: String::from_utf8_lossy(&source).into_owned(),
            target: String::from_utf8_lossy(&target).into_owned(),
            fs_type,
            options,
        })
        .collect()
}

/// Parses `/proc/mounts` preserving raw non-UTF-8 byte paths for `statvfs(2)`.
pub(crate) fn parse_proc_mounts_raw(content: &[u8]) -> Vec<(Vec<u8>, Vec<u8>, String, String)> {
    let mut mounts = Vec::new();
    for line in content.split(|&b| b == b'\n') {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        // `/proc/mounts` separates fields with ASCII spaces/tabs; preserve Unicode whitespace like U+00A0.
        let mut parts = line.split(|&b| b == b' ' || b == b'\t').filter(|s| !s.is_empty());
        let (Some(source), Some(target), Some(fs_type), Some(options)) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        mounts.push((
            unescape_proc_mount_bytes(source),
            unescape_proc_mount_bytes(target),
            String::from_utf8_lossy(fs_type).into_owned(),
            String::from_utf8_lossy(options).into_owned(),
        ));
    }
    mounts
}

fn unescape_proc_mount_bytes(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\'
            && i + 3 < bytes.len()
            && bytes[i + 1..i + 4].iter().all(|b| (b'0'..=b'7').contains(b))
            && let Ok(octal) = std::str::from_utf8(&bytes[i + 1..i + 4])
            && let Ok(val) = u8::from_str_radix(octal, 8)
        {
            out.push(val);
            i += 4;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    out
}

/// Enumerates PCI devices from `pci_dir` (typically `/sys/bus/pci/devices`).
pub fn collect_pci_at(pci_dir: &Path) -> Vec<LinuxPciDevice> {
    let mut devices = Vec::new();
    for address in read_dir_names(pci_dir) {
        let dev_dir = pci_dir.join(&address);
        let (Some(vendor_id), Some(device_id)) =
            (read_hex_u32(&dev_dir.join("vendor")), read_hex_u32(&dev_dir.join("device")))
        else {
            continue;
        };
        let class_code = read_hex_u32(&dev_dir.join("class")).unwrap_or(0);
        let subsystem_vendor_id = read_hex_u32(&dev_dir.join("subsystem_vendor"));
        let subsystem_device_id = read_hex_u32(&dev_dir.join("subsystem_device"));
        let revision = read_hex_u16(&dev_dir.join("revision"));
        let driver = read_symlink_basename(&dev_dir.join("driver"));
        let iommu_group = read_symlink_basename(&dev_dir.join("iommu_group")).and_then(|s| s.parse().ok());

        devices.push(LinuxPciDevice {
            address,
            vendor_id,
            device_id,
            subsystem_vendor_id,
            subsystem_device_id,
            class_code,
            revision,
            driver,
            iommu_group,
        });
    }
    devices
}

/// Enumerates USB devices from `usb_dir` (typically `/sys/bus/usb/devices`).
pub fn collect_usb_at(usb_dir: &Path) -> Vec<LinuxUsbDevice> {
    let mut devices = Vec::new();
    for sys_name in read_dir_names(usb_dir) {
        // Interface nodes look like `1-2:1.0`; skip them so we only list USB devices.
        if sys_name.contains(':') {
            continue;
        }
        let dev_dir = usb_dir.join(&sys_name);
        let (Some(vendor_id), Some(product_id)) = (
            read_hex_u16(&dev_dir.join("idVendor")),
            read_hex_u16(&dev_dir.join("idProduct")),
        ) else {
            continue;
        };
        let bus_num = read_u32(&dev_dir.join("busnum"))
            .and_then(|v| u16::try_from(v).ok())
            .unwrap_or(0);
        let dev_num = read_u32(&dev_dir.join("devnum"))
            .and_then(|v| u16::try_from(v).ok())
            .unwrap_or(0);
        let device_class = read_hex_u16(&dev_dir.join("bDeviceClass")).unwrap_or(0);

        devices.push(LinuxUsbDevice {
            sys_name,
            bus_num,
            dev_num,
            vendor_id,
            product_id,
            manufacturer: read_trimmed(&dev_dir.join("manufacturer")),
            product: read_trimmed(&dev_dir.join("product")),
            serial: read_trimmed(&dev_dir.join("serial")),
            speed_mbps: read_trimmed(&dev_dir.join("speed")),
            device_class,
            max_power: read_trimmed(&dev_dir.join("bMaxPower")),
        });
    }
    devices
}

/// Enumerates DRM cards and attached connectors from `drm_dir` (typically `/sys/class/drm`).
pub fn collect_drm_at(drm_dir: &Path) -> Vec<LinuxDrmCard> {
    let entries = read_dir_names(drm_dir);
    let mut cards = Vec::new();

    for entry in &entries {
        if !entry.starts_with("card") || entry.contains('-') {
            continue;
        }
        let card_num = &entry["card".len()..];
        if card_num.is_empty() || !card_num.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let card_dir = drm_dir.join(entry);
        let dev_dir = card_dir.join("device");

        let driver = read_symlink_basename(&dev_dir.join("driver"));
        let pci_slot = read_symlink_basename(&dev_dir)
            .filter(|s| s.contains(':'))
            .or_else(|| {
                read_text(&dev_dir.join("uevent")).and_then(|uevent| {
                    uevent
                        .lines()
                        .find_map(|l| l.strip_prefix("PCI_SLOT_NAME=").map(|v| v.trim().to_owned()))
                })
            });
        let vendor_id = read_hex_u32(&dev_dir.join("vendor"));
        let device_id = read_hex_u32(&dev_dir.join("device"));
        let vram_total_bytes = read_u64(&dev_dir.join("mem_info_vram_total"));
        let vram_used_bytes = read_u64(&dev_dir.join("mem_info_vram_used"));

        let prefix = format!("{entry}-");
        let mut connectors = Vec::new();
        for conn_entry in &entries {
            let Some(conn_name) = conn_entry.strip_prefix(&prefix) else {
                continue;
            };
            let conn_dir = drm_dir.join(conn_entry);
            let Some(status) = read_trimmed(&conn_dir.join("status")) else {
                continue;
            };
            let enabled = read_trimmed(&conn_dir.join("enabled"));
            let dpms = read_trimmed(&conn_dir.join("dpms"));
            let modes = read_text(&conn_dir.join("modes"))
                .map(|raw| {
                    raw.lines()
                        .map(str::trim)
                        .filter(|l| !l.is_empty())
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default();

            connectors.push(LinuxDrmConnector {
                name: conn_name.to_owned(),
                status,
                enabled,
                dpms,
                modes,
            });
        }

        cards.push(LinuxDrmCard {
            card: entry.clone(),
            driver,
            pci_slot,
            vendor_id,
            device_id,
            vram_total_bytes,
            vram_used_bytes,
            connectors,
        });
    }

    cards
}

/// Enumerates `hwmon` sensor chips and their temperature/fan/electrical channels.
pub fn collect_hwmon_at(hwmon_dir: &Path) -> Vec<LinuxHwmonDevice> {
    let mut devices = Vec::new();
    for id in read_dir_names(hwmon_dir) {
        if !id.starts_with("hwmon") {
            continue;
        }
        let dir = hwmon_dir.join(&id);
        let name = read_trimmed(&dir.join("name")).unwrap_or_else(|| id.clone());
        let files = read_dir_names(&dir);
        let category = classify_hwmon_category(&name);

        let mut temps = Vec::new();
        let mut fans = Vec::new();
        let mut electrical = Vec::new();

        let is_channel_idx = |idx: &str| !idx.is_empty() && idx.chars().all(|c| c.is_ascii_digit());

        for file in &files {
            if let Some(prefix) = file.strip_suffix("_input") {
                if let Some(idx) = prefix.strip_prefix("temp").filter(|s| is_channel_idx(s)) {
                    if let Some(milli_c) = read_i64(&dir.join(file)) {
                        let label = read_trimmed(&dir.join(format!("temp{idx}_label")))
                            .map(|l| format!("{name} {l}"))
                            .unwrap_or_else(|| format!("{name} temp{idx}"));
                        let max_c = read_i64(&dir.join(format!("temp{idx}_max"))).map(|v| v as f64 / 1000.0);
                        let critical_c =
                            read_i64(&dir.join(format!("temp{idx}_crit"))).map(|v| v as f64 / 1000.0);
                        temps.push(ThermalSensorInfo {
                            label,
                            category: Some(category.to_owned()),
                            current_c: milli_c as f64 / 1000.0,
                            max_c,
                            critical_c,
                        });
                    }
                } else if let Some(idx) = prefix.strip_prefix("fan").filter(|s| is_channel_idx(s)) {
                    if let Some(rpm) = read_u32(&dir.join(file)) {
                        let label = read_trimmed(&dir.join(format!("fan{idx}_label")))
                            .map(|l| format!("{name} {l}"))
                            .unwrap_or_else(|| format!("{name} fan{idx}"));
                        fans.push(FanSensorInfo { label, rpm });
                    }
                } else if let Some(idx) = prefix.strip_prefix("in").filter(|s| is_channel_idx(s)) {
                    if let Some(milli_v) = read_i64(&dir.join(file)) {
                        let label = read_trimmed(&dir.join(format!("in{idx}_label")))
                            .map(|l| format!("{name} {l}"))
                            .unwrap_or_else(|| format!("{name} in{idx}"));
                        electrical.push(ElectricalSensorInfo {
                            label,
                            kind: "voltage".to_owned(),
                            value: milli_v as f64 / 1000.0,
                            unit: "V".to_owned(),
                        });
                    }
                } else if let Some(idx) = prefix.strip_prefix("curr").filter(|s| is_channel_idx(s)) {
                    if let Some(milli_a) = read_i64(&dir.join(file)) {
                        let label = read_trimmed(&dir.join(format!("curr{idx}_label")))
                            .map(|l| format!("{name} {l}"))
                            .unwrap_or_else(|| format!("{name} curr{idx}"));
                        electrical.push(ElectricalSensorInfo {
                            label,
                            kind: "current".to_owned(),
                            value: milli_a as f64 / 1000.0,
                            unit: "A".to_owned(),
                        });
                    }
                } else if let Some(idx) = prefix.strip_prefix("power").filter(|s| is_channel_idx(s))
                    && let Some(micro_w) = read_u64(&dir.join(file))
                {
                    let label = read_trimmed(&dir.join(format!("power{idx}_label")))
                        .map(|l| format!("{name} {l}"))
                        .unwrap_or_else(|| format!("{name} power{idx}"));
                    electrical.push(ElectricalSensorInfo {
                        label,
                        kind: "power".to_owned(),
                        value: micro_w as f64 / 1_000_000.0,
                        unit: "W".to_owned(),
                    });
                }
            } else if let Some(prefix) = file.strip_suffix("_average")
                && let Some(idx) = prefix.strip_prefix("power").filter(|s| is_channel_idx(s))
                && !files.iter().any(|f| f == &format!("power{idx}_input"))
                && let Some(micro_w) = read_u64(&dir.join(file))
            {
                let label = read_trimmed(&dir.join(format!("power{idx}_label")))
                    .map(|l| format!("{name} {l}"))
                    .unwrap_or_else(|| format!("{name} power{idx}"));
                electrical.push(ElectricalSensorInfo {
                    label,
                    kind: "power".to_owned(),
                    value: micro_w as f64 / 1_000_000.0,
                    unit: "W".to_owned(),
                });
            }
        }

        devices.push(LinuxHwmonDevice {
            id,
            name,
            temps,
            fans,
            electrical,
        });
    }
    devices
}

fn classify_hwmon_category(name: &str) -> &'static str {
    let lower = name.to_ascii_lowercase();
    if lower.contains("k10temp")
        || lower.contains("coretemp")
        || lower.contains("zenpower")
        || lower.contains("cpu")
    {
        "cpu"
    } else if lower.contains("amdgpu")
        || lower.contains("nouveau")
        || lower.contains("nvidia")
        || lower.contains("radeon")
        || lower.contains("i915")
        || lower == "xe"
    {
        "gpu"
    } else if lower.contains("nvme") || lower.contains("drivetemp") {
        "storage"
    } else if lower.contains("bat") || lower.contains("acpi") {
        "acpi"
    } else if lower.contains("iwlwifi") || lower.contains("r8169") || lower.contains("mt7921") {
        "network"
    } else {
        "board"
    }
}

/// Enumerates thermal zones under `thermal_dir` (typically `/sys/class/thermal`).
pub fn collect_thermal_zones_at(thermal_dir: &Path) -> Vec<LinuxThermalZone> {
    let mut zones = Vec::new();
    for entry in read_dir_names(thermal_dir) {
        if !entry.starts_with("thermal_zone") {
            continue;
        }
        let dir = thermal_dir.join(&entry);
        let Some(milli_c) = read_i64(&dir.join("temp")) else {
            continue;
        };
        let zone_type = read_trimmed(&dir.join("type")).unwrap_or_else(|| entry.clone());
        let mut trip_points_c = Vec::new();
        for file in read_dir_names(&dir) {
            if file.starts_with("trip_point_")
                && file.ends_with("_temp")
                && let Some(tp_mc) = read_i64(&dir.join(&file))
            {
                trip_points_c.push(tp_mc as f64 / 1000.0);
            }
        }
        zones.push(LinuxThermalZone {
            zone: entry,
            zone_type,
            temp_c: milli_c as f64 / 1000.0,
            trip_points_c,
        });
    }
    zones
}

/// Enumerates power supply entries under `power_dir` (typically `/sys/class/power_supply`).
pub fn collect_power_supplies_at(power_dir: &Path) -> Vec<LinuxPowerSupply> {
    let mut supplies = Vec::new();
    for name in read_dir_names(power_dir) {
        let dir = power_dir.join(&name);
        if !dir.is_dir() {
            continue;
        }
        supplies.push(LinuxPowerSupply {
            name,
            supply_type: read_trimmed(&dir.join("type")),
            status: read_trimmed(&dir.join("status")),
            online: read_u32(&dir.join("online")).map(|v| v != 0),
            present: read_u32(&dir.join("present")).map(|v| v != 0),
            capacity_percent: read_u32(&dir.join("capacity")).and_then(|v| u16::try_from(v).ok()),
            usb_type: read_trimmed(&dir.join("usb_type")),
            manufacturer: read_trimmed(&dir.join("manufacturer")),
            model_name: read_trimmed(&dir.join("model_name")),
            technology: read_trimmed(&dir.join("technology")),
            voltage_now_uv: read_u64(&dir.join("voltage_now")),
            current_now_ua: read_i64(&dir.join("current_now")),
            power_now_uw: read_u64(&dir.join("power_now")),
            energy_now_uwh: read_u64(&dir.join("energy_now")),
            energy_full_uwh: read_u64(&dir.join("energy_full")),
            energy_full_design_uwh: read_u64(&dir.join("energy_full_design")),
            charge_now_uah: read_u64(&dir.join("charge_now")),
            charge_full_uah: read_u64(&dir.join("charge_full")),
            charge_full_design_uah: read_u64(&dir.join("charge_full_design")),
            cycle_count: read_u32(&dir.join("cycle_count")),
            temp_tenth_c: read_i64(&dir.join("temp")),
        });
    }
    supplies
}

/// Enumerates block devices under `block_dir` (typically `/sys/block`).
pub fn collect_block_devices_at(block_dir: &Path) -> Vec<LinuxBlockDevice> {
    let mut devices = Vec::new();
    for name in read_dir_names(block_dir) {
        let dir = block_dir.join(&name);
        let size_sectors = read_u64(&dir.join("size")).unwrap_or(0);
        let queue_dir = dir.join("queue");
        let dev_dir = dir.join("device");

        let scheduler = read_trimmed(&queue_dir.join("scheduler")).map(|raw| {
            // Active scheduler is enclosed in brackets: `none [mq-deadline] bfq`.
            raw.split_whitespace()
                .find_map(|tok| tok.strip_prefix('[').and_then(|t| t.strip_suffix(']')))
                .map(str::to_owned)
                .unwrap_or(raw)
        });

        devices.push(LinuxBlockDevice {
            name,
            size_bytes: size_sectors.saturating_mul(512),
            rotational: read_u32(&queue_dir.join("rotational")).map(|v| v != 0),
            removable: read_u32(&dir.join("removable")).is_some_and(|v| v != 0),
            read_only: read_u32(&dir.join("ro")).is_some_and(|v| v != 0),
            scheduler,
            logical_block_size: read_u32(&queue_dir.join("logical_block_size")),
            physical_block_size: read_u32(&queue_dir.join("physical_block_size")),
            model: read_trimmed(&dev_dir.join("model")),
            serial: read_trimmed(&dev_dir.join("serial")),
            vendor: read_trimmed(&dev_dir.join("vendor")),
            transport: read_trimmed(&dev_dir.join("transport")),
        });
    }
    devices
}

/// Reads Device Tree model, compatible strings, and serial number from `dt_dir` (`/proc/device-tree`).
pub fn collect_device_tree_at(dt_dir: &Path) -> Option<LinuxDeviceTreeInfo> {
    if !dt_dir.exists() {
        return None;
    }
    let model = read_trimmed(&dt_dir.join("model"));
    let serial_number = read_trimmed(&dt_dir.join("serial-number"));
    let compatible = read_text(&dt_dir.join("compatible"))
        .map(|raw| {
            raw.split('\0')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    if model.is_none() && compatible.is_empty() && serial_number.is_none() {
        return None;
    }

    Some(LinuxDeviceTreeInfo {
        model,
        compatible,
        serial_number,
    })
}
