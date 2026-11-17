import { useLayoutEffect, useRef, useState } from "react";
import { cn } from "@/lib/utils";

type TabsProps = {
  tabs: string[];
  active: string;
  onChange: (tab: string) => void;
};

// underline slides to the active tab
export function Tabs({ tabs, active, onChange }: TabsProps) {
  const list = useRef<HTMLDivElement>(null);
  const [bar, setBar] = useState({ left: 0, width: 0 });

  useLayoutEffect(() => {
    const node = list.current?.querySelector<HTMLElement>('[aria-selected="true"]');
    if (node) setBar({ left: node.offsetLeft, width: node.offsetWidth });
  }, [active, tabs]);

  return (
    <div ref={list} role="tablist" className="relative flex gap-1 overflow-x-auto border-b border-line">
      {tabs.map((tab) => (
        <button
          key={tab}
          role="tab"
          aria-selected={tab === active}
          onClick={() => onChange(tab)}
          className={cn(
            "whitespace-nowrap rounded-t-md px-3 py-2 text-sm font-medium transition-colors duration-150",
            tab === active ? "text-ink" : "text-muted hover:text-ink",
          )}
        >
          {tab}
        </button>
      ))}
      <span
        aria-hidden="true"
        className="absolute bottom-0 left-0 h-0.5 origin-left rounded-full bg-accent transition-transform duration-200 ease-out"
        style={{ width: bar.width, transform: `translateX(${bar.left}px)` }}
      />
    </div>
  );
}
