import { CircleAlert, CircleCheck } from "lucide-react";
import { createContext, useCallback, useContext, useState, type ReactNode } from "react";

type Toast = { id: number; text: string; bad: boolean };
type Notify = (text: string, bad?: boolean) => void;

const ToastContext = createContext<Notify>(() => undefined);

export function useToast(): Notify {
  return useContext(ToastContext);
}

// short messages, auto hide
export function ToastProvider({ children }: { children: ReactNode }) {
  const [items, setItems] = useState<Toast[]>([]);

  const notify = useCallback<Notify>((text, bad = false) => {
    const id = Date.now() + Math.random();
    setItems((list) => [...list, { id, text, bad }]);
    setTimeout(() => setItems((list) => list.filter((item) => item.id !== id)), 4000);
  }, []);

  return (
    <ToastContext.Provider value={notify}>
      {children}
      <div aria-live="polite" className="fixed bottom-4 right-4 z-50 flex max-w-sm flex-col gap-2">
        {items.map((item) => (
          <div
            key={item.id}
            role={item.bad ? "alert" : "status"}
            style={{ animation: "toast-in var(--m200) var(--ease-out) both" }}
            className={
              "flex items-start gap-2.5 rounded-xl border bg-panel px-3.5 py-2.5 text-sm shadow-[var(--shadow-pop)] " +
              (item.bad ? "border-bad/40" : "border-line-strong")
            }
          >
            {item.bad ? <CircleAlert className="mt-0.5 size-4 shrink-0 text-bad" /> : <CircleCheck className="mt-0.5 size-4 shrink-0 text-ok" />}
            <span className={item.bad ? "text-bad" : "text-ink"}>{item.text}</span>
          </div>
        ))}
      </div>
    </ToastContext.Provider>
  );
}

// readable error text
export function errorText(error: unknown): string {
  const raw = error instanceof Error ? error.message : String(error);
  try {
    const parsed = JSON.parse(raw) as { error?: string };
    return parsed.error ?? raw;
  } catch {
    return raw;
  }
}
