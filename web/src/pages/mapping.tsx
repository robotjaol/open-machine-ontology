import { useState } from "react";
import { api, send } from "@/lib/api";
import { useLoad } from "@/lib/use-load";
import { QUANTITIES, VALUE_KINDS, type Ontology, type Suggestion, type TagRule, type UnmappedTag } from "@/types";
import { DataTable, type Column } from "@/components/data-table";
import { Badge } from "@/components/ui/badge";
import { Empty, PageHeader, SkeletonRows } from "@/components/ui/blocks";
import { Button } from "@/components/ui/button";
import { ConfirmDialog, Dialog } from "@/components/ui/dialog";
import { Field, Select } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { errorText, useToast } from "@/components/ui/toast";

type Props = { canEdit: boolean };

type Form = {
  original: string | null;
  pattern: string;
  concept_id: string;
  quantity: string;
  unit_in: string;
  unit_out: string;
  scale: string;
  offset: string;
  min: string;
  max: string;
};

const EMPTY: Form = {
  original: null,
  pattern: "",
  concept_id: "",
  quantity: "generic",
  unit_in: "",
  unit_out: "",
  scale: "1",
  offset: "0",
  min: "",
  max: "",
};

function fromRule(rule: TagRule): Form {
  return {
    original: rule.pattern,
    pattern: rule.pattern,
    concept_id: rule.concept_id,
    quantity: rule.quantity,
    unit_in: rule.unit_in,
    unit_out: rule.unit_out,
    scale: String(rule.scale ?? 1),
    offset: String(rule.offset ?? 0),
    min: rule.min == null ? "" : String(rule.min),
    max: rule.max == null ? "" : String(rule.max),
  };
}

function toRule(form: Form): TagRule {
  return {
    pattern: form.pattern.trim(),
    concept_id: form.concept_id,
    quantity: form.quantity,
    unit_in: form.unit_in.trim(),
    unit_out: form.unit_out.trim(),
    scale: Number(form.scale),
    offset: Number(form.offset),
    min: form.min === "" ? null : Number(form.min),
    max: form.max === "" ? null : Number(form.max),
  };
}

export function MappingPage({ canEdit }: Props) {
  const notify = useToast();
  const { data, error, loading, reload } = useLoad(async () => {
    const [rules, ontology, unmapped] = await Promise.all([
      api<TagRule[]>("/v1/mappings"),
      api<Ontology>("/v1/ontology"),
      api<UnmappedTag[]>("/v1/tags/unmapped"),
    ]);
    return { rules, ontology, unmapped };
  });
  const [form, setForm] = useState<Form | null>(null);
  const [hints, setHints] = useState<Suggestion[]>([]);
  const [removing, setRemoving] = useState<TagRule | null>(null);

  if (loading) return <SkeletonRows />;
  if (error || !data) return <Empty title="Cannot load mappings" text={error} />;

  const targets = data.ontology.concepts.filter((item) => VALUE_KINDS.includes(item.kind));

  async function askHints(pattern: string) {
    try {
      setHints(await send<Suggestion[]>("POST", "/v1/mappings/suggest", { tag: pattern }));
    } catch (problem) {
      notify(errorText(problem), true);
    }
  }

  function open(next: Form) {
    setHints([]);
    setForm(next);
    if (next.pattern) askHints(next.pattern);
  }

  async function save() {
    if (!form) return;
    try {
      const rule = toRule(form);
      if (form.original !== null) {
        await send("PUT", "/v1/mappings?pattern=" + encodeURIComponent(form.original), rule);
      } else {
        await send("POST", "/v1/mappings", rule);
      }
      notify("Mapping saved");
      setForm(null);
      reload();
    } catch (problem) {
      notify(errorText(problem), true);
    }
  }

  async function remove(rule: TagRule) {
    try {
      await send("DELETE", "/v1/mappings?pattern=" + encodeURIComponent(rule.pattern));
      notify("Mapping deleted");
      reload();
    } catch (problem) {
      notify(errorText(problem), true);
    }
  }

  async function clearUnmapped() {
    try {
      await send("DELETE", "/v1/tags/unmapped");
      reload();
    } catch (problem) {
      notify(errorText(problem), true);
    }
  }

  const columns: Column<TagRule>[] = [
    { key: "pattern", label: "Pattern", className: "font-mono", sortValue: (row) => row.pattern },
    { key: "concept_id", label: "Concept", className: "font-mono", sortValue: (row) => row.concept_id },
    { key: "quantity", label: "Quantity", render: (row) => <Badge>{row.quantity}</Badge>, sortValue: (row) => row.quantity },
    { key: "unit", label: "Unit", render: (row) => `${row.unit_in} to ${row.unit_out}` },
    {
      key: "range",
      label: "Valid range",
      className: "font-mono text-muted",
      render: (row) => (row.min == null && row.max == null ? "any" : `${row.min ?? "-"} to ${row.max ?? "-"}`),
    },
  ];
  if (canEdit) {
    columns.push({
      key: "actions",
      label: "",
      render: (row) => (
        <div className="flex gap-1">
          <Button size="sm" onClick={() => open(fromRule(row))}>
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
    <div className="space-y-5">
      <PageHeader title="Tag mapping">
        {canEdit && (
          <Button variant="primary" onClick={() => open(EMPTY)}>
            Add mapping
          </Button>
        )}
      </PageHeader>
      <DataTable rows={data.rules} columns={columns} rowKey={(row) => row.pattern} empty="No mappings yet" />

      <section>
        <div className="mb-2 flex items-center justify-between">
          <h3 className="text-sm font-semibold">Unmapped tags</h3>
          {canEdit && data.unmapped.length > 0 && (
            <Button size="sm" onClick={clearUnmapped}>
              Clear list
            </Button>
          )}
        </div>
        <DataTable
          rows={data.unmapped}
          rowKey={(row) => row.tag}
          empty="Every incoming tag has a mapping"
          columns={[
            { key: "tag", label: "Tag", className: "font-mono", sortValue: (row) => row.tag },
            { key: "source", label: "Source", sortValue: (row) => row.source },
            { key: "count", label: "Seen", className: "font-mono", sortValue: (row) => row.count },
            ...(canEdit
              ? [
                  {
                    key: "actions",
                    label: "",
                    render: (row: UnmappedTag) => (
                      <Button size="sm" onClick={() => open({ ...EMPTY, pattern: row.tag })}>
                        Map tag
                      </Button>
                    ),
                  },
                ]
              : []),
          ]}
        />
      </section>

      <Dialog open={form !== null} title={form?.original ? "Edit mapping" : "Add mapping"} onClose={() => setForm(null)} wide>
        {form && (
          <div className="space-y-3">
            <div className="grid grid-cols-1 gap-3 md:grid-cols-3">
              <Field label="Tag pattern" hint="Star matches any text">
                <Input value={form.pattern} onChange={(event) => setForm({ ...form, pattern: event.target.value })} className="font-mono" />
              </Field>
              <Field label="Concept">
                <Select value={form.concept_id} onChange={(event) => setForm({ ...form, concept_id: event.target.value })}>
                  <option value="">Select concept</option>
                  {targets.map((item) => (
                    <option key={item.id} value={item.id}>
                      {item.id}
                    </option>
                  ))}
                </Select>
              </Field>
              <Field label="Quantity">
                <Select value={form.quantity} onChange={(event) => setForm({ ...form, quantity: event.target.value })}>
                  {QUANTITIES.map((item) => (
                    <option key={item}>{item}</option>
                  ))}
                </Select>
              </Field>
              <Field label="Unit in">
                <Input value={form.unit_in} onChange={(event) => setForm({ ...form, unit_in: event.target.value })} />
              </Field>
              <Field label="Unit out">
                <Input value={form.unit_out} onChange={(event) => setForm({ ...form, unit_out: event.target.value })} />
              </Field>
              <Field label="Scale">
                <Input type="number" value={form.scale} onChange={(event) => setForm({ ...form, scale: event.target.value })} />
              </Field>
              <Field label="Offset">
                <Input type="number" value={form.offset} onChange={(event) => setForm({ ...form, offset: event.target.value })} />
              </Field>
              <Field label="Valid min">
                <Input type="number" value={form.min} onChange={(event) => setForm({ ...form, min: event.target.value })} />
              </Field>
              <Field label="Valid max">
                <Input type="number" value={form.max} onChange={(event) => setForm({ ...form, max: event.target.value })} />
              </Field>
            </div>
            <div className="flex flex-wrap items-center gap-2">
              <Button size="sm" onClick={() => askHints(form.pattern)} disabled={!form.pattern}>
                Suggest
              </Button>
              {hints.map((hint) => (
                <button
                  key={hint.reason}
                  type="button"
                  onClick={() => setForm({ ...form, quantity: hint.quantity, unit_in: hint.unit, unit_out: hint.unit })}
                  className="rounded-lg border border-line px-2 py-1 text-xs hover:bg-surface"
                >
                  {hint.quantity} {hint.unit} <span className="text-muted">score {hint.score}</span>
                </button>
              ))}
            </div>
            <div className="flex justify-end gap-2 pt-2">
              <Button onClick={() => setForm(null)}>Cancel</Button>
              <Button variant="primary" onClick={save} disabled={!form.pattern.trim() || !form.concept_id}>
                Save mapping
              </Button>
            </div>
          </div>
        )}
      </Dialog>

      <ConfirmDialog
        open={removing !== null}
        title="Delete mapping"
        message={removing ? "Tags matching " + removing.pattern + " will become unmapped." : ""}
        action="Delete mapping"
        onConfirm={() => removing && remove(removing)}
        onClose={() => setRemoving(null)}
      />
    </div>
  );
}
