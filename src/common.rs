//! Unified, cross-platform normalized hardware and device telemetry models.

#![forbid(unsafe_code)]

#[cfg(feature = "nsh")]
use nsh_core::element::{JsObject, PropEnum};
use serde::{Deserialize, Serialize};

use crate::ext::PlatformExt;

/// Target platform identity and subsystem availability metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct PlatformInfo {
    /// Target operating system identifier (`"linux"`, `"macos"`, `"windows"`, `"ios"`, `"android"`, `"web"`, ...).
    pub os: String,
    /// Target OS family (`"unix"`, `"windows"`, `"wasm"`, ...).
    pub family: String,
    /// Target CPU architecture (`"x86_64"`, `"aarch64"`, `"wasm32"`, ...).
    pub arch: String,
    /// Native pointer width in bits (`32` or `64`).
    pub pointer_width: u16,
    /// Target byte order (`"little"` or `"big"`).
    pub endianness: String,
    /// Available hardware telemetry subsystems on this target.
    pub subsystems: Vec<String>,
}

/// Cross-platform system, OS, firmware, and virtualization identity.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct SystemInfo {
    /// Hostname reported by the OS.
    pub hostname: Option<String>,
    /// Short OS name (for example `"Linux"`, `"macOS"`, `"Windows"`).
    pub os_name: String,
    /// Human-readable OS display name (for example `"NixOS 26.11"` or `"macOS 15.3"`).
    pub os_pretty_name: Option<String>,
    /// OS version identifier.
    pub os_version: Option<String>,
    /// Kernel release or version string.
    pub kernel_version: Option<String>,
    /// OS build identifier, where reported.
    pub build_version: Option<String>,
    /// CPU architecture identifier.
    pub arch: String,
    /// System uptime in seconds since boot.
    pub uptime_secs: Option<u64>,
    /// Boot timestamp as Unix epoch seconds (UTC).
    pub boot_timestamp_secs: Option<u64>,
    /// Chassis form factor (for example `"Desktop"`, `"Laptop"`, `"Rack Mount Chassis"`).
    pub chassis_type: Option<String>,
    /// Hardware system vendor / manufacturer.
    pub vendor: Option<String>,
    /// Hardware product or model name.
    pub product_name: Option<String>,
    /// Hardware product version or revision.
    pub product_version: Option<String>,
    /// Motherboard / baseboard vendor.
    pub board_vendor: Option<String>,
    /// Motherboard / baseboard model name.
    pub board_name: Option<String>,
    /// Firmware / BIOS vendor.
    pub bios_vendor: Option<String>,
    /// Firmware / BIOS version.
    pub bios_version: Option<String>,
    /// Firmware / BIOS release date string.
    pub bios_date: Option<String>,
    /// Detected virtualization, container, or translation environment hint (for example `"docker"`, `"kvm"`, `"rosetta2"`).
    pub virtualization: Option<String>,
}

/// Cross-platform CPU topology, frequency, cache, features, load, and thermal telemetry.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct CpuInfo {
    /// CPU vendor identifier (for example `"GenuineIntel"`, `"AuthenticAMD"`, `"Apple"`).
    pub vendor: Option<String>,
    /// Processor brand string (for example `"AMD Ryzen 9 9950X 16-Core Processor"`).
    pub brand: Option<String>,
    /// Normalized model name when separate from brand.
    pub model_name: Option<String>,
    /// Number of physical CPU cores.
    pub physical_cores: Option<u32>,
    /// Number of logical CPU threads visible to the OS.
    pub logical_cores: u32,
    /// Base / nominal clock frequency in MHz.
    pub base_mhz: Option<f64>,
    /// Current / average observed clock frequency in MHz.
    pub current_mhz: Option<f64>,
    /// Maximum / boost clock frequency in MHz.
    pub max_mhz: Option<f64>,
    /// L1 instruction cache size in bytes (per core or system-reported).
    pub l1_instruction_cache_bytes: Option<u64>,
    /// L1 data cache size in bytes (per core or system-reported).
    pub l1_data_cache_bytes: Option<u64>,
    /// L2 cache size in bytes.
    pub l2_cache_bytes: Option<u64>,
    /// L3 cache size in bytes.
    pub l3_cache_bytes: Option<u64>,
    /// Sorted list of CPU architecture feature flags (for example `"avx2"`, `"neon"`, `"aes"`).
    pub features: Vec<String>,
    /// 1-minute system load average.
    pub load_average_1m: Option<f64>,
    /// 5-minute system load average.
    pub load_average_5m: Option<f64>,
    /// 15-minute system load average.
    pub load_average_15m: Option<f64>,
    /// Overall CPU utilization percentage (`0.0..=100.0`) when measurable.
    pub usage_percent: Option<f64>,
    /// Per-logical-core utilization percentages (`0.0..=100.0`) when measurable.
    pub per_core_usage_percent: Vec<f64>,
    /// Primary CPU package or core temperature in degrees Celsius.
    pub temperature_c: Option<f64>,
}

/// Physical memory module (DIMM / SO-DIMM / soldered bank) descriptor.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct MemoryModuleInfo {
    /// Physical slot / device locator label (for example `"DIMM_A1"`).
    pub slot: Option<String>,
    /// Bank locator label (for example `"BANK 0"`).
    pub bank_locator: Option<String>,
    /// Installed module capacity in bytes.
    pub capacity_bytes: Option<u64>,
    /// Configured or rated memory transfer speed in MHz / MT/s.
    pub speed_mhz: Option<u32>,
    /// Memory technology string (for example `"DDR5"`, `"LPDDR5"`).
    pub memory_type: Option<String>,
    /// Memory module manufacturer.
    pub manufacturer: Option<String>,
    /// Manufacturer part number.
    pub part_number: Option<String>,
}

/// System RAM, swap, page size, and installed physical memory modules.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct MemoryInfo {
    /// Total physical RAM in bytes.
    pub total_bytes: u64,
    /// Available physical RAM in bytes.
    pub available_bytes: u64,
    /// Used physical RAM in bytes.
    pub used_bytes: u64,
    /// Completely free physical RAM in bytes.
    pub free_bytes: u64,
    /// Total configured swap space in bytes.
    pub swap_total_bytes: u64,
    /// Used swap space in bytes.
    pub swap_used_bytes: u64,
    /// Free swap space in bytes.
    pub swap_free_bytes: u64,
    /// OS virtual memory page size in bytes.
    pub page_size_bytes: Option<u64>,
    /// Installed physical memory modules when exposed by firmware/SMBIOS.
    pub modules: Vec<MemoryModuleInfo>,
}

/// Storage device media classification.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "nsh", derive(PropEnum))]
pub enum DiskKind {
    /// Solid-state drive (SATA/SAS/USB flash).
    Ssd,
    /// Mechanical spinning hard disk drive.
    Hdd,
    /// NVMe solid-state drive.
    Nvme,
    /// Virtual, loop, RAM, or network-backed volume.
    Virtual,
    /// Unknown or unclassified media kind.
    #[default]
    Unknown,
}

/// Mounted filesystem volume or block storage device.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct DiskInfo {
    /// Volume or block device name.
    pub name: String,
    /// Backing device path (for example `"/dev/nvme0n1p2"` or `"\\\\.\\C:"`).
    pub device_path: Option<String>,
    /// Mount point path (for example `"/"` or `"C:\\"`).
    pub mount_point: Option<String>,
    /// Filesystem type (for example `"ext4"`, `"btrfs"`, `"apfs"`, `"NTFS"`).
    pub fs_type: Option<String>,
    /// Total capacity in bytes.
    pub total_bytes: u64,
    /// Available bytes for unprivileged callers.
    pub available_bytes: u64,
    /// Used bytes (`total_bytes - available_bytes` or filesystem-reported used bytes).
    pub used_bytes: u64,
    /// Whether the underlying media is removable.
    pub removable: bool,
    /// Storage media classification.
    pub kind: DiskKind,
    /// Whether the volume is mounted read-only.
    pub read_only: bool,
    /// Storage hardware model string, if available.
    pub model: Option<String>,
    /// Storage hardware serial string, if available.
    pub serial: Option<String>,
}

/// Graphics adapter / GPU descriptor.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct GpuInfo {
    /// Adapter display name or DRM card identifier.
    pub name: String,
    /// Resolved vendor name (for example `"AMD"`, `"NVIDIA"`, `"Intel"`, `"Apple"`).
    pub vendor: Option<String>,
    /// PCI vendor ID when available (for example `0x1002`, `0x10DE`, `0x8086`).
    pub vendor_id: Option<u32>,
    /// PCI device ID when available.
    pub device_id: Option<u32>,
    /// Active kernel or userspace graphics driver name.
    pub driver: Option<String>,
    /// Dedicated video memory capacity in bytes, if reported.
    pub vram_bytes: Option<u64>,
    /// Bus or PCI slot address (for example `"0000:01:00.0"`).
    pub bus_slot: Option<String>,
}

/// Connected display / monitor descriptor.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct DisplayInfo {
    /// Display or connector name (for example `"DP-1"`, `"Built-in Retina Display"`, `"\\\\.\\DISPLAY1"`).
    pub name: String,
    /// Active horizontal resolution in pixels.
    pub width_px: Option<u32>,
    /// Active vertical resolution in pixels.
    pub height_px: Option<u32>,
    /// Logical-to-physical display scale factor.
    pub scale_factor: Option<f64>,
    /// Estimated or OS-reported dots per inch.
    pub dpi: Option<f64>,
    /// Active vertical refresh rate in Hz.
    pub refresh_rate_hz: Option<f64>,
    /// Whether this monitor is the primary display.
    pub primary: bool,
    /// Bits per pixel / color depth, when reported.
    pub bit_depth: Option<u16>,
}

/// Network interface link classification.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "nsh", derive(PropEnum))]
pub enum NetworkInterfaceKind {
    /// Wired Ethernet adapter.
    Ethernet,
    /// Wireless LAN (802.11 Wi-Fi) adapter.
    Wifi,
    /// Host loopback interface (`lo`, `lo0`).
    Loopback,
    /// Cellular WWAN / modem interface.
    Cellular,
    /// VPN / tunnel interface (`tun`, `tap`, `wg`, `utun`, `tailscale`).
    Vpn,
    /// Virtual bridge, veth, container, or hypervisor interface.
    Virtual,
    /// Other or unclassified interface kind.
    #[default]
    Other,
}

/// Network interface configuration and traffic statistics.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct NetworkInterfaceInfo {
    /// Interface name (for example `"en0"`, `"eth0"`, `"eno1"`, `"lo"`).
    pub name: String,
    /// Classified link type.
    pub kind: NetworkInterfaceKind,
    /// Hardware MAC address formatted as lowercase colon-separated hex (`"aa:bb:cc:dd:ee:ff"`).
    pub mac: Option<String>,
    /// Assigned IPv4 addresses.
    pub ipv4: Vec<String>,
    /// Assigned IPv6 addresses.
    pub ipv6: Vec<String>,
    /// Maximum Transmission Unit in bytes.
    pub mtu: Option<u32>,
    /// Link speed in megabits per second, when reported.
    pub speed_mbps: Option<u64>,
    /// Whether the interface is administratively up.
    pub is_up: bool,
    /// Whether the interface has active carrier / running state.
    pub is_running: bool,
    /// Cumulative received bytes.
    pub rx_bytes: u64,
    /// Cumulative transmitted bytes.
    pub tx_bytes: u64,
    /// Cumulative received packets.
    pub rx_packets: u64,
    /// Cumulative transmitted packets.
    pub tx_packets: u64,
}

/// Current host power supply source.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "nsh", derive(PropEnum))]
pub enum PowerSource {
    /// Powered from mains AC / external adapter.
    Ac,
    /// Running on internal battery power.
    Battery,
    /// Powered from an uninterruptible power supply.
    Ups,
    /// Unable to determine active power source.
    #[default]
    Unknown,
}

/// Battery charge state.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "nsh", derive(PropEnum))]
pub enum BatteryState {
    /// Battery is actively charging.
    Charging,
    /// Battery is actively discharging.
    Discharging,
    /// Battery is fully charged.
    Full,
    /// Battery is connected to external power but not charging.
    NotCharging,
    /// Battery is depleted.
    Empty,
    /// Battery state could not be determined.
    #[default]
    Unknown,
}

/// Detailed telemetry for a single system battery.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct BatteryInfo {
    /// OS battery identifier (for example `"BAT0"`, `"InternalBattery-0"`).
    pub name: String,
    /// Current charging/discharging state.
    pub state: BatteryState,
    /// State of charge percentage (`0.0..=100.0`).
    pub percentage: Option<f64>,
    /// Present terminal voltage in millivolts (`mV`).
    pub voltage_mv: Option<f64>,
    /// Instantaneous charge/discharge power in milliwatts (`mW`).
    pub power_mw: Option<f64>,
    /// Current stored energy in milliwatt-hours (`mWh`).
    pub energy_now_mwh: Option<f64>,
    /// Last full-charge capacity in milliwatt-hours (`mWh`).
    pub energy_full_mwh: Option<f64>,
    /// Factory design capacity in milliwatt-hours (`mWh`).
    pub energy_design_mwh: Option<f64>,
    /// Battery health percentage (`energy_full / energy_design * 100`).
    pub health_percent: Option<f64>,
    /// Charge cycle count.
    pub cycle_count: Option<u32>,
    /// Battery pack temperature in degrees Celsius.
    pub temperature_c: Option<f64>,
    /// Estimated seconds remaining until empty while discharging.
    pub time_to_empty_secs: Option<u64>,
    /// Estimated seconds remaining until full while charging.
    pub time_to_full_secs: Option<u64>,
    /// Battery manufacturer name.
    pub manufacturer: Option<String>,
    /// Battery model name.
    pub model: Option<String>,
}

/// Host power supply and battery summary.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct PowerInfo {
    /// Active power source classification.
    pub source: PowerSource,
    /// Whether external AC power is currently connected.
    pub on_ac_power: Option<bool>,
    /// Detected batteries.
    pub batteries: Vec<BatteryInfo>,
}

/// Temperature sensor reading in degrees Celsius.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct ThermalSensorInfo {
    /// Sensor display label.
    pub label: String,
    /// Sensor category (for example `"cpu"`, `"gpu"`, `"nvme"`, `"acpi"`, `"battery"`).
    pub category: Option<String>,
    /// Current temperature in degrees Celsius.
    pub current_c: f64,
    /// High / maximum operating threshold in degrees Celsius.
    pub max_c: Option<f64>,
    /// Critical shutdown threshold in degrees Celsius.
    pub critical_c: Option<f64>,
}

/// Cooling fan speed sensor reading.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct FanSensorInfo {
    /// Fan sensor label.
    pub label: String,
    /// Measured rotational speed in RPM.
    pub rpm: u32,
}

/// Voltage, power, or current hardware monitor reading.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct ElectricalSensorInfo {
    /// Sensor display label.
    pub label: String,
    /// Measurement kind (`"voltage"`, `"power"`, or `"current"`).
    pub kind: String,
    /// Measured numeric value in [`Self::unit`].
    pub value: f64,
    /// Unit symbol (`"V"`, `"W"`, or `"A"`).
    pub unit: String,
}

/// Aggregated thermal, fan, and electrical hardware sensor readings.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct SensorsInfo {
    /// Temperature sensors.
    pub thermals: Vec<ThermalSensorInfo>,
    /// Cooling fan speed sensors.
    pub fans: Vec<FanSensorInfo>,
    /// Voltage, power, and current sensors.
    pub electrical: Vec<ElectricalSensorInfo>,
}

/// Summarized PCI device entry.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct PciDeviceSummary {
    /// PCI domain:bus:slot.function address (for example `"0000:01:00.0"`).
    pub address: String,
    /// 16-bit PCI vendor ID.
    pub vendor_id: u32,
    /// 16-bit PCI device ID.
    pub device_id: u32,
    /// 24-bit PCI class/subclass/prog-if code.
    pub class_code: u32,
    /// Bound kernel driver name, if any.
    pub driver: Option<String>,
    /// Human-readable class or device summary.
    pub description: Option<String>,
}

/// Summarized USB device entry.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct UsbDeviceSummary {
    /// USB bus number.
    pub bus: u16,
    /// USB device number on the bus.
    pub device: u16,
    /// 16-bit USB vendor ID.
    pub vendor_id: u16,
    /// 16-bit USB product ID.
    pub product_id: u16,
    /// Manufacturer string descriptor, if exposed without device I/O.
    pub manufacturer: Option<String>,
    /// Product string descriptor, if exposed without device I/O.
    pub product: Option<String>,
    /// Negotiated link speed string (for example `"480"`, `"5000"`, `"10000"` Mbps).
    pub speed: Option<String>,
    /// USB device class byte (`0..=255`).
    pub device_class: u16,
}

/// Summarized input, audio, Bluetooth, or camera peripheral device.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct PeripheralDeviceInfo {
    /// Human-readable device name.
    pub name: String,
    /// Category string (`"input"`, `"audio"`, `"bluetooth"`, or `"camera"`).
    pub category: String,
    /// Bus or subsystem hint (for example `"usb"`, `"pci"`, `"hid"`, `"alsa"`, `"v4l2"`).
    pub bus: Option<String>,
    /// OS sysfs or device node path, if available.
    pub path: Option<String>,
}

/// Aggregated peripheral device inventory across buses and device classes.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct PeripheralsInfo {
    /// Enumerated PCI devices.
    pub pci: Vec<PciDeviceSummary>,
    /// Enumerated USB devices.
    pub usb: Vec<UsbDeviceSummary>,
    /// Enumerated input devices (keyboards, mice, touchpads, gamepads).
    pub input: Vec<PeripheralDeviceInfo>,
    /// Enumerated audio cards / devices.
    pub audio: Vec<PeripheralDeviceInfo>,
    /// Enumerated Bluetooth adapters / controllers.
    pub bluetooth: Vec<PeripheralDeviceInfo>,
    /// Enumerated video capture / camera devices.
    pub cameras: Vec<PeripheralDeviceInfo>,
}

/// Complete hardware and target device telemetry snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct HardwareSnapshot {
    /// Target platform identity and available subsystems.
    pub platform: PlatformInfo,
    /// System, OS, firmware, and virtualization details.
    pub system: SystemInfo,
    /// CPU topology, frequency, cache, features, load, and thermal telemetry.
    pub cpu: CpuInfo,
    /// System RAM, swap, page size, and DIMM inventory.
    pub memory: MemoryInfo,
    /// Mounted filesystems and block storage devices.
    pub disks: Vec<DiskInfo>,
    /// Graphics adapters.
    pub gpus: Vec<GpuInfo>,
    /// Connected displays / monitors.
    pub displays: Vec<DisplayInfo>,
    /// Network interfaces and traffic counters.
    pub network: Vec<NetworkInterfaceInfo>,
    /// Power source and battery telemetry.
    pub power: PowerInfo,
    /// Thermal, fan, and electrical sensor readings.
    pub sensors: SensorsInfo,
    /// Summarized PCI, USB, input, audio, Bluetooth, and camera peripherals.
    pub peripherals: PeripheralsInfo,
    /// Active platform-specific native extension payload.
    pub ext: PlatformExt,
}

/// Maps well-known PCI vendor IDs to human-readable vendor names.
#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(crate) fn pci_vendor_name(vendor_id: u32) -> Option<&'static str> {
    match vendor_id {
        0x1002 => Some("AMD"),
        0x10DE => Some("NVIDIA"),
        0x8086 => Some("Intel"),
        0x106B => Some("Apple"),
        0x1AF4 => Some("Red Hat (Virtio)"),
        0x15AD => Some("VMware"),
        0x1234 => Some("QEMU"),
        0x1414 => Some("Microsoft"),
        0x5143 => Some("Qualcomm"),
        0x13B5 => Some("ARM"),
        0x1022 => Some("AMD"),
        _ => None,
    }
}

/// Maps top-level PCI base class codes (`(class_code >> 16) & 0xFF`) to descriptions.
#[cfg(target_os = "linux")]
pub(crate) fn pci_class_description(class_code: u32) -> &'static str {
    match (class_code >> 16) & 0xFF {
        0x00 => "Unclassified device",
        0x01 => "Mass storage controller",
        0x02 => "Network controller",
        0x03 => "Display controller",
        0x04 => "Multimedia controller",
        0x05 => "Memory controller",
        0x06 => "Bridge",
        0x07 => "Communication controller",
        0x08 => "Generic system peripheral",
        0x09 => "Input device controller",
        0x0A => "Docking station",
        0x0B => "Processor",
        0x0C => "Serial bus controller",
        0x0D => "Wireless controller",
        0x0E => "Intelligent controller",
        0x0F => "Satellite communications controller",
        0x10 => "Encryption controller",
        0x11 => "Signal processing controller",
        0x12 => "Processing accelerator",
        0x13 => "Non-essential instrumentation",
        _ => "PCI device",
    }
}
