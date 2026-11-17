import { useState } from "react";
import { api } from "@/lib/api";
import { usePoll } from "@/lib/use-poll";
import { useLoad } from "@/lib/use-load";
import type { HealthReport, MachineHealth, ParameterRow, SeriesView } from "@/types";
import { BarChart, ChartCard, CountUp, Donut, fixed, LineChart, ScoreRing, StatusTag, STATUS_COLOR, type Band, type Line, type Limit, type Mark } from "@/components/charts";
import { Empty, PageHeader, SkeletonRows } from "@/components/ui/blocks";
import { cn } from "@/lib/utils";

type Overview = { health: HealthReport; rows: ParameterRow[] };

async function loadOverview(): Promise<Overview> {
  const [health, list] = await Promise.all([
    api<HealthReport>("/v1/analytics/health"),
    api<{ items: ParameterRow[] }>("/v1/analytics/concepts?limit=12"),
  ]);
  return { health, rows: list.items };
}

function clock(ms: number): string {
  return new Date(ms).toLocaleTimeString([], { hour12: false });
}

// ms to words
export function eta(ms: number | null): string {
  if (ms === null) return "none";
  const seconds = Math.round(ms / 1000);
  if (seconds < 90) return seconds + " s";
  const minutes = Math.round(seconds / 60);
  if (minutes < 120) return minutes + " min";
  return (minutes / 60).toFixed(1) + " h";
}

// tiles for every machine
function PlantMap({ machines, selected, onPick }: { machines: MachineHealth[]; selected: string; onPick: (machine: MachineHealth) => void }) {
  const areas = Array.from(new Set(machines.map((item) => item.area))).sort();
  return (
    <div className="space-y-2">
      {areas.map((area) => (
        <div key={area}>
          <div className="mb-1 text-xs text-muted">{area}</div>
          <div className="grid grid-cols-4 gap-1.5 sm:grid-cols-8">
            {machines
              .filter((item) => item.area === area)
              .sort((left, right) => left.id.localeCompare(right.id))
              .map((item, index) => (
                <button
                  key={item.id}
                  type="button"
                  onClick={() => onPick(item)}
                  aria-pressed={selected === item.id}
                  title={`${item.label}: score ${Math.round(item.score)}, worst ${item.worst_label}`}
                  className={cn(
                    "rise rounded-md border bg-surface px-1.5 py-1.5 text-left text-xs hover:bg-accent-soft",
                    selected === item.id ? "border-ink" : "border-line",
                  )}
                  style={{ animationDelay: index * 30 + "ms", borderLeft: "4px solid " + STATUS_COLOR[item.status] }}
                >
                  <div className="truncate font-mono">{item.id}</div>
                  <div className="flex items-center justify-between gap-1">
                    <span className="font-mono">{Math.round(item.score)}</span>
                    <StatusTag status={item.status} />
                  </div>
                </button>
              ))}
          </div>
        </div>
      ))}
    </div>
  );
}

function SeriesPanel({ concept }: { concept: string }) {
  const { data, error } = useLoad(() => api<SeriesView>("/v1/analytics/series?horizon=60&concept=" + encodeURIComponent(concept)), [concept]);
  if (error) return <Empty title="Cannot load series" text={error} />;
  if (!data) return <SkeletonRows rows={3} />;

  const past = data.timestamps.length;
  const future = data.forecast_timestamps.length;
  const x = [...data.timestamps, ...data.forecast_timestamps];
  const pad = (list: number[], front: boolean): (number | null)[] => (front ? [...list, ...Array(future).fill(null)] : [...Array(past - 1).fill(null), data.values[past - 1] ?? null, ...list]);
  const fit = data.forecast;
  const lines: Line[] = [{ name: "Measured", values: pad(data.values, true) }];
  const bands: Band[] = [];
  if (fit) {
    lines.push({ name: "Forecast", values: pad(fit.forecast, false), dash: true });
    bands.push({
      low: [...Array(past).fill(null), ...fit.low],
      high: [...Array(past).fill(null), ...fit.high],
      color: "var(--c2)",
    });
  }
  const marks: Mark[] = data.anomalies.map((index) => ({ index, label: "spike at " + clock(data.timestamps[index] ?? 0) }));
  if (data.shift_index !== null) marks.push({ index: data.shift_index, label: "level shift" });
  const limits: Limit[] = [];
  if (data.max !== null) limits.push({ value: data.max, label: "max " + data.max + " " + data.unit });
  if (data.min !== null) limits.push({ value: data.min, label: "min " + data.min + " " + data.unit });
  const unit = data.unit ? " " + data.unit : "";
  const report = data.report;
  const tableRows = data.timestamps.slice(-40).map((time, index) => [clock(time), fixed(data.values[data.values.length - 40 + index] ?? data.values[index] ?? 0, 2)]);

  return (
    <ChartCard
      title={`${data.label} (${data.concept})`}
      note={
        report
          ? `Score ${Math.round(report.score)}. Trend ${fixed(report.trend_per_step * 1000 / (data.step_ms || 1) * 60, 2)}${unit} per min, ${data.anomalies.length} spikes${data.shift_index !== null ? ", level shift found" : ""}. Limit reached in ${eta(report.steps_to_limit === null ? null : report.steps_to_limit * data.step_ms)}.`
          : "Not enough points yet"
      }
      table={{ head: ["Time", "Value" + unit], rows: tableRows }}
    >
      <LineChart
        key={concept}
        label={`${data.label} with forecast`}
        x={x}
        lines={lines}
        bands={bands}
        limits={limits}
        marks={marks}
        xFormat={clock}
        yFormat={(value) => fixed(value, 1)}
        height={260}
      />
    </ChartCard>
  );
}

export function InsightsPage() {
  const { data, error } = usePoll(loadOverview, 6000);
  const [picked, setPicked] = useState("");

  if (error && !data) return <Empty title="Cannot load insights" text={error} />;
  if (!data) return <SkeletonRows rows={5} />;
  const { health, rows } = data;
  if (health.machines.length === 0) {
    return (
      <div className="space-y-3">
        <PageHeader title="Insights" />
        <Empty title="Not enough readings yet" text="Insights need 20 readings per parameter. Start the simulator, or run the server with SEED_DEMO=heavy for a 32 machine plant." />
      </div>
    );
  }

  const selected = picked || rows[0]?.id || health.machines[0]?.worst_id || "";
  const areas = Array.from(new Set(health.machines.map((item) => item.area))).sort();
  const plantStatus = health.plant_score >= 80 ? "ok" : health.plant_score >= 60 ? "watch" : "risk";
  const statusColor = { ok: STATUS_COLOR.ok!, watch: STATUS_COLOR.watch!, risk: STATUS_COLOR.risk! };

  return (
    <div className="space-y-4">
      <PageHeader title="Insights">
        <span className="text-xs text-muted">Refreshes every 6 s. Scores are a heuristic, see the formula below.</span>
      </PageHeader>

      <div className="stagger grid gap-3 lg:grid-cols-3">
        <ChartCard title="Plant health" note={`${health.machines.length} machines, ${health.machines.reduce((sum, item) => sum + item.parameters, 0)} parameters`}>
          <div className="flex flex-wrap items-center justify-around gap-3">
            <ScoreRing value={health.plant_score} label="Mean machine score" status={plantStatus} />
            <ul className="space-y-1 text-sm">
              {(["ok", "watch", "risk"] as const).map((name) => (
                <li key={name} className="flex items-center gap-3">
                  <StatusTag status={name} />
                  <span className="ml-auto font-mono text-lg">
                    <CountUp value={health[name]} />
                  </span>
                </li>
              ))}
            </ul>
          </div>
        </ChartCard>
        <ChartCard
          title="Status by area"
          note="Machines per status"
          table={{
            head: ["Area", "ok", "watch", "risk"],
            rows: areas.map((area) => [area, ...(["ok", "watch", "risk"] as const).map((name) => health.machines.filter((item) => item.area === area && item.status === name).length)]),
          }}
        >
          <BarChart
            label="Machines per status in each area"
            categories={areas}
            stacked
            height={170}
            yFormat={(value) => String(Math.round(value))}
            series={(["ok", "watch", "risk"] as const).map((name) => ({
              name,
              color: statusColor[name],
              values: areas.map((area) => health.machines.filter((item) => item.area === area && item.status === name).length),
            }))}
          />
        </ChartCard>
        <ChartCard title="Score mix" note="Share of machines by status">
          <Donut
            label="Machines by status"
            centerLabel="machines"
            format={(value) => String(Math.round(value))}
            slices={(["ok", "watch", "risk"] as const).map((name) => ({ name, value: health[name], color: statusColor[name] }))}
          />
        </ChartCard>
      </div>

      <ChartCard title="Plant map" note="Each tile is a machine. Click one to chart its weakest parameter.">
        <PlantMap
          machines={health.machines}
          selected={health.machines.find((item) => item.worst_id === selected)?.id ?? ""}
          onPick={(machine) => setPicked(machine.worst_id)}
        />
      </ChartCard>

      <div className="stagger grid gap-3 xl:grid-cols-[2fr_1fr]">
        <SeriesPanel concept={selected} />
        <ChartCard title="Needs attention" note="Lowest scoring parameters">
          <ul className="max-h-[22rem] space-y-1 overflow-auto text-xs">
            {rows.map((row) => (
              <li key={row.id}>
                <button
                  type="button"
                  onClick={() => setPicked(row.id)}
                  aria-pressed={selected === row.id}
                  className={cn("w-full rounded-md border px-2 py-1.5 text-left hover:bg-accent-soft", selected === row.id ? "border-ink" : "border-line")}
                >
                  <div className="flex items-center justify-between gap-2">
                    <span className="truncate font-mono">{row.id}</span>
                    <span className="font-mono">{Math.round(row.score)}</span>
                  </div>
                  <div className="mt-0.5 flex flex-wrap gap-x-3 text-muted">
                    <span>{row.eta_ms === null ? "no limit risk" : "limit in " + eta(row.eta_ms)}</span>
                    <span>{row.recent_anomalies} recent spikes</span>
                    {row.shift_index !== null && <span>shift</span>}
                  </div>
                </button>
              </li>
            ))}
          </ul>
        </ChartCard>
      </div>

      <p className="text-xs text-muted">
        Formula: {health.formula}. Forecast is a Holt linear trend with an 80% band. Limit time uses a straight line over the last 60 points and only counts when the slope is significant (t above 8). Data on this page may be synthetic.
      </p>
    </div>
  );
}
