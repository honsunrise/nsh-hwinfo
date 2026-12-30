# nsh-hwinfo

Cross-platform hardware and target device information module (`nshm`) for [Native Shell](https://nsh.dev) (`0.12.0`), backed by the pure-Rust [`hwif`](https://github.com/honsunrise/hwif) crate.

For non-NSH pure-Rust applications, depend directly on [`hwif`](https://github.com/honsunrise/hwif).

## Architecture

`nsh-hwinfo` wraps `hwif` with Native Shell capability authorization (`application`), restricted-access redaction, and JS/TSX `HwInfo` bindings across two layers:

1. **`common`**: unified, cross-platform normalized hardware models (`platform`, `system`, `cpu`, `memory`, `disks`, `diskIo`, `gpus`, `displays`, `network`, `networkConfig`, `power`, `sensors`, `peripherals`, `security`, `accelerators`, `runtimeEnv`, and combined `snapshot`).
2. **`ext`**: native OS-specific extensions (`linux`, `macos`, `windows`, `ios`, `android`, `web`) exposed both as a platform-discriminated enum (`HwInfo.ext()` -> `{ platform, data }`) and as typed per-OS accessors (`HwInfo.linuxExt()`, `HwInfo.macosExt()`, `HwInfo.windowsExt()`, `HwInfo.iosExt()`, `HwInfo.androidExt()`, `HwInfo.webExt()`).

## NSH Capabilities Required

Apps that declare `capabilities` in `nsh.json` must grant `"application": true`:

```json
{
  "capabilities": {
    "application": true
  }
}
```

Ungranted calls return `ERR_ACCESS_DENIED`.

## TSX Usage

```tsx
import { HwInfo } from "nsh-hwinfo";

const snap = HwInfo.snapshot();
console.log(snap.platform.os, snap.cpu.logicalCores, snap.memory.totalBytes);
console.log("Security:", snap.security.uefiBoot, snap.security.tpmVersion);
console.log("Accelerators:", snap.accelerators.map((a) => a.name));

const ext = HwInfo.ext();
if (ext.platform === "linux") {
  console.log("Distro:", ext.data.osRelease.prettyName);
  console.log("NVMe controllers:", ext.data.nvmeControllers.length);
} else if (ext.platform === "macos") {
  console.log("Apple Silicon:", ext.data.isAppleSilicon, "Cycles:", ext.data.smartBattery?.cycleCount);
} else if (ext.platform === "windows") {
  console.log("Windows build:", ext.data.currentBuild, "DXGI GPUs:", ext.data.dxgiAdapters.length);
}
```

## Platform Support

| Platform | Common Layer | Native `ext` Highlights |
| --- | --- | --- |
| Linux | Full (`sysfs` / `procfs` / `statvfs` / `getifaddrs`) | DMI/SMBIOS, `/etc/os-release`, cpufreq/SMT/NUMA/vulnerabilities, `/proc/meminfo`, PCI, USB, DRM + EDID/HDR, `hwmon`, thermal zones, `power_supply`, NVMe, Thunderbolt, RAPL, IIO, cgroup quotas, PSI, `/proc/diskstats`, routing/DNS/wireless, TPM/UEFI/Secure Boot/SELinux/AppArmor/LUKS, `/sys/class/accel` NPUs |
| macOS | System, CPU, Memory, Disks, GPUs, Displays, Network, Routing/DNS, Power, Peripherals, Security, Accelerators, Runtime | `sysctlbyname` (P/E cores, caches, ISA features, Rosetta 2), Mach VM & CPU usage, `getfsstat` volumes, IOKit (`AppleSmartBattery`, USB, PCI, thermal warning), CoreGraphics displays, SystemConfiguration (Wi-Fi/Ethernet + router/DNS), CoreAudio, SIP, Metal/ANE |
| Windows | System, CPU, Memory, Disks, Disk I/O, GPUs, Displays, Network, Routing/DNS, Power, Peripherals, Security, Accelerators, Runtime | Win32 `GetNativeSystemInfo`, `GetLogicalProcessorInformationEx`, `GetSystemTimes`, `GlobalMemoryStatusEx`, `K32EnumPageFilesW`, `GetAdaptersAddresses`/`GetIfEntry2`, DXGI 64-bit VRAM, `IOCTL_STORAGE_QUERY_PROPERTY`/`IOCTL_DISK_PERFORMANCE`, HiDPI + Registry EDID, `SetupAPI` peripherals & NPUs, `RSMB` SMBIOS, UEFI/Secure Boot/TPM/VBS/HVCI |
| iOS | System, CPU, Memory, Disks, GPUs, Displays, Network, Power, Security, Accelerators, Runtime | `sysctlbyname`, Mach VM & CPU usage, `getfsstat`, `NSProcessInfo` (`thermalState`, `lowPowerMode`), `UIDevice` battery, `UIScreen` scale/ProMotion/P3 gamut, `MTLCreateSystemDefaultDevice`, Secure Enclave & ANE |
| Android | System, CPU, Memory, Disks, Disk I/O, GPUs, Displays, Network, Routing/DNS, Sensors, Security, Accelerators, Runtime | Bionic `__system_property_read_callback` (`ro.*` SoC, ABI, security patch, Verified Boot, bootloader, crypto, LCD density, OpenGL ES/Vulkan), Linux `procfs`/`sysfs`, NDK `AThermalManager` & `ASensorManager`, Vulkan `libvulkan.so` GPU probing |
| Web / WASM | Platform, System, CPU, Runtime | WASM target features (`simd128`, `atomics`, `bulk-memory`) plus structured host-injectable browser telemetry (`WebExtInfo`) |

## Examples

- [`examples/hwinfo-dashboard`](examples/hwinfo-dashboard): Interactive multi-tab Hardware Telemetry Dashboard exercising all common telemetry sections (including Security & Runtime, AI/NPU Accelerators, Block Disk I/O, Routing/DNS/Wireless, EDID/HDR Displays, Motion/Env Sensors) and `HwInfo.ext()`. See [`examples/README.md`](examples/README.md).

## Development

This repository uses [devenv](https://devenv.sh/) (native 2.x workflow) with pinned Rust `1.99.1`, nightly `rustfmt`, `taplo`, and Native Shell (`nsh 0.12.0`):

```sh
devenv shell -- taplo format --check
devenv shell -- cargo fmt --all -- --check
devenv shell -- cargo clippy --locked --all-targets -- -D warnings
devenv shell -- cargo clippy --locked --no-default-features --all-targets -- -D warnings
devenv shell -- cargo test --locked
devenv shell -- cargo test --locked --no-default-features
devenv shell -- cargo doc --no-deps
```
