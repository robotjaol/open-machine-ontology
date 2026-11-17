import { useState } from "react";
import { downloadFile, send, api } from "@/lib/api";
import { useLoad } from "@/lib/use-load";
import { CONCEPT_KINDS, PREDICATES, type Concept, type Ontology, type Relation } from "@/types";
import { DataTable, type Column } from "@/components/data-table";
import { Badge } from "@/components/ui/badge";
import { Empty, PageHeader, SkeletonRows } from "@/components/ui/blocks";
import { Button } from "@/components/ui/button";
import { ConfirmDialog, Dialog } from "@/components/ui/dialog";
import { Field, Select } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { errorText, useToast } from "@/components/ui/toast";

type Props = { canEdit: boolean };

const EMPTY: Concept = { id: "", kind: "machine", label: "", parent: null };

export function RegistryPage({ canEdit }: Props) {
  const notify = useToast();
  const { data, error, loading, reload } = useLoad(() => api<Ontology>("/v1/ontology"));
  const [form, setForm] = useState<Concept | null>(null);
  const [editing, setEditing] = useState(false);
  const [removing, setRemoving] = useState<Concept | null>(null);
  const [relation, setRelation] = useState<Relation>({ from: "", predicate: "hasPart", to: "" });
  const [dropping, setDropping] = useState<Relation | null>(null);
  const [filter, setFilter] = useState("");

  if (loading) return <SkeletonRows />;
  if (error || !data) return <Empty title="Cannot load registry" text={error} />;

  const ids = data.concepts.map((item) => item.id);
  const rows = data.concepts.filter(
    (item) => !filter || (item.id + " " + item.label + " " + item.kind).toLowerCase().includes(filter.toLowerCase()),
  );
  const childCount = (id: string) => data.concepts.filter((item) => item.parent === id).length;

  async function saveConcept() {
    if (!form) return;
    try {
      if (editing) {
        await send("PATCH", "/v1/concepts/" + encodeURIComponent(form.id), { label: form.label });
      } else {
        await send("POST", "/v1/concepts", form);
      }
      notify(editing ? "Concept updated" : "Concept added");
      setForm(null);
      reload();
    } catch (problem) {
      notify(errorText(problem), true);
    }
  }

  async function removeConcept(item: Concept) {
    try {
      await send("DELETE", "/v1/concepts/" + encodeURIComponent(item.id));
      notify("Concept deleted");
      reload();
    } catch (problem) {
      notify(errorText(problem), true);
    }
  }

  async function addRelation() {
    try {
      await send("POST", "/v1/relations", relation);
      notify("Relation added");
      setRelation({ from: "", predicate: "hasPart", to: "" });
      reload();
    } catch (problem) {
      notify(errorText(problem), true);
    }
  }

  async function dropRelation(item: Relation) {
    try {
      await send("DELETE", "/v1/relations", item);
      notify("Relation deleted");
      reload();
    } catch (problem) {
      notify(errorText(problem), true);
    }
  }

  const columns: Column<Concept>[] = [
    { key: "id", label: "Id", className: "font-mono", sortValue: (row) => row.id },
    { key: "label", label: "Label", sortValue: (row) => row.label },
    { key: "kind", label: "Kind", render: (row) => <Badge>{row.kind}</Badge>, sortValue: (row) => row.kind },
    { key: "parent", label: "Parent", className: "font-mono text-muted", sortValue: (row) => row.parent },
    { key: "children", label: "Children", className: "font-mono", render: (row) => String(childCount(row.id)) },
  ];
  if (canEdit) {
    columns.push({
      key: "actions",
      label: "",
      render: (row) => (
        <div className="flex gap-1">
          <Button
            size="sm"
            onClick={() => {
              setEditing(true);
              setForm(row);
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
    <div className="space-y-5">
      <PageHeader title="Registry">
        <Input
          value={filter}
          onChange={(event) => setFilter(event.target.value)}
          placeholder="Filter concepts"
          aria-label="Filter concepts"
          className="w-48"
        />
        <Button onClick={() => downloadFile("/v1/ontology.ttl", "ontology.ttl").catch((p) => notify(errorText(p), true))}>
          Export Turtle
        </Button>
        {canEdit && (
          <Button
            variant="primary"
            onClick={() => {
              setEditing(false);
              setForm(EMPTY);
            }}
          >
            Add concept
          </Button>
        )}
      </PageHeader>
      <DataTable rows={rows} columns={columns} rowKey={(row) => row.id} empty="No concepts match" />

      <section>
        <h3 className="mb-2 text-sm font-semibold">Relations</h3>
        {canEdit && (
          <div className="mb-3 grid grid-cols-1 gap-3 md:grid-cols-4">
            <Field label="From">
              <Select value={relation.from} onChange={(event) => setRelation({ ...relation, from: event.target.value })}>
                <option value="">Select</option>
                {ids.map((id) => (
                  <option key={id}>{id}</option>
                ))}
              </Select>
            </Field>
            <Field label="Predicate">
              <Select value={relation.predicate} onChange={(event) => setRelation({ ...relation, predicate: event.target.value })}>
                {PREDICATES.map((item) => (
                  <option key={item}>{item}</option>
                ))}
              </Select>
            </Field>
            <Field label="To">
              <Select value={relation.to} onChange={(event) => setRelation({ ...relation, to: event.target.value })}>
                <option value="">Select</option>
                {ids.map((id) => (
                  <option key={id}>{id}</option>
                ))}
              </Select>
            </Field>
            <div className="flex items-end">
              <Button variant="primary" onClick={addRelation} disabled={!relation.from || !relation.to}>
                Add relation
              </Button>
            </div>
          </div>
        )}
        <DataTable
          rows={data.relations}
          rowKey={(row) => row.from + row.predicate + row.to}
          empty="No relations yet"
          columns={[
            { key: "from", label: "From", className: "font-mono" },
            { key: "predicate", label: "Predicate", render: (row) => <Badge tone="accent">{row.predicate}</Badge> },
            { key: "to", label: "To", className: "font-mono" },
            ...(canEdit
              ? [
                  {
                    key: "actions",
                    label: "",
                    render: (row: Relation) => (
                      <Button size="sm" onClick={() => setDropping(row)}>
                        Delete
                      </Button>
                    ),
                  },
                ]
              : []),
          ]}
        />
      </section>

      <Dialog open={form !== null} title={editing ? "Edit concept" : "Add concept"} onClose={() => setForm(null)}>
        {form && (
          <div className="space-y-3">
            <Field label="Id" hint="Letters, digits, dot, dash, underscore">
              <Input
                value={form.id}
                disabled={editing}
                onChange={(event) => setForm({ ...form, id: event.target.value })}
                className="font-mono"
              />
            </Field>
            <Field label="Label">
              <Input value={form.label} onChange={(event) => setForm({ ...form, label: event.target.value })} />
            </Field>
            {!editing && (
              <>
                <Field label="Kind">
                  <Select value={form.kind} onChange={(event) => setForm({ ...form, kind: event.target.value })}>
                    {CONCEPT_KINDS.map((item) => (
                      <option key={item}>{item}</option>
                    ))}
                  </Select>
                </Field>
                <Field label="Parent">
                  <Select value={form.parent ?? ""} onChange={(event) => setForm({ ...form, parent: event.target.value || null })}>
                    <option value="">None</option>
                    {ids.map((id) => (
                      <option key={id}>{id}</option>
                    ))}
                  </Select>
                </Field>
              </>
            )}
            <div className="flex justify-end gap-2 pt-2">
              <Button onClick={() => setForm(null)}>Cancel</Button>
              <Button variant="primary" onClick={saveConcept} disabled={!form.id || !form.label.trim()}>
                {editing ? "Save concept" : "Add concept"}
              </Button>
            </div>
          </div>
        )}
      </Dialog>

      <ConfirmDialog
        open={removing !== null}
        title={"Delete " + (removing?.id ?? "")}
        message="This removes the concept and its relations. It is refused when children or mappings use it."
        action="Delete concept"
        onConfirm={() => removing && removeConcept(removing)}
        onClose={() => setRemoving(null)}
      />
      <ConfirmDialog
        open={dropping !== null}
        title="Delete relation"
        message={dropping ? dropping.from + " " + dropping.predicate + " " + dropping.to : ""}
        action="Delete relation"
        onConfirm={() => dropping && dropRelation(dropping)}
        onClose={() => setDropping(null)}
      />
    </div>
  );
}
