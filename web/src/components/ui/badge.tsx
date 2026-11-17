import type { HTMLAttributes } from "react";
import { cn } from "@/lib/utils";

type Tone = "neutral" | "ok" | "bad" | "accent";

// colors follow theme
const tones: Record<Tone, string> = {
  neutral: "bg-hover text-muted border-line",
  ok: "bg-ok/10 text-ok border-ok/25",
  bad: "bg-bad/10 text-bad border-bad/25",
  accent: "bg-accent-soft text-accent border-accent/25",
};

const dots: Record<Tone, string> = {
  neutral: "bg-muted",
  ok: "bg-ok",
  bad: "bg-bad",
  accent: "bg-accent",
};

type BadgeProps = HTMLAttributes<HTMLSpanElement> & { tone?: Tone };

// dot plus label, never color alone
export function Badge({ className, tone = "neutral", children, ...props }: BadgeProps) {
  return (
    <span
      className={cn("inline-flex items-center gap-1.5 rounded-full border px-2 py-0.5 text-xs font-medium", tones[tone], className)}
      {...props}
    >
      <span className={cn("size-1.5 rounded-full", dots[tone])} aria-hidden="true" />
      {children}
    </span>
  );
}
