import { Text, View } from "nsh";
import type { HardwareSnapshot } from "nsh-hwinfo";
import { Badge, EmptyState, KeyValueRow, MeterBar, SectionCard } from "./components";
import {
  formatBytes,
  formatHex16,
  formatHex24,
  formatKib,
  formatMhz,
  formatOptional,
  formatUptime,
  matchesFilter,
  percentOf,
} from "./format";

export function PlatformExtView(props: { snap: HardwareSnapshot; filter: string }) {
  const ext = props.snap.ext;
  const q = props.filter;

  if (ext.platform === "linux") {
    const d = ext.data;
    const vulns = Object.entries(d.cpu.vulnerabilities).filter(([k, v]) => matchesFilter(q, k, v));
    const pci = d.pciDevices.filter((p) =>
      matchesFilter(q, p.address, p.driver, formatHex16(p.vendorId), formatHex16(p.deviceId), formatHex24(p.classCode)),
    );
    const usb = d.usbDevices.filter((u) =>
      matchesFilter(q, u.sysName, u.manufacturer, u.product, formatHex16(u.vendorId), formatHex16(u.productId)),
    );
    const blocks = d.blockDevices.filter((b) =>
      matchesFilter(q, b.name, b.model, b.vendor, b.transport, b.scheduler),
    );
    const drm = d.drmCards.filter((c) => matchesFilter(q, c.card, c.driver, c.pciSlot));

    return (
      <View class="gap-3">
        <SectionCard
          title="Linux Native Extension"
          subtitle="DMI / SMBIOS, OS release, cgroup, kernel runtime, DRM, PCI/USB, hwmon, and Device Tree"
          badge="linux"
          badgeTone="accent"
        >
          <KeyValueRow label="Distribution" value={formatOptional(d.osRelease.prettyName ?? d.osRelease.name ?? d.osRelease.id)} />
          <KeyValueRow label="Version / Build" value={`${formatOptional(d.osRelease.versionId)} · ${formatOptional(d.osRelease.buildId)}`} />
          <KeyValueRow label="Init / Cgroup" value={`${formatOptional(d.runtime.initSystem)} / ${formatOptional(d.runtime.cgroupVersion)}`} />
          <KeyValueRow label="Container" value={formatOptional(d.runtime.container)} />
          <KeyValueRow label="Display Session" value={`${formatOptional(d.runtime.displayServer)} (${formatOptional(d.runtime.xdgCurrentDesktop)})`} />
          <KeyValueRow label="SMT / NUMA" value={`SMT=${formatOptional(d.cpu.smtActive)} · NUMA nodes=${d.cpu.numaNodes.length}`} />
          <KeyValueRow
            label="DMI Product / Board"
            value={`${formatOptional(d.dmi.sysVendor)} ${formatOptional(d.dmi.productName)} / ${formatOptional(d.dmi.boardName)}`}
          />
          <KeyValueRow
            label="DMI BIOS"
            value={`${formatOptional(d.dmi.biosVendor)} ${formatOptional(d.dmi.biosVersion)} (${formatOptional(d.dmi.biosDate)})`}
          />
        </SectionCard>

        <SectionCard
          title="Linux /proc/meminfo Breakdown"
          badge={`Slab ${formatKib(d.meminfo.slabKb)}`}
        >
          <KeyValueRow label="Buffers / Cached" value={`${formatKib(d.meminfo.buffersKb)} / ${formatKib(d.meminfo.cachedKb)}`} />
          <KeyValueRow label="Shmem / Reclaimable" value={`${formatKib(d.meminfo.shmemKb)} / ${formatKib(d.meminfo.sReclaimableKb)}`} />
          <KeyValueRow label="Active / Inactive" value={`${formatKib(d.meminfo.activeKb)} / ${formatKib(d.meminfo.inactiveKb)}`} />
          <KeyValueRow
            label="HugePages (Free / Total)"
            value={`${formatOptional(d.meminfo.hugepagesFree)} / ${formatOptional(d.meminfo.hugepagesTotal)} (${formatKib(d.meminfo.hugepagesizeKb)})`}
          />
        </SectionCard>

        {d.deviceTree ? (
          <SectionCard title="Device Tree (SBC / SoC)" badge="OF">
            <KeyValueRow label="Model" value={formatOptional(d.deviceTree.model)} />
            <KeyValueRow label="Compatible" value={d.deviceTree.compatible.join(", ") || "N/A"} />
          </SectionCard>
        ) : null}

        <SectionCard
          title={`DRM Graphics Cards (${drm.length})`}
          badge={`${d.hwmon.length} hwmon · ${d.thermalZones.length} thermal`}
        >
          {drm.length === 0 ? (
            <EmptyState message="No matching DRM cards reported in /sys/class/drm." />
          ) : (
            drm.slice(0, 6).map((card) => (
              <View class="rounded-lg border border-border/60 bg-secondary/30 p-3 gap-1">
                <View class="flex-row items-center justify-between gap-2">
                  <Text class="text-xs font-semibold text-foreground">{`${card.card} · ${card.driver ?? "unknown"}`}</Text>
                  <Badge label={card.pciSlot ?? "integrated"} />
                </View>
                <Text class="text-[11px] text-muted-foreground">
                  {`VRAM: ${card.vramUsedBytes !== null && card.vramUsedBytes !== undefined ? formatBytes(card.vramUsedBytes) : "N/A"} / ${card.vramTotalBytes !== null && card.vramTotalBytes !== undefined ? formatBytes(card.vramTotalBytes) : "N/A"} · Connectors: ${card.connectors.map((c) => `${c.name}(${c.status ?? "?"})`).join(", ") || "none"}`}
                </Text>
              </View>
            ))
          )}
        </SectionCard>

        <SectionCard
          title={`Block Topology (${blocks.length}) · PCI (${pci.length}) · USB (${usb.length})`}
          subtitle="Filtered by active search query"
        >
          {blocks.slice(0, 6).map((b) => (
            <KeyValueRow
              label={`${b.name} (${b.transport ?? (b.rotational ? "HDD" : "SSD")})`}
              value={`${formatBytes(b.sizeBytes)} · sched=${b.scheduler ?? "none"} · ${b.model ?? "generic"}`}
            />
          ))}
          {pci.slice(0, 6).map((p) => (
            <KeyValueRow
              label={`PCI ${p.address}`}
              value={`${formatHex16(p.vendorId)}:${formatHex16(p.deviceId)} · driver=${p.driver ?? "none"}`}
            />
          ))}
          {usb.slice(0, 6).map((u) => (
            <KeyValueRow
              label={`USB ${u.sysName}`}
              value={`${u.product ?? u.manufacturer ?? "Device"} (${formatHex16(u.vendorId)}:${formatHex16(u.productId)})`}
            />
          ))}
        </SectionCard>

        <SectionCard
          title={`CPU Mitigations (${vulns.length})`}
          badge={`${d.cpu.cores.length} cpufreq cores`}
        >
          {vulns.length === 0 ? (
            <EmptyState message="No matching CPU vulnerability entries." />
          ) : (
            vulns.slice(0, 10).map(([name, status]) => <KeyValueRow label={name} value={status} />)
          )}
        </SectionCard>
      </View>
    );
  }

  if (ext.platform === "macos") {
    const d = ext.data;
    const gpus = d.gpus.filter((g) => matchesFilter(q, g.name, g.vendor, g.metalSupport));
    return (
      <View class="gap-3">
        <SectionCard
          title="macOS Native Extension"
          subtitle="sysctlbyname topology, Apple Silicon P/E cores, caches, Metal GPUs, and pmset power"
          badge={d.isAppleSilicon ? "Apple Silicon" : "Intel Mac"}
          badgeTone="accent"
        >
          <KeyValueRow label="Hardware Model" value={`${formatOptional(d.hwModel)} (${formatOptional(d.hwMachine)})`} />
          <KeyValueRow label="CPU Brand" value={formatOptional(d.cpuBrand)} />
          <KeyValueRow
            label="Topology (Phys / Log)"
            value={`${formatOptional(d.physicalCpu)} physical / ${formatOptional(d.logicalCpu)} logical`}
          />
          <KeyValueRow
            label="P-Cores / E-Cores"
            value={`${formatOptional(d.perfLevel0PhysicalCpu)} performance / ${formatOptional(d.perfLevel1PhysicalCpu)} efficiency`}
          />
          <KeyValueRow
            label="Caches (L1i / L1d / L2 / L3)"
            value={`${formatBytes(d.l1iCacheBytes)} / ${formatBytes(d.l1dCacheBytes)} / ${formatBytes(d.l2CacheBytes)} / ${formatBytes(d.l3CacheBytes)}`}
          />
          <KeyValueRow label="Physical Memory" value={formatBytes(d.memsizeBytes)} />
          <KeyValueRow label="macOS Version / Build" value={`${formatOptional(d.osProductVersion)} (${formatOptional(d.osBuildVersion)})`} />
          <KeyValueRow label="Darwin Kernel" value={formatOptional(d.kernelRelease)} />
          <KeyValueRow label="Rosetta 2 Translated" value={formatOptional(d.rosettaTranslated)} />
          <KeyValueRow
            label="Power / Battery"
            value={`${formatOptional(d.powerSource)} · ${d.batteryPercent !== null && d.batteryPercent !== undefined ? `${d.batteryPercent}%` : "N/A"} (${formatOptional(d.batteryState)})`}
          />
        </SectionCard>

        <SectionCard title={`Metal GPUs (${gpus.length}) & Displays (${d.displays.length})`}>
          {gpus.length === 0 ? (
            <EmptyState message="No matching macOS GPU entries." />
          ) : (
            gpus.map((g) => (
              <KeyValueRow
                label={g.name}
                value={`${g.vendor ?? "Apple"} · cores=${formatOptional(g.coreCount)} · ${g.metalSupport ?? "Metal"}`}
              />
            ))
          )}
          {d.displays.map((disp) => (
            <KeyValueRow
              label={`${disp.name}${disp.mainDisplay ? " (Main)" : ""}`}
              value={`${formatOptional(disp.widthPx)}x${formatOptional(disp.heightPx)} @ ${disp.refreshRateHz ? `${disp.refreshRateHz.toFixed(0)} Hz` : "N/A"}`}
            />
          ))}
        </SectionCard>
      </View>
    );
  }

  if (ext.platform === "windows") {
    const d = ext.data;
    const drives = d.logicalDrives.filter((dr) =>
      matchesFilter(q, dr.rootPath, dr.volumeLabel, dr.fsName, dr.driveType),
    );
    return (
      <View class="gap-3">
        <SectionCard
          title="Windows Native Extension"
          subtitle="Win32 APIs, Registry hardware keys, GDI adapters, and raw RSMB SMBIOS tables"
          badge="windows"
          badgeTone="accent"
        >
          <KeyValueRow label="Computer / Edition" value={`${formatOptional(d.computerName)} · ${formatOptional(d.productName)} ${formatOptional(d.displayVersion)}`} />
          <KeyValueRow label="Build / UBR" value={`${formatOptional(d.currentBuild)}.${formatOptional(d.ubr)}`} />
          <KeyValueRow label="Processor (Registry)" value={`${formatOptional(d.cpuNameRegistry)} (${formatMhz(d.cpuMhzRegistry)})`} />
          <KeyValueRow
            label="Architecture / Logical"
            value={`${formatOptional(d.processorArchitecture)} · ${formatOptional(d.logicalProcessors, " logical")}`}
          />
          <KeyValueRow label="System (Registry)" value={`${formatOptional(d.systemManufacturerRegistry)} ${formatOptional(d.systemProductNameRegistry)}`} />
          <KeyValueRow label="BIOS (Registry)" value={`${formatOptional(d.biosVendorRegistry)} ${formatOptional(d.biosVersionRegistry)} (${formatOptional(d.biosReleaseDateRegistry)})`} />
          <KeyValueRow
            label="Uptime"
            value={
              d.uptimeMs !== null && d.uptimeMs !== undefined
                ? formatUptime(Math.floor(d.uptimeMs / 1000))
                : "N/A"
            }
          />
          {d.memoryLoadPercent !== null && d.memoryLoadPercent !== undefined ? (
            <MeterBar
              percent={d.memoryLoadPercent}
              label="Win32 Memory Load"
              valueLabel={`${d.memoryLoadPercent}% (${formatBytes(Math.max(0, d.totalPhysBytes - d.availPhysBytes))} / ${formatBytes(d.totalPhysBytes)})`}
            />
          ) : (
            <KeyValueRow label="Win32 Memory Load" value="N/A" />
          )}
        </SectionCard>

        {d.smbios ? (
          <SectionCard
            title="Decoded SMBIOS Tables (RSMB)"
            badge={`${d.smbios.memoryDevices.length} DIMMs`}
            badgeTone="good"
          >
            <KeyValueRow label="BIOS" value={`${formatOptional(d.smbios.biosVendor)} ${formatOptional(d.smbios.biosVersion)}`} />
            <KeyValueRow label="System" value={`${formatOptional(d.smbios.systemManufacturer)} ${formatOptional(d.smbios.systemProductName)}`} />
            <KeyValueRow label="Baseboard" value={`${formatOptional(d.smbios.boardManufacturer)} ${formatOptional(d.smbios.boardProduct)}`} />
            <KeyValueRow label="Chassis" value={formatOptional(d.smbios.chassisType)} />
          </SectionCard>
        ) : null}

        <SectionCard title={`Logical Drives (${drives.length}) & GDI Adapters (${d.displayAdapters.length})`}>
          {drives.map((dr) => {
            const used = Math.max(0, dr.totalBytes - dr.availableBytes);
            return (
              <MeterBar
                percent={percentOf(used, dr.totalBytes)}
                label={`${dr.rootPath} ${dr.volumeLabel ? `(${dr.volumeLabel})` : ""} · ${dr.fsName ?? dr.driveType}`}
                valueLabel={`${formatBytes(used)} / ${formatBytes(dr.totalBytes)}`}
              />
            );
          })}
          {d.displayAdapters.map((ad) => (
            <KeyValueRow
              label={`${ad.deviceName}${ad.primary ? " (Primary)" : ""}`}
              value={`${ad.adapterString} · ${formatOptional(ad.widthPx)}x${formatOptional(ad.heightPx)} @ ${formatOptional(ad.refreshRateHz, " Hz")}`}
            />
          ))}
        </SectionCard>
      </View>
    );
  }

  if (ext.platform === "ios") {
    const d = ext.data;
    return (
      <SectionCard
        title="iOS Native Extension"
        subtitle="Apple sysctlbyname hardware identifier, P/E core counts, and sandbox runtime"
        badge={d.isSimulator ? "iOS Simulator" : "iOS Device"}
        badgeTone={d.isSimulator ? "warn" : "accent"}
      >
        <KeyValueRow label="Hardware Machine" value={formatOptional(d.hwMachine)} />
        <KeyValueRow label="Board Model" value={formatOptional(d.hwModel)} />
        <KeyValueRow label="CPU (Phys / Logical)" value={`${formatOptional(d.physicalCpu)} / ${formatOptional(d.ncpu)}`} />
        <KeyValueRow
          label="P-Cores / E-Cores"
          value={`${formatOptional(d.perfLevel0PhysicalCpu)} / ${formatOptional(d.perfLevel1PhysicalCpu)}`}
        />
        <KeyValueRow label="Memory" value={formatBytes(d.memsizeBytes)} />
        <KeyValueRow label="iOS Version / Build" value={`${formatOptional(d.osProductVersion)} (${formatOptional(d.osBuildVersion)})`} />
        <KeyValueRow label="Darwin Kernel" value={formatOptional(d.kernelRelease)} />
        <KeyValueRow label="Sandbox Home" value={formatOptional(d.sandboxHome)} />
      </SectionCard>
    );
  }

  if (ext.platform === "android") {
    const d = ext.data;
    return (
      <View class="gap-3">
        <SectionCard
          title="Android Native Extension"
          subtitle="Bionic system properties, SoC identity, ABI list, and Linux meminfo"
          badge={d.androidRelease ? `Android ${d.androidRelease}` : "android"}
          badgeTone="accent"
        >
          <KeyValueRow label="Device" value={`${formatOptional(d.productManufacturer)} ${formatOptional(d.productModel)} (${formatOptional(d.productBrand)} / ${formatOptional(d.productDevice)})`} />
          <KeyValueRow label="SoC / Hardware" value={`${formatOptional(d.socManufacturer)} ${formatOptional(d.socModel)} · hw=${formatOptional(d.hardware)} · board=${formatOptional(d.boardPlatform)}`} />
          <KeyValueRow label="Android Release / SDK" value={`${formatOptional(d.androidRelease)} (API ${formatOptional(d.sdkInt)})`} />
          <KeyValueRow label="CPU ABIs" value={d.cpuAbilist.join(", ") || "N/A"} />
          <KeyValueRow label="Build Fingerprint" value={formatOptional(d.buildFingerprint)} />
          <KeyValueRow label="RAM Total / Avail" value={`${formatKib(d.meminfo.memTotalKb)} / ${formatKib(d.meminfo.memAvailableKb)}`} />
        </SectionCard>
        {d.deviceTree ? (
          <SectionCard title="Device Tree">
            <KeyValueRow label="Model" value={formatOptional(d.deviceTree.model)} />
            <KeyValueRow label="Compatible" value={d.deviceTree.compatible.join(", ") || "N/A"} />
          </SectionCard>
        ) : null}
      </View>
    );
  }

  if (ext.platform === "web") {
    const d = ext.data;
    return (
      <SectionCard
        title="Web / WebAssembly Extension"
        subtitle="Browser / WASM target metadata with graceful sandboxed degradation"
        badge={d.isWasm ? "wasm32" : "web"}
        badgeTone="accent"
      >
        <KeyValueRow label="Target Architecture" value={`${d.arch} (${d.pointerWidth}-bit ${d.endianness})`} />
        <KeyValueRow label="Navigator Platform" value={formatOptional(d.navigatorPlatform)} />
        <KeyValueRow label="Hardware Concurrency" value={formatOptional(d.hardwareConcurrency, " threads")} />
        <KeyValueRow label="Device Memory" value={d.deviceMemoryGb ? `${d.deviceMemoryGb} GiB` : "N/A"} />
        <KeyValueRow label="WebGL Vendor" value={formatOptional(d.webglVendor)} />
        <KeyValueRow label="WebGL Renderer" value={formatOptional(d.webglRenderer)} />
        <KeyValueRow label="User Agent" value={formatOptional(d.userAgent)} />
      </SectionCard>
    );
  }

  return (
    <SectionCard title={`Platform Extension: ${ext.platform}`} badge={ext.platform}>
      <KeyValueRow label="OS" value={ext.data.os} />
      <KeyValueRow label="Architecture" value={ext.data.arch} />
      <KeyValueRow label="Family" value={ext.data.family} />
    </SectionCard>
  );
}
