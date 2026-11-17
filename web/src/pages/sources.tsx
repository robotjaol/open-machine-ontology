import { useState } from "react";
import { api, send } from "@/lib/api";
import { usePoll } from "@/lib/use-poll";
import type { SimTag, SourceSpec, SourceView } from "@/types";
import { DataTable, type Column } from "@/components/data-table";
import { Badge } from "@/components/ui/badge";
import { Empty, PageHeader, SkeletonRows } from "@/components/ui/blocks";
import { Button } from "@/components/ui/button";
import { ConfirmDialog, Dialog } from "@/components/ui/dialog";
import { Field, Select, Textarea } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { Switch } from "@/components/ui/switch";
import { errorText, useToast } from "@/components/ui/toast";
import { stateTone } from "@/pages/overview";

type Props = { canEdit: boolean };

type Form = {
  id: string;
  kind: "modbus" | "mqtt" | "sim";
  enabled: boolean;
  name: string;
  interval_ms: string;
  address: string;
  unit_id: string;
  client_id: string;
  username: string;
  password: string;
  // one line per item
  lines: string;
};

const EMPTY: Form = {
  id: "",
  kind: "sim",
  enabled: true,
  name: "",
  interval_ms: "1000",
  address: "",
  unit_id: "1",
  client_id: "forta-ontology",
  username: "",
  password: "",
  lines: "",
};

const HELP = {
  modbus: "One point per line: tag, start register, count. Example: Filler1_Temp_PV,100,1",
  mqtt: "One topic filter per line. Example: plant/#",
  sim: "One tag per line: tag, mode (wave, counter, flag, drift), base, amplitude, period. Example: Filler1_Temp_PV,wave,150,10,60",
};

function toForm(item: SourceView): Form {
  let lines = "";
  if (item.kind === "modbus") lines = (item.points ?? []).map((p) => `${p.tag},${p.start},${p.count}`).join("\n");
  if (item.kind === "mqtt") lines = (item.topics ?? []).join("\n");
  if (item.kind === "sim") lines = (item.tags ?? []).map((t) => `${t.tag},${t.mode},${t.base},${t.amplitude},${t.period}`).join("\n");
  return {
    id: item.id,
    kind: item.kind,
    enabled: item.enabled,
    name: item.name,
    interval_ms: String(item.interval_ms),
    address: item.address ?? "",
    unit_id: String(item.unit_id ?? 1),
    client_id: item.client_id ?? "forta-ontology",
    username: item.username ?? "",
    password: item.password ?? "",
    lines,
  };
}

function rows(text: string): string[][] {
  return text
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => line.length > 0)
    .map((line) => line.split(",").map((part) => part.trim()));
}

// form text to api body
export function toSpec(form: Form): SourceSpec {
  const base = {
    id: form.id.trim(),
    enabled: form.enabled,
    name: form.name.trim(),
    interval_ms: Number(form.interval_ms),
  };
  if (form.kind === "modbus") {
    return {
      ...base,
      kind: "modbus",
      address: form.address.trim(),
      unit_id: Number(form.unit_id),
      points: rows(form.lines).map((cells) => ({ tag: cells[0], start: Number(cells[1]), count: Number(cells[2] ?? 1) })),
    };
  }
  if (form.kind === "mqtt") {
    return {
      ...base,
      kind: "mqtt",
      address: form.address.trim(),
      client_id: form.client_id.trim() || "forta-ontology",
      topics: rows(form.lines).map((cells) => cells[0]),
      username: form.username.trim() || null,
      password: form.password || null,
    };
  }
  return {
    ...base,
    kind: "sim",
    tags: rows(form.lines).map((cells) => ({
      tag: cells[0],
      mode: cells[1] as SimTag["mode"],
      base: Number(cells[2] ?? 0),
      amplitude: Number(cells[3] ?? 0),
      period: Number(cells[4] ?? 60),
    })),
  };
}

function ago(ms: number | null): string {
  if (!ms) return "never";
  const seconds = Math.max(0, Math.round((Date.now() - ms) / 1000));
  return seconds < 60 ? seconds + " s ago" : Math.round(seconds / 60) + " min ago";
}

export function SourcesPage({ canEdit }: Props) {
  const notify = useToast();
  const { data, error, reload } = usePoll(() => api<SourceView[]>("/v1/sources"), 2000);
  const [form, setForm] = useState<Form | null>(null);
  const [editing, setEditing] = useState(false);
  const [removing, setRemoving] = useState<SourceView | null>(null);

  async function save() {
    if (!form) return;
    try {
      const spec = toSpec(form);
      if (editing) await send("PUT", "/v1/sources/" + encodeURIComponent(spec.id), spec);
      else await send("POST", "/v1/sources", spec);
      notify(editing ? "Source updated" : "Source added");
      setForm(null);
      reload();
    } catch (problem) {
      notify(errorText(problem), true);
    }
  }

  async function toggle(item: SourceView) {
    try {
      const { status: _status, ...spec } = item;
      await send("PUT", "/v1/sources/" + encodeURIComponent(item.id), { ...spec, enabled: !item.enabled });
      notify(item.enabled ? "Source disabled" : "Source enabled");
      reload();
    } catch (problem) {
      notify(errorText(problem), true);
    }
  }

  async function remove(item: SourceView) {
    try {
      await send("DELETE", "/v1/sources/" + encodeURIComponent(item.id));
      notify("Source deleted");
      reload();
    } catch (problem) {
      notify(errorText(problem), true);
    }
  }

  if (error && !data) return <Empty title="Cannot load sources" text={error} />;
  if (!data) return <SkeletonRows />;

  const columns: Column<SourceView>[] = [
    { key: "id", label: "Id", className: "font-mono", sortValue: (row) => row.id },
    { key: "kind", label: "Kind", render: (row) => <Badge>{row.kind}</Badge>, sortValue: (row) => row.kind },
    { key: "target", label: "Target", className: "font-mono text-muted", render: (row) => row.address ?? row.name },
    { key: "interval", label: "Interval", className: "font-mono", render: (row) => row.interval_ms + " ms" },
    {
      key: "state",
      label: "State",
      render: (row) => <Badge tone={stateTone(row.status.state)}>{row.status.state || "idle"}</Badge>,
      sortValue: (row) => row.status.state,
    },
    { key: "readings", label: "Readings", className: "font-mono", sortValue: (row) => row.status.readings, render: (row) => String(row.status.readings) },
    { key: "errors", label: "Errors", className: "font-mono", sortValue: (row) => row.status.errors, render: (row) => String(row.status.errors) },
    { key: "last", label: "Last ok", className: "text-muted", render: (row) => ago(row.status.last_ok_ms) },
    {
      key: "problem",
      label: "Last error",
      className: "max-w-xs truncate text-bad",
      render: (row) => row.status.last_error ?? "",
    },
  ];
  if (canEdit) {
    columns.push({
      key: "actions",
      label: "",
      render: (row) => (
        <div className="flex gap-1">
          <Button size="sm" onClick={() => toggle(row)}>
            {row.enabled ? "Disable" : "Enable"}
          </Button>
          <Button
            size="sm"
            onClick={() => {
              setEditing(true);
              setForm(toForm(row));
            }}
          >
            Edit
          </Button>
          <Button size="sm" onClick={() => setRemoving(row)}>
            Delete
          </Button>
        </div>
      ),
    });
  }

  return (
    <div className="space-y-3">
      <PageHeader title="Data sources">
        {canEdit && (
          <Button
            variant="primary"
            onClick={() => {
              setEditing(false);
              setForm(EMPTY);
            }}
          >
            Add source
          </Button>
        )}
      </PageHeader>
      <DataTable
        rows={data}
        columns={columns}
        rowKey={(row) => row.id}
        empty="No data sources"
      />

      <Dialog open={form !== null} title={editing ? "Edit source" : "Add source"} onClose={() => setForm(null)} wide>
        {form && (
          <div className="space-y-3">
            <div className="grid grid-cols-1 gap-3 md:grid-cols-3">
              <Field label="Id">
                <Input value={form.id} disabled={editing} onChange={(event) => setForm({ ...form, id: event.target.value })} className="font-mono" />
              </Field>
              <Field label="Kind">
                <Select
                  value={form.kind}
                  disabled={editing}
                  onChange={(event) => setForm({ ...form, kind: event.target.value as Form["kind"], lines: "" })}
                >
                  <option value="sim">Simulator</option>
                  <option value="modbus">Modbus TCP</option>
                  <option value="mqtt">MQTT</option>
                </Select>
              </Field>
              <Field label="Name">
                <Input value={form.name} onChange={(event) => setForm({ ...form, name: event.target.value })} />
              </Field>
              <Field label="Interval ms" hint="100 to 3600000">
                <Input type="number" value={form.interval_ms} onChange={(event) => setForm({ ...form, interval_ms: event.target.value })} />
              </Field>
              {form.kind !== "sim" && (
                <Field label="Address" hint="host:port">
                  <Input value={form.address} onChange={(event) => setForm({ ...form, address: event.target.value })} className="font-mono" />
                </Field>
              )}
              {form.kind === "modbus" && (
                <Field label="Unit id">
                  <Input type="number" value={form.unit_id} onChange={(event) => setForm({ ...form, unit_id: event.target.value })} />
                </Field>
              )}
              {form.kind === "mqtt" && (
                <>
                  <Field label="Client id">
                    <Input value={form.client_id} onChange={(event) => setForm({ ...form, client_id: event.target.value })} />
                  </Field>
                  <Field label="Username">
                    <Input value={form.username} onChange={(event) => setForm({ ...form, username: event.target.value })} autoComplete="off" />
                  </Field>
                  <Field label="Password" hint="Stored on the server, never shown again">
                    <Input
                      type="password"
                      value={form.password}
                      onChange={(event) => setForm({ ...form, password: event.target.value })}
                      autoComplete="new-password"
                    />
                  </Field>
                </>
              )}
            </div>
            <Field label={form.kind === "mqtt" ? "Topics" : form.kind === "modbus" ? "Points" : "Simulated tags"} hint={HELP[form.kind]}>
              <Textarea rows={5} value={form.lines} onChange={(event) => setForm({ ...form, lines: event.target.value })} className="font-mono" />
            </Field>
            <Switch label="Start polling when saved" checked={form.enabled} onChange={(value) => setForm({ ...form, enabled: value })} />
            <div className="flex justify-end gap-2 pt-2">
              <Button onClick={() => setForm(null)}>Cancel</Button>
              <Button variant="primary" onClick={save} disabled={!form.id || !form.name.trim()}>
                {editing ? "Save source" : "Add source"}
              </Button>
            </div>
          </div>
        )}
      </Dialog>

      <ConfirmDialog
        open={removing !== null}
        title={"Delete " + (removing?.id ?? "")}
        message="Polling stops at once. Stored readings stay until restart."
        action="Delete source"
        onConfirm={() => removing && remove(removing)}
        onClose={() => setRemoving(null)}
      />
    </div>
  );
}
