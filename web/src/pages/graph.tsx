import { useMemo, useState } from "react";
import { api } from "@/lib/api";
import { useLoad } from "@/lib/use-load";
import type { Concept, Ontology, Reading } from "@/types";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Empty, PageHeader, SkeletonRows } from "@/components/ui/blocks";

const ROW = 30;
const COLUMN = 210;
const WIDTH = 170;

type Placed = { concept: Concept; x: number; y: number };

// depth first rows
function place(concepts: Concept[], isOpen: (id: string) => boolean): Placed[] {
  const result: Placed[] = [];
  const byParent = new Map<string | null, Concept[]>();
  for (const concept of concepts) {
    const list = byParent.get(concept.parent) ?? [];
    list.push(concept);
    byParent.set(concept.parent, list);
  }
  function walk(parent: string | null, depth: number) {
    for (const concept of byParent.get(parent) ?? []) {
      result.push({ concept, x: 12 + depth * COLUMN, y: 12 + result.length * ROW });
      if (isOpen(concept.id)) walk(concept.id, depth + 1);
    }
  }
  walk(null, 0);
  return result;
}

// how many concepts below
function countBelow(concepts: Concept[]): Map<string, number> {
  const direct = new Map<string, string[]>();
  for (const concept of concepts) {
    if (!concept.parent) continue;
    direct.set(concept.parent, [...(direct.get(concept.parent) ?? []), concept.id]);
  }
  const total = new Map<string, number>();
  function count(id: string): number {
    const known = total.get(id);
    if (known !== undefined) return known;
    const sum = (direct.get(id) ?? []).reduce((acc, child) => acc + 1 + count(child), 0);
    total.set(id, sum);
    return sum;
  }
  for (const concept of concepts) count(concept.id);
  return total;
}

const FILL: Record<string, string> = {
  machine: "var(--color-accent-soft)",
  parameter: "var(--color-surface)",
  counter: "var(--color-surface)",
  alarm: "var(--color-surface)",
  state: "var(--color-surface)",
};

export function GraphPage() {
  const { data, error, loading } = useLoad(async () => {
    const [ontology, latest] = await Promise.all([api<Ontology>("/v1/ontology"), api<Reading[]>("/v1/readings/latest")]);
    return { ontology, latest };
  });
  const [picked, setPicked] = useState("");
  // null means default view
  const [openIds, setOpenIds] = useState<Set<string> | null>(null);

  const concepts = data?.ontology.concepts;
  const below = useMemo(() => countBelow(concepts ?? []), [concepts]);
  // big plants start folded
  const isOpen = (id: string) => {
    if (openIds) return openIds.has(id);
    if ((concepts?.length ?? 0) <= 60) return true;
    const kind = concepts?.find((item) => item.id === id)?.kind;
    return kind === "site" || kind === "area";
  };
  const placed = useMemo(() => (concepts ? place(concepts, isOpen) : []), [concepts, openIds]); // eslint-disable-line react-hooks/exhaustive-deps

  function flip(id: string) {
    const next = new Set(openIds ?? (concepts ?? []).filter((item) => isOpen(item.id)).map((item) => item.id));
    if (next.has(id)) next.delete(id);
    else next.add(id);
    setOpenIds(next);
  }
  if (loading) return <SkeletonRows />;
  if (error || !data) return <Empty title="Cannot load graph" text={error} />;
  if (placed.length === 0) return <Empty title="Ontology is empty" text="Add concepts on the Registry page." />;

  const spot = new Map(placed.map((item) => [item.concept.id, item]));
  const maxDepth = Math.max(...placed.map((item) => (item.x - 12) / COLUMN));
  const width = 24 + (maxDepth + 1) * COLUMN + 80;
  const height = 24 + placed.length * ROW;
  const chosen = data.ontology.concepts.find((item) => item.id === picked);
  const reading = data.latest.find((item) => item.concept_id === picked);
  const related = data.ontology.relations.filter((item) => item.from === picked || item.to === picked);

  return (
    <div className="space-y-3">
      <PageHeader title="Ontology graph">
        <span className="text-xs text-muted">
          {placed.length} of {data.ontology.concepts.length} concepts shown
        </span>
        <Button size="sm" onClick={() => setOpenIds(new Set(data.ontology.concepts.map((item) => item.id)))}>
          Expand all
        </Button>
        <Button size="sm" onClick={() => setOpenIds(new Set())}>
          Collapse all
        </Button>
      </PageHeader>
      <p className="text-xs text-muted">Solid lines are the ISA 95 hierarchy. Dashed lines are semantic relations. Select a node for details.</p>
      <div className="stagger grid gap-3 lg:grid-cols-[1fr_16rem]">
        <div className="overflow-auto card">
          <svg viewBox={`0 0 ${width} ${height}`} width="100%" style={{ maxWidth: width, minHeight: Math.min(height, 240) }} preserveAspectRatio="xMinYMin meet" role="img" aria-label="Ontology hierarchy and relations">
            {placed.map((item) => {
              const parent = item.concept.parent ? spot.get(item.concept.parent) : null;
              if (!parent) return null;
              return (
                <path
                  key={"p" + item.concept.id}
                  d={`M ${parent.x + WIDTH} ${parent.y + 11} C ${parent.x + WIDTH + 18} ${parent.y + 11}, ${item.x - 18} ${item.y + 11}, ${item.x} ${item.y + 11}`}
                  fill="none"
                  stroke="var(--color-line)"
                  strokeWidth="1.5"
                />
              );
            })}
            {data.ontology.relations.map((relation, index) => {
              const from = spot.get(relation.from);
              const to = spot.get(relation.to);
              if (!from || !to) return null;
              const bend = 30 + (index % 4) * 10;
              const middle = (from.y + to.y) / 2 + 11;
              return (
                <g key={"r" + index}>
                  <path
                    d={`M ${from.x + WIDTH} ${from.y + 11} C ${from.x + WIDTH + bend} ${from.y + 11}, ${to.x + WIDTH + bend} ${to.y + 11}, ${to.x + WIDTH} ${to.y + 11}`}
                    fill="none"
                    stroke="var(--color-accent)"
                    strokeDasharray="4 3"
                  />
                  <text x={Math.max(from.x, to.x) + WIDTH + bend * 0.8 + 2} y={middle} fontSize="10" fill="var(--color-accent)">
                    {relation.predicate}
                  </text>
                </g>
              );
            })}
            {placed.map((item) => {
              const live = data.latest.find((entry) => entry.concept_id === item.concept.id);
              return (
                <g
                  key={item.concept.id}
                  tabIndex={0}
                  role="button"
                  aria-label={item.concept.label}
                  onClick={() => setPicked(item.concept.id)}
                  onKeyDown={(event) => {
                    if (event.key === "Enter" || event.key === " ") setPicked(item.concept.id);
                  }}
                  style={{ cursor: "pointer" }}
                >
                  <rect
                    x={item.x}
                    y={item.y}
                    width={WIDTH}
                    height={22}
                    rx={4}
                    fill={FILL[item.concept.kind] ?? "var(--color-panel)"}
                    stroke={picked === item.concept.id ? "var(--color-accent)" : "var(--color-line)"}
                    strokeWidth={picked === item.concept.id ? 2 : 1}
                  />
                  <text x={item.x + 8} y={item.y + 15} fontSize="11" fill="var(--color-ink)">
                    {item.concept.label.length > 20 ? item.concept.label.slice(0, 19) + "..." : item.concept.label}
                  </text>
                  {live && (
                    <circle cx={item.x + WIDTH - 10} cy={item.y + 11} r={4} fill={live.quality === "good" ? "var(--color-ok)" : "var(--color-bad)"} />
                  )}
                  {(below.get(item.concept.id) ?? 0) > 0 && (
                    <g
                      role="button"
                      tabIndex={0}
                      aria-expanded={isOpen(item.concept.id)}
                      aria-label={(isOpen(item.concept.id) ? "Collapse " : "Expand ") + item.concept.label}
                      onClick={(event) => {
                        event.stopPropagation();
                        flip(item.concept.id);
                      }}
                      onKeyDown={(event) => {
                        if (event.key === "Enter" || event.key === " ") {
                          event.stopPropagation();
                          flip(item.concept.id);
                        }
                      }}
                    >
                      <rect x={item.x + WIDTH + 4} y={item.y + 2} width={isOpen(item.concept.id) ? 18 : 34} height={18} rx={4} fill="var(--color-panel)" stroke="var(--color-line)" />
                      <text x={item.x + WIDTH + (isOpen(item.concept.id) ? 13 : 21)} y={item.y + 15} fontSize="11" textAnchor="middle" fill="var(--color-muted)">
                        {isOpen(item.concept.id) ? "-" : "+" + below.get(item.concept.id)}
                      </text>
                    </g>
                  )}
                </g>
              );
            })}
          </svg>
        </div>
        <aside className="card p-3 text-sm" aria-live="polite">
          {!chosen && <p className="text-muted">No node selected.</p>}
          {chosen && (
            <div className="space-y-2">
              <div className="font-semibold">{chosen.label}</div>
              <div className="font-mono text-xs text-muted">{chosen.id}</div>
              <Badge>{chosen.kind}</Badge>
              <div className="text-xs text-muted">Parent: {chosen.parent ?? "none"}</div>
              {reading ? (
                <div className="font-mono">
                  {reading.value.toFixed(2)} {reading.unit}
                </div>
              ) : (
                <div className="text-xs text-muted">No live value</div>
              )}
              {related.length > 0 && (
                <ul className="space-y-1 text-xs">
                  {related.map((item, index) => (
                    <li key={index} className="font-mono">
                      {item.from} {item.predicate} {item.to}
                    </li>
                  ))}
                </ul>
              )}
            </div>
          )}
        </aside>
      </div>
    </div>
  );
}
