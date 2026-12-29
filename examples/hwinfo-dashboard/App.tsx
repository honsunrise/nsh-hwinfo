import { cleanup, computed, mount, platform, Scroll, signal, Text, View, windowSize } from "nsh";
import { Input } from "nsh/base";
import { Window } from "nsh/desktop";
import { HwInfo, type HardwareSnapshot } from "nsh-hwinfo";
import {
  Badge,
  type BadgeTone,
  EmptyState,
  KeyValueRow,
  KpiCard,
  MeterBar,
  NavItem,
  SectionCard,
} from "./components";
import { PlatformExtView } from "./extViews";
import {
  aggregateUniqueStorage,
  buildDiagnosticsSummary,
  formatBytes,
  formatError,
  formatHex16,
  formatHex24,
  formatMhz,
  formatOptional,
  formatPercent,
  formatUptime,
  matchesFilter,
  percentOf,
} from "./format";

type TabId =
  | "overview"
  | "cpu_mem"
  | "storage_gpu"
  | "network_bus"
  | "power_sensors"
  | "ext"
  | "diagnostics";

function thermalTone(tempC: number, maxC?: number | null, critC?: number | null): BadgeTone {
  if (critC !== null && critC !== undefined && tempC >= critC - 5) return "danger";
  if (maxC !== null && maxC !== undefined && tempC >= maxC - 5) return "warn";
  if (tempC >= 80) return "danger";
  if (tempC >= 65) return "warn";
  return "good";
}

function OverviewTab(props: { snap: HardwareSnapshot }) {
  const s = props.snap;
  const memPct = percentOf(s.memory.usedBytes, s.memory.totalBytes);
  const storage = aggregateUniqueStorage(s.disks);
  const diskTotal = storage.totalBytes;
  const diskUsed = storage.usedBytes;
  const diskPct = percentOf(diskUsed, diskTotal);
  const primaryBat = s.power.batteries[0];
  const hottest = s.sensors.thermals.reduce<number | null>(
    (acc, t) => (acc === null || t.currentC > acc ? t.currentC : acc),
    s.cpu.temperatureC ?? null,
  );
  const upInterfaces = s.network.filter((i) => i.isUp).length;

  return (
    <View class="gap-4">
      <View class="rounded-xl border border-border bg-card p-5 gap-3">
        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <View class="gap-1 flex-1 min-w-[200px]">
            <Text class="text-lg font-semibold text-foreground">
              {s.system.hostname ?? s.system.productName ?? s.system.osName}
            </Text>
            <Text class="text-xs text-muted-foreground">
              {`${s.system.osPrettyName ?? s.system.osName} · Kernel ${formatOptional(s.system.kernelVersion)} · Uptime ${formatUptime(s.system.uptimeSecs)}`}
            </Text>
          </View>
          <View class="flex-row flex-wrap gap-1.5">
            <Badge label={`${s.platform.os} / ${s.platform.arch}`} tone="accent" />
            <Badge label={`${s.platform.pointerWidth}-bit ${s.platform.endianness}`} />
            {s.system.virtualization ? (
              <Badge label={`virt: ${s.system.virtualization}`} tone="warn" />
            ) : null}
          </View>
        </View>
        <View class="flex-row flex-wrap gap-2">
          <Badge label={`ext=${s.ext.platform}`} tone="good" />
          <Badge label={`${s.gpus.length} GPU`} />
          <Badge label={`${s.displays.length} Display`} />
          <Badge label={`${upInterfaces}/${s.network.length} Net UP`} />
          <Badge label={`${s.peripherals.pci.length} PCI · ${s.peripherals.usb.length} USB`} />
        </View>
      </View>

      <View class="flex-row flex-wrap gap-3">
        <KpiCard
          title="Processor"
          value={`${s.cpu.logicalCores} Threads`}
          subtitle={`${s.cpu.brand ?? s.cpu.modelName ?? s.cpu.vendor ?? "CPU"} · ${formatMhz(s.cpu.currentMhz ?? s.cpu.baseMhz)}`}
          badge={s.cpu.physicalCores ? `${s.cpu.physicalCores}P` : s.platform.arch}
          badgeTone="accent"
          meterPercent={s.cpu.usagePercent ?? undefined}
        />
        <KpiCard
          title="Memory"
          value={formatBytes(s.memory.totalBytes)}
          subtitle={`Used ${formatBytes(s.memory.usedBytes)} · Avail ${formatBytes(s.memory.availableBytes)}`}
          badge={`${memPct.toFixed(0)}%`}
          badgeTone={memPct >= 85 ? "danger" : memPct >= 65 ? "warn" : "good"}
          meterPercent={memPct}
        />
        <KpiCard
          title="Storage"
          value={diskTotal > 0 ? formatBytes(diskTotal) : `${s.disks.length} Vol`}
          subtitle={
            diskTotal > 0
              ? `Used ${formatBytes(diskUsed)} across ${storage.uniqueDevices} device(s)`
              : "No mounted volume telemetry"
          }
          badge={`${storage.uniqueDevices} Dev`}
          meterPercent={diskTotal > 0 ? diskPct : undefined}
        />
        <KpiCard
          title="Power & Thermal"
          value={
            primaryBat?.percentage !== undefined && primaryBat?.percentage !== null
              ? `${primaryBat.percentage.toFixed(0)}%`
              : s.power.source.toUpperCase()
          }
          subtitle={
            hottest !== null
              ? `Peak temp ${hottest.toFixed(1)} °C · ${s.sensors.thermals.length} thermal, ${s.sensors.fans.length} fan`
              : `AC: ${formatOptional(s.power.onAcPower)} · ${s.power.batteries.length} battery(s)`
          }
          badge={s.power.source}
          badgeTone={s.power.onAcPower === false ? "warn" : "good"}
          meterPercent={primaryBat?.percentage ?? undefined}
          meterTone={
            primaryBat?.percentage !== undefined && primaryBat?.percentage !== null
              ? primaryBat.percentage < 20
                ? "danger"
                : primaryBat.percentage < 45
                  ? "warn"
                  : "good"
              : undefined
          }
        />
      </View>

      <View class="flex-row flex-wrap gap-3">
        <View class="min-w-[260px] flex-1">
          <SectionCard title="System & Firmware" subtitle="Identity, chassis, and BIOS">
            <KeyValueRow label="Vendor / Product" value={`${formatOptional(s.system.vendor)} ${formatOptional(s.system.productName)}`} />
            <KeyValueRow label="Motherboard" value={`${formatOptional(s.system.boardVendor)} ${formatOptional(s.system.boardName)}`} />
            <KeyValueRow label="Chassis" value={formatOptional(s.system.chassisType)} />
            <KeyValueRow
              label="BIOS"
              value={`${formatOptional(s.system.biosVendor)} ${formatOptional(s.system.biosVersion)} (${formatOptional(s.system.biosDate)})`}
            />
            <KeyValueRow label="OS Build" value={formatOptional(s.system.buildVersion)} />
          </SectionCard>
        </View>
        <View class="min-w-[260px] flex-1">
          <SectionCard
            title="Security & Runtime"
            subtitle="Trust root, boot posture, and process environment"
            badge={s.security.tpmPresent ? `TPM ${s.security.tpmVersion ?? ""}`.trim() : "Posture"}
            badgeTone={s.security.secureBoot ? "good" : "neutral"}
          >
            <KeyValueRow
              label="UEFI / Secure Boot"
              value={`${formatOptional(s.security.uefiBoot)} / ${formatOptional(s.security.secureBoot)}`}
            />
            <KeyValueRow
              label="Integrity / Encryption"
              value={`${formatOptional(s.security.platformIntegrity)} · ${formatOptional(s.security.diskEncryption)}`}
            />
            <KeyValueRow
              label="Timezone / Locale"
              value={`${formatOptional(s.runtimeEnv.timezone)} · ${formatOptional(s.runtimeEnv.locale)}`}
            />
            <KeyValueRow
              label="Process RSS / FD Limit"
              value={`${s.runtimeEnv.processRssBytes ? formatBytes(s.runtimeEnv.processRssBytes) : "N/A"} / ${formatOptional(s.runtimeEnv.processOpenFilesLimit)}`}
            />
            {s.runtimeEnv.cgroupLimits ? (
              <KeyValueRow
                label="Cgroup Quota (CPU / Mem)"
                value={`${formatOptional(s.runtimeEnv.cgroupLimits.cpuQuotaCores, " cores")} / ${s.runtimeEnv.cgroupLimits.memoryMaxBytes ? formatBytes(s.runtimeEnv.cgroupLimits.memoryMaxBytes) : "unlimited"}`}
              />
            ) : null}
            {s.runtimeEnv.pressure ? (
              <KeyValueRow
                label="PSI avg10 (CPU / Mem / IO)"
                value={`${formatPercent(s.runtimeEnv.pressure.cpuSomeAvg10)} / ${formatPercent(s.runtimeEnv.pressure.memorySomeAvg10)} / ${formatPercent(s.runtimeEnv.pressure.ioSomeAvg10)}`}
              />
            ) : null}
          </SectionCard>
        </View>
        <View class="min-w-[260px] flex-1">
          <SectionCard
            title="Active Subsystems"
            subtitle={`NSH host runtime: ${platform.os} (${platform.desktop ? "desktop" : "mobile/web"})`}
            badge={`${s.platform.subsystems.length} modules`}
            badgeTone="accent"
          >
            <View class="flex-row flex-wrap gap-1.5 pt-1">
              {s.platform.subsystems.map((sub) => (
                <Badge label={sub} tone="neutral" />
              ))}
            </View>
          </SectionCard>
        </View>
      </View>
    </View>
  );
}

function CpuMemTab(props: { snap: HardwareSnapshot; filter: string }) {
  const cpu = props.snap.cpu;
  const mem = props.snap.memory;
  const memPct = percentOf(mem.usedBytes, mem.totalBytes);
  const swapPct = percentOf(mem.swapUsedBytes, mem.swapTotalBytes);
  const filteredFlags = cpu.features.filter((f) => matchesFilter(props.filter, f));

  return (
    <View class="gap-3">
      <SectionCard
        title="Processor Telemetry"
        subtitle={cpu.brand ?? cpu.modelName ?? "Host CPU"}
        badge={`${cpu.logicalCores} logical`}
        badgeTone="accent"
      >
        <KeyValueRow label="Vendor" value={formatOptional(cpu.vendor)} />
        <KeyValueRow
          label="Topology"
          value={`${formatOptional(cpu.physicalCores)} physical / ${cpu.logicalCores} logical`}
        />
        <KeyValueRow
          label="Clock (Base / Cur / Max)"
          value={`${formatMhz(cpu.baseMhz)} / ${formatMhz(cpu.currentMhz)} / ${formatMhz(cpu.maxMhz)}`}
        />
        <KeyValueRow
          label="Cache (L1i / L1d / L2 / L3)"
          value={`${formatBytes(cpu.l1InstructionCacheBytes)} / ${formatBytes(cpu.l1DataCacheBytes)} / ${formatBytes(cpu.l2CacheBytes)} / ${formatBytes(cpu.l3CacheBytes)}`}
        />
        <KeyValueRow
          label="Load Average (1m / 5m / 15m)"
          value={
            cpu.loadAverage1m !== undefined && cpu.loadAverage1m !== null
              ? `${cpu.loadAverage1m.toFixed(2)} / ${(cpu.loadAverage5m ?? 0).toFixed(2)} / ${(cpu.loadAverage15m ?? 0).toFixed(2)}`
              : "N/A"
          }
        />
        <KeyValueRow
          label="Package Temperature"
          value={cpu.temperatureC !== undefined && cpu.temperatureC !== null ? `${cpu.temperatureC.toFixed(1)} °C` : "N/A"}
        />
        {cpu.usagePercent !== undefined && cpu.usagePercent !== null ? (
          <MeterBar percent={cpu.usagePercent} label="Overall CPU Utilization" />
        ) : null}
      </SectionCard>

      {cpu.perCoreUsagePercent.length > 0 ? (
        <SectionCard title={`Per-Core Utilization (${cpu.perCoreUsagePercent.length} cores)`}>
          <View class="flex-row flex-wrap gap-2">
            {cpu.perCoreUsagePercent.slice(0, 16).map((pct, idx) => (
              <View class="min-w-[130px] flex-1 rounded-lg border border-border/60 bg-secondary/30 p-2">
                <MeterBar percent={pct} label={`CPU ${idx}`} valueLabel={`${pct.toFixed(0)}%`} height={5} />
              </View>
            ))}
          </View>
        </SectionCard>
      ) : null}

      <SectionCard
        title="RAM & Swap"
        badge={mem.pageSizeBytes ? `Page ${formatBytes(mem.pageSizeBytes)}` : undefined}
      >
        <MeterBar
          percent={memPct}
          label="Physical Memory"
          valueLabel={`${formatBytes(mem.usedBytes)} / ${formatBytes(mem.totalBytes)} (${memPct.toFixed(1)}%)`}
        />
        <MeterBar
          percent={swapPct}
          label="Swap Space"
          valueLabel={`${formatBytes(mem.swapUsedBytes)} / ${formatBytes(mem.swapTotalBytes)}`}
        />
        <KeyValueRow label="Available / Free RAM" value={`${formatBytes(mem.availableBytes)} / ${formatBytes(mem.freeBytes)}`} />
        <KeyValueRow label="Physical DIMM Modules" value={`${mem.modules.length}`} />
        {mem.modules.map((mod) => (
          <View class="rounded-lg border border-border/60 bg-secondary/30 p-2.5 gap-0.5">
            <Text class="text-xs font-medium text-foreground">
              {`${mod.slot ?? "DIMM"} · ${mod.capacityBytes != null ? formatBytes(mod.capacityBytes) : "Unknown"} · ${mod.memoryType ?? "RAM"}`}
            </Text>
            <Text class="text-[11px] text-muted-foreground">
              {`Speed: ${mod.speedMhz ? `${mod.speedMhz} MHz` : "N/A"} · Vendor: ${mod.manufacturer ?? "N/A"} · Part: ${mod.partNumber ?? "N/A"}`}
            </Text>
          </View>
        ))}
      </SectionCard>

      <SectionCard title={`Instruction Set Flags (${filteredFlags.length} / ${cpu.features.length})`}>
        {filteredFlags.length === 0 ? (
          <EmptyState message="No matching CPU feature flags." />
        ) : (
          <View class="flex-row flex-wrap gap-1.5">
            {filteredFlags.slice(0, 40).map((flag) => (
              <Badge label={flag} />
            ))}
          </View>
        )}
      </SectionCard>
    </View>
  );
}

function StorageGpuTab(props: { snap: HardwareSnapshot; filter: string }) {
  const q = props.filter;
  const disks = props.snap.disks.filter((d) =>
    matchesFilter(q, d.name, d.mountPoint, d.devicePath, d.fsType, d.kind, d.model),
  );
  const gpus = props.snap.gpus.filter((g) =>
    matchesFilter(q, g.name, g.vendor, g.driver, g.busSlot, formatHex16(g.vendorId)),
  );
  const displays = props.snap.displays.filter((d) => matchesFilter(q, d.name));

  return (
    <View class="gap-3">
      <SectionCard
        title={`Mounted Volumes (${disks.length})`}
        subtitle={disks.length > 24 ? `Showing first 24 of ${disks.length} mounts — use filter to narrow` : undefined}
        badge="Storage"
      >
        {disks.length === 0 ? (
          <EmptyState message="No matching storage volumes reported." />
        ) : (
          disks.slice(0, 24).map((disk) => {
            const pct = percentOf(disk.usedBytes, disk.totalBytes);
            return (
              <View class="rounded-lg border border-border/60 bg-secondary/30 p-3 gap-2">
                <View class="flex-row flex-wrap items-center justify-between gap-2">
                  <Text class="text-xs font-semibold text-foreground">
                    {disk.mountPoint ?? disk.name}
                  </Text>
                  <View class="flex-row flex-wrap gap-1">
                    <Badge label={disk.kind.toUpperCase()} tone="accent" />
                    {disk.fsType ? <Badge label={disk.fsType} /> : null}
                    {disk.removable ? <Badge label="Removable" tone="warn" /> : null}
                    {disk.readOnly ? <Badge label="RO" tone="neutral" /> : null}
                  </View>
                </View>
                <MeterBar
                  percent={pct}
                  label={disk.devicePath ?? disk.model ?? disk.name}
                  valueLabel={`${formatBytes(disk.usedBytes)} / ${formatBytes(disk.totalBytes)} (${formatBytes(disk.availableBytes)} free)`}
                />
              </View>
            );
          })
        )}
      </SectionCard>

      <SectionCard title={`Graphics Adapters (${gpus.length})`} badge="GPU">
        {gpus.length === 0 ? (
          <EmptyState message="No matching graphics adapters reported." />
        ) : (
          gpus.map((gpu) => (
            <View class="rounded-lg border border-border/60 bg-secondary/30 p-3 gap-1">
              <View class="flex-row items-center justify-between gap-2">
                <Text class="text-xs font-semibold text-foreground">{gpu.name}</Text>
                <Badge label={gpu.vendor ?? "GPU"} tone="accent" />
              </View>
              <Text class="text-[11px] text-muted-foreground">
                {`Driver: ${gpu.driver ?? "N/A"} · VRAM: ${gpu.vramBytes ? formatBytes(gpu.vramBytes) : "shared/N/A"} · PCI: ${gpu.busSlot ?? "N/A"} (${formatHex16(gpu.vendorId)}:${formatHex16(gpu.deviceId)})`}
              </Text>
            </View>
          ))
        )}
      </SectionCard>

      <SectionCard title={`Connected Displays (${displays.length})`} badge="Displays">
        {displays.length === 0 ? (
          <EmptyState message="No connected displays reported (expected on headless hosts)." />
        ) : (
          displays.map((disp) => (
            <View class="rounded-lg border border-border/60 bg-secondary/30 p-3 gap-1">
              <View class="flex-row flex-wrap items-center justify-between gap-2">
                <Text class="text-xs font-semibold text-foreground">
                  {disp.model ? `${disp.name} · ${disp.model}` : disp.name}
                </Text>
                <View class="flex-row gap-1">
                  {disp.primary ? <Badge label="Primary" tone="good" /> : null}
                  {disp.hdrSupported ? <Badge label="HDR" tone="accent" /> : null}
                  {disp.manufacturer ? <Badge label={disp.manufacturer} /> : null}
                </View>
              </View>
              <Text class="text-[11px] text-muted-foreground">
                {`Resolution: ${formatOptional(disp.widthPx)}x${formatOptional(disp.heightPx)} · Refresh: ${disp.refreshRateHz ? `${disp.refreshRateHz.toFixed(1)} Hz` : "N/A"} · Scale: ${disp.scaleFactor ? `${disp.scaleFactor.toFixed(2)}x` : "N/A"} · DPI: ${disp.dpi ? disp.dpi.toFixed(0) : "N/A"} · Depth: ${formatOptional(disp.bitDepth, "-bit")}`}
              </Text>
            </View>
          ))
        )}
      </SectionCard>

      <SectionCard title={`AI / NPU & Compute Accelerators (${props.snap.accelerators.length})`} badge="Accelerators">
        {props.snap.accelerators.length === 0 ? (
          <EmptyState message="No dedicated NPU or compute accelerators reported." />
        ) : (
          props.snap.accelerators.map((acc) => (
            <View class="rounded-lg border border-border/60 bg-secondary/30 p-3 gap-1">
              <View class="flex-row flex-wrap items-center justify-between gap-2">
                <Text class="text-xs font-semibold text-foreground">{acc.name}</Text>
                <View class="flex-row gap-1">
                  <Badge label={acc.kind.toUpperCase()} tone="accent" />
                  {acc.unifiedMemory ? <Badge label="Unified Mem" tone="good" /> : null}
                </View>
              </View>
              <Text class="text-[11px] text-muted-foreground">
                {`Vendor: ${acc.vendor ?? "N/A"} · Driver: ${acc.driver ?? "N/A"} · Backends: ${acc.computeBackends.join(", ") || "N/A"}`}
              </Text>
            </View>
          ))
        )}
      </SectionCard>

      {props.snap.diskIo.length > 0 ? (
        <SectionCard title={`Block Disk I/O (${props.snap.diskIo.length})`} badge="I/O">
          {props.snap.diskIo.slice(0, 8).map((io) => (
            <KeyValueRow
              label={io.device}
              value={`R ${formatBytes(io.readBytes)} (${io.readsCompleted}) · W ${formatBytes(io.writeBytes)} (${io.writesCompleted})`}
            />
          ))}
        </SectionCard>
      ) : null}
    </View>
  );
}

function NetworkBusTab(props: { snap: HardwareSnapshot; filter: string }) {
  const q = props.filter;
  const ifaces = props.snap.network.filter((i) =>
    matchesFilter(q, i.name, i.kind, i.mac, i.ipv4.join(" "), i.ipv6.join(" ")),
  );
  const pci = props.snap.peripherals.pci.filter((p) =>
    matchesFilter(q, p.address, p.driver, p.description, formatHex16(p.vendorId), formatHex16(p.deviceId)),
  );
  const usb = props.snap.peripherals.usb.filter((u) =>
    matchesFilter(q, u.manufacturer, u.product, formatHex16(u.vendorId), formatHex16(u.productId)),
  );
  const others = [
    ...props.snap.peripherals.input,
    ...props.snap.peripherals.audio,
    ...props.snap.peripherals.bluetooth,
    ...props.snap.peripherals.cameras,
  ].filter((d) => matchesFilter(q, d.name, d.category, d.bus, d.path));

  return (
    <View class="gap-3">
      <SectionCard title="Routing, DNS & Wireless" badge={props.snap.networkConfig.primaryInterface ?? "L3"}>
        <KeyValueRow
          label="Default Gateways"
          value={props.snap.networkConfig.defaultGateways.join(", ") || "N/A"}
        />
        <KeyValueRow
          label="DNS Resolvers"
          value={props.snap.networkConfig.dnsServers.join(", ") || "N/A"}
        />
        <KeyValueRow
          label="Search Domains"
          value={props.snap.networkConfig.searchDomains.join(", ") || "N/A"}
        />
        {props.snap.networkConfig.wifiLinks.map((w) => (
          <KeyValueRow
            label={`Wi-Fi ${w.interface}`}
            value={`Signal ${w.signalDbm != null ? `${w.signalDbm.toFixed(0)} dBm` : "N/A"} · Noise ${w.noiseDbm != null ? `${w.noiseDbm.toFixed(0)} dBm` : "N/A"}`}
          />
        ))}
      </SectionCard>

      <SectionCard title={`Network Interfaces (${ifaces.length})`} badge="Network">
        {ifaces.length === 0 ? (
          <EmptyState message="No matching network interfaces." />
        ) : (
          ifaces.map((iface) => (
            <View class="rounded-lg border border-border/60 bg-secondary/30 p-3 gap-1">
              <View class="flex-row flex-wrap items-center justify-between gap-2">
                <Text class="text-xs font-semibold text-foreground">{iface.name}</Text>
                <View class="flex-row gap-1">
                  <Badge label={iface.kind} tone="accent" />
                  <Badge label={iface.isUp ? "UP" : "DOWN"} tone={iface.isUp ? "good" : "neutral"} />
                  {iface.speedMbps ? <Badge label={`${iface.speedMbps} Mbps`} /> : null}
                </View>
              </View>
              <Text class="text-[11px] text-muted-foreground">
                {`MAC: ${iface.mac ?? "N/A"} · MTU: ${formatOptional(iface.mtu)} · IPv4: ${iface.ipv4.join(", ") || "none"}`}
              </Text>
              {iface.ipv6.length > 0 ? (
                <Text class="text-[11px] text-muted-foreground">{`IPv6: ${iface.ipv6.slice(0, 2).join(", ")}`}</Text>
              ) : null}
              <Text class="text-[11px] text-muted-foreground">
                {`RX ${formatBytes(iface.rxBytes)} (${iface.rxPackets} pkts) · TX ${formatBytes(iface.txBytes)} (${iface.txPackets} pkts)`}
              </Text>
            </View>
          ))
        )}
      </SectionCard>

      <SectionCard
        title={`PCI (${pci.length}) & USB (${usb.length}) Bus Devices`}
        subtitle="Filtered device inventory"
      >
        {pci.length === 0 && usb.length === 0 ? (
          <EmptyState message="No matching PCI or USB devices." />
        ) : (
          <View class="gap-1">
            {pci.slice(0, 8).map((p) => (
              <KeyValueRow
                label={`PCI ${p.address} (${p.driver ?? "unbound"})`}
                value={`${p.description ?? formatHex24(p.classCode)} · ${formatHex16(p.vendorId)}:${formatHex16(p.deviceId)}`}
              />
            ))}
            {usb.slice(0, 8).map((u) => (
              <KeyValueRow
                label={`USB ${u.bus}:${u.device}`}
                value={`${u.product ?? u.manufacturer ?? "USB Device"} (${formatHex16(u.vendorId)}:${formatHex16(u.productId)}) ${u.speed ? `@ ${u.speed}M` : ""}`}
              />
            ))}
          </View>
        )}
      </SectionCard>

      <SectionCard title={`Input / Audio / Bluetooth / Camera (${others.length})`}>
        {others.length === 0 ? (
          <EmptyState message="No matching peripheral devices." />
        ) : (
          others.slice(0, 12).map((dev) => (
            <KeyValueRow
              label={`[${dev.category}] ${dev.name}`}
              value={dev.bus ?? dev.path ?? "detected"}
            />
          ))
        )}
      </SectionCard>
    </View>
  );
}

function PowerSensorsTab(props: { snap: HardwareSnapshot; filter: string }) {
  const q = props.filter;
  const power = props.snap.power;
  const thermals = props.snap.sensors.thermals.filter((t) => matchesFilter(q, t.label, t.category));
  const fans = props.snap.sensors.fans.filter((f) => matchesFilter(q, f.label));
  const electrical = props.snap.sensors.electrical.filter((e) => matchesFilter(q, e.label, e.kind));

  return (
    <View class="gap-3">
      <SectionCard
        title="Power & Batteries"
        badge={power.source.toUpperCase()}
        badgeTone={power.onAcPower === false ? "warn" : "good"}
      >
        <KeyValueRow label="Power Source" value={power.source} />
        <KeyValueRow label="AC Connected" value={formatOptional(power.onAcPower)} />
        {power.batteries.length === 0 ? (
          <EmptyState message="No internal batteries detected (desktop / AC-powered host)." />
        ) : (
          power.batteries.map((bat) => (
            <View class="rounded-lg border border-border/60 bg-secondary/30 p-3 gap-2">
              <View class="flex-row items-center justify-between gap-2">
                <Text class="text-xs font-semibold text-foreground">{bat.name}</Text>
                <Badge label={bat.state} tone={bat.state === "charging" || bat.state === "full" ? "good" : "warn"} />
              </View>
              {bat.percentage !== undefined && bat.percentage !== null ? (
                <MeterBar
                  percent={bat.percentage}
                  label="Charge Level"
                  tone={bat.percentage < 20 ? "danger" : bat.percentage < 45 ? "warn" : "good"}
                />
              ) : null}
              <Text class="text-[11px] text-muted-foreground">
                {`Health: ${formatPercent(bat.healthPercent)} · Cycles: ${formatOptional(bat.cycleCount)} · Voltage: ${bat.voltageMv ? `${(bat.voltageMv / 1000).toFixed(2)} V` : "N/A"} · Power: ${bat.powerMw ? `${(bat.powerMw / 1000).toFixed(2)} W` : "N/A"}`}
              </Text>
            </View>
          ))
        )}
      </SectionCard>

      <SectionCard title={`Thermal Sensors (${thermals.length})`} badge="°C">
        {thermals.length === 0 ? (
          <EmptyState message="No matching thermal sensors reported." />
        ) : (
          thermals.slice(0, 14).map((t) => {
            const scaleMax = t.criticalC ?? t.maxC ?? 100;
            const pct = percentOf(t.currentC, scaleMax > 0 ? scaleMax : 100);
            return (
              <MeterBar
                percent={pct}
                tone={thermalTone(t.currentC, t.maxC, t.criticalC)}
                label={`${t.label}${t.category ? ` (${t.category})` : ""}`}
                valueLabel={`${t.currentC.toFixed(1)} °C${t.criticalC ? ` / crit ${t.criticalC.toFixed(0)} °C` : ""}`}
              />
            );
          })
        )}
      </SectionCard>

      <SectionCard title={`Cooling Fans (${fans.length}) & Electrical (${electrical.length})`}>
        {fans.length === 0 && electrical.length === 0 ? (
          <EmptyState message="No matching fan or electrical sensor readings." />
        ) : (
          <View class="gap-1">
            {fans.slice(0, 8).map((f) => (
              <KeyValueRow label={`Fan: ${f.label}`} value={`${f.rpm} RPM`} />
            ))}
            {electrical.slice(0, 10).map((e) => (
              <KeyValueRow label={`${e.label} (${e.kind})`} value={`${e.value.toFixed(3)} ${e.unit}`} />
            ))}
          </View>
        )}
      </SectionCard>

      {props.snap.sensors.motionAndEnv.length > 0 ? (
        <SectionCard title={`Motion & Environmental Sensors (${props.snap.sensors.motionAndEnv.length})`} badge="IIO/NDK">
          {props.snap.sensors.motionAndEnv.slice(0, 12).map((ms) => (
            <KeyValueRow label={`[${ms.sensorType}] ${ms.name}`} value={ms.vendor ?? "hardware"} />
          ))}
        </SectionCard>
      ) : null}
    </View>
  );
}

function DiagnosticsTab(props: {
  snap: HardwareSnapshot;
  sampleCount: number;
  mode: "summary" | "json";
  onModeChange: (next: "summary" | "json") => void;
}) {
  const rawJson = () => JSON.stringify(props.snap, null, 2);
  const displayPayload = () => {
    if (props.mode === "summary") {
      return buildDiagnosticsSummary(props.snap, props.sampleCount);
    }
    const full = rawJson();
    if (full.length <= 6000) {
      return full;
    }
    return `${full.slice(0, 6000)}\n... [truncated preview: showing 6,000 of ${full.length} chars]`;
  };

  return (
    <SectionCard
      title="Diagnostics Report"
      subtitle={`Structured hardware snapshot (${rawJson().length} JSON chars) for issue reports and support`}
      badge={`Sample #${props.sampleCount}`}
      badgeTone="accent"
    >
      <View class="flex-row gap-2 pb-1">
        <NavItem
          label="Summary"
          active={props.mode === "summary"}
          compact
          onPress={() => props.onModeChange("summary")}
        />
        <NavItem
          label="Raw JSON"
          active={props.mode === "json"}
          compact
          onPress={() => props.onModeChange("json")}
        />
      </View>
      <View class="rounded-lg border border-border bg-secondary/40 p-3">
        <Text class="text-[11px] font-mono text-foreground">{displayPayload()}</Text>
      </View>
    </SectionCard>
  );
}

function App() {
  const activeTab = signal<TabId>("overview");
  const filterQuery = signal("");
  const autoRefresh = signal(false);
  const diagMode = signal<"summary" | "json">("summary");
  const sampleCount = signal(0);
  const status = signal("Initializing hardware telemetry...");
  const snapshot = signal<HardwareSnapshot | null>(null);

  let sampleSeq = 0;

  const refresh = () => {
    try {
      const next = HwInfo.snapshot();
      sampleSeq += 1;
      sampleCount.set(sampleSeq);
      snapshot.set(next);
      status.set(
        `Sample #${sampleSeq} · ${next.platform.os}/${next.platform.arch} · ${next.cpu.logicalCores} threads · ext=${next.ext.platform}`,
      );
    } catch (err) {
      status.set(`Snapshot failed: ${formatError(err)}`);
    }
  };

  let refreshTimer: ReturnType<typeof setInterval> | undefined;

  const stopAutoRefresh = () => {
    if (refreshTimer !== undefined) {
      clearInterval(refreshTimer);
      refreshTimer = undefined;
    }
    autoRefresh.set(false);
  };

  const toggleAutoRefresh = () => {
    if (autoRefresh()) {
      stopAutoRefresh();
      return;
    }
    autoRefresh.set(true);
    refreshTimer = setInterval(() => {
      refresh();
    }, 2000);
  };

  cleanup(stopAutoRefresh);
  refresh();

  const isCompact = computed(() => windowSize().width < (platform.desktop ? 720 : 900));

  const tabs = (snap: HardwareSnapshot | null): Array<{ id: TabId; label: string; count?: string }> => [
    { id: "overview", label: "Overview" },
    { id: "cpu_mem", label: "CPU & Memory", count: snap ? `${snap.cpu.logicalCores}T` : undefined },
    { id: "storage_gpu", label: "Storage & GPU", count: snap ? `${snap.disks.length}` : undefined },
    { id: "network_bus", label: "Network & Bus", count: snap ? `${snap.network.length}` : undefined },
    {
      id: "power_sensors",
      label: "Power & Sensors",
      count: snap ? `${snap.sensors.thermals.length}` : undefined,
    },
    { id: "ext", label: "Platform Ext", count: snap ? snap.ext.platform : undefined },
    { id: "diagnostics", label: "Diagnostics" },
  ];

  const renderContent = () => {
    const snap = snapshot();
    const q = filterQuery();
    const tab = activeTab();
    const count = sampleCount();
    const mode = diagMode();
    if (!snap) {
      return <EmptyState message={status()} />;
    }
    switch (tab) {
      case "overview":
        return <OverviewTab snap={snap} />;
      case "cpu_mem":
        return <CpuMemTab snap={snap} filter={q} />;
      case "storage_gpu":
        return <StorageGpuTab snap={snap} filter={q} />;
      case "network_bus":
        return <NetworkBusTab snap={snap} filter={q} />;
      case "power_sensors":
        return <PowerSensorsTab snap={snap} filter={q} />;
      case "ext":
        return <PlatformExtView snap={snap} filter={q} />;
      case "diagnostics":
        return (
          <DiagnosticsTab
            snap={snap}
            sampleCount={count}
            mode={mode}
            onModeChange={(next) => diagMode.set(next)}
          />
        );
    }
  };

  return (
    <View class="flex-1 bg-background">
      <View class="border-b border-border bg-card px-5 py-3.5 gap-3">
        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <View class="gap-0.5 flex-1 min-w-[200px]">
            <Text class="text-lg font-semibold text-foreground">Hardware Inspector</Text>
            <Text class="text-xs text-muted-foreground">{status()}</Text>
          </View>
          <View class="flex-row flex-wrap items-center gap-2">
            <View
              role="button"
              onPress={toggleAutoRefresh}
              class={
                autoRefresh()
                  ? "rounded-lg border border-emerald-500/40 bg-emerald-500/15 px-3 py-1.5"
                  : "rounded-lg border border-border bg-secondary px-3 py-1.5"
              }
            >
              <Text
                class={
                  autoRefresh()
                    ? "text-xs font-medium text-emerald-600"
                    : "text-xs font-medium text-secondary-foreground"
                }
              >
                {autoRefresh() ? "Auto: ON (2s)" : "Auto: OFF"}
              </Text>
            </View>
            <View role="button" onPress={refresh} class="rounded-lg bg-primary px-3.5 py-1.5">
              <Text class="text-xs font-semibold text-primary-foreground">Refresh</Text>
            </View>
          </View>
        </View>

        <View class="flex-row items-center gap-2">
          <View class="flex-1">
            <Input
              testID="filter-input"
              value={filterQuery()}
              placeholder="Filter disks, interfaces, sensors, PCI/USB, flags..."
              onChange={({ value }) => filterQuery.set(value)}
              class="h-8 rounded-lg border border-border bg-background px-3 text-xs text-foreground"
            />
          </View>
          {filterQuery().trim().length > 0 ? (
            <View
              role="button"
              onPress={() => filterQuery.set("")}
              class="rounded-lg border border-border bg-secondary px-2.5 py-1.5"
            >
              <Text class="text-xs text-secondary-foreground">Clear</Text>
            </View>
          ) : null}
        </View>
      </View>
      {isCompact() ? (
        <View class="flex-1">
          <View class="border-b border-border bg-card/60 px-4 py-2">
            <View class="flex-row flex-wrap gap-1.5">
              {tabs(snapshot()).map((tab) => (
                <NavItem
                  label={tab.label}
                  count={tab.count}
                  active={activeTab() === tab.id}
                  compact
                  onPress={() => activeTab.set(tab.id)}
                />
              ))}
            </View>
          </View>
          <Scroll class="flex-1">
            <View class="p-4 pb-[env(safe-area-inset-bottom)]">{renderContent()}</View>
          </Scroll>
        </View>
      ) : (
        <View class="flex-1 flex-row">
          <View class="w-56 border-r border-border bg-card/50 p-3 gap-1.5">
            <Text class="px-2 pb-1 text-[11px] font-semibold text-muted-foreground">TELEMETRY</Text>
            {tabs(snapshot()).map((tab) => (
              <NavItem
                label={tab.label}
                count={tab.count}
                active={activeTab() === tab.id}
                compact={false}
                onPress={() => activeTab.set(tab.id)}
              />
            ))}
          </View>
          <Scroll class="flex-1">
            <View class="p-5">{renderContent()}</View>
          </Scroll>
        </View>
      )}
    </View>
  );
}

mount(() => (
  <Window id="main" title="nsh-hwinfo Hardware Inspector" width={980} height={680}>
    {App}
  </Window>
));
