import type { InputHTMLAttributes } from "react";
import { cn } from "@/lib/utils";

// one look for every text control
export const controlStyle =
  "w-full rounded-lg border border-line-strong bg-panel text-sm text-ink shadow-xs transition-[border-color,box-shadow] duration-150 ease-out placeholder:text-muted/70 hover:border-muted/50 focus-visible:border-accent focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-accent/25 disabled:opacity-60";

export function Input({ className, ...props }: InputHTMLAttributes<HTMLInputElement>) {
  return <input className={cn(controlStyle, "h-9 px-3", className)} {...props} />;
}
