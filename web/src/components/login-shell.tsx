import type { ReactNode } from "react";

// centered card on a quiet dot grid
export function LoginShell({ title, subtitle, children }: { title: string; subtitle: string; children: ReactNode }) {
  return (
    <div className="relative grid min-h-screen place-items-center px-4">
      <div className="dots pointer-events-none absolute inset-0" aria-hidden="true" />
      <div className="page-in relative w-full max-w-sm">
        <div className="mb-6 flex flex-col items-center text-center">
          <span className="mb-4 grid size-10 place-items-center rounded-xl bg-accent text-base font-semibold text-on-accent shadow-sm" aria-hidden="true">
            F
          </span>
          <h1 className="text-xl font-semibold tracking-tight">{title}</h1>
          <p className="mt-1 text-sm text-muted">{subtitle}</p>
        </div>
        <div className="card p-5 shadow-[var(--shadow-sm)]">{children}</div>
      </div>
    </div>
  );
}
