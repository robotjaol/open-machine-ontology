import { api } from "@/lib/api";
import { usePoll } from "@/lib/use-poll";
import type { Ontology, Reading, SourceView, TagRule, UnmappedTag } from "@/types";
import { Empty, PageHeader, SkeletonRows, Stat } from "@/components/ui/blocks";
import { Badge } from "@/components/ui/badge";
import { Table, Td, Th } from "@/components/ui/table";

type Snapshot = {
  ontology: Ontology;
  rules: TagRule[];
  sources: SourceView[];
  unmapped: UnmappedTag[];
  latest: Reading[];
};

async function load(): Promise<Snapshot> {
  const [ontology, rules, sources, unmapped, latest] = await Promise.all([
    api<Ontology>("/v1/ontology"),
    api<TagRule[]>("/v1/mappings"),
    api<SourceView[]>("/v1/sources"),
    api<UnmappedTag[]>("/v1/tags/unmapped"),
    api<Reading[]>("/v1/readings/latest"),
  ]);
  return { ontology, rules, sources, unmapped, latest };
}

export function stateTone(state: string): "ok" | "bad" | "accent" | "neutral" {
  if (state === "running") return "ok";
  if (state === "error") return "bad";
  if (state === "degraded" || state === "starting") return "accent";
  return "neutral";
}

export function OverviewPage() {
  const { data, error } = usePoll(load, 3000);

  if (error && !data) return <Empty title="Cannot load overview" text={error} />;
  if (!data) return <SkeletonRows rows={4} />;

  const running = data.sources.filter((item) => item.status.state === "running").length;
  return (
    <div className="space-y-4">
      <PageHeader title="Overview" />
      <div className="grid grid-cols-2 gap-3 md:grid-cols-5">
        <Stat label="Concepts" value={String(data.ontology.concepts.length)} note={data.ontology.relations.length + " relations"} />
        <Stat label="Mappings" value={String(data.rules.length)} />
        <Stat
          label="Sources running"
          value={running + " / " + data.sources.length}
          tone={data.sources.length > 0 && running === data.sources.length ? "ok" : "normal"}
        />
        <Stat label="Unmapped tags" value={String(data.unmapped.length)} tone={data.unmapped.length > 0 ? "bad" : "ok"} />
        <Stat label="Live values" value={String(data.latest.length)} />
      </div>
      <section>
        <h3 className="mb-2 text-sm font-semibold">Source health</h3>
        {data.sources.length === 0 ? (
          <Empty title="No sources yet" text="Add a simulator, Modbus or MQTT source on the Sources page." />
        ) : (
          <Table>
            <thead>
              <tr>
                <Th>Source</Th>
                <Th>State</Th>
                <Th>Readings</Th>
                <Th>Errors</Th>
              </tr>
            </thead>
            <tbody>
              {data.sources.map((item) => (
                <tr key={item.id}>
                  <Td className="font-mono">{item.id}</Td>
                  <Td>
                    <Badge tone={stateTone(item.status.state)}>{item.status.state || "idle"}</Badge>
                  </Td>
                  <Td className="font-mono">{item.status.readings}</Td>
                  <Td className="font-mono">{item.status.errors}</Td>
                </tr>
              ))}
            </tbody>
          </Table>
        )}
      </section>
    </div>
  );
}
