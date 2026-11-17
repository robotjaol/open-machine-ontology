import { Inbox } from "lucide-react";
import { useEffect, useRef, useState, type ReactNode } from "react";
import { cn } from "@/lib/utils";

export function Skeleton({ className }: { className?: string }) {
  return <div className={cn("skeleton", className)} aria-hidden="true" />;
}

export function SkeletonRows({ rows = 5 }: { rows?: number }) {
  return (
    <div className="space-y-2" role="status" aria-label="Loading">
      {Array.from({ length: rows }, (_, index) => (
        <Skeleton key={index} className="h-9 w-full" />
      ))}
    </div>
  );
}

// tiles then panels, same shape as a dashboard
export function PageSkeleton() {
  return (
    <div className="space-y-4" role="status" aria-label="Loading">
      <Skeleton className="h-6 w-40" />
      <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
        {Array.from({ length: 4 }, (_, index) => (
          <Skeleton key={index} className="h-24 rounded-xl" />
        ))}
      </div>
      <div className="grid gap-3 lg:grid-cols-2">
        <Skeleton className="h-56 rounded-xl" />
        <Skeleton className="h-56 rounded-xl" />
      </div>
    </div>
  );
}

type EmptyProps = { title: string; text?: string; action?: ReactNode };

export function Empty({ title, text, action }: EmptyProps) {
  return (
    <div className="flex flex-col items-center rounded-xl border border-dashed border-line-strong px-4 py-10 text-center">
      <span className="mb-3 grid size-9 place-items-center rounded-full bg-hover text-muted">
        <Inbox className="size-4" aria-hidden="true" />
      </span>
      <p className="text-sm font-medium">{title}</p>
      {text && <p className="mt-1 max-w-sm text-xs text-muted">{text}</p>}
      {action && <div className="mt-4">{action}</div>}
    </div>
  );
}

function reducedMotion(): boolean {
  return typeof window !== "undefined" && !!window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

// split "$1,234.5 k" into prefix, number, suffix
const NUMBER_PART = /^([^0-9-]*)(-?\d[\d,]*(?:\.\d+)?)([^0-9]*)$/;

// counts the number inside a formatted string, text stays as is
function layout(number: number, digits: string, prefix: string, suffix: string): string {
  const decimals = digits.includes(".") ? digits.split(".")[1].length : 0;
  const text = number.toLocaleString("en-US", { minimumFractionDigits: decimals, maximumFractionDigits: decimals, useGrouping: digits.includes(",") });
  return prefix + text + suffix;
}

export function AnimatedValue({ value }: { value: string }) {
  const match = NUMBER_PART.exec(value);
  const [shown, setShown] = useState(() => (match && !reducedMotion() ? layout(0, match[2], match[1], match[3]) : value));
  const previous = useRef(0);

  useEffect(() => {
    if (!match || reducedMotion()) {
      setShown(value);
      return;
    }
    const [, prefix, digits, suffix] = match;
    const target = Number(digits.replace(/,/g, ""));
    const origin = previous.current;
    const start = performance.now();
    let frame = 0;
    const draw = (number: number) => setShown(layout(number, digits, prefix, suffix));
    const tick = (now: number) => {
      const progress = Math.min(1, (now - start) / 600);
      const eased = 1 - Math.pow(1 - progress, 3);
      draw(origin + (target - origin) * eased);
      if (progress < 1) frame = requestAnimationFrame(tick);
      else previous.current = target;
    };
    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [value]);

  return <span aria-label={value}>{shown}</span>;
}

type StatProps = { label: string; value: string; note?: string; tone?: "normal" | "bad" | "ok" };

export function Stat({ label, value, note, tone = "normal" }: StatProps) {
  const color = tone === "bad" ? "text-bad" : tone === "ok" ? "text-ok" : "text-ink";
  return (
    <div className="card card-hover spot p-4">
      <div className="text-xs font-medium text-muted">{label}</div>
      <div className={cn("mt-1.5 font-mono text-2xl font-medium tracking-tight", color)}>
        <AnimatedValue value={value} />
      </div>
      {note && <div className="mt-1 text-xs text-muted">{note}</div>}
    </div>
  );
}

type Bar = { label: string; value: number; note?: string };

// bars grow once, from the left
export function BarList({ bars, format }: { bars: Bar[]; format?: (value: number) => string }) {
  const max = Math.max(1, ...bars.map((bar) => bar.value));
  const show = format ?? ((value: number) => String(value));
  return (
    <ul className="space-y-2.5">
      {bars.map((bar, index) => (
        <li key={bar.label} className="text-xs">
          <div className="mb-1 flex justify-between">
            <span>{bar.label}</span>
            <span className="font-mono text-muted">
              {show(bar.value)}
              {bar.note ? " / " + bar.note : ""}
            </span>
          </div>
          <div className="h-1.5 overflow-hidden rounded-full bg-hover">
            <div
              className="h-full origin-left rounded-full bg-accent"
              style={{ width: (bar.value / max) * 100 + "%", animation: "grow var(--m300) var(--ease-out) both", animationDelay: index * 40 + "ms" }}
            />
          </div>
        </li>
      ))}
    </ul>
  );
}

export function PageHeader({ title, description, children }: { title: string; description?: string; children?: ReactNode }) {
  return (
    <div className="mb-4 flex flex-wrap items-end justify-between gap-2">
      <div>
        <h2 className="text-lg font-semibold tracking-tight">{title}</h2>
        {description && <p className="mt-0.5 text-xs text-muted">{description}</p>}
      </div>
      <div className="flex flex-wrap items-center gap-2">{children}</div>
    </div>
  );
}
