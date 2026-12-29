# nsh-hwinfo

Cross-platform hardware and target device information module (`nshm`) and Rust library for [Native Shell](https://nsh.dev) (`0.11.1`).

## Architecture

`nsh-hwinfo` separates telemetry into two explicit layers:

1. **`common`**: unified, cross-platform normalized hardware models (`PlatformInfo`, `SystemInfo`, `CpuInfo`, `MemoryInfo`, `DiskInfo`, `GpuInfo`, `DisplayInfo`, `NetworkInterfaceInfo`, `PowerInfo`, `SensorsInfo`, `PeripheralsInfo`, and combined `HardwareSnapshot`).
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

const ext = HwInfo.ext();
if (ext.platform === "linux") {
  console.log("Distro:", ext.data.osRelease.prettyName);
  console.log("DRM cards:", ext.data.drmCards.length);
} else if (ext.platform === "macos") {
  console.log("Apple Silicon:", ext.data.isAppleSilicon, "P-cores:", ext.data.perfLevel0PhysicalCpu);
} else if (ext.platform === "windows") {
  console.log("Windows build:", ext.data.currentBuild, "SMBIOS:", ext.data.smbios?.biosVersion);
}
```

## Rust Usage

`nsh-hwinfo` can also be used as a plain Rust crate with `--no-default-features` (disabling `nsh-core` bindings):

```rust
let snapshot = nsh_hwinfo::snapshot();
println!("{} on {}", snapshot.system.os_name, snapshot.platform.arch);
```

## Platform Support

| Platform | Common Layer | Native `ext` Highlights |
| --- | --- | --- |
| Linux | Full (`sysfs` / `procfs` / `statvfs` / `getifaddrs`) | DMI/SMBIOS, `/etc/os-release`, cpufreq/SMT/NUMA/vulnerabilities, `/proc/meminfo`, PCI, USB, DRM cards & connectors, `hwmon`, thermal zones, `power_supply`, block topology, Device Tree |
| macOS | System, CPU, Memory, Disks, GPUs, Displays, Network, Power | `sysctlbyname` (model, P/E core counts, L1/L2/L3 caches, Rosetta 2, boot time), Metal/display/battery probes |
| Windows | System, CPU, Memory, Disks, GPUs, Displays, Power | Win32 `GetNativeSystemInfo`, `GlobalMemoryStatusEx`, `GetSystemPowerStatus`, logical drives, GDI display modes, Registry hardware/OS keys, raw `RSMB` SMBIOS table parser (Types 0/1/2/3/17) |
| iOS | System, CPU, Memory, Network | `sysctlbyname` (`hw.machine`, `hw.model`, `hw.ncpu`, `hw.memsize`, `kern.osproductversion`), sandbox & simulator detection |
| Android | System, CPU, Memory, Network | `__system_property_get` + `/system/build.prop` (`ro.product.*`, `ro.soc.*`, ABI list, SDK int), `/proc/meminfo`, Device Tree |
| Web / WASM | Platform, System, CPU | Target metadata (`WebExtInfo`) with graceful degradation on `wasm32-unknown-unknown` |

## Examples

- [`examples/hwinfo-dashboard`](examples/hwinfo-dashboard): Interactive multi-tab Hardware Telemetry Dashboard exercising both common views and `HwInfo.ext()`. See [`examples/README.md`](examples/README.md).

## Development

This repository uses [devenv](https://devenv.sh/) (native 2.x workflow) with pinned Rust `1.99.1`, nightly `rustfmt`, `taplo`, and Native Shell (`nsh 0.11.1`):

```sh
devenv shell -- taplo format --check
devenv shell -- cargo fmt --all -- --check
devenv shell -- cargo clippy --locked --all-targets -- -D warnings
devenv shell -- cargo clippy --locked --no-default-features --all-targets -- -D warnings
devenv shell -- cargo test --locked
devenv shell -- cargo test --locked --no-default-features
devenv shell -- cargo doc --no-deps
```
