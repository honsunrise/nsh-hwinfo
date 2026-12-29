//! Pure-Rust SMBIOS / DMI raw table parser (Types 0, 1, 2, 3, and 17).
//!
//! Decodes both raw SMBIOS structure streams (such as Linux `/sys/firmware/dmi/tables/DMI`)
//! and Windows `GetSystemFirmwareTable('RSMB', 0, ...)` `RawSMBIOSData` envelopes.

#![forbid(unsafe_code)]

#[cfg(feature = "nsh")]
use nsh_core::element::JsObject;
use serde::{Deserialize, Serialize};

use crate::common::MemoryModuleInfo;

/// Decoded SMBIOS firmware metadata extracted from Types 0, 1, 2, 3, and 17.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "nsh", derive(JsObject))]
pub struct SmbiosData {
    /// SMBIOS major specification version, when parsed from an envelope header.
    pub major_version: Option<u16>,
    /// SMBIOS minor specification version, when parsed from an envelope header.
    pub minor_version: Option<u16>,
    /// Type 0: BIOS vendor string.
    pub bios_vendor: Option<String>,
    /// Type 0: BIOS version string.
    pub bios_version: Option<String>,
    /// Type 0: BIOS release date string.
    pub bios_release_date: Option<String>,
    /// Type 1: System manufacturer.
    pub system_manufacturer: Option<String>,
    /// Type 1: System product name.
    pub system_product_name: Option<String>,
    /// Type 1: System version.
    pub system_version: Option<String>,
    /// Type 1: System SKU number.
    pub system_sku: Option<String>,
    /// Type 1: System family.
    pub system_family: Option<String>,
    /// Type 2: Baseboard manufacturer.
    pub board_manufacturer: Option<String>,
    /// Type 2: Baseboard product name.
    pub board_product: Option<String>,
    /// Type 2: Baseboard version.
    pub board_version: Option<String>,
    /// Type 3: Chassis manufacturer.
    pub chassis_manufacturer: Option<String>,
    /// Type 3: Decoded chassis type label (for example `"Desktop"`, `"Laptop"`, `"Notebook"`).
    pub chassis_type: Option<String>,
    /// Type 3: Raw numeric chassis type code (lower 7 bits of SMBIOS Type 3 offset 0x05).
    pub chassis_type_code: Option<u16>,
    /// Type 17: Physical memory devices (DIMM / SO-DIMM slots).
    pub memory_devices: Vec<MemoryModuleInfo>,
}

/// Parses a Windows `RawSMBIOSData` buffer returned by `GetSystemFirmwareTable(RSMB, 0, ...)`.
///
/// Envelope layout:
/// - `0`: `Used20CallingMethod` (`u8`)
/// - `1`: `SMBIOSMajorVersion` (`u8`)
/// - `2`: `SMBIOSMinorVersion` (`u8`)
/// - `3`: `DmiRevision` (`u8`)
/// - `4..8`: `Length` (`u32`, little-endian)
/// - `8..8 + Length`: SMBIOS structure table bytes
pub fn parse_windows_raw_smbios(raw: &[u8]) -> Option<SmbiosData> {
    if raw.len() < 8 {
        return None;
    }
    let major = u16::from(raw[1]);
    let minor = u16::from(raw[2]);
    let declared_len = u32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]) as usize;
    let payload = raw.get(8..)?;
    let slice_len = declared_len.min(payload.len());
    let mut parsed = parse_smbios_table(&payload[..slice_len]);
    parsed.major_version = Some(major);
    parsed.minor_version = Some(minor);
    Some(parsed)
}

/// Parses a raw SMBIOS structure stream (such as `/sys/firmware/dmi/tables/DMI`).
pub fn parse_smbios_table(table: &[u8]) -> SmbiosData {
    let mut data = SmbiosData::default();
    let mut offset = 0usize;

    while offset + 4 <= table.len() {
        let structure_type = table[offset];
        let formatted_len = usize::from(table[offset + 1]);
        if formatted_len < 4 || offset + formatted_len > table.len() {
            break;
        }
        let formatted = &table[offset..offset + formatted_len];
        let strings_start = offset + formatted_len;
        let (strings, next_offset) = parse_string_section(table, strings_start);

        match structure_type {
            0 => parse_type0_bios(formatted, &strings, &mut data),
            1 => parse_type1_system(formatted, &strings, &mut data),
            2 => parse_type2_baseboard(formatted, &strings, &mut data),
            3 => parse_type3_chassis(formatted, &strings, &mut data),
            17 => {
                if let Some(dimm) = parse_type17_memory_device(formatted, &strings) {
                    data.memory_devices.push(dimm);
                }
            },
            127 => break,
            _ => {},
        }

        if next_offset <= offset {
            break;
        }
        offset = next_offset;
    }

    data
}

/// Maps an SMBIOS Type 3 chassis type code (lower 7 bits) to a human-readable label.
pub fn chassis_type_name(code: u16) -> &'static str {
    match code & 0x7F {
        0x01 => "Other",
        0x02 => "Unknown",
        0x03 => "Desktop",
        0x04 => "Low Profile Desktop",
        0x05 => "Pizza Box",
        0x06 => "Mini Tower",
        0x07 => "Tower",
        0x08 => "Portable",
        0x09 => "Laptop",
        0x0A => "Notebook",
        0x0B => "Hand Held",
        0x0C => "Docking Station",
        0x0D => "All in One",
        0x0E => "Sub Notebook",
        0x0F => "Space-saving",
        0x10 => "Lunch Box",
        0x11 => "Main Server Chassis",
        0x12 => "Expansion Chassis",
        0x13 => "SubChassis",
        0x14 => "Bus Expansion Chassis",
        0x15 => "Peripheral Chassis",
        0x16 => "RAID Chassis",
        0x17 => "Rack Mount Chassis",
        0x18 => "Sealed-case PC",
        0x19 => "Multi-system Chassis",
        0x1A => "Compact PCI",
        0x1B => "Advanced TCA",
        0x1C => "Blade",
        0x1D => "Blade Enclosure",
        0x1E => "Tablet",
        0x1F => "Convertible",
        0x20 => "Detachable",
        0x21 => "IoT Gateway",
        0x22 => "Embedded PC",
        0x23 => "Mini PC",
        0x24 => "Stick PC",
        _ => "Unknown",
    }
}

/// Maps an SMBIOS Type 17 memory type byte to a human-readable technology name.
pub fn memory_type_name(code: u8) -> &'static str {
    match code {
        0x01 => "Other",
        0x02 => "Unknown",
        0x03 => "DRAM",
        0x0F => "SDRAM",
        0x12 => "DDR",
        0x13 => "DDR2",
        0x14 => "DDR2 FB-DIMM",
        0x18 => "DDR3",
        0x1A => "DDR4",
        0x1B => "LPDDR",
        0x1C => "LPDDR2",
        0x1D => "LPDDR3",
        0x1E => "LPDDR4",
        0x1F => "Logical non-volatile device",
        0x20 => "HBM",
        0x21 => "HBM2",
        0x22 => "DDR5",
        0x23 => "LPDDR5",
        0x24 => "HBM3",
        _ => "Unknown",
    }
}

fn parse_string_section(table: &[u8], start: usize) -> (Vec<String>, usize) {
    let mut strings = Vec::new();
    let mut pos = start;
    if pos + 1 >= table.len() {
        return (strings, table.len());
    }
    if table[pos] == 0 && table[pos + 1] == 0 {
        return (strings, pos + 2);
    }

    while pos < table.len() {
        if table[pos] == 0 {
            return (strings, pos + 1);
        }
        let end = table[pos..]
            .iter()
            .position(|&b| b == 0)
            .map_or(table.len(), |rel| pos + rel);
        let value = String::from_utf8_lossy(&table[pos..end]).trim().to_owned();
        strings.push(value);
        pos = end.saturating_add(1);
    }

    (strings, table.len())
}

fn get_string(formatted: &[u8], strings: &[String], index_offset: usize) -> Option<String> {
    let idx = usize::from(*formatted.get(index_offset)?);
    if idx == 0 {
        return None;
    }
    let val = strings.get(idx - 1)?.trim();
    if val.is_empty()
        || val.eq_ignore_ascii_case("to be filled by o.e.m.")
        || val.eq_ignore_ascii_case("not specified")
        || val.eq_ignore_ascii_case("none")
    {
        return None;
    }
    Some(val.to_owned())
}

fn read_u16_le(buf: &[u8], offset: usize) -> Option<u16> {
    let b0 = *buf.get(offset)?;
    let b1 = *buf.get(offset + 1)?;
    Some(u16::from_le_bytes([b0, b1]))
}

fn read_u32_le(buf: &[u8], offset: usize) -> Option<u32> {
    let b0 = *buf.get(offset)?;
    let b1 = *buf.get(offset + 1)?;
    let b2 = *buf.get(offset + 2)?;
    let b3 = *buf.get(offset + 3)?;
    Some(u32::from_le_bytes([b0, b1, b2, b3]))
}

fn parse_type0_bios(formatted: &[u8], strings: &[String], out: &mut SmbiosData) {
    out.bios_vendor = get_string(formatted, strings, 0x04);
    out.bios_version = get_string(formatted, strings, 0x05);
    out.bios_release_date = get_string(formatted, strings, 0x08);
}

fn parse_type1_system(formatted: &[u8], strings: &[String], out: &mut SmbiosData) {
    out.system_manufacturer = get_string(formatted, strings, 0x04);
    out.system_product_name = get_string(formatted, strings, 0x05);
    out.system_version = get_string(formatted, strings, 0x06);
    out.system_sku = get_string(formatted, strings, 0x19);
    out.system_family = get_string(formatted, strings, 0x1A);
}

fn parse_type2_baseboard(formatted: &[u8], strings: &[String], out: &mut SmbiosData) {
    out.board_manufacturer = get_string(formatted, strings, 0x04);
    out.board_product = get_string(formatted, strings, 0x05);
    out.board_version = get_string(formatted, strings, 0x06);
}

fn parse_type3_chassis(formatted: &[u8], strings: &[String], out: &mut SmbiosData) {
    out.chassis_manufacturer = get_string(formatted, strings, 0x04);
    if let Some(&raw_code) = formatted.get(0x05) {
        let code = u16::from(raw_code & 0x7F);
        out.chassis_type_code = Some(code);
        out.chassis_type = Some(chassis_type_name(code).to_owned());
    }
}

fn parse_type17_memory_device(formatted: &[u8], strings: &[String]) -> Option<MemoryModuleInfo> {
    let raw_size = read_u16_le(formatted, 0x0C)?;
    if raw_size == 0 {
        // Empty slot without an installed module.
        return None;
    }

    let capacity_bytes = if raw_size == 0xFFFF {
        // Installed module whose capacity is unknown per DMTF DSP0134.
        None
    } else if raw_size == 0x7FFF {
        let ext_mb = read_u32_le(formatted, 0x1C)? & 0x7FFF_FFFF;
        (ext_mb > 0)
            .then(|| u64::from(ext_mb).checked_mul(1024 * 1024))
            .flatten()
    } else if (raw_size & 0x8000) != 0 {
        let kb = u64::from(raw_size & 0x7FFF);
        kb.checked_mul(1024)
    } else {
        let mb = u64::from(raw_size);
        mb.checked_mul(1024 * 1024)
    };

    let slot = get_string(formatted, strings, 0x10);
    let bank_locator = get_string(formatted, strings, 0x11);
    let memory_type = formatted
        .get(0x12)
        .copied()
        .map(|code| memory_type_name(code).to_owned());

    // Per SMBIOS 3.3+ (DSP0134), Extended Speed (0x54) applies only when Speed (0x15) == 0xFFFF,
    // and Extended Configured Memory Speed (0x58) applies only when Configured Speed (0x20) == 0xFFFF.
    let raw_rated = read_u16_le(formatted, 0x15);
    let rated_speed = match raw_rated {
        Some(0xFFFF) => read_u32_le(formatted, 0x54)
            .map(|v| v & 0x7FFF_FFFF)
            .filter(|&s| s != 0),
        Some(s) if s != 0 => Some(u32::from(s)),
        _ => None,
    };

    let raw_configured = read_u16_le(formatted, 0x20);
    let configured_speed = match raw_configured {
        Some(0xFFFF) => read_u32_le(formatted, 0x58)
            .map(|v| v & 0x7FFF_FFFF)
            .filter(|&s| s != 0),
        Some(s) if s != 0 => Some(u32::from(s)),
        _ => None,
    };

    let speed_mhz = configured_speed.or(rated_speed);

    let manufacturer = get_string(formatted, strings, 0x17);
    let part_number = get_string(formatted, strings, 0x1A);

    Some(MemoryModuleInfo {
        slot,
        bank_locator,
        capacity_bytes,
        speed_mhz,
        memory_type,
        manufacturer,
        part_number,
    })
}
