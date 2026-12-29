//! macOS-specific hardware and OS telemetry (`sysctlbyname`, Apple Silicon P/E core topology,
//! Rosetta 2 detection, memory/cache sizes, display, GPU, and power telemetry).

#[cfg(feature = "nsh")]
use nsh_core::element::JsObject;
use serde::{Deserialize, Serialize};

/// Summarized macOS display entry (parsed from display probes).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct MacosDisplayInfo {
    /// Display name (for example `"Built-in Retina Display"`).
    pub name: String,
    /// Pixel width.
    pub width_px: Option<u32>,
    /// Pixel height.
    pub height_px: Option<u32>,
    /// Refresh rate in Hz.
    pub refresh_rate_hz: Option<f64>,
    /// Scale factor (for example `2.0` on Retina).
    pub scale_factor: Option<f64>,
    /// Whether this is the main display.
    pub main_display: bool,
}

/// Summarized macOS GPU / Metal adapter entry.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct MacosGpuInfo {
    /// GPU model / chipset name (for example `"Apple M4 Max"`).
    pub name: String,
    /// Vendor string (for example `"Apple"`, `"AMD"`, `"Intel"`).
    pub vendor: Option<String>,
    /// GPU core count (on Apple Silicon), if reported.
    pub core_count: Option<u32>,
    /// Metal family / feature support string (for example `"Metal 3"`).
    pub metal_support: Option<String>,
    /// Dedicated VRAM in bytes when discrete GPU reports it.
    pub vram_bytes: Option<u64>,
}

/// macOS-specific native extension payload.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct MacosExtInfo {
    /// Hardware model identifier (`hw.model`, for example `"Mac16,1"`).
    pub hw_model: Option<String>,
    /// Machine architecture (`hw.machine`, for example `"arm64"` or `"x86_64"`).
    pub hw_machine: Option<String>,
    /// Processor brand string (`machdep.cpu.brand_string`).
    pub cpu_brand: Option<String>,
    /// Total physical CPU cores (`hw.physicalcpu`).
    pub physical_cpu: Option<u32>,
    /// Total logical CPU threads (`hw.logicalcpu`).
    pub logical_cpu: Option<u32>,
    /// Performance-core count (`hw.perflevel0.physicalcpu`) on Apple Silicon.
    pub perf_level0_physical_cpu: Option<u32>,
    /// Efficiency-core count (`hw.perflevel1.physicalcpu`) on Apple Silicon.
    pub perf_level1_physical_cpu: Option<u32>,
    /// L1 instruction cache size in bytes (`hw.l1icachesize`).
    pub l1i_cache_bytes: Option<u64>,
    /// L1 data cache size in bytes (`hw.l1dcachesize`).
    pub l1d_cache_bytes: Option<u64>,
    /// L2 cache size in bytes (`hw.l2cachesize`).
    pub l2_cache_bytes: Option<u64>,
    /// L3 cache size in bytes (`hw.l3cachesize`).
    pub l3_cache_bytes: Option<u64>,
    /// Total physical memory in bytes (`hw.memsize`).
    pub memsize_bytes: Option<u64>,
    /// macOS marketing version (`kern.osproductversion`, for example `"15.3.1"`).
    pub os_product_version: Option<String>,
    /// macOS build version (`kern.osversion`, for example `"24D70"`).
    pub os_build_version: Option<String>,
    /// Darwin kernel release (`kern.osrelease`).
    pub kernel_release: Option<String>,
    /// Boot timestamp in Unix epoch seconds (`kern.boottime`).
    pub boot_timestamp_secs: Option<u64>,
    /// Whether the current process is translated under Rosetta 2 (`sysctl.proc_translated == 1`).
    pub rosetta_translated: Option<bool>,
    /// Whether running on Apple Silicon (`hw.machine == "arm64"` or Apple brand).
    pub is_apple_silicon: bool,
    /// Detected GPU / Metal adapters.
    pub gpus: Vec<MacosGpuInfo>,
    /// Detected displays.
    pub displays: Vec<MacosDisplayInfo>,
    /// Active power source reported by `pmset -g batt` (`"AC Power"` or `"Battery Power"`).
    pub power_source: Option<String>,
    /// Primary internal battery percentage (`0.0..=100.0`).
    pub battery_percent: Option<f64>,
    /// Primary internal battery charging state string (`"charging"`, `"discharging"`, `"charged"`).
    pub battery_state: Option<String>,
    /// Estimated minutes remaining from `pmset -g batt`.
    pub battery_remaining_mins: Option<u32>,
}

/// Parsed battery line summary from `pmset -g batt` output.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParsedPmsetBattery {
    /// Power source header (`"AC Power"` / `"Battery Power"`).
    pub power_source: Option<String>,
    /// Battery name (for example `"InternalBattery-0"`).
    pub name: Option<String>,
    /// Charge percentage (`0.0..=100.0`).
    pub percentage: Option<f64>,
    /// State token (`"charging"`, `"discharging"`, `"charged"`, `"finishing charge"`, `"AC attached"`).
    pub state: Option<String>,
    /// Remaining minutes until empty or full, if reported (`H:MM`).
    pub remaining_mins: Option<u32>,
}

/// Parses the textual output of `pmset -g batt`.
pub fn parse_pmset_batt(output: &str) -> ParsedPmsetBattery {
    let mut parsed = ParsedPmsetBattery::default();
    for line in output.lines() {
        let trimmed = line.trim();
        if let Some(start) = trimmed.find('\'')
            && let Some(end_rel) = trimmed[start + 1..].find('\'')
        {
            parsed.power_source = Some(trimmed[start + 1..start + 1 + end_rel].to_owned());
            continue;
        }
        if !trimmed.starts_with('-') {
            continue;
        }
        let body = trimmed.trim_start_matches('-').trim();
        let Some((name_part, rest)) = body.split_once('\t') else {
            continue;
        };
        let name = name_part.split_whitespace().next().unwrap_or("InternalBattery-0");
        parsed.name = Some(name.to_owned());

        let fields: Vec<&str> = rest.split(';').map(str::trim).collect();
        if let Some(pct_field) = fields.first()
            && let Some(pct_str) = pct_field.strip_suffix('%')
            && let Ok(pct) = pct_str.trim().parse::<f64>()
        {
            parsed.percentage = Some(pct);
        }
        if let Some(state_field) = fields.get(1)
            && !state_field.is_empty()
        {
            parsed.state = Some((*state_field).to_ascii_lowercase());
        }
        if let Some(time_field) = fields.get(2)
            && let Some(hm) = time_field.split_whitespace().next()
            && let Some((h_str, m_str)) = hm.split_once(':')
            && let (Ok(hours), Ok(mins)) = (h_str.parse::<u32>(), m_str.parse::<u32>())
        {
            parsed.remaining_mins = Some(hours.saturating_mul(60).saturating_add(mins));
        }
        break;
    }
    parsed
}

/// Collects macOS-specific hardware metadata when compiled for macOS; returns `None` elsewhere.
#[cfg(target_os = "macos")]
pub fn collect_live() -> Option<MacosExtInfo> {
    Some(macos_native::collect())
}

/// Returns `None` on non-macOS targets.
#[cfg(not(target_os = "macos"))]
pub fn collect_live() -> Option<MacosExtInfo> {
    None
}

#[cfg(target_os = "macos")]
mod macos_native {
    use std::ffi::CString;
    use std::process::Command;

    use super::{MacosDisplayInfo, MacosExtInfo, MacosGpuInfo, parse_pmset_batt};

    fn sysctl_string(name: &str) -> Option<String> {
        let cname = CString::new(name).ok()?;
        let mut size: libc::size_t = 0;
        // SAFETY: Querying buffer size with null output pointer is documented `sysctlbyname` usage.
        let rc = unsafe {
            libc::sysctlbyname(cname.as_ptr(), std::ptr::null_mut(), &mut size, std::ptr::null_mut(), 0)
        };
        if rc != 0 || size == 0 || size > 64 * 1024 {
            return None;
        }
        let mut buf = vec![0u8; size];
        // SAFETY: `buf` has `size` writable bytes matching the queried length.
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

    fn sysctl_i32(name: &str) -> Option<i32> {
        let cname = CString::new(name).ok()?;
        let mut val: i32 = 0;
        let mut size = std::mem::size_of::<i32>();
        // SAFETY: `val` is a valid `i32` buffer of `size` bytes.
        let rc = unsafe {
            libc::sysctlbyname(
                cname.as_ptr(),
                (&mut val as *mut i32).cast(),
                &mut size,
                std::ptr::null_mut(),
                0,
            )
        };
        if rc == 0 && size == std::mem::size_of::<i32>() {
            Some(val)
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

    fn run_command_utf8(program: &str, args: &[&str]) -> Option<String> {
        let output = Command::new(program).args(args).output().ok()?;
        if !output.status.success() {
            return None;
        }
        Some(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    fn probe_displays_and_gpus() -> (Vec<MacosGpuInfo>, Vec<MacosDisplayInfo>) {
        let mut gpus = Vec::new();
        let mut displays = Vec::new();
        let Some(raw) = run_command_utf8("/usr/sbin/system_profiler", &["SPDisplaysDataType"]) else {
            return (gpus, displays);
        };

        let mut current_gpu: Option<MacosGpuInfo> = None;
        let mut in_displays = false;
        let mut current_display: Option<MacosDisplayInfo> = None;

        for line in raw.lines() {
            let indent = line.len() - line.trim_start().len();
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if indent == 4 && trimmed.ends_with(':') {
                if let Some(d) = current_display.take() {
                    displays.push(d);
                }
                if let Some(g) = current_gpu.take() {
                    gpus.push(g);
                }
                in_displays = false;
                current_gpu = Some(MacosGpuInfo {
                    name: trimmed.trim_end_matches(':').to_owned(),
                    ..Default::default()
                });
                continue;
            }
            if trimmed == "Displays:" {
                in_displays = true;
                continue;
            }
            if in_displays {
                if indent == 8 && trimmed.ends_with(':') {
                    if let Some(d) = current_display.take() {
                        displays.push(d);
                    }
                    current_display = Some(MacosDisplayInfo {
                        name: trimmed.trim_end_matches(':').to_owned(),
                        ..Default::default()
                    });
                } else if let Some(disp) = current_display.as_mut()
                    && let Some((k, v)) = trimmed.split_once(':')
                {
                    let key = k.trim();
                    let val = v.trim();
                    if key == "Resolution" {
                        let nums: Vec<u32> = val
                            .split(|c: char| !c.is_ascii_digit())
                            .filter_map(|t| t.parse::<u32>().ok())
                            .collect();
                        if nums.len() >= 2 {
                            disp.width_px = Some(nums[0]);
                            disp.height_px = Some(nums[1]);
                        }
                        if val.contains("Retina") {
                            disp.scale_factor = Some(2.0);
                        }
                        if let Some(hz) = parse_hz_from_mode(val) {
                            disp.refresh_rate_hz = Some(hz);
                        }
                    } else if key == "UI Looks like" {
                        if let Some(hz) = parse_hz_from_mode(val) {
                            disp.refresh_rate_hz = Some(hz);
                        }
                    } else if key == "Main Display" && val.eq_ignore_ascii_case("yes") {
                        disp.main_display = true;
                    }
                }
            } else if let Some(gpu) = current_gpu.as_mut()
                && let Some((k, v)) = trimmed.split_once(':')
            {
                let key = k.trim();
                let val = v.trim();
                match key {
                    "Chipset Model" => gpu.name = val.to_owned(),
                    "Vendor" => gpu.vendor = Some(val.to_owned()),
                    "Total Number of Cores" => gpu.core_count = val.parse::<u32>().ok(),
                    "Metal Support" => gpu.metal_support = Some(val.to_owned()),
                    "VRAM (Total)" => {
                        let parts: Vec<&str> = val.split_whitespace().collect();
                        if let Some(num) = parts.first().and_then(|s| s.parse::<u64>().ok()) {
                            let mult = match parts.get(1).copied().unwrap_or("") {
                                "GB" => 1024 * 1024 * 1024,
                                "MB" => 1024 * 1024,
                                _ => 1,
                            };
                            gpu.vram_bytes = num.checked_mul(mult);
                        }
                    },
                    _ => {},
                }
            }
        }
        if let Some(d) = current_display.take() {
            displays.push(d);
        }
        if let Some(g) = current_gpu.take() {
            gpus.push(g);
        }
        (gpus, displays)
    }

    fn parse_hz_from_mode(val: &str) -> Option<f64> {
        let after_at = val.split_once('@')?.1.trim_start();
        let num_end = after_at
            .find(|c: char| !c.is_ascii_digit() && c != '.')
            .unwrap_or(after_at.len());
        let (num_str, rest) = after_at.split_at(num_end);
        let rest_trimmed = rest.trim_start();
        if !rest_trimmed
            .get(..2)
            .is_some_and(|s| s.eq_ignore_ascii_case("hz"))
        {
            return None;
        }
        let hz = num_str.parse::<f64>().ok()?;
        (hz.is_finite() && hz > 0.0).then_some(hz)
    }

    pub(super) fn collect() -> MacosExtInfo {
        let hw_model = sysctl_string("hw.model");
        let hw_machine = sysctl_string("hw.machine");
        let cpu_brand = sysctl_string("machdep.cpu.brand_string");
        let physical_cpu = sysctl_u64("hw.physicalcpu").and_then(|v| u32::try_from(v).ok());
        let logical_cpu = sysctl_u64("hw.logicalcpu").and_then(|v| u32::try_from(v).ok());
        let perf_level0_physical_cpu =
            sysctl_u64("hw.perflevel0.physicalcpu").and_then(|v| u32::try_from(v).ok());
        let perf_level1_physical_cpu =
            sysctl_u64("hw.perflevel1.physicalcpu").and_then(|v| u32::try_from(v).ok());
        let l1i_cache_bytes = sysctl_u64("hw.l1icachesize");
        let l1d_cache_bytes = sysctl_u64("hw.l1dcachesize");
        let l2_cache_bytes = sysctl_u64("hw.l2cachesize");
        let l3_cache_bytes = sysctl_u64("hw.l3cachesize");
        let memsize_bytes = sysctl_u64("hw.memsize");
        let os_product_version = sysctl_string("kern.osproductversion");
        let os_build_version = sysctl_string("kern.osversion");
        let kernel_release = sysctl_string("kern.osrelease");
        let boot_timestamp_secs = sysctl_boottime_secs();
        let rosetta_translated = sysctl_i32("sysctl.proc_translated").map(|v| v == 1);
        let is_apple_silicon = hw_machine.as_deref() == Some("arm64")
            || cpu_brand
                .as_deref()
                .is_some_and(|b| b.to_ascii_lowercase().contains("apple"));

        let (gpus, displays) = probe_displays_and_gpus();
        let pmset = run_command_utf8("/usr/bin/pmset", &["-g", "batt"])
            .map(|out| parse_pmset_batt(&out))
            .unwrap_or_default();

        MacosExtInfo {
            hw_model,
            hw_machine,
            cpu_brand,
            physical_cpu,
            logical_cpu,
            perf_level0_physical_cpu,
            perf_level1_physical_cpu,
            l1i_cache_bytes,
            l1d_cache_bytes,
            l2_cache_bytes,
            l3_cache_bytes,
            memsize_bytes,
            os_product_version,
            os_build_version,
            kernel_release,
            boot_timestamp_secs,
            rosetta_translated,
            is_apple_silicon,
            gpus,
            displays,
            power_source: pmset.power_source,
            battery_percent: pmset.percentage,
            battery_state: pmset.state,
            battery_remaining_mins: pmset.remaining_mins,
        }
    }
}
