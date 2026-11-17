import { api } from "@/lib/api";
import { usePoll } from "@/lib/use-poll";
import type { HistoryPoint, Ontology, Reading } from "@/types";
import { Badge } from "@/components/ui/badge";
import { Empty, PageHeader, SkeletonRows } from "@/components/ui/blocks";
import { Table, Td, Th } from "@/components/ui/table";

type Row = { reading: Reading; label: string; points: HistoryPoint[] };

async function load(): Promise<Row[]> {
  const [latest, ontology] = await Promise.all([api<Reading[]>("/v1/readings/latest"), api<Ontology>("/v1/ontology")]);
  const names = new Map(ontology.concepts.map((item) => [item.id, item.label]));
  return Promise.all(
    latest.slice(0, 40).map(async (reading) => ({
      reading,
      label: names.get(reading.concept_id) ?? reading.concept_id,
      points: await api<HistoryPoint[]>("/v1/readings/history?concept=" + encodeURIComponent(reading.concept_id)),
    })),
  );
}

function Spark({ points }: { points: HistoryPoint[] }) {
  if (points.length < 2) return <span className="text-xs text-muted">collecting</span>;
  const values = points.map((item) => item.value);
  const low = Math.min(...values);
  const high = Math.max(...values);
  const span = high - low || 1;
  const path = points
    .map((item, index) => {
      const x = (index / (points.length - 1)) * 120;
      const y = 22 - ((item.value - low) / span) * 20;
      return (index === 0 ? "M" : "L") + x.toFixed(1) + " " + y.toFixed(1);
    })
    .join(" ");
  return (
    <svg width="120" height="24" role="img" aria-label={`Trend, ${low.toFixed(1)} to ${high.toFixed(1)}`}>
      <path d={path} fill="none" stroke="var(--color-accent)" strokeWidth="1.5" />
    </svg>
  );
}

export function LivePage() {
  const { data, error } = usePoll(load, 2000);

  if (error && !data) return <Empty title="Cannot load live values" text={error} />;
  if (!data) return <SkeletonRows />;

  return (
    <div className="space-y-3">
      <PageHeader title="Live values" />
      {data.length === 0 ? (
        <Empty title="No readings yet" text="Add a simulator source and a mapping, or post readings to /v1/readings." />
      ) : (
        <Table>
          <thead>
            <tr>
              <Th>Concept</Th>
              <Th>Source tag</Th>
              <Th>Value</Th>
              <Th>Quality</Th>
              <Th>Trend</Th>
            </tr>
          </thead>
          <tbody>
            {data.map((row) => (
              <tr key={row.reading.concept_id}>
                <Td>
                  <div>{row.label}</div>
                  <div className="font-mono text-xs text-muted">{row.reading.concept_id}</div>
                </Td>
                <Td className="font-mono text-muted">{row.reading.tag}</Td>
                <Td className="font-mono">
                  {row.reading.value.toFixed(2)} {row.reading.unit}
                </Td>
                <Td>
                  <Badge tone={row.reading.quality === "good" ? "ok" : "bad"}>{row.reading.quality}</Badge>
                </Td>
                <Td>
                  <Spark points={row.points} />
                </Td>
              </tr>
            ))}
          </tbody>
        </Table>
      )}
    </div>
  );
}
