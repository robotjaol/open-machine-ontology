import { cn } from "@/lib/utils";

type SwitchProps = { checked: boolean; onChange: (value: boolean) => void; label: string; disabled?: boolean };

// toggle with a sliding thumb
export function Switch({ checked, onChange, label, disabled }: SwitchProps) {
  return (
    <label className={cn("inline-flex items-center gap-2 text-sm", disabled ? "opacity-60" : "cursor-pointer")}>
      <button
        type="button"
        role="switch"
        aria-checked={checked}
        aria-label={label}
        disabled={disabled}
        onClick={() => onChange(!checked)}
        className={cn(
          "relative h-5 w-9 shrink-0 rounded-full border transition-colors duration-150 ease-out",
          checked ? "border-accent bg-accent" : "border-line-strong bg-hover",
        )}
      >
        <span
          className={cn(
            "absolute left-0.5 top-0.5 size-3.5 rounded-full bg-white shadow-xs transition-transform duration-150 ease-out",
            checked ? "translate-x-4" : "translate-x-0",
          )}
        />
      </button>
      <span>{label}</span>
    </label>
  );
}
