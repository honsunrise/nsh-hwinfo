//! Real integration tests for `nsh-hwinfo` (zero mocks).
//!
//! Covers live host hardware collection, real temporary filesystem fixtures for Linux
//! `sysfs`/`procfs`, real binary SMBIOS table fixtures, cross-platform native parsers,
//! JSON round-trips, and NSH capability enforcement.

#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::path::Path;

use nsh_hwinfo::ext::android::{from_properties, parse_build_prop};
#[cfg(unix)]
use nsh_hwinfo::ext::linux::{LinuxEnvSnapshot, collect_from_root};
use nsh_hwinfo::ext::linux::{
    parse_cpuinfo, parse_meminfo, parse_os_release, parse_proc_mounts, parse_proc_stat,
};
use nsh_hwinfo::ext::macos::parse_pmset_batt;
use nsh_hwinfo::ext::web::current_target_info;
use nsh_hwinfo::ext::windows::parse_pnp_pci_ids;
use nsh_hwinfo::{
    PlatformExt, chassis_type_name, memory_type_name, parse_smbios_table, parse_windows_raw_smbios,
};

#[cfg(unix)]
fn write_file(path: &Path, content: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent dirs");
    }
    fs::write(path, content).expect("write fixture file");
}

#[test]
fn live_host_common_and_ext_queries_succeed() {
    let platform = nsh_hwinfo::platform();
    assert!(!platform.os.is_empty());
    assert!(!platform.arch.is_empty());
    assert!(platform.pointer_width == 32 || platform.pointer_width == 64);
    assert!(platform.endianness == "little" || platform.endianness == "big");
    assert!(platform.subsystems.iter().any(|s| s == "system"));
    assert!(platform.subsystems.iter().any(|s| s == "cpu"));

    let system = nsh_hwinfo::system();
    assert!(!system.os_name.is_empty());
    assert_eq!(system.arch, platform.arch);

    let cpu = nsh_hwinfo::cpu();
    let memory = nsh_hwinfo::memory();

    #[cfg(not(target_family = "wasm"))]
    {
        assert!(cpu.logical_cores >= 1, "host must expose at least 1 logical core");
        assert!(memory.total_bytes > 0, "host must report non-zero RAM");
    }
    #[cfg(target_family = "wasm")]
    {
        assert!(memory.used_bytes <= memory.total_bytes);
    }

    let disks = nsh_hwinfo::disks();
    let gpus = nsh_hwinfo::gpus();
    let displays = nsh_hwinfo::displays();
    let network = nsh_hwinfo::network();
    let power = nsh_hwinfo::power();
    let sensors = nsh_hwinfo::sensors();
    let peripherals = nsh_hwinfo::peripherals();

    // Ensure every section is coherent and JSON-serializable.
    let snap = nsh_hwinfo::snapshot();
    assert_eq!(snap.platform.os, platform.os);
    assert_eq!(snap.cpu.logical_cores, cpu.logical_cores);
    #[cfg(not(target_family = "wasm"))]
    assert!(snap.memory.total_bytes > 0);

    let _ = (&disks, &gpus, &displays, &network, &power, &sensors, &peripherals);

    let encoded = serde_json::to_string(&snap).expect("serialize HardwareSnapshot to JSON");
    let decoded: nsh_hwinfo::HardwareSnapshot =
        serde_json::from_str(&encoded).expect("deserialize HardwareSnapshot from JSON");
    assert_eq!(decoded.platform, snap.platform);
    assert_eq!(decoded.system.os_name, snap.system.os_name);

    #[cfg(target_os = "linux")]
    {
        assert_eq!(platform.os, "linux");
        assert!(matches!(snap.ext, PlatformExt::Linux(_)));
        let linux = nsh_hwinfo::linux_ext().expect("linux_ext must be Some on Linux");
        assert!(linux.meminfo.mem_total_kb > 0);
        assert!(nsh_hwinfo::macos_ext().is_none());
        assert!(nsh_hwinfo::windows_ext().is_none());
        assert!(nsh_hwinfo::ios_ext().is_none());
        assert!(nsh_hwinfo::android_ext().is_none());
        assert!(nsh_hwinfo::web_ext().is_none());
        assert!(!network.is_empty(), "Linux host should expose at least loopback interface");
        for disk in &disks {
            assert!(disk.total_bytes > 0);
        }
    }

    #[cfg(target_os = "macos")]
    {
        assert_eq!(platform.os, "macos");
        assert!(matches!(snap.ext, PlatformExt::Macos(_)));
        let macos = nsh_hwinfo::macos_ext().expect("macos_ext must be Some on macOS");
        assert!(macos.memsize_bytes.unwrap_or(0) > 0);
        assert!(nsh_hwinfo::linux_ext().is_none());
        assert!(nsh_hwinfo::windows_ext().is_none());
    }

    #[cfg(windows)]
    {
        assert_eq!(platform.os, "windows");
        assert!(matches!(snap.ext, PlatformExt::Windows(_)));
        let win = nsh_hwinfo::windows_ext().expect("windows_ext must be Some on Windows");
        assert!(win.total_phys_bytes > 0);
        assert!(!win.logical_drives.is_empty());
        assert!(nsh_hwinfo::linux_ext().is_none());
        assert!(nsh_hwinfo::macos_ext().is_none());
    }

    #[cfg(target_os = "ios")]
    {
        assert_eq!(platform.os, "ios");
        assert!(matches!(snap.ext, PlatformExt::Ios(_)));
        let ios = nsh_hwinfo::ios_ext().expect("ios_ext must be Some on iOS");
        assert!(ios.memsize_bytes.unwrap_or(0) > 0);
        assert!(nsh_hwinfo::linux_ext().is_none());
    }

    #[cfg(target_os = "android")]
    {
        assert_eq!(platform.os, "android");
        assert!(matches!(snap.ext, PlatformExt::Android(_)));
        assert!(nsh_hwinfo::android_ext().is_some());
        assert!(nsh_hwinfo::linux_ext().is_none());
    }

    #[cfg(target_family = "wasm")]
    {
        assert_eq!(platform.os, "web");
        assert!(matches!(snap.ext, PlatformExt::Web(_)));
        let web = nsh_hwinfo::web_ext().expect("web_ext must be Some on Web/WASM");
        assert!(web.is_wasm);
        assert!(nsh_hwinfo::linux_ext().is_none());
        assert!(nsh_hwinfo::macos_ext().is_none());
        assert!(nsh_hwinfo::windows_ext().is_none());
    }
}

// Linux sysfs/procfs paths include colons (e.g. PCI `0000:00:02.0`, USB `1-2:1.0`),
// which are disallowed in Windows NTFS filenames.
#[cfg(unix)]
#[test]
fn linux_sysfs_procfs_fixture_tree_parses_all_subsystems() {
    let tmp = tempfile::tempdir().expect("create tempdir");
    let root = tmp.path();

    // DMI
    write_file(&root.join("sys/class/dmi/id/bios_vendor"), b"American Megatrends\n");
    write_file(&root.join("sys/class/dmi/id/bios_version"), b"3.14\n");
    write_file(&root.join("sys/class/dmi/id/bios_date"), b"05/12/2026\n");
    write_file(&root.join("sys/class/dmi/id/board_vendor"), b"ASUSTeK\n");
    write_file(&root.join("sys/class/dmi/id/board_name"), b"PROART X870E\n");
    write_file(&root.join("sys/class/dmi/id/chassis_type"), b"3\n");
    write_file(&root.join("sys/class/dmi/id/sys_vendor"), b"Custom Workstation\n");
    write_file(&root.join("sys/class/dmi/id/product_name"), b"Neotrantor WS\n");
    write_file(&root.join("sys/class/dmi/id/product_sku"), b"To Be Filled By O.E.M.\n");

    // /etc/os-release
    write_file(
        &root.join("etc/os-release"),
        b"ID=nixos\nNAME=NixOS\nPRETTY_NAME=\"NixOS 26.11 (Vicuna)\"\nVERSION=\"26.11\"\nVERSION_ID=\"26.11\"\nBUILD_ID=\"26.11.20261201\"\n",
    );

    // Runtime files
    write_file(&root.join("proc/cmdline"), b"init=/nix/store/abc-nixos/init quiet splash\n");
    write_file(
        &root.join("proc/version"),
        b"Linux version 7.3.9 (nixbld@localhost) (gcc 15.1)\n",
    );
    fs::create_dir_all(root.join("run/systemd/system")).expect("systemd dir");
    write_file(&root.join("sys/fs/cgroup/cgroup.controllers"), b"cpuset cpu io memory pids\n");
    write_file(&root.join(".dockerenv"), b"");

    // CPU sysfs: cpufreq, SMT, NUMA, vulnerabilities
    write_file(&root.join("sys/devices/system/cpu/smt/active"), b"1\n");
    write_file(&root.join("sys/devices/system/cpu/smt/control"), b"on\n");
    write_file(
        &root.join("sys/devices/system/cpu/cpu0/cpufreq/scaling_governor"),
        b"schedutil\n",
    );
    write_file(
        &root.join("sys/devices/system/cpu/cpu0/cpufreq/scaling_driver"),
        b"amd-pstate-epp\n",
    );
    write_file(&root.join("sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq"), b"4200000\n");
    write_file(&root.join("sys/devices/system/cpu/cpu0/cpufreq/scaling_min_freq"), b"400000\n");
    write_file(&root.join("sys/devices/system/cpu/cpu0/cpufreq/scaling_max_freq"), b"5750000\n");
    write_file(&root.join("sys/devices/system/cpu/cpu0/cpufreq/base_frequency"), b"4300000\n");
    fs::create_dir_all(root.join("sys/devices/system/node/node0")).expect("node0");
    fs::create_dir_all(root.join("sys/devices/system/node/node1")).expect("node1");
    write_file(
        &root.join("sys/devices/system/cpu/vulnerabilities/spectre_v2"),
        b"Mitigation: Enhanced / Automatic IBRS\n",
    );

    // /proc/meminfo
    write_file(
        &root.join("proc/meminfo"),
        b"MemTotal:       65536000 kB\nMemFree:        12000000 kB\nMemAvailable:   48000000 kB\nBuffers:          512000 kB\nCached:         20000000 kB\nSlab:            1500000 kB\nSReclaimable:    1100000 kB\nShmem:            256000 kB\nActive:         18000000 kB\nInactive:       14000000 kB\nSwapTotal:      16777216 kB\nSwapFree:       16000000 kB\nHugePages_Total:       4\nHugePages_Free:        2\nHugepagesize:       2048 kB\n",
    );

    // PCI
    let pci_dev = root.join("sys/bus/pci/devices/0000:01:00.0");
    write_file(&pci_dev.join("vendor"), b"0x1002\n");
    write_file(&pci_dev.join("device"), b"0x744c\n");
    write_file(&pci_dev.join("subsystem_vendor"), b"0x1043\n");
    write_file(&pci_dev.join("subsystem_device"), b"0x05e1\n");
    write_file(&pci_dev.join("class"), b"0x030000\n");
    write_file(&pci_dev.join("revision"), b"0xc8\n");

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let fake_driver = root.join("sys/bus/pci/drivers/amdgpu");
        let fake_iommu = root.join("sys/kernel/iommu_groups/14");
        fs::create_dir_all(&fake_driver).expect("driver dir");
        fs::create_dir_all(&fake_iommu).expect("iommu dir");
        symlink(&fake_driver, pci_dev.join("driver")).expect("symlink pci driver");
        symlink(&fake_iommu, pci_dev.join("iommu_group")).expect("symlink iommu group");
    }

    // USB (device + interface to verify interfaces with `:` are filtered out)
    let usb_dev = root.join("sys/bus/usb/devices/1-2");
    write_file(&usb_dev.join("busnum"), b"1\n");
    write_file(&usb_dev.join("devnum"), b"4\n");
    write_file(&usb_dev.join("idVendor"), b"1d6b\n");
    write_file(&usb_dev.join("idProduct"), b"0003\n");
    write_file(&usb_dev.join("manufacturer"), b"Linux Foundation\n");
    write_file(&usb_dev.join("product"), b"3.0 root hub\n");
    write_file(&usb_dev.join("speed"), b"5000\n");
    write_file(&usb_dev.join("bDeviceClass"), b"09\n");
    write_file(&usb_dev.join("bMaxPower"), b"0mA\n");
    write_file(&root.join("sys/bus/usb/devices/1-2:1.0/idVendor"), b"1d6b\n");

    // DRM card & connectors
    let drm_card = root.join("sys/class/drm/card0");
    write_file(&drm_card.join("device/vendor"), b"0x1002\n");
    write_file(&drm_card.join("device/device"), b"0x744c\n");
    write_file(&drm_card.join("device/mem_info_vram_total"), b"25769803776\n");
    write_file(&drm_card.join("device/mem_info_vram_used"), b"2147483648\n");
    write_file(&drm_card.join("device/uevent"), b"DRIVER=amdgpu\nPCI_SLOT_NAME=0000:01:00.0\n");
    let dp1 = root.join("sys/class/drm/card0-DP-1");
    write_file(&dp1.join("status"), b"connected\n");
    write_file(&dp1.join("enabled"), b"enabled\n");
    write_file(&dp1.join("dpms"), b"On\n");
    write_file(&dp1.join("modes"), b"3840x2160\n2560x1440\n");

    // hwmon
    let hwmon0 = root.join("sys/class/hwmon/hwmon0");
    write_file(&hwmon0.join("name"), b"k10temp\n");
    write_file(&hwmon0.join("temp1_label"), b"Tctl\n");
    write_file(&hwmon0.join("temp1_input"), b"54250\n");
    write_file(&hwmon0.join("temp1_max"), b"95000\n");
    write_file(&hwmon0.join("temp1_crit"), b"105000\n");
    write_file(&hwmon0.join("fan1_label"), b"CPU Fan\n");
    write_file(&hwmon0.join("fan1_input"), b"1420\n");
    write_file(&hwmon0.join("in0_label"), b"Vcore\n");
    write_file(&hwmon0.join("in0_input"), b"1215\n");
    write_file(&hwmon0.join("power1_label"), b"PPT\n");
    write_file(&hwmon0.join("power1_average"), b"65500000\n");

    // Thermal zone
    let tz0 = root.join("sys/class/thermal/thermal_zone0");
    write_file(&tz0.join("type"), b"x86_pkg_temp\n");
    write_file(&tz0.join("temp"), b"52000\n");
    write_file(&tz0.join("trip_point_0_temp"), b"85000\n");
    write_file(&tz0.join("trip_point_1_temp"), b"100000\n");

    // Power supplies (AC + Battery)
    let ac = root.join("sys/class/power_supply/AC");
    write_file(&ac.join("type"), b"Mains\n");
    write_file(&ac.join("online"), b"1\n");
    let bat0 = root.join("sys/class/power_supply/BAT0");
    write_file(&bat0.join("type"), b"Battery\n");
    write_file(&bat0.join("status"), b"Charging\n");
    write_file(&bat0.join("present"), b"1\n");
    write_file(&bat0.join("capacity"), b"82\n");
    write_file(&bat0.join("manufacturer"), b"Simplo\n");
    write_file(&bat0.join("model_name"), b"L22C4P71\n");
    write_file(&bat0.join("voltage_now"), b"15400000\n");
    write_file(&bat0.join("power_now"), b"28500000\n");
    write_file(&bat0.join("energy_now"), b"65600000\n");
    write_file(&bat0.join("energy_full"), b"80000000\n");
    write_file(&bat0.join("energy_full_design"), b"86000000\n");
    write_file(&bat0.join("cycle_count"), b"42\n");
    write_file(&bat0.join("temp"), b"315\n");

    // Block device
    let nvme = root.join("sys/block/nvme0n1");
    write_file(&nvme.join("size"), b"3907029168\n");
    write_file(&nvme.join("removable"), b"0\n");
    write_file(&nvme.join("ro"), b"0\n");
    write_file(&nvme.join("queue/rotational"), b"0\n");
    write_file(&nvme.join("queue/scheduler"), b"[none] mq-deadline kyber\n");
    write_file(&nvme.join("queue/logical_block_size"), b"512\n");
    write_file(&nvme.join("queue/physical_block_size"), b"4096\n");
    write_file(&nvme.join("device/model"), b"Samsung SSD 990 PRO 2TB\n");
    write_file(&nvme.join("device/serial"), b"S73VNJ0W123456\n");
    write_file(&nvme.join("device/transport"), b"pcie\n");

    // Device Tree (ARM/RISC-V SBC)
    write_file(&root.join("proc/device-tree/model"), b"Raspberry Pi 5 Model B Rev 1.0\0");
    write_file(
        &root.join("proc/device-tree/compatible"),
        b"raspberrypi,5-model-b\0brcm,bcm2712\0",
    );
    write_file(&root.join("proc/device-tree/serial-number"), b"10000000abcdef12\0");

    let env = LinuxEnvSnapshot {
        wayland_display: Some("wayland-1".to_owned()),
        x11_display: Some(":0".to_owned()),
        xdg_session_type: Some("wayland".to_owned()),
        xdg_current_desktop: Some("Hyprland".to_owned()),
        wsl_distro_name: None,
        container_env: None,
    };

    let info = collect_from_root(root, &env);

    assert_eq!(info.dmi.bios_vendor.as_deref(), Some("American Megatrends"));
    assert_eq!(info.dmi.chassis_type.as_deref(), Some("Desktop"));
    assert_eq!(info.dmi.chassis_type_code, Some(3));
    assert_eq!(info.dmi.product_sku, None, "placeholder OEM string must be filtered");

    assert_eq!(info.os_release.id.as_deref(), Some("nixos"));
    assert_eq!(info.os_release.pretty_name.as_deref(), Some("NixOS 26.11 (Vicuna)"));
    assert_eq!(info.runtime.init_system.as_deref(), Some("systemd"));
    assert_eq!(info.runtime.cgroup_version.as_deref(), Some("v2"));
    assert_eq!(info.runtime.container.as_deref(), Some("docker"));
    assert_eq!(info.runtime.display_server.as_deref(), Some("wayland"));

    assert_eq!(info.cpu.smt_active, Some(true));
    assert_eq!(info.cpu.numa_nodes, vec![0, 1]);
    assert_eq!(info.cpu.cores.len(), 1);
    assert_eq!(info.cpu.cores[0].scaling_driver.as_deref(), Some("amd-pstate-epp"));
    assert_eq!(info.cpu.cores[0].max_khz, Some(5_750_000));
    assert!(info.cpu.vulnerabilities.contains_key("spectre_v2"));

    assert_eq!(info.meminfo.mem_total_kb, 65_536_000);
    assert_eq!(info.meminfo.hugepages_total, 4);
    assert_eq!(info.meminfo.hugepagesize_kb, 2048);

    assert_eq!(info.pci_devices.len(), 1);
    assert_eq!(info.pci_devices[0].vendor_id, 0x1002);
    assert_eq!(info.pci_devices[0].device_id, 0x744c);
    #[cfg(unix)]
    {
        assert_eq!(info.pci_devices[0].driver.as_deref(), Some("amdgpu"));
        assert_eq!(info.pci_devices[0].iommu_group, Some(14));
    }

    assert_eq!(info.usb_devices.len(), 1);
    assert_eq!(info.usb_devices[0].vendor_id, 0x1d6b);
    assert_eq!(info.usb_devices[0].product.as_deref(), Some("3.0 root hub"));

    assert_eq!(info.drm_cards.len(), 1);
    assert_eq!(info.drm_cards[0].vram_total_bytes, Some(25_769_803_776));
    assert_eq!(info.drm_cards[0].connectors.len(), 1);
    assert_eq!(info.drm_cards[0].connectors[0].name, "DP-1");
    assert_eq!(info.drm_cards[0].connectors[0].modes, vec!["3840x2160", "2560x1440"]);

    assert_eq!(info.hwmon.len(), 1);
    assert_eq!(info.hwmon[0].temps.len(), 1);
    assert!((info.hwmon[0].temps[0].current_c - 54.25).abs() < 1e-6);
    assert_eq!(info.hwmon[0].fans[0].rpm, 1420);
    assert_eq!(info.hwmon[0].electrical.len(), 2);

    assert_eq!(info.thermal_zones.len(), 1);
    assert!((info.thermal_zones[0].temp_c - 52.0).abs() < 1e-6);
    assert_eq!(info.thermal_zones[0].trip_points_c, vec![85.0, 100.0]);

    assert_eq!(info.power_supplies.len(), 2);
    let bat = info
        .power_supplies
        .iter()
        .find(|p| p.name == "BAT0")
        .expect("BAT0 present");
    assert_eq!(bat.capacity_percent, Some(82));
    assert_eq!(bat.cycle_count, Some(42));

    assert_eq!(info.block_devices.len(), 1);
    assert_eq!(info.block_devices[0].scheduler.as_deref(), Some("none"));
    assert_eq!(info.block_devices[0].rotational, Some(false));
    assert_eq!(info.block_devices[0].model.as_deref(), Some("Samsung SSD 990 PRO 2TB"));

    let dt = info.device_tree.expect("device tree should be parsed");
    assert_eq!(dt.model.as_deref(), Some("Raspberry Pi 5 Model B Rev 1.0"));
    assert_eq!(dt.compatible, vec!["raspberrypi,5-model-b", "brcm,bcm2712"]);
}

#[test]
fn linux_text_parsers_handle_real_proc_formats() {
    let cpuinfo_raw = "\
processor\t: 0
vendor_id\t: AuthenticAMD
model name\t: AMD Ryzen 9 9950X 16-Core Processor
cpu MHz\t\t: 4300.000
cache size\t: 1024 KB
physical id\t: 0
core id\t\t: 0
cpu cores\t: 2
flags\t\t: fpu sse avx2 avx512f aes

processor\t: 1
vendor_id\t: AuthenticAMD
model name\t: AMD Ryzen 9 9950X 16-Core Processor
cpu MHz\t\t: 4500.000
physical id\t: 0
core id\t\t: 0
cpu cores\t: 2
flags\t\t: fpu sse avx2 avx512f aes

processor\t: 2
vendor_id\t: AuthenticAMD
model name\t: AMD Ryzen 9 9950X 16-Core Processor
cpu MHz\t\t: 4700.000
physical id\t: 0
core id\t\t: 1
cpu cores\t: 2
flags\t\t: fpu sse avx2 avx512f aes
";
    let parsed_cpu = parse_cpuinfo(cpuinfo_raw);
    assert_eq!(parsed_cpu.vendor.as_deref(), Some("AuthenticAMD"));
    assert_eq!(parsed_cpu.logical_cores, 3);
    assert_eq!(parsed_cpu.physical_cores, Some(2));
    assert!((parsed_cpu.avg_mhz.unwrap() - 4500.0).abs() < 1e-6);
    assert_eq!(parsed_cpu.cache_size_bytes, Some(1024 * 1024));
    assert!(parsed_cpu.features.contains(&"avx512f".to_owned()));

    let stat_raw = "\
cpu  1000 50 300 8000 100 0 50 0 0 0
cpu0 500 25 150 4000 50 0 25 0 0 0
cpu1 500 25 150 4000 50 0 25 0 0 0
btime 1767000000
";
    let stat = parse_proc_stat(stat_raw);
    assert_eq!(stat.boot_time_secs, Some(1_767_000_000));
    assert_eq!(stat.total, Some((1400, 9500)));
    assert_eq!(stat.per_core.len(), 2);

    let mounts_raw = "/dev/nvme0n1p2 / btrfs rw,relatime,compress=zstd 0 0\n\
                      /dev/sda1 /mnt/My\\040Backup ext4 ro,nosuid 0 0\n";
    let mounts = parse_proc_mounts(mounts_raw);
    assert_eq!(mounts.len(), 2);
    assert_eq!(mounts[1].target, "/mnt/My Backup");
    assert_eq!(mounts[1].fs_type, "ext4");

    let os_rel = parse_os_release("NAME=\"Ubuntu\"\nVERSION=\"24.04.2 LTS (Noble Numbat)\"\n");
    assert_eq!(os_rel.name.as_deref(), Some("Ubuntu"));
    assert_eq!(os_rel.version.as_deref(), Some("24.04.2 LTS (Noble Numbat)"));

    let mem = parse_meminfo("MemTotal: 8192 kB\nMemAvailable: 4096 kB\n");
    assert_eq!(mem.mem_total_kb, 8192);
    assert_eq!(mem.mem_available_kb, 4096);
}

fn push_smbios_struct(buf: &mut Vec<u8>, struct_type: u8, formatted_body: &[u8], strings: &[&str]) {
    let total_len = (4 + formatted_body.len()) as u8;
    buf.push(struct_type);
    buf.push(total_len);
    buf.extend_from_slice(&0x0001u16.to_le_bytes()); // handle
    buf.extend_from_slice(formatted_body);
    if strings.is_empty() {
        buf.extend_from_slice(&[0, 0]);
    } else {
        for s in strings {
            buf.extend_from_slice(s.as_bytes());
            buf.push(0);
        }
        buf.push(0);
    }
}

#[test]
fn smbios_binary_table_and_windows_rsmb_envelope_decode_correctly() {
    let mut table = Vec::new();

    // Type 0: BIOS (formatted length = 0x18 -> 20 body bytes)
    let mut t0 = vec![0u8; 20];
    t0[0] = 1; // vendor -> string 1
    t0[1] = 2; // version -> string 2
    t0[4] = 3; // release date -> string 3 (offset 0x08 - 4 = 4)
    push_smbios_struct(&mut table, 0, &t0, &["Phoenix Technologies", "2.40", "11/20/2026"]);

    // Type 1: System (formatted length = 0x1B -> 23 body bytes)
    let mut t1 = vec![0u8; 23];
    t1[0] = 1; // manufacturer
    t1[1] = 2; // product
    t1[2] = 3; // version
    t1[0x19 - 4] = 4; // SKU
    t1[0x1A - 4] = 5; // Family
    push_smbios_struct(
        &mut table,
        1,
        &t1,
        &["Framework", "Laptop 16", "A7", "FRMWK-16-2026", "Framework 16"],
    );

    // Type 2: Baseboard
    let mut t2 = vec![0u8; 10];
    t2[0] = 1;
    t2[1] = 2;
    t2[2] = 3;
    push_smbios_struct(&mut table, 2, &t2, &["Framework", "FRANMZCP09", "Rev 1.1"]);

    // Type 3: Chassis (Notebook = 0x0A, with bit 7 lock flag set -> 0x8A)
    let mut t3 = vec![0u8; 8];
    t3[0] = 1;
    t3[1] = 0x8A;
    push_smbios_struct(&mut table, 3, &t3, &["Framework"]);

    // Type 17: 32 GiB DDR5-5600 DIMM (using extended size 0x7FFF -> offset 0x1C u32 MB)
    let mut t17_a = vec![0u8; 0x24 - 4];
    t17_a[0x0C - 4..0x0E - 4].copy_from_slice(&0x7FFFu16.to_le_bytes());
    t17_a[0x10 - 4] = 1; // slot
    t17_a[0x11 - 4] = 2; // bank
    t17_a[0x12 - 4] = 0x22; // DDR5
    t17_a[0x15 - 4..0x17 - 4].copy_from_slice(&5600u16.to_le_bytes());
    t17_a[0x17 - 4] = 3; // manufacturer
    t17_a[0x1A - 4] = 4; // part number
    t17_a[0x1C - 4..0x20 - 4].copy_from_slice(&32768u32.to_le_bytes()); // 32768 MiB = 32 GiB
    t17_a[0x20 - 4..0x22 - 4].copy_from_slice(&5600u16.to_le_bytes()); // configured speed
    push_smbios_struct(&mut table, 17, &t17_a, &["DIMM 0", "P0 CHANNEL A", "Crucial", "CT32G56C46S5"]);

    // Type 17: Empty slot (size = 0) -> must be skipped
    let t17_empty = vec![0u8; 0x24 - 4];
    push_smbios_struct(&mut table, 17, &t17_empty, &["DIMM 1"]);

    // Type 127: End-of-table marker
    push_smbios_struct(&mut table, 127, &[], &[]);

    let raw_parsed = parse_smbios_table(&table);
    assert_eq!(raw_parsed.bios_vendor.as_deref(), Some("Phoenix Technologies"));
    assert_eq!(raw_parsed.bios_version.as_deref(), Some("2.40"));
    assert_eq!(raw_parsed.system_manufacturer.as_deref(), Some("Framework"));
    assert_eq!(raw_parsed.system_product_name.as_deref(), Some("Laptop 16"));
    assert_eq!(raw_parsed.board_product.as_deref(), Some("FRANMZCP09"));
    assert_eq!(raw_parsed.chassis_type.as_deref(), Some("Notebook"));
    assert_eq!(raw_parsed.chassis_type_code, Some(0x0A));
    assert_eq!(raw_parsed.memory_devices.len(), 1);
    let dimm = &raw_parsed.memory_devices[0];
    assert_eq!(dimm.slot.as_deref(), Some("DIMM 0"));
    assert_eq!(dimm.capacity_bytes, Some(32 * 1024 * 1024 * 1024));
    assert_eq!(dimm.speed_mhz, Some(5600));
    assert_eq!(dimm.memory_type.as_deref(), Some("DDR5"));
    assert_eq!(dimm.manufacturer.as_deref(), Some("Crucial"));

    // Wrap in Windows RawSMBIOSData header (SMBIOS 3.6)
    let mut rsmb = Vec::with_capacity(8 + table.len());
    rsmb.push(0); // Used20CallingMethod
    rsmb.push(3); // SMBIOSMajorVersion
    rsmb.push(6); // SMBIOSMinorVersion
    rsmb.push(0); // DmiRevision
    rsmb.extend_from_slice(&(table.len() as u32).to_le_bytes());
    rsmb.extend_from_slice(&table);

    let win_parsed = parse_windows_raw_smbios(&rsmb).expect("parse RawSMBIOSData");
    assert_eq!(win_parsed.major_version, Some(3));
    assert_eq!(win_parsed.minor_version, Some(6));
    assert_eq!(win_parsed.memory_devices, raw_parsed.memory_devices);
    assert_eq!(chassis_type_name(0x17), "Rack Mount Chassis");
    assert_eq!(memory_type_name(0x23), "LPDDR5");
}

#[test]
fn cross_platform_native_parsers_work_deterministically() {
    // macOS pmset
    let pmset_out = "Now drawing from 'Battery Power'\n -InternalBattery-0 (id=123456)\t78%; discharging; 5:42 remaining present: true\n";
    let batt = parse_pmset_batt(pmset_out);
    assert_eq!(batt.power_source.as_deref(), Some("Battery Power"));
    assert_eq!(batt.name.as_deref(), Some("InternalBattery-0"));
    assert_eq!(batt.percentage, Some(78.0));
    assert_eq!(batt.state.as_deref(), Some("discharging"));
    assert_eq!(batt.remaining_mins, Some(342));

    // Windows PnP PCI IDs
    let (vid, did) = parse_pnp_pci_ids(r"PCI\VEN_10DE&DEV_2684&SUBSYS_123410DE&REV_A1");
    assert_eq!(vid, Some(0x10DE));
    assert_eq!(did, Some(0x2684));

    // Android build.prop
    let props = parse_build_prop(
        "# comment\nro.product.model=Pixel 9 Pro\nro.product.manufacturer=Google\nro.soc.manufacturer=Google\nro.soc.model=Tensor G4\nro.build.version.release=15\nro.build.version.sdk=35\nro.product.cpu.abilist=arm64-v8a,armeabi-v7a\n",
    );
    let android = from_properties(&props, Default::default(), None);
    assert_eq!(android.product_model.as_deref(), Some("Pixel 9 Pro"));
    assert_eq!(android.soc_model.as_deref(), Some("Tensor G4"));
    assert_eq!(android.sdk_int, Some(35));
    assert_eq!(android.cpu_abilist, vec!["arm64-v8a", "armeabi-v7a"]);

    // Web target info
    let web = current_target_info();
    assert!(!web.arch.is_empty());
    assert_eq!(web.is_wasm, cfg!(target_family = "wasm"));
}

#[test]
fn all_six_platform_ext_variants_serialize_with_expected_tags() {
    let cases: Vec<(&str, PlatformExt)> = vec![
        ("linux", PlatformExt::Linux(Default::default())),
        ("macos", PlatformExt::Macos(Default::default())),
        ("windows", PlatformExt::Windows(Default::default())),
        (
            "ios",
            PlatformExt::Ios(nsh_hwinfo::ext::ios::IosExtInfo {
                hw_machine: Some("iPhone17,1".to_owned()),
                ncpu: Some(6),
                physical_cpu: Some(6),
                perf_level0_physical_cpu: Some(2),
                perf_level1_physical_cpu: Some(4),
                memsize_bytes: Some(8 * 1024 * 1024 * 1024),
                os_product_version: Some("19.0".to_owned()),
                is_simulator: false,
                ..Default::default()
            }),
        ),
        ("android", PlatformExt::Android(Default::default())),
        ("web", PlatformExt::Web(current_target_info())),
    ];

    for (expected_tag, variant) in cases {
        let json = serde_json::to_value(&variant).expect("serialize PlatformExt variant");
        assert_eq!(
            json.get("platform").and_then(serde_json::Value::as_str),
            Some(expected_tag),
            "unexpected tag for {expected_tag}: {json}"
        );
        assert!(json.get("data").is_some(), "missing data payload for {expected_tag}");
        let roundtrip: PlatformExt = serde_json::from_value(json).expect("deserialize PlatformExt");
        assert_eq!(roundtrip, variant);
    }
}

#[test]
fn smbios_type17_unknown_size_and_extended_speeds_follow_dsp0134() {
    let mut table = Vec::new();

    // Empty slot (raw_size == 0) must still be skipped.
    let mut empty = vec![0u8; 0x22];
    empty[0] = 17;
    empty[1] = 0x22;
    empty[0x0C..0x0E].copy_from_slice(&0u16.to_le_bytes());
    table.extend_from_slice(&empty);
    table.extend_from_slice(b"\0\0");

    // Installed module with unknown size (0xFFFF) must be preserved with capacity_bytes == None.
    let mut unknown_size = vec![0u8; 0x22];
    unknown_size[0] = 17;
    unknown_size[1] = 0x22;
    unknown_size[0x0C..0x0E].copy_from_slice(&0xFFFFu16.to_le_bytes());
    unknown_size[0x10] = 1;
    unknown_size[0x12] = 0x22; // DDR5
    unknown_size[0x15..0x17].copy_from_slice(&5600u16.to_le_bytes());
    unknown_size[0x20..0x22].copy_from_slice(&4800u16.to_le_bytes());
    table.extend_from_slice(&unknown_size);
    table.extend_from_slice(b"DIMM_B1\0\0");

    // Module with standard configured speed (4800) and non-zero garbage in 0x54 must keep 4800,
    // not let 0x54 override configured speed when 0x15 != 0xFFFF.
    let mut std_speed = vec![0u8; 0x5C];
    std_speed[0] = 17;
    std_speed[1] = 0x5C;
    std_speed[0x0C..0x0E].copy_from_slice(&16384u16.to_le_bytes());
    std_speed[0x10] = 1;
    std_speed[0x15..0x17].copy_from_slice(&5600u16.to_le_bytes());
    std_speed[0x20..0x22].copy_from_slice(&4800u16.to_le_bytes());
    std_speed[0x54..0x58].copy_from_slice(&99999u32.to_le_bytes());
    table.extend_from_slice(&std_speed);
    table.extend_from_slice(b"DIMM_B2\0\0");

    // Module using extended configured speed (0x20 == 0xFFFF -> read 0x58 masked 31-bit)
    // and extended rated speed (0x15 == 0xFFFF -> read 0x54).
    let mut ext_speed = vec![0u8; 0x5C];
    ext_speed[0] = 17;
    ext_speed[1] = 0x5C;
    ext_speed[0x0C..0x0E].copy_from_slice(&32768u16.to_le_bytes());
    ext_speed[0x10] = 1;
    ext_speed[0x15..0x17].copy_from_slice(&0xFFFFu16.to_le_bytes());
    ext_speed[0x20..0x22].copy_from_slice(&0xFFFFu16.to_le_bytes());
    ext_speed[0x54..0x58].copy_from_slice(&72000u32.to_le_bytes());
    ext_speed[0x58..0x5C].copy_from_slice(&(0x8000_0000u32 | 68000u32).to_le_bytes());
    table.extend_from_slice(&ext_speed);
    table.extend_from_slice(b"DIMM_C1\0\0");

    table.extend_from_slice(&[127, 4, 0, 0, 0, 0]);

    let decoded = parse_smbios_table(&table);
    assert_eq!(decoded.memory_devices.len(), 3);

    assert_eq!(decoded.memory_devices[0].slot.as_deref(), Some("DIMM_B1"));
    assert_eq!(decoded.memory_devices[0].capacity_bytes, None);
    assert_eq!(decoded.memory_devices[0].speed_mhz, Some(4800));

    assert_eq!(decoded.memory_devices[1].slot.as_deref(), Some("DIMM_B2"));
    assert_eq!(decoded.memory_devices[1].capacity_bytes, Some(16384 * 1024 * 1024));
    assert_eq!(decoded.memory_devices[1].speed_mhz, Some(4800));

    assert_eq!(decoded.memory_devices[2].slot.as_deref(), Some("DIMM_C1"));
    assert_eq!(decoded.memory_devices[2].speed_mhz, Some(68000));
}

#[test]
fn linux_parsers_handle_guest_jiffies_overflow_nbsp_and_non_octal_escapes() {
    // KVM host: user=50 includes guest=50; idle=50 -> total must be 100 (50% busy), not 150.
    // Second line overflows u64 and must be safely dropped without panicking.
    // Third line has a malformed non-numeric token in col 1 and must be dropped rather than shifting idle.
    let stat = parse_proc_stat(
        "cpu  50 0 0 50 0 0 0 0 50 0\n\
         cpu0 18446744073709551615 1 0 0\n\
         cpu1 10 bad 20 100 5 0 0 0 0 0\n\
         cpu2 30 0 10 60 0 0 0 0 20 0\n",
    );
    assert_eq!(stat.total, Some((50, 100)));
    assert_eq!(stat.per_core, vec![(40, 100)]);

    // Mount point containing U+00A0 non-breaking space and literal `\+40` alongside real octal `\040`.
    let mounts = parse_proc_mounts("/dev/sda1 /mnt/My\u{00A0}Drive\\040One\\+40 ext4 rw,relatime 0 0\n");
    assert_eq!(mounts.len(), 1);
    assert_eq!(mounts[0].target, "/mnt/My\u{00A0}Drive One\\+40");
    assert_eq!(mounts[0].fs_type, "ext4");
}

#[cfg(unix)]
#[test]
fn linux_container_and_hwmon_classification_avoid_false_positives() {
    // Bare-metal Microsoft Surface built on a host named `wsl-builder` must NOT be classified as WSL or Hyper-V.
    let surface_tmp = tempfile::tempdir().expect("tempdir");
    let root = surface_tmp.path();
    write_file(
        &root.join("proc/version"),
        b"Linux version 6.12.1 (ci@wsl-builder) (gcc 14.2.0) #1 SMP PREEMPT_DYNAMIC\n",
    );
    write_file(&root.join("sys/class/dmi/id/sys_vendor"), b"Microsoft Corporation\n");
    write_file(&root.join("sys/class/dmi/id/product_name"), b"Surface Laptop 5\n");
    write_file(&root.join("sys/class/hwmon/hwmon0/name"), b"bxe\n");
    write_file(&root.join("sys/class/hwmon/hwmon0/temp1_input"), b"45000\n");
    write_file(&root.join("sys/class/hwmon/hwmon0/temp_emergency_input"), b"99000\n");
    write_file(&root.join("sys/class/hwmon/hwmon1/name"), b"xe\n");
    write_file(&root.join("sys/class/hwmon/hwmon1/temp1_input"), b"52000\n");

    let ext = collect_from_root(root, &LinuxEnvSnapshot::default());
    assert_eq!(ext.runtime.container, None);
    assert_eq!(ext.hwmon.len(), 2);
    assert_eq!(ext.hwmon[0].temps.len(), 1);
    assert_eq!(ext.hwmon[0].temps[0].category.as_deref(), Some("board"));
    assert_eq!(ext.hwmon[1].temps[0].category.as_deref(), Some("gpu"));

    // Real WSL2 kernel release in `/proc/version` must still be detected as WSL.
    let wsl_tmp = tempfile::tempdir().expect("tempdir");
    write_file(
        &wsl_tmp.path().join("proc/version"),
        b"Linux version 5.15.153.1-microsoft-standard-WSL2 (root@build) #1 SMP\n",
    );
    let wsl_ext = collect_from_root(wsl_tmp.path(), &LinuxEnvSnapshot::default());
    assert_eq!(wsl_ext.runtime.container.as_deref(), Some("wsl"));

    // Actual Hyper-V VM (Microsoft Corporation + Virtual Machine) must be detected.
    let hv_tmp = tempfile::tempdir().expect("tempdir");
    write_file(&hv_tmp.path().join("sys/class/dmi/id/sys_vendor"), b"Microsoft Corporation\n");
    write_file(&hv_tmp.path().join("sys/class/dmi/id/product_name"), b"Virtual Machine\n");
    let hv_ext = collect_from_root(hv_tmp.path(), &LinuxEnvSnapshot::default());
    assert_eq!(hv_ext.runtime.container.as_deref(), Some("hyperv"));
}

#[cfg(feature = "nsh")]
mod nsh_capability_tests {
    use std::sync::Arc;

    use nsh_core::access::{Access, Capabilities, TrustedPaths};
    use nsh_core::element::{Quotas, System, codes, declarations};
    use nsh_hwinfo::{HwInfo, authorize_hwinfo_access};

    fn make_system(application: bool) -> System {
        let mut declared = Capabilities::default();
        declared.application = application;
        System::new(
            Arc::new(Access {
                declared,
                granted: None,
            }),
            None,
            TrustedPaths::default(),
            Quotas::default(),
        )
    }

    fn make_unrestricted_system() -> System {
        System::new(Arc::new(Access::all()), None, TrustedPaths::default(), Quotas::default())
    }

    #[test]
    fn capability_enforcement_blocks_ungranted_and_permits_granted_or_unrestricted() {
        let denied = make_system(false);
        let err = authorize_hwinfo_access(&denied, "snapshot").expect_err("must deny without capability");
        assert_eq!(err.code(), codes::ACCESS_DENIED);

        let js_err = HwInfo::platform(make_system(false)).expect_err("HwInfo.platform must deny");
        assert!(
            format!("{js_err:?}").contains("application"),
            "error should explain missing application capability: {js_err:?}"
        );

        let js_err_ext = HwInfo::ext(make_system(false)).expect_err("HwInfo.ext must deny");
        assert!(format!("{js_err_ext:?}").contains("application"));

        // Granted via `capabilities.application: true`
        let granted_plat = HwInfo::platform(make_system(true)).expect("granted platform");
        assert!(!granted_plat.os.is_empty());
        let granted_snap = HwInfo::snapshot(make_system(true)).expect("granted snapshot");
        assert!(granted_snap.cpu.logical_cores >= 1);

        // Unrestricted standalone mode
        let unrestricted_plat = HwInfo::platform(make_unrestricted_system()).expect("unrestricted platform");
        assert_eq!(unrestricted_plat.os, granted_plat.os);
    }

    #[test]
    fn typescript_declarations_export_hwinfo_and_platform_ext() {
        let ui_set = nsh_hwinfo::registry();
        let dts = declarations(&ui_set, &[]);
        assert!(dts.contains("HwInfo"), "declarations must export HwInfo:\n{dts}");
        assert!(dts.contains("snapshot"), "declarations must export snapshot");
        assert!(dts.contains("linuxExt"), "declarations must export linuxExt");
        assert!(dts.contains("macosExt"), "declarations must export macosExt");
        assert!(dts.contains("windowsExt"), "declarations must export windowsExt");
        assert!(dts.contains("iosExt"), "declarations must export iosExt");
        assert!(dts.contains("androidExt"), "declarations must export androidExt");
        assert!(dts.contains("webExt"), "declarations must export webExt");
        assert!(dts.contains("PlatformExt"), "declarations must export PlatformExt");
    }
}
