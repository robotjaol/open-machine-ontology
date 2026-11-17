import type { ReactNode, SelectHTMLAttributes, TextareaHTMLAttributes } from "react";
import { cn } from "@/lib/utils";
import { controlStyle } from "@/components/ui/input";

type FieldProps = { label: string; error?: string; hint?: string; children: ReactNode };

// label with message
export function Field({ label, error, hint, children }: FieldProps) {
  return (
    <label className="block text-xs text-muted">
      <span className="mb-1.5 block font-medium text-ink/80">{label}</span>
      {children}
      {hint && !error && <span className="mt-1.5 block">{hint}</span>}
      {error && (
        <span role="alert" className="mt-1.5 block text-bad">
          {error}
        </span>
      )}
    </label>
  );
}

export function Select({ className, ...props }: SelectHTMLAttributes<HTMLSelectElement>) {
  return <select className={cn(controlStyle, "h-9 px-3", className)} {...props} />;
}

export function Textarea({ className, ...props }: TextareaHTMLAttributes<HTMLTextAreaElement>) {
  return <textarea className={cn(controlStyle, "p-2.5", className)} {...props} />;
}
