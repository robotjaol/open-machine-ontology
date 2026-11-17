import { CornerDownLeft, LogOut, Moon, Search, Sun, type LucideIcon } from "lucide-react";
import { useEffect, useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

export type NavItem = { id: string; label: string; icon: LucideIcon };

type ShellProps = {
  brand: string;
  items: NavItem[];
  current: string;
  user: { name: string; role: string } | null;
  theme: "light" | "dark";
  onTheme: () => void;
  onLogout?: () => void;
  footer?: ReactNode;
  children: ReactNode;
};

type Command = { id: string; label: string; group: string; icon: LucideIcon; run: () => void };

// soft light follows the pointer on cards with the spot class
function useSpotlight() {
  useEffect(() => {
    const move = (event: PointerEvent) => {
      const target = (event.target as Element | null)?.closest?.(".spot") as HTMLElement | null;
      if (!target) return;
      const box = target.getBoundingClientRect();
      target.style.setProperty("--mx", event.clientX - box.left + "px");
      target.style.setProperty("--my", event.clientY - box.top + "px");
    };
    document.addEventListener("pointermove", move, { passive: true });
    return () => document.removeEventListener("pointermove", move);
  }, []);
}

function initials(name: string): string {
  const parts = name.trim().split(/\s+/).filter(Boolean);
  return ((parts[0]?.[0] ?? "?") + (parts[1]?.[0] ?? "")).toUpperCase();
}

function CommandPalette({ open, onClose, commands }: { open: boolean; onClose: () => void; commands: Command[] }) {
  const ref = useRef<HTMLDialogElement>(null);
  const [query, setQuery] = useState("");
  const [index, setIndex] = useState(0);

  useEffect(() => {
    const element = ref.current;
    if (!element) return;
    if (open && !element.open) {
      setQuery("");
      setIndex(0);
      element.showModal();
    }
    if (!open && element.open) element.close();
  }, [open]);

  const list = commands.filter((command) => command.label.toLowerCase().includes(query.trim().toLowerCase()));
  const active = Math.min(index, Math.max(0, list.length - 1));

  function run(command: Command | undefined) {
    if (!command) return;
    onClose();
    command.run();
  }

  let lastGroup = "";
  return (
    <dialog
      ref={ref}
      onClose={onClose}
      onClick={(event) => {
        if (event.target === ref.current) onClose();
      }}
      aria-label="Command menu"
      className="sheet mx-auto mt-[14vh] w-[calc(100%-2rem)] max-w-lg rounded-2xl border border-line-strong bg-panel p-0 text-ink shadow-[var(--shadow-pop)]"
    >
      <div className="flex items-center gap-2 border-b border-line px-4">
        <Search className="size-4 shrink-0 text-muted" aria-hidden="true" />
        <input
          value={query}
          onChange={(event) => {
            setQuery(event.target.value);
            setIndex(0);
          }}
          onKeyDown={(event) => {
            if (event.key === "ArrowDown") {
              event.preventDefault();
              setIndex(Math.min(list.length - 1, active + 1));
            } else if (event.key === "ArrowUp") {
              event.preventDefault();
              setIndex(Math.max(0, active - 1));
            } else if (event.key === "Enter") {
              event.preventDefault();
              run(list[active]);
            }
          }}
          placeholder="Go to a page or run an action"
          aria-label="Search commands"
          className="h-12 flex-1 bg-transparent text-sm outline-none placeholder:text-muted/70"
        />
        <span className="kbd">Esc</span>
      </div>
      <ul role="listbox" aria-label="Commands" className="max-h-72 overflow-y-auto p-1.5">
        {list.length === 0 && <li className="px-3 py-6 text-center text-xs text-muted">Nothing matches</li>}
        {list.map((command, position) => {
          const header = command.group !== lastGroup ? command.group : "";
          lastGroup = command.group;
          const Icon = command.icon;
          return (
            <li key={command.id} role="presentation">
              {header && <div className="px-2.5 pb-1 pt-2 text-[11px] font-medium uppercase tracking-wide text-muted">{header}</div>}
              <button
                type="button"
                role="option"
                aria-selected={position === active}
                onMouseMove={() => setIndex(position)}
                onClick={() => run(command)}
                className={cn(
                  "flex w-full items-center gap-2.5 rounded-lg px-2.5 py-2 text-left text-sm transition-colors duration-100",
                  position === active ? "bg-hover text-ink" : "text-muted",
                )}
              >
                <Icon className="size-4 shrink-0" aria-hidden="true" />
                <span className="flex-1">{command.label}</span>
                {position === active && <CornerDownLeft className="size-3.5 text-muted" aria-hidden="true" />}
              </button>
            </li>
          );
        })}
      </ul>
    </dialog>
  );
}

export function AppShell({ brand, items, current, user, theme, onTheme, onLogout, footer, children }: ShellProps) {
  useSpotlight();
  const [palette, setPalette] = useState(false);
  const list = useRef<HTMLUListElement>(null);
  const [mark, setMark] = useState({ top: 0, height: 0 });

  // sliding marker follows the active link on wide screens
  useLayoutEffect(() => {
    const place = () => {
      const node = list.current?.querySelector<HTMLElement>('[aria-current="page"]');
      if (node) setMark({ top: node.offsetTop, height: node.offsetHeight });
    };
    place();
    window.addEventListener("resize", place);
    return () => window.removeEventListener("resize", place);
  }, [current, items]);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "k") {
        event.preventDefault();
        setPalette((value) => !value);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  const commands: Command[] = [
    ...items.map((item) => ({
      id: "go-" + item.id,
      label: item.label,
      group: "Go to",
      icon: item.icon,
      run: () => {
        window.location.hash = item.id;
      },
    })),
    { id: "theme", label: theme === "dark" ? "Switch to light theme" : "Switch to dark theme", group: "Actions", icon: theme === "dark" ? Sun : Moon, run: onTheme },
    ...(onLogout ? [{ id: "logout", label: "Sign out", group: "Actions", icon: LogOut, run: onLogout }] : []),
  ];

  const themeLabel = theme === "dark" ? "Switch to light theme" : "Switch to dark theme";
  const ThemeIcon = theme === "dark" ? Sun : Moon;

  return (
    <div className="min-h-screen md:flex">
      <aside className="border-b border-line bg-panel md:w-60 md:shrink-0 md:border-b-0 md:border-r">
        <div className="md:sticky md:top-0 md:flex md:h-screen md:flex-col">
        <div className="flex items-center gap-2.5 px-4 py-3.5 md:py-5">
          <span className="grid size-7 place-items-center rounded-lg bg-accent text-sm font-semibold text-on-accent" aria-hidden="true">
            F
          </span>
          <span className="flex-1 text-sm font-semibold tracking-tight">{brand}</span>
          <span className="flex gap-1 md:hidden">
            <Button size="iconSm" variant="ghost" onClick={() => setPalette(true)} aria-label="Open command menu" title="Search">
              <Search className="size-4" />
            </Button>
            <Button size="iconSm" variant="ghost" onClick={onTheme} aria-label={themeLabel} title={themeLabel}>
              <ThemeIcon className="size-4" />
            </Button>
            {onLogout && (
              <Button size="iconSm" variant="ghost" onClick={onLogout} aria-label="Sign out" title="Sign out">
                <LogOut className="size-4" />
              </Button>
            )}
          </span>
        </div>
        <button
          type="button"
          onClick={() => setPalette(true)}
          aria-label="Open command menu"
          className="mx-3 mb-3 hidden h-9 items-center gap-2 rounded-lg border border-line-strong bg-surface px-2.5 text-sm text-muted shadow-xs transition-colors duration-150 hover:bg-hover md:flex"
        >
          <Search className="size-4" aria-hidden="true" />
          <span className="flex-1 text-left">Search</span>
          <span className="kbd">Ctrl K</span>
        </button>
        <nav aria-label="Main" className="px-2 pb-2 md:flex-1 md:overflow-y-auto md:px-3">
          <ul ref={list} className="relative flex gap-1 overflow-x-auto md:block md:space-y-0.5 md:overflow-visible">
            <span
              aria-hidden="true"
              className="absolute left-0 top-0 hidden w-0.5 rounded-full bg-accent transition-transform duration-200 ease-out md:block"
              style={{ height: Math.max(0, mark.height - 12), transform: `translateY(${mark.top + 6}px)`, opacity: mark.height ? 1 : 0 }}
            />
            {items.map((item) => {
              const Icon = item.icon;
              const on = current === item.id;
              return (
                <li key={item.id}>
                  <a
                    href={"#" + item.id}
                    aria-current={on ? "page" : undefined}
                    className={cn(
                      "flex items-center gap-2.5 whitespace-nowrap rounded-lg px-2.5 py-2 text-sm transition-colors duration-150 md:pl-3.5",
                      on ? "bg-hover font-medium text-ink" : "text-muted hover:bg-hover hover:text-ink",
                    )}
                  >
                    <Icon className={cn("size-4 shrink-0 transition-colors duration-150", on && "text-accent")} aria-hidden="true" />
                    {item.label}
                  </a>
                </li>
              );
            })}
          </ul>
        </nav>
        <div className="hidden border-t border-line p-3 md:block">
          {footer && <div className="mb-2 px-1 text-xs text-muted">{footer}</div>}
          <div className="flex items-center gap-2.5">
            {user && (
              <>
                <span className="grid size-8 shrink-0 place-items-center rounded-full bg-hover text-xs font-medium" aria-hidden="true">
                  {initials(user.name)}
                </span>
                <span className="min-w-0 flex-1 leading-tight">
                  <span className="block truncate text-sm font-medium">{user.name}</span>
                  <span className="block truncate text-xs text-muted">{user.role}</span>
                </span>
              </>
            )}
            {!user && <span className="flex-1" />}
            <Button size="iconSm" variant="ghost" onClick={onTheme} aria-label={themeLabel} title={themeLabel}>
              <ThemeIcon className="size-4" />
            </Button>
            {onLogout && (
              <Button size="iconSm" variant="ghost" onClick={onLogout} aria-label="Sign out" title="Sign out">
                <LogOut className="size-4" />
              </Button>
            )}
          </div>
        </div>
        </div>
      </aside>
      <main className="min-w-0 flex-1">
        <div key={current} className="page-in mx-auto max-w-7xl p-4 md:p-6">
          {children}
        </div>
      </main>
      <CommandPalette open={palette} onClose={() => setPalette(false)} commands={commands} />
    </div>
  );
}
