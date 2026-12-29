import { type JSX, Text, View } from "nsh";

export type BadgeTone = "neutral" | "accent" | "good" | "warn" | "danger";

const BADGE_BG: Record<BadgeTone, string> = {
  neutral: "bg-secondary border-border",
  accent: "bg-primary/15 border-primary/30",
  good: "bg-emerald-500/15 border-emerald-500/35",
  warn: "bg-amber-500/15 border-amber-500/35",
  danger: "bg-rose-500/15 border-rose-500/35",
};

const BADGE_TEXT: Record<BadgeTone, string> = {
  neutral: "text-secondary-foreground",
  accent: "text-primary",
  good: "text-emerald-600",
  warn: "text-amber-600",
  danger: "text-rose-600",
};

export function Badge(props: { label: string; tone?: BadgeTone }) {
  return (
    <View class={`rounded-full border px-2.5 py-0.5 ${BADGE_BG[props.tone ?? "neutral"]}`}>
      <Text class={`text-[11px] font-medium ${BADGE_TEXT[props.tone ?? "neutral"]}`}>
        {props.label}
      </Text>
    </View>
  );
}

export function meterTone(percent: number): BadgeTone {
  if (percent >= 85) return "danger";
  if (percent >= 65) return "warn";
  return "good";
}

function meterFillColor(tone: BadgeTone): string {
  switch (tone) {
    case "danger":
      return "#e11d48";
    case "warn":
      return "#d97706";
    case "accent":
      return "#2563eb";
    case "good":
      return "#10b981";
    default:
      return "#64748b";
  }
}

export function MeterBar(props: {
  percent: number;
  tone?: BadgeTone;
  label?: string;
  valueLabel?: string;
  height?: number;
}) {
  const clamped = () =>
    Number.isFinite(props.percent) ? Math.max(0, Math.min(100, props.percent)) : 0;
  const tone = () => props.tone ?? meterTone(clamped());
  const h = () => props.height ?? 7;
  return (
    <View class="gap-1.5">
      {props.label || props.valueLabel ? (
        <View class="flex-row items-center justify-between gap-2">
          <Text class="text-xs text-muted-foreground">{props.label ?? ""}</Text>
          <Text class="text-xs font-medium text-foreground">
            {props.valueLabel ?? `${clamped().toFixed(1)}%`}
          </Text>
        </View>
      ) : null}
      <View class="w-full overflow-hidden rounded-full bg-secondary" style={{ height: h() }}>
        <View
          style={{
            width: `${Math.max(clamped() > 0 ? 2 : 0, Math.round(clamped()))}%`,
            height: h(),
            backgroundColor: meterFillColor(tone()),
            borderRadius: 999,
          }}
        />
      </View>
    </View>
  );
}

export function KpiCard(props: {
  title: string;
  value: string;
  subtitle: string;
  badge?: string;
  badgeTone?: BadgeTone;
  meterPercent?: number;
  meterTone?: BadgeTone;
}) {
  return (
    <View class="min-w-[180px] flex-1 rounded-xl border border-border bg-card p-4 gap-2">
      <View class="flex-row items-center justify-between gap-2">
        <Text class="text-xs font-medium text-muted-foreground">{props.title}</Text>
        {props.badge ? <Badge label={props.badge} tone={props.badgeTone ?? "neutral"} /> : null}
      </View>
      <Text class="text-xl font-semibold text-foreground">{props.value}</Text>
      <Text class="text-xs text-muted-foreground">{props.subtitle}</Text>
      {props.meterPercent !== undefined ? (
        <MeterBar percent={props.meterPercent} tone={props.meterTone} height={6} />
      ) : null}
    </View>
  );
}

export function SectionCard(props: {
  title: string;
  subtitle?: string;
  badge?: string;
  badgeTone?: BadgeTone;
  children: JSX.Element | Array<JSX.Element | null | false>;
}) {
  return (
    <View class="rounded-xl border border-border bg-card p-4 gap-3">
      <View class="flex-row items-center justify-between gap-2">
        <View class="gap-0.5 flex-1">
          <Text class="text-sm font-semibold text-foreground">{props.title}</Text>
          {props.subtitle ? (
            <Text class="text-xs text-muted-foreground">{props.subtitle}</Text>
          ) : null}
        </View>
        {props.badge ? <Badge label={props.badge} tone={props.badgeTone ?? "neutral"} /> : null}
      </View>
      <View class="gap-1.5">{props.children}</View>
    </View>
  );
}

export function KeyValueRow(props: { label: string; value: string }) {
  return (
    <View class="flex-row items-center justify-between border-b border-border/60 py-1.5 gap-4">
      <Text class="text-xs text-muted-foreground">{props.label}</Text>
      <Text class="text-xs font-medium text-foreground">{props.value}</Text>
    </View>
  );
}

export function NavItem(props: {
  label: string;
  count?: string;
  active: boolean;
  compact: boolean;
  onPress: () => void;
}) {
  const activeStyle = () =>
    props.active ? "bg-primary border-primary" : "bg-secondary/70 border-border";
  const textClass = () =>
    props.active
      ? "text-xs font-semibold text-primary-foreground"
      : "text-xs font-medium text-secondary-foreground";
  const countClass = () =>
    props.active ? "text-[11px] text-primary-foreground/80" : "text-[11px] text-muted-foreground";

  return (
    <View
      role="button"
      accessibilityLabel={props.label}
      onPress={props.onPress}
      class={
        props.compact
          ? `flex-row items-center gap-1.5 rounded-full border px-3 py-1.5 ${activeStyle()}`
          : `flex-row items-center justify-between rounded-lg border px-3 py-2 ${activeStyle()}`
      }
    >
      <Text class={textClass()}>{props.label}</Text>
      {props.count ? <Text class={countClass()}>{props.count}</Text> : null}
    </View>
  );
}

export function EmptyState(props: { message: string }) {
  return (
    <View class="rounded-lg border border-border/70 bg-secondary/40 px-4 py-3">
      <Text class="text-xs text-muted-foreground">{props.message}</Text>
    </View>
  );
}
