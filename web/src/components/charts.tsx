import { useEffect, useId, useMemo, useRef, useState, type KeyboardEvent as ReactKeyboardEvent, type ReactNode, type RefObject } from "react";
import { cn } from "@/lib/utils";

// chart colors, see index.css
export const SERIES = ["var(--c1)", "var(--c2)", "var(--c3)", "var(--c4)", "var(--c5)", "var(--c6)"];
// one hue, light to dark
const RAMP = ["var(--s1)", "var(--s2)", "var(--s3)", "var(--s4)", "var(--s5)", "var(--s6)", "var(--s7)"];
export const STATUS_COLOR: Record<string, string> = {
  ok: "var(--st-good)",
  good: "var(--st-good)",
  watch: "var(--st-warn)",
  warning: "var(--st-warn)",
  risk: "var(--st-bad)",
  critical: "var(--st-bad)",
};

// number helpers
export function compact(value: number): string {
  return new Intl.NumberFormat("en-US", { notation: "compact", maximumFractionDigits: 1 }).format(value);
}

export function fixed(value: number, digits = 1): string {
  return Number.isFinite(value) ? value.toFixed(digits) : "-";
}

export function percent(value: number, digits = 0): string {
  return (value * 100).toFixed(digits) + "%";
}

// motion preference
export function useReducedMotion(): boolean {
  const [reduced, setReduced] = useState(() =>
    typeof window !== "undefined" && window.matchMedia ? window.matchMedia("(prefers-reduced-motion: reduce)").matches : false,
  );
  useEffect(() => {
    if (!window.matchMedia) return;
    const query = window.matchMedia("(prefers-reduced-motion: reduce)");
    const onChange = () => setReduced(query.matches);
    query.addEventListener("change", onChange);
    return () => query.removeEventListener("change", onChange);
  }, []);
  return reduced;
}

// true after first paint
function useEntered(): boolean {
  const reduced = useReducedMotion();
  const [entered, setEntered] = useState(false);
  useEffect(() => {
    if (reduced) {
      setEntered(true);
      return;
    }
    const frame = requestAnimationFrame(() => requestAnimationFrame(() => setEntered(true)));
    return () => cancelAnimationFrame(frame);
  }, [reduced]);
  return entered;
}

function useWidth(): [RefObject<HTMLDivElement | null>, number] {
  const ref = useRef<HTMLDivElement | null>(null);
  const [width, setWidth] = useState(560);
  useEffect(() => {
    const node = ref.current;
    if (!node) return;
    setWidth(Math.max(240, node.clientWidth));
    if (typeof ResizeObserver === "undefined") return;
    const watcher = new ResizeObserver(() => setWidth(Math.max(240, node.clientWidth)));
    watcher.observe(node);
    return () => watcher.disconnect();
  }, []);
  return [ref, width];
}

// number that counts up
export function CountUp({ value, format }: { value: number; format?: (value: number) => string }) {
  const reduced = useReducedMotion();
  const [shown, setShown] = useState(reduced ? value : 0);
  const from = useRef(0);
  useEffect(() => {
    if (reduced) {
      setShown(value);
      return;
    }
    const start = performance.now();
    const origin = from.current;
    let frame = 0;
    const tick = (now: number) => {
      const progress = Math.min(1, (now - start) / 900);
      const eased = 1 - Math.pow(1 - progress, 3);
      const current = origin + (value - origin) * eased;
      setShown(current);
      if (progress < 1) frame = requestAnimationFrame(tick);
      else from.current = value;
    };
    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
  }, [value, reduced]);
  return <>{(format ?? ((number: number) => String(Math.round(number))))(shown)}</>;
}

type Table = { head: string[]; rows: (string | number)[][] };

// card with chart and table view
export function ChartCard({
  title,
  note,
  children,
  table,
  actions,
  className,
}: {
  title: string;
  note?: string;
  children: ReactNode;
  table?: Table;
  actions?: ReactNode;
  className?: string;
}) {
  const [view, setView] = useState<"chart" | "table">("chart");
  return (
    <section className={cn("card card-hover min-w-0 p-4", className)}>
      <div className="mb-3 flex flex-wrap items-start justify-between gap-2">
        <div className="min-w-0">
          <h3 className="text-sm font-semibold tracking-tight">{title}</h3>
          {note && <p className="mt-0.5 text-xs text-muted">{note}</p>}
        </div>
        <div className="flex items-center gap-2">
          {actions}
          {table && (
            <div role="group" aria-label="View" className="flex gap-0.5 rounded-lg border border-line bg-hover p-0.5 text-xs">
              {(["chart", "table"] as const).map((item) => (
                <button
                  key={item}
                  type="button"
                  aria-pressed={view === item}
                  onClick={() => setView(item)}
                  className={cn("rounded-md px-2.5 py-1 capitalize transition-[background-color,color,box-shadow] duration-150", view === item ? "bg-panel font-medium text-ink shadow-xs" : "text-muted hover:text-ink")}
                >
                  {item}
                </button>
              ))}
            </div>
          )}
        </div>
      </div>
      {view === "table" && table ? (
        <div className="max-h-64 overflow-auto">
          <table className="w-full text-left text-xs">
            <thead>
              <tr>
                {table.head.map((cell) => (
                  <th key={cell} className="sticky top-0 border-b border-line bg-panel px-2 py-1 font-medium text-muted">
                    {cell}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {table.rows.map((row, index) => (
                <tr key={index} className="border-b border-line/60 transition-colors duration-100 hover:bg-hover">
                  {row.map((cell, position) => (
                    <td key={position} className="px-2 py-1 font-mono">
                      {cell}
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      ) : (
        children
      )}
    </section>
  );
}

function Tip({ left, top, width, children }: { left: number; top: number; width: number; children: ReactNode }) {
  const flip = left > width * 0.6;
  return (
    <div
      role="status"
      className="tip pointer-events-none absolute z-10 whitespace-nowrap px-2.5 py-1.5 text-xs"
      style={{ left: flip ? undefined : left + 12, right: flip ? width - left + 12 : undefined, top: Math.max(0, top) }}
    >
      {children}
    </div>
  );
}

export function Legend({
  items,
  hidden,
  onToggle,
}: {
  items: { name: string; color: string; dash?: boolean; value?: string }[];
  hidden?: string[];
  onToggle?: (name: string) => void;
}) {
  return (
    <ul className="mt-2 flex flex-wrap gap-x-4 gap-y-1 text-xs">
      {items.map((item) => {
        const off = hidden?.includes(item.name);
        const swatch = (
          <svg width="18" height="8" aria-hidden="true">
            <line x1="1" y1="4" x2="17" y2="4" stroke={item.color} strokeWidth="2.5" strokeLinecap="round" strokeDasharray={item.dash ? "4 3" : undefined} />
          </svg>
        );
        const label = (
          <>
            {swatch}
            <span className={off ? "text-muted line-through" : ""}>{item.name}</span>
            {item.value && <span className="font-mono text-muted">{item.value}</span>}
          </>
        );
        return (
          <li key={item.name}>
            {onToggle ? (
              <button type="button" aria-pressed={!off} onClick={() => onToggle(item.name)} className="flex items-center gap-1.5 rounded-md px-1 transition-colors duration-100 hover:bg-hover">
                {label}
              </button>
            ) : (
              <span className="flex items-center gap-1.5 px-1">{label}</span>
            )}
          </li>
        );
      })}
    </ul>
  );
}

// pick friendly axis steps
function niceTicks(low: number, high: number, count = 4): number[] {
  if (!(high > low)) return [low];
  const rough = (high - low) / count;
  const power = Math.pow(10, Math.floor(Math.log10(rough)));
  const ratio = rough / power;
  const step = (ratio >= 5 ? 10 : ratio >= 2 ? 5 : ratio >= 1.5 ? 2 : 1) * power;
  const ticks: number[] = [];
  for (let value = Math.ceil(low / step) * step; value <= high + step * 1e-6; value += step) {
    ticks.push(Number(value.toFixed(10)));
  }
  return ticks;
}

export type Line = { name: string; values: (number | null)[]; color?: string; dash?: boolean; fill?: boolean };
export type Band = { low: (number | null)[]; high: (number | null)[]; color?: string };
export type Limit = { value: number; label: string };
export type Mark = { index: number; line?: number; label?: string };

// lines, bands, limits, marks
export function LineChart({
  x,
  lines,
  bands = [],
  limits = [],
  marks = [],
  height = 220,
  xFormat = (value: number) => String(value),
  yFormat = (value: number) => compact(value),
  label,
  animate = true,
  yMin,
  yMax,
  xTickValues,
}: {
  x: number[];
  lines: Line[];
  bands?: Band[];
  limits?: Limit[];
  marks?: Mark[];
  height?: number;
  xFormat?: (value: number) => string;
  yFormat?: (value: number) => string;
  label: string;
  animate?: boolean;
  yMin?: number;
  yMax?: number;
  xTickValues?: number[];
}) {
  const [box, width] = useWidth();
  const entered = useEntered() || !animate;
  const [hidden, setHidden] = useState<string[]>([]);
  const [hover, setHover] = useState<number | null>(null);
  const clip = useId();

  const margin = { left: 46, right: 10, top: 8, bottom: 22 };
  const inner = { width: Math.max(10, width - margin.left - margin.right), height: height - margin.top - margin.bottom };
  const visible = lines.map((line, index) => ({ line, index })).filter((item) => !hidden.includes(item.line.name));

  const scale = useMemo(() => {
    const numbers: number[] = [];
    for (const item of visible) for (const value of item.line.values) if (value !== null && Number.isFinite(value)) numbers.push(value);
    for (const band of bands) for (const list of [band.low, band.high]) for (const value of list) if (value !== null && Number.isFinite(value)) numbers.push(value);
    let low = numbers.length ? Math.min(...numbers) : 0;
    let high = numbers.length ? Math.max(...numbers) : 1;
    const span = Math.max(high - low, 1e-9);
    // limits near the data stay visible
    for (const limit of limits) {
      if (limit.value > high && limit.value - high < span * 1.5) high = limit.value;
      if (limit.value < low && low - limit.value < span * 1.5) low = limit.value;
    }
    if (yMin !== undefined) low = yMin;
    if (yMax !== undefined) high = yMax;
    const pad = (high - low) * 0.06 || 1;
    if (yMin === undefined) low -= pad;
    if (yMax === undefined) high += pad;
    const first = x[0] ?? 0;
    const last = x[x.length - 1] ?? 1;
    return { low, high, first, last: last === first ? first + 1 : last };
  }, [visible, bands, limits, x, yMin, yMax]);

  const px = (value: number) => margin.left + ((value - scale.first) / (scale.last - scale.first)) * inner.width;
  const py = (value: number) => margin.top + (1 - (value - scale.low) / (scale.high - scale.low)) * inner.height;
  const yTicks = niceTicks(scale.low, scale.high, 4);
  const xTicks =
    xTickValues ?? Array.from({ length: Math.min(5, x.length) }, (_, index) => x[Math.round((index / Math.max(1, Math.min(5, x.length) - 1)) * (x.length - 1))] ?? 0);

  function pathOf(values: (number | null)[]): string {
    let text = "";
    let pen = false;
    values.forEach((value, index) => {
      const at = x[index];
      if (value === null || !Number.isFinite(value) || at === undefined) {
        pen = false;
        return;
      }
      text += (pen ? "L" : "M") + px(at).toFixed(1) + " " + py(value).toFixed(1);
      pen = true;
    });
    return text;
  }

  function bandPath(band: Band): string {
    const top: string[] = [];
    const bottom: string[] = [];
    band.high.forEach((value, index) => {
      const low = band.low[index];
      const at = x[index];
      if (value === null || low === null || low === undefined || at === undefined) return;
      top.push(px(at).toFixed(1) + " " + py(value).toFixed(1));
      bottom.push(px(at).toFixed(1) + " " + py(low).toFixed(1));
    });
    if (top.length < 2) return "";
    return "M" + top.join("L") + "L" + bottom.reverse().join("L") + "Z";
  }

  function moveTo(clientX: number, rect: DOMRect) {
    const at = scale.first + ((clientX - rect.left - margin.left) / inner.width) * (scale.last - scale.first);
    let best = 0;
    let gap = Infinity;
    x.forEach((value, index) => {
      const distance = Math.abs(value - at);
      if (distance < gap) {
        gap = distance;
        best = index;
      }
    });
    setHover(best);
  }

  function onKey(event: ReactKeyboardEvent) {
    if (event.key === "ArrowRight") setHover((hover ?? -1) + 1 < x.length ? (hover ?? -1) + 1 : x.length - 1);
    else if (event.key === "ArrowLeft") setHover(Math.max(0, (hover ?? 1) - 1));
    else if (event.key === "Escape") setHover(null);
    else return;
    event.preventDefault();
  }

  const hoverX = hover !== null && x[hover] !== undefined ? px(x[hover]!) : 0;
  return (
    <div>
      <div ref={box} className="relative" onPointerLeave={() => setHover(null)}>
        <svg
          width={width}
          height={height}
          role="img"
          aria-label={label}
          tabIndex={0}
          onKeyDown={onKey}
          onBlur={() => setHover(null)}
          onPointerMove={(event) => moveTo(event.clientX, event.currentTarget.getBoundingClientRect())}
          className="block touch-pan-y rounded-sm"
        >
          <defs>
            <clipPath id={clip}>
              <rect x={margin.left} y={margin.top - 2} width={inner.width} height={inner.height + 4} />
            </clipPath>
          </defs>
          {yTicks.map((tick) => (
            <g key={tick}>
              <line x1={margin.left} x2={width - margin.right} y1={py(tick)} y2={py(tick)} stroke="var(--color-line)" strokeWidth="1" strokeDasharray="2 4" />
              <text x={margin.left - 6} y={py(tick) + 3.5} textAnchor="end" fontSize="10.5" fill="var(--color-muted)">
                {yFormat(tick)}
              </text>
            </g>
          ))}
          {xTicks.map((tick, index) => (
            <text key={index} x={px(tick)} y={height - 6} textAnchor={index === 0 && !xTickValues ? "start" : index === xTicks.length - 1 && !xTickValues ? "end" : "middle"} fontSize="10.5" fill="var(--color-muted)">
              {xFormat(tick)}
            </text>
          ))}
          <g clipPath={"url(#" + clip + ")"}>
            {bands.map((band, index) => (
              <path
                key={index}
                d={bandPath(band)}
                fill={band.color ?? SERIES[0]}
                opacity={entered ? 0.18 : 0}
                style={{ transition: "opacity 700ms ease 500ms" }}
              />
            ))}
            {limits.map((limit) =>
              limit.value >= scale.low && limit.value <= scale.high ? (
                <g key={limit.label}>
                  <line x1={margin.left} x2={width - margin.right} y1={py(limit.value)} y2={py(limit.value)} stroke="var(--st-bad)" strokeWidth="1.25" strokeDasharray="5 4" />
                  <text x={margin.left + 4} y={py(limit.value) - 4} fontSize="10.5" fill="var(--color-ink)">
                    {limit.label}
                  </text>
                </g>
              ) : null,
            )}
            {visible.map(({ line, index }) => {
              const color = line.color ?? SERIES[index % SERIES.length];
              const d = pathOf(line.values);
              if (line.dash) {
                return (
                  <path key={line.name} d={d} fill="none" stroke={color} strokeWidth="2" strokeDasharray="5 4" strokeLinecap="round" opacity={entered ? 1 : 0} style={{ transition: "opacity 600ms ease 700ms" }} />
                );
              }
              return (
                <path
                  key={line.name}
                  d={d}
                  pathLength={1}
                  fill="none"
                  stroke={color}
                  strokeWidth="2"
                  strokeLinejoin="round"
                  strokeLinecap="round"
                  strokeDasharray="1"
                  strokeDashoffset={entered ? 0 : 1}
                  style={{ transition: "stroke-dashoffset 1100ms cubic-bezier(.2,.7,.2,1)" }}
                />
              );
            })}
            {marks.map((mark, position) => {
              const owner = lines[mark.line ?? 0];
              const at = x[mark.index];
              const value = owner?.values[mark.index];
              if (!owner || at === undefined || value === null || value === undefined || hidden.includes(owner.name)) return null;
              return (
                <circle key={position} cx={px(at)} cy={py(value)} r="4.5" fill="none" stroke="var(--st-bad)" strokeWidth="2" opacity={entered ? 1 : 0} style={{ transition: "opacity 400ms ease 900ms" }}>
                  <title>{mark.label ?? "anomaly"}</title>
                </circle>
              );
            })}
          </g>
          {hover !== null && (
            <g>
              <line x1={hoverX} x2={hoverX} y1={margin.top} y2={height - margin.bottom} stroke="var(--color-line-strong)" strokeWidth="1" strokeDasharray="3 3" />
              {visible.map(({ line, index }) => {
                const value = line.values[hover];
                if (value === null || value === undefined) return null;
                return <circle key={line.name} cx={hoverX} cy={py(value)} r="4" fill={line.color ?? SERIES[index % SERIES.length]} stroke="var(--color-panel)" strokeWidth="2" />;
              })}
            </g>
          )}
        </svg>
        {hover !== null && x[hover] !== undefined && (
          <Tip left={hoverX} top={margin.top} width={width}>
            <div className="font-mono text-muted">{xFormat(x[hover]!)}</div>
            {visible.map(({ line, index }) => {
              const value = line.values[hover];
              if (value === null || value === undefined) return null;
              return (
                <div key={line.name} className="flex items-center gap-1.5">
                  <span className="inline-block h-2 w-2 rounded-full" style={{ background: line.color ?? SERIES[index % SERIES.length] }} />
                  <span>{line.name}</span>
                  <span className="ml-auto pl-3 font-mono">{yFormat(value)}</span>
                </div>
              );
            })}
          </Tip>
        )}
      </div>
      {lines.length > 1 && (
        <Legend
          items={lines.map((line, index) => ({ name: line.name, color: line.color ?? SERIES[index % SERIES.length], dash: line.dash }))}
          hidden={hidden}
          onToggle={(name) => setHidden((now) => (now.includes(name) ? now.filter((item) => item !== name) : [...now, name]))}
        />
      )}
    </div>
  );
}

export type BarSeries = { name: string; values: number[]; color?: string };

// path with round top
function roundTop(x: number, y: number, width: number, height: number, radius: number): string {
  const r = Math.min(radius, width / 2, height);
  if (height <= 0) return "";
  return `M${x} ${y + height}V${y + r}Q${x} ${y} ${x + r} ${y}H${x + width - r}Q${x + width} ${y} ${x + width} ${y + r}V${y + height}Z`;
}

// vertical bars, grouped or stacked
export function BarChart({
  categories,
  series,
  stacked = false,
  height = 220,
  yFormat = (value: number) => compact(value),
  label,
}: {
  categories: string[];
  series: BarSeries[];
  stacked?: boolean;
  height?: number;
  yFormat?: (value: number) => string;
  label: string;
}) {
  const [box, width] = useWidth();
  const entered = useEntered();
  const [hover, setHover] = useState<number | null>(null);
  const margin = { left: 46, right: 8, top: 8, bottom: 24 };
  const innerWidth = Math.max(10, width - margin.left - margin.right);
  const innerHeight = height - margin.top - margin.bottom;
  const count = categories.length;
  const slot = innerWidth / Math.max(1, count);

  const totals = categories.map((_, index) =>
    stacked ? series.reduce((sum, item) => sum + (item.values[index] ?? 0), 0) : Math.max(0, ...series.map((item) => item.values[index] ?? 0)),
  );
  const top = Math.max(1e-9, ...totals);
  const ticks = niceTicks(0, top, 4);
  const limit = Math.max(top, ticks[ticks.length - 1] ?? top);
  const py = (value: number) => margin.top + (1 - value / limit) * innerHeight;
  const labelEvery = Math.max(1, Math.ceil(count / Math.max(2, Math.floor(innerWidth / 54))));

  return (
    <div>
      <div ref={box} className="relative" onPointerLeave={() => setHover(null)}>
        <svg width={width} height={height} role="img" aria-label={label} className="block">
          {ticks.map((tick) => (
            <g key={tick}>
              <line x1={margin.left} x2={width - margin.right} y1={py(tick)} y2={py(tick)} stroke="var(--color-line)" strokeDasharray="2 4" />
              <text x={margin.left - 6} y={py(tick) + 3.5} textAnchor="end" fontSize="10.5" fill="var(--color-muted)">
                {yFormat(tick)}
              </text>
            </g>
          ))}
          {categories.map((name, index) => {
            const groupWidth = Math.min(slot * 0.7, 46);
            const barWidth = stacked ? groupWidth : groupWidth / series.length;
            const left = margin.left + slot * index + (slot - groupWidth) / 2;
            let running = 0;
            return (
              <g key={name + index} opacity={hover === null || hover === index ? 1 : 0.55} style={{ transition: "opacity 120ms" }}>
                {series.map((item, position) => {
                  const value = item.values[index] ?? 0;
                  const color = item.color ?? SERIES[position % SERIES.length];
                  const base = stacked ? running : 0;
                  if (stacked) running += value;
                  const barTop = py(base + value);
                  // 2px gap between stack parts
                  const barHeight = Math.max(0, py(base) - barTop - (stacked && base > 0 ? 2 : 0));
                  const x = stacked ? left : left + barWidth * position + 1;
                  const w = stacked ? barWidth : Math.max(2, barWidth - 2);
                  return (
                    <path
                      key={item.name}
                      d={roundTop(x, barTop, w, barHeight, 4)}
                      fill={color}
                      style={{
                        transformBox: "fill-box",
                        transformOrigin: "bottom",
                        transform: entered ? "scaleY(1)" : "scaleY(0)",
                        transition: `transform 700ms cubic-bezier(.2,.7,.2,1) ${Math.min(index, 20) * 25}ms`,
                      }}
                    />
                  );
                })}
                {index % labelEvery === 0 && (
                  <text x={left + groupWidth / 2} y={height - 7} textAnchor="middle" fontSize="10.5" fill="var(--color-muted)">
                    {name}
                  </text>
                )}
                <rect x={margin.left + slot * index} y={margin.top} width={slot} height={innerHeight} fill="transparent" onPointerEnter={() => setHover(index)} onPointerMove={() => setHover(index)} />
              </g>
            );
          })}
          <line x1={margin.left} x2={width - margin.right} y1={py(0)} y2={py(0)} stroke="var(--color-muted)" />
        </svg>
        {hover !== null && (
          <Tip left={margin.left + slot * hover + slot / 2} top={margin.top} width={width}>
            <div className="font-mono text-muted">{categories[hover]}</div>
            {series.map((item, position) => (
              <div key={item.name} className="flex items-center gap-1.5">
                <span className="inline-block h-2 w-2 rounded-sm" style={{ background: item.color ?? SERIES[position % SERIES.length] }} />
                <span>{item.name}</span>
                <span className="ml-auto pl-3 font-mono">{yFormat(item.values[hover] ?? 0)}</span>
              </div>
            ))}
          </Tip>
        )}
      </div>
      {series.length > 1 && <Legend items={series.map((item, position) => ({ name: item.name, color: item.color ?? SERIES[position % SERIES.length] }))} />}
    </div>
  );
}

export type HBar = { label: string; value: number; note?: string; color?: string };

// ranked horizontal bars
export function HBars({ items, format = (value: number) => compact(value), max }: { items: HBar[]; format?: (value: number) => string; max?: number }) {
  const entered = useEntered();
  const top = max ?? Math.max(1e-9, ...items.map((item) => item.value));
  return (
    <ul className="space-y-2">
      {items.map((item, index) => (
        <li key={item.label} className="text-xs" title={item.label + ": " + format(item.value) + (item.note ? " (" + item.note + ")" : "")}>
          <div className="mb-1 flex justify-between gap-2">
            <span className="truncate">{item.label}</span>
            <span className="shrink-0 font-mono text-muted">
              {format(item.value)}
              {item.note ? " / " + item.note : ""}
            </span>
          </div>
          <div className="h-2 rounded-full bg-hover">
            <div
              className="h-2 rounded"
              style={{
                width: entered ? Math.max(1, (item.value / top) * 100) + "%" : "0%",
                background: item.color ?? SERIES[0],
                transition: `width 800ms cubic-bezier(.2,.7,.2,1) ${Math.min(index, 14) * 40}ms`,
              }}
            />
          </div>
        </li>
      ))}
    </ul>
  );
}

export type Slice = { name: string; value: number; color?: string };

// ring with legend
export function Donut({
  slices,
  centerLabel,
  size = 150,
  format = (value: number) => compact(value),
  label,
}: {
  slices: Slice[];
  centerLabel: string;
  size?: number;
  format?: (value: number) => string;
  label: string;
}) {
  const entered = useEntered();
  const [hover, setHover] = useState<number | null>(null);
  const total = slices.reduce((sum, item) => sum + Math.max(0, item.value), 0) || 1;
  const radius = size / 2 - 12;
  const gap = slices.length > 1 ? 0.8 : 0;
  let offset = 0;
  const active = hover === null ? null : slices[hover];
  return (
    <div className="flex flex-wrap items-center gap-4">
      <svg width={size} height={size} role="img" aria-label={label} className="shrink-0">
        <g transform={`rotate(-90 ${size / 2} ${size / 2})`}>
          {slices.map((item, index) => {
            const share = (Math.max(0, item.value) / total) * 100;
            const start = offset;
            offset += share;
            const length = Math.max(0, share - gap);
            return (
              <circle
                key={item.name}
                cx={size / 2}
                cy={size / 2}
                r={radius}
                fill="none"
                stroke={item.color ?? SERIES[index % SERIES.length]}
                strokeWidth={hover === index ? 22 : 18}
                pathLength={100}
                strokeDasharray={entered ? `${length} ${100 - length}` : `0 100`}
                strokeDashoffset={-start}
                style={{ transition: `stroke-dasharray 900ms cubic-bezier(.2,.7,.2,1) ${index * 90}ms, stroke-width 120ms` }}
                onPointerEnter={() => setHover(index)}
                onPointerLeave={() => setHover(null)}
              />
            );
          })}
        </g>
        <text x={size / 2} y={size / 2 - 2} textAnchor="middle" fontSize="18" fontFamily="var(--font-mono)" fill="var(--color-ink)">
          {format(active ? active.value : total)}
        </text>
        <text x={size / 2} y={size / 2 + 14} textAnchor="middle" fontSize="10.5" fill="var(--color-muted)">
          {active ? active.name : centerLabel}
        </text>
      </svg>
      <ul className="min-w-0 flex-1 space-y-1 text-xs">
        {slices.map((item, index) => (
          <li key={item.name} className="flex items-center gap-2" onPointerEnter={() => setHover(index)} onPointerLeave={() => setHover(null)}>
            <span className="inline-block h-2.5 w-2.5 shrink-0 rounded-sm" style={{ background: item.color ?? SERIES[index % SERIES.length] }} />
            <span className="truncate">{item.name}</span>
            <span className="ml-auto font-mono text-muted">
              {format(item.value)} / {percent(item.value / total)}
            </span>
          </li>
        ))}
      </ul>
    </div>
  );
}

// tiny trend line
export function Sparkline({ values, color = SERIES[0], width = 96, height = 28, label }: { values: number[]; color?: string; width?: number; height?: number; label: string }) {
  const entered = useEntered();
  if (values.length < 2) return null;
  const low = Math.min(...values);
  const high = Math.max(...values);
  const span = high - low || 1;
  const points = values.map((value, index) => [(index / (values.length - 1)) * (width - 6) + 3, height - 3 - ((value - low) / span) * (height - 6)] as const);
  const d = points.map((point, index) => (index === 0 ? "M" : "L") + point[0].toFixed(1) + " " + point[1].toFixed(1)).join("");
  const end = points[points.length - 1]!;
  return (
    <svg width={width} height={height} role="img" aria-label={label} className="block">
      <path d={d} pathLength={1} fill="none" stroke={color} strokeWidth="1.75" strokeLinecap="round" strokeLinejoin="round" strokeDasharray="1" strokeDashoffset={entered ? 0 : 1} style={{ transition: "stroke-dashoffset 900ms ease-out" }} />
      <circle cx={end[0]} cy={end[1]} r="2.5" fill={color} opacity={entered ? 1 : 0} style={{ transition: "opacity 300ms ease 800ms" }} />
    </svg>
  );
}

// color for 0 to 1
function ramp(share: number): string {
  const index = Math.min(RAMP.length - 1, Math.max(0, Math.round(share * (RAMP.length - 1))));
  return RAMP[index]!;
}

// grid of cells, darker is more
export function Heatmap({
  rows,
  cols,
  values,
  format = (value: number) => compact(value),
  colEvery = 1,
  label,
}: {
  rows: string[];
  cols: string[];
  values: number[][];
  format?: (value: number) => string;
  colEvery?: number;
  label: string;
}) {
  const [box, width] = useWidth();
  const entered = useEntered();
  const [hover, setHover] = useState<[number, number] | null>(null);
  const left = 34;
  const top = 4;
  const bottom = 18;
  const cell = Math.max(6, Math.min(34, (width - left - 4) / Math.max(1, cols.length)));
  const rowHeight = Math.min(28, Math.max(14, cell));
  const height = top + rows.length * rowHeight + bottom;
  const peak = Math.max(1e-9, ...values.flat());
  return (
    <div>
      <div ref={box} className="relative" onPointerLeave={() => setHover(null)}>
        <svg width={width} height={height} role="img" aria-label={label} className="block">
          {rows.map((name, row) => (
            <g key={name}>
              <text x={left - 6} y={top + row * rowHeight + rowHeight / 2 + 3.5} textAnchor="end" fontSize="10.5" fill="var(--color-muted)">
                {name}
              </text>
              {cols.map((_, col) => {
                const value = values[row]?.[col] ?? 0;
                return (
                  <rect
                    key={col}
                    x={left + col * cell + 1}
                    y={top + row * rowHeight + 1}
                    width={cell - 2}
                    height={rowHeight - 2}
                    rx="2"
                    fill={ramp(value / peak)}
                    opacity={entered ? 1 : 0}
                    stroke={hover && hover[0] === row && hover[1] === col ? "var(--color-ink)" : "none"}
                    style={{ transition: `opacity 400ms ease ${(col + row * 2) * 12}ms` }}
                    onPointerEnter={() => setHover([row, col])}
                  />
                );
              })}
            </g>
          ))}
          {cols.map((name, col) =>
            col % colEvery === 0 ? (
              <text key={col} x={left + col * cell + cell / 2} y={height - 5} textAnchor="middle" fontSize="10" fill="var(--color-muted)">
                {name}
              </text>
            ) : null,
          )}
        </svg>
        {hover && (
          <Tip left={left + hover[1] * cell + cell / 2} top={top + hover[0] * rowHeight - 4} width={width}>
            <span className="font-mono text-muted">
              {rows[hover[0]]} {cols[hover[1]]}
            </span>
            <span className="ml-2 font-mono">{format(values[hover[0]]?.[hover[1]] ?? 0)}</span>
          </Tip>
        )}
      </div>
      <div className="mt-2 flex items-center gap-2 text-xs text-muted">
        <span>0</span>
        <div className="h-2 w-24 rounded" style={{ background: `linear-gradient(90deg, ${RAMP.join(",")})` }} />
        <span>{format(peak)}</span>
      </div>
    </div>
  );
}

export type Stage = { label: string; value: number };

// stages with drop off
export function Funnel({ stages }: { stages: Stage[] }) {
  const entered = useEntered();
  const top = Math.max(1, stages[0]?.value ?? 1);
  return (
    <ol className="space-y-1.5">
      {stages.map((stage, index) => {
        const before = index > 0 ? stages[index - 1]!.value : 0;
        const keep = before > 0 ? stage.value / before : null;
        return (
          <li key={stage.label} className="grid grid-cols-[84px_1fr_auto] items-center gap-2 text-xs">
            <span className="truncate">{stage.label}</span>
            <div className="h-6 rounded-md bg-hover">
              <div
                className="h-6 rounded"
                style={{
                  width: entered ? Math.max(2, (stage.value / top) * 100) + "%" : "0%",
                  background: RAMP[Math.min(5, index + 1)],
                  transition: `width 800ms cubic-bezier(.2,.7,.2,1) ${index * 110}ms`,
                }}
              />
            </div>
            <span className="w-24 text-right font-mono text-muted">
              {compact(stage.value)}
              {keep !== null ? " / " + percent(keep) : ""}
            </span>
          </li>
        );
      })}
    </ol>
  );
}

// score ring, 0 to 100
export function ScoreRing({ value, label, status, size = 120 }: { value: number; label: string; status: string; size?: number }) {
  const entered = useEntered();
  const radius = size / 2 - 10;
  const color = STATUS_COLOR[status] ?? SERIES[0];
  return (
    <div className="flex flex-col items-center">
      <svg width={size} height={size} role="img" aria-label={`${label} ${Math.round(value)} of 100, ${status}`}>
        <g transform={`rotate(-90 ${size / 2} ${size / 2})`}>
          <circle cx={size / 2} cy={size / 2} r={radius} fill="none" stroke="var(--color-line)" strokeWidth="10" />
          <circle
            cx={size / 2}
            cy={size / 2}
            r={radius}
            fill="none"
            stroke={color}
            strokeWidth="10"
            strokeLinecap="round"
            pathLength={100}
            strokeDasharray={`${entered ? Math.max(0, Math.min(100, value)) : 0} 100`}
            style={{ transition: "stroke-dasharray 1100ms cubic-bezier(.2,.7,.2,1)" }}
          />
        </g>
        <text x={size / 2} y={size / 2 + 6} textAnchor="middle" fontSize="24" fontFamily="var(--font-mono)" fill="var(--color-ink)">
          <CountUp value={value} />
        </text>
      </svg>
      <div className="mt-1 text-xs text-muted">{label}</div>
    </div>
  );
}

// status word with shape
export function StatusTag({ status }: { status: string }) {
  const color = STATUS_COLOR[status] ?? "var(--color-muted)";
  const good = status === "ok" || status === "good";
  const warn = status === "watch" || status === "warning";
  return (
    <span className="inline-flex items-center gap-1 text-xs">
      <svg width="10" height="10" aria-hidden="true">
        {good ? <circle cx="5" cy="5" r="4" fill={color} /> : warn ? <path d="M5 1 L9.5 9 L0.5 9 Z" fill={color} /> : <rect x="1" y="1" width="8" height="8" rx="1" fill={color} />}
      </svg>
      {status}
    </span>
  );
}
