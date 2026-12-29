import type { HardwareSnapshot } from "nsh-hwinfo";

export function formatBytes(bytes: number | null | undefined): string {
  if (bytes === null || bytes === undefined || !Number.isFinite(bytes) || bytes <= 0) {
    return "0 B";
  }
  const units = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return `${value.toFixed(unit === 0 ? 0 : value >= 100 ? 1 : 2)} ${units[unit]}`;
}

export function formatKib(kib: number | null | undefined): string {
  if (kib === null || kib === undefined || !Number.isFinite(kib) || kib <= 0) {
    return "0 B";
  }
  return formatBytes(kib * 1024);
}

export function formatUptime(secs: number | null | undefined): string {
  if (secs === null || secs === undefined || !Number.isFinite(secs) || secs < 0) {
    return "N/A";
  }
  const whole = Math.floor(secs);
  const days = Math.floor(whole / 86400);
  const hours = Math.floor((whole % 86400) / 3600);
  const mins = Math.floor((whole % 3600) / 60);
  const rem = whole % 60;
  if (days > 0) return `${days}d ${hours}h ${mins}m`;
  if (hours > 0) return `${hours}h ${mins}m ${rem}s`;
  if (mins > 0) return `${mins}m ${rem}s`;
  return `${rem}s`;
}

export function formatMhz(mhz: number | null | undefined): string {
  if (mhz === null || mhz === undefined || !Number.isFinite(mhz) || mhz <= 0) {
    return "N/A";
  }
  if (mhz >= 1000) {
    return `${(mhz / 1000).toFixed(2)} GHz`;
  }
  return `${mhz.toFixed(0)} MHz`;
}

export function formatPercent(value: number | null | undefined): string {
  if (value === null || value === undefined || !Number.isFinite(value)) {
    return "N/A";
  }
  return `${Math.max(0, Math.min(100, value)).toFixed(1)}%`;
}

export function formatHex16(value: number | null | undefined): string {
  if (value === null || value === undefined || !Number.isFinite(value)) {
    return "N/A";
  }
  return `0x${value.toString(16).padStart(4, "0")}`;
}

export function formatHex24(value: number | null | undefined): string {
  if (value === null || value === undefined || !Number.isFinite(value)) {
    return "N/A";
  }
  return `0x${value.toString(16).padStart(6, "0")}`;
}

export function formatOptional(
  value: string | number | boolean | null | undefined,
  suffix = "",
): string {
  if (value === null || value === undefined || value === "") {
    return "N/A";
  }
  return `${String(value)}${suffix}`;
}

export function percentOf(used: number, total: number): number {
  if (!Number.isFinite(used) || !Number.isFinite(total) || total <= 0) {
    return 0;
  }
  return Math.max(0, Math.min(100, (used / total) * 100));
}

export function matchesFilter(query: string, ...fields: Array<string | number | null | undefined>): boolean {
  const needle = query.trim().toLowerCase();
  if (!needle) {
    return true;
  }
  for (const field of fields) {
    if (field !== null && field !== undefined && String(field).toLowerCase().includes(needle)) {
      return true;
    }
  }
  return false;
}

export function formatError(err: unknown): string {
  if (err && typeof err === "object") {
    const code = "code" in err ? String((err as { code?: unknown }).code ?? "") : "";
    const message = "message" in err ? String((err as { message?: unknown }).message ?? err) : String(err);
    return code ? `[${code}] ${message}` : message;
  }
  return String(err);
}

export function aggregateUniqueStorage(
  disks: HardwareSnapshot["disks"],
): { totalBytes: number; usedBytes: number; uniqueDevices: number } {
  const seen = new Set<string>();
  let totalBytes = 0;
  let usedBytes = 0;
  let uniqueDevices = 0;
  for (const disk of disks) {
    const key = disk.devicePath ?? `${disk.name}:${disk.mountPoint ?? ""}`;
    if (seen.has(key)) {
      continue;
    }
    seen.add(key);
    uniqueDevices += 1;
    totalBytes += disk.totalBytes;
    usedBytes += disk.usedBytes;
  }
  return { totalBytes, usedBytes, uniqueDevices };
}

export function buildDiagnosticsSummary(snap: HardwareSnapshot, sampleNumber: number): string {
  const memPct = percentOf(snap.memory.usedBytes, snap.memory.totalBytes);
  const storage = aggregateUniqueStorage(snap.disks);
  const lines = [
    `=== nsh-hwinfo Diagnostics Report (Sample #${sampleNumber}) ===`,
    `Target:     ${snap.platform.os} (${snap.platform.family} / ${snap.platform.arch} / ${snap.platform.pointerWidth}-bit ${snap.platform.endianness})`,
    `Host:       ${snap.system.hostname ?? "N/A"} | OS: ${snap.system.osPrettyName ?? snap.system.osName}`,
    `Kernel:     ${snap.system.kernelVersion ?? "N/A"} | Uptime: ${formatUptime(snap.system.uptimeSecs)}`,
    `Hardware:   ${[snap.system.vendor, snap.system.productName, snap.system.boardName].filter(Boolean).join(" / ") || "N/A"}`,
    `CPU:        ${snap.cpu.brand ?? snap.cpu.modelName ?? "N/A"} (${snap.cpu.physicalCores ?? "?"}P / ${snap.cpu.logicalCores}L, cur ${formatMhz(snap.cpu.currentMhz)})`,
    `Memory:     ${formatBytes(snap.memory.usedBytes)} / ${formatBytes(snap.memory.totalBytes)} (${memPct.toFixed(1)}%), Swap ${formatBytes(snap.memory.swapUsedBytes)} / ${formatBytes(snap.memory.swapTotalBytes)}`,
    `Storage:    ${storage.uniqueDevices} device(s) (${snap.disks.length} mount(s)), ${formatBytes(storage.usedBytes)} / ${formatBytes(storage.totalBytes)} used, ${snap.diskIo.length} I/O counter(s)`,
    `Graphics:   ${snap.gpus.length} GPU(s), ${snap.displays.length} display(s), ${snap.accelerators.length} accelerator(s)`,
    `Network:    ${snap.network.length} interface(s) (${snap.network.filter((i) => i.isUp).length} UP), GW=[${snap.networkConfig.defaultGateways.join(", ")}], DNS=[${snap.networkConfig.dnsServers.join(", ")}]`,
    `Power:      source=${snap.power.source}, ac=${formatOptional(snap.power.onAcPower)}, batteries=${snap.power.batteries.length}`,
    `Sensors:    ${snap.sensors.thermals.length} thermal, ${snap.sensors.fans.length} fan, ${snap.sensors.electrical.length} electrical, ${snap.sensors.motionAndEnv.length} motion/env`,
    `Security:   UEFI=${formatOptional(snap.security.uefiBoot)}, SecureBoot=${formatOptional(snap.security.secureBoot)}, TPM=${formatOptional(snap.security.tpmPresent)} (${formatOptional(snap.security.tpmVersion)}), Integrity=${formatOptional(snap.security.platformIntegrity)}, Enc=${formatOptional(snap.security.diskEncryption)}`,
    `Runtime:    TZ=${formatOptional(snap.runtimeEnv.timezone)}, Locale=${formatOptional(snap.runtimeEnv.locale)}, Thermal=${formatOptional(snap.runtimeEnv.thermalState)}, RSS=${snap.runtimeEnv.processRssBytes ? formatBytes(snap.runtimeEnv.processRssBytes) : "N/A"}`,
    `Bus:        ${snap.peripherals.pci.length} PCI, ${snap.peripherals.usb.length} USB, ${snap.peripherals.input.length} input, ${snap.peripherals.audio.length} audio`,
    `Ext:        platform=${snap.ext.platform}`,
  ];
  return lines.join("\n");
}
