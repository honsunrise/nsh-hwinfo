//! Minimal, strictly scoped Unix libc FFI helpers (`statvfs`, `sysconf`, `uname`, `getifaddrs`).

#![cfg(unix)]

use std::collections::BTreeMap;
use std::ffi::{CStr, CString};
use std::net::{Ipv4Addr, Ipv6Addr};

/// Basic `uname(2)` fields.
#[derive(Debug, Clone, Default)]
#[allow(dead_code)]
pub(crate) struct UnameInfo {
    pub nodename: String,
    pub release: String,
}

/// Filesystem capacity and mount flags returned by `statvfs(2)`.
#[derive(Debug, Clone, Copy, Default)]
#[allow(dead_code)]
pub(crate) struct FsStat {
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub used_bytes: u64,
    pub read_only: bool,
}

/// Per-interface addresses and flags collected via `getifaddrs(3)`.
#[derive(Debug, Clone, Default)]
#[allow(dead_code)]
pub(crate) struct IfAddrSummary {
    pub ipv4: Vec<String>,
    pub ipv6: Vec<String>,
    pub is_up: bool,
    pub is_running: bool,
    pub is_loopback: bool,
    pub mac: Option<String>,
    pub mtu: Option<u32>,
    pub speed_mbps: Option<u64>,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
    pub rx_packets: u64,
    pub tx_packets: u64,
}

/// Returns the OS virtual memory page size in bytes.
pub(crate) fn page_size_bytes() -> Option<u64> {
    // SAFETY: `sysconf(_SC_PAGESIZE)` has no preconditions or pointer arguments.
    let size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    u64::try_from(size).ok().filter(|&v| v > 0)
}

/// Queries `uname(2)` for kernel and host identity.
pub(crate) fn uname() -> Option<UnameInfo> {
    let mut raw: libc::utsname = unsafe { std::mem::zeroed() };
    // SAFETY: `raw` is a valid mutable pointer to `libc::utsname`.
    if unsafe { libc::uname(&mut raw) } != 0 {
        return None;
    }

    let cstr_field = |buf: &[libc::c_char]| -> String {
        // SAFETY: `uname(2)` guarantees NUL-terminated strings inside each fixed buffer.
        #[allow(clippy::unnecessary_cast)]
        let bytes: Vec<u8> = buf.iter().take_while(|&&c| c != 0).map(|&c| c as u8).collect();
        String::from_utf8_lossy(&bytes).into_owned()
    };

    Some(UnameInfo {
        nodename: cstr_field(&raw.nodename),
        release: cstr_field(&raw.release),
    })
}

/// Queries `statvfs(2)` for a mounted filesystem path.
#[allow(dead_code)]
pub(crate) fn statvfs(path: &str) -> Option<FsStat> {
    statvfs_bytes(path.as_bytes())
}

/// Queries `statvfs(2)` for a raw byte filesystem path (preserving non-UTF-8 Unix paths).
#[allow(dead_code)]
pub(crate) fn statvfs_bytes(path: &[u8]) -> Option<FsStat> {
    let cpath = CString::new(path).ok()?;
    let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: `cpath` is a valid NUL-terminated path and `st` is writable.
    if unsafe { libc::statvfs(cpath.as_ptr(), &mut st) } != 0 {
        return None;
    }

    #[allow(clippy::unnecessary_cast)]
    let frsize = if st.f_frsize > 0 {
        st.f_frsize as u64
    } else {
        st.f_bsize as u64
    };
    #[allow(clippy::unnecessary_cast)]
    let total_bytes = (st.f_blocks as u64).saturating_mul(frsize);
    #[allow(clippy::unnecessary_cast)]
    let available_bytes = (st.f_bavail as u64).saturating_mul(frsize);
    #[allow(clippy::unnecessary_cast)]
    let free_bytes = (st.f_bfree as u64).saturating_mul(frsize);
    let used_bytes = total_bytes.saturating_sub(free_bytes);
    #[allow(clippy::unnecessary_cast)]
    let read_only = (st.f_flag as u64 & libc::ST_RDONLY as u64) != 0;

    Some(FsStat {
        total_bytes,
        available_bytes,
        used_bytes,
        read_only,
    })
}

/// Queries 1m / 5m / 15m load averages on Unix targets supporting `getloadavg(3)`.
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    all(target_os = "linux", target_env = "gnu")
))]
#[allow(dead_code)]
pub(crate) fn load_averages() -> Option<(f64, f64, f64)> {
    let mut vals = [0.0f64; 3];
    // SAFETY: `vals` has room for 3 `c_double` entries.
    let count = unsafe { libc::getloadavg(vals.as_mut_ptr(), 3) };
    if count == 3 {
        Some((vals[0], vals[1], vals[2]))
    } else {
        None
    }
}

/// Fallback when `getloadavg(3)` is not available (for example Android / musl).
#[cfg(not(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    all(target_os = "linux", target_env = "gnu")
)))]
#[allow(dead_code)]
pub(crate) fn load_averages() -> Option<(f64, f64, f64)> {
    None
}

/// Enumerates interface addresses, flags, and (on Apple/BSD) link-layer stats via `getifaddrs(3)`.
pub(crate) fn interface_addresses() -> BTreeMap<String, IfAddrSummary> {
    let mut result: BTreeMap<String, IfAddrSummary> = BTreeMap::new();
    let mut head: *mut libc::ifaddrs = std::ptr::null_mut();

    // SAFETY: `head` receives an allocated linked list freed unconditionally with `freeifaddrs`.
    if unsafe { libc::getifaddrs(&mut head) } != 0 || head.is_null() {
        return result;
    }

    let mut cur = head;
    while !cur.is_null() {
        // SAFETY: `cur` is a non-null node in the linked list returned by `getifaddrs`.
        let ifa = unsafe { &*cur };
        if !ifa.ifa_name.is_null() {
            // SAFETY: `ifa_name` is a NUL-terminated interface name string.
            let name = unsafe { CStr::from_ptr(ifa.ifa_name) }
                .to_string_lossy()
                .into_owned();
            let entry = result.entry(name).or_default();

            let flags = ifa.ifa_flags as i32;
            entry.is_up |= (flags & libc::IFF_UP) != 0;
            entry.is_running |= (flags & libc::IFF_RUNNING) != 0;
            entry.is_loopback |= (flags & libc::IFF_LOOPBACK) != 0;

            if !ifa.ifa_addr.is_null() {
                // SAFETY: `ifa_addr` is a non-null `sockaddr` pointer.
                let family = unsafe { (*ifa.ifa_addr).sa_family } as i32;
                if family == libc::AF_INET {
                    // SAFETY: `AF_INET` guarantees `ifa_addr` points to a `sockaddr_in`; `read_unaligned`
                    // avoids UB on 2-byte aligned `sockaddr` buffers returned by `getifaddrs`.
                    let sin = unsafe { std::ptr::read_unaligned(ifa.ifa_addr.cast::<libc::sockaddr_in>()) };
                    let ip = Ipv4Addr::from(u32::from_be(sin.sin_addr.s_addr)).to_string();
                    if !entry.ipv4.contains(&ip) {
                        entry.ipv4.push(ip);
                    }
                } else if family == libc::AF_INET6 {
                    // SAFETY: `AF_INET6` guarantees `ifa_addr` points to a `sockaddr_in6`; `read_unaligned`
                    // avoids UB on 2-byte aligned `sockaddr` buffers returned by `getifaddrs`.
                    let sin6 = unsafe { std::ptr::read_unaligned(ifa.ifa_addr.cast::<libc::sockaddr_in6>()) };
                    let ip = Ipv6Addr::from(sin6.sin6_addr.s6_addr).to_string();
                    if !entry.ipv6.contains(&ip) {
                        entry.ipv6.push(ip);
                    }
                } else {
                    extract_link_layer(ifa, family, entry);
                }
            }
        }
        cur = ifa.ifa_next;
    }

    // SAFETY: `head` was allocated by `getifaddrs`.
    unsafe { libc::freeifaddrs(head) };
    result
}

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd"))]
fn extract_link_layer(ifa: &libc::ifaddrs, family: i32, entry: &mut IfAddrSummary) {
    if family != libc::AF_LINK {
        return;
    }
    let base = ifa.ifa_addr.cast::<u8>();
    let data_offset = std::mem::offset_of!(libc::sockaddr_dl, sdl_data);
    // SAFETY: `AF_LINK` guarantees `ifa_addr` points to at least the fixed header of `sockaddr_dl`
    // up to `sdl_data`, and `sdl_len` reports the total valid byte length of the variable-length record.
    let (sdl_len, nlen, alen) = unsafe {
        let len = usize::from(*base.add(std::mem::offset_of!(libc::sockaddr_dl, sdl_len)));
        if len < data_offset {
            (0usize, 0usize, 0usize)
        } else {
            let nlen = usize::from(*base.add(std::mem::offset_of!(libc::sockaddr_dl, sdl_nlen)));
            let alen = usize::from(*base.add(std::mem::offset_of!(libc::sockaddr_dl, sdl_alen)));
            (len, nlen, alen)
        }
    };
    if alen == 6
        && let Some(mac_start) = data_offset.checked_add(nlen)
        && let Some(mac_end) = mac_start.checked_add(alen)
        && mac_end <= sdl_len
    {
        // SAFETY: `mac_start..mac_end` lies within the `sdl_len` bytes owned by `ifa_addr`.
        let mac_bytes = unsafe { std::slice::from_raw_parts(base.add(mac_start), alen) };
        let mac = mac_bytes
            .iter()
            .map(|&b| format!("{b:02x}"))
            .collect::<Vec<_>>()
            .join(":");
        if mac != "00:00:00:00:00:00" {
            entry.mac = Some(mac);
        }
    }
    if !ifa.ifa_data.is_null() {
        // SAFETY: On Apple/BSD `AF_LINK`, `ifa_data` points to `libc::if_data`.
        let data = unsafe { std::ptr::read_unaligned(ifa.ifa_data.cast::<libc::if_data>()) };
        if data.ifi_mtu > 0 {
            entry.mtu = Some(data.ifi_mtu);
        }
        if data.ifi_baudrate > 0 {
            entry.speed_mbps = Some(u64::from(data.ifi_baudrate) / 1_000_000);
        }
        entry.rx_bytes = u64::from(data.ifi_ibytes);
        entry.tx_bytes = u64::from(data.ifi_obytes);
        entry.rx_packets = u64::from(data.ifi_ipackets);
        entry.tx_packets = u64::from(data.ifi_opackets);
    }
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct DarwinVmMemory {
    pub used_bytes: u64,
    pub available_bytes: u64,
    pub free_bytes: u64,
    pub swap_total_bytes: u64,
    pub swap_used_bytes: u64,
    pub swap_free_bytes: u64,
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[allow(deprecated)]
pub(crate) fn darwin_vm_memory_stats(total_bytes: u64) -> Option<DarwinVmMemory> {
    unsafe extern "C" {
        fn mach_port_deallocate(task: libc::mach_port_t, name: libc::mach_port_t) -> libc::kern_return_t;
    }

    let page_size = page_size_bytes()?;
    let mut vm: libc::vm_statistics64 = unsafe { std::mem::zeroed() };
    let mut count = libc::HOST_VM_INFO64_COUNT;

    // SAFETY: `mach_host_self()` returns a send right that is released with `mach_port_deallocate`;
    // `vm` has size `HOST_VM_INFO64_COUNT` `integer_t` units.
    let kr = unsafe {
        let host = libc::mach_host_self();
        let kr = libc::host_statistics64(
            host,
            libc::HOST_VM_INFO64,
            (&mut vm as *mut libc::vm_statistics64).cast(),
            &mut count,
        );
        mach_port_deallocate(libc::mach_task_self(), host);
        kr
    };
    if kr != libc::KERN_SUCCESS {
        return None;
    }

    // Mach `free_count` includes `speculative_count`; exclude speculative cache pages from free RAM.
    let free_pages = u64::from(vm.free_count).saturating_sub(u64::from(vm.speculative_count));
    let free_bytes = free_pages.saturating_mul(page_size);
    let app_pages = u64::from(vm.internal_page_count).saturating_sub(u64::from(vm.purgeable_count));
    let used_pages = app_pages
        .saturating_add(u64::from(vm.wire_count))
        .saturating_add(u64::from(vm.compressor_page_count));
    let used_bytes = used_pages.saturating_mul(page_size).min(total_bytes);
    let available_bytes = total_bytes.saturating_sub(used_bytes);

    let (swap_total_bytes, swap_used_bytes, swap_free_bytes) = darwin_swap_usage().unwrap_or((0, 0, 0));

    Some(DarwinVmMemory {
        used_bytes,
        available_bytes,
        free_bytes: free_bytes.min(total_bytes),
        swap_total_bytes,
        swap_used_bytes,
        swap_free_bytes,
    })
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn darwin_swap_usage() -> Option<(u64, u64, u64)> {
    let cname = CString::new("vm.swapusage").ok()?;
    let mut xsw: libc::xsw_usage = unsafe { std::mem::zeroed() };
    let mut size = std::mem::size_of::<libc::xsw_usage>();
    // SAFETY: `xsw` is a valid writable `xsw_usage` buffer of `size` bytes.
    let rc = unsafe {
        libc::sysctlbyname(
            cname.as_ptr(),
            (&mut xsw as *mut libc::xsw_usage).cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    if rc == 0 && size >= std::mem::size_of::<libc::xsw_usage>() {
        Some((xsw.xsu_total, xsw.xsu_used, xsw.xsu_avail))
    } else {
        None
    }
}

#[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "freebsd")))]
fn extract_link_layer(_ifa: &libc::ifaddrs, _family: i32, _entry: &mut IfAddrSummary) {}
