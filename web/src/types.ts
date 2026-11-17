export type Concept = {
  id: string;
  kind: string;
  label: string;
  parent: string | null;
};

export type Relation = { from: string; predicate: string; to: string };

export type Ontology = {
  concepts: Concept[];
  relations: Relation[];
};

export type TagRule = {
  pattern: string;
  concept_id: string;
  quantity: string;
  unit_in: string;
  unit_out: string;
  scale?: number;
  offset?: number;
  min?: number | null;
  max?: number | null;
};

export type Suggestion = {
  kind: string;
  quantity: string;
  unit: string;
  score: number;
  reason: string;
};

export type Reading = {
  concept_id: string;
  tag: string;
  value: number;
  unit: string;
  timestamp_ms: number;
  quality: "good" | "out_of_range";
};

export type HistoryPoint = { timestamp_ms: number; value: number };

export type UnmappedTag = { tag: string; count: number; last_ms: number; source: string };

export type SourceStatus = {
  state: string;
  polls: number;
  readings: number;
  errors: number;
  last_ok_ms: number | null;
  last_error: string | null;
};

export type SimTag = { tag: string; mode: "wave" | "counter" | "flag" | "drift"; base: number; amplitude: number; period: number };

export type SourceSpec = {
  id: string;
  enabled: boolean;
  kind: "modbus" | "mqtt" | "sim";
  name: string;
  interval_ms: number;
  // modbus and mqtt
  address?: string;
  unit_id?: number;
  points?: { tag: string; start: number; count: number }[];
  client_id?: string;
  topics?: string[];
  username?: string | null;
  password?: string | null;
  // sim
  tags?: SimTag[];
};

export type SourceView = SourceSpec & { status: SourceStatus };

export const CONCEPT_KINDS = [
  "site",
  "area",
  "production_line",
  "workstation",
  "machine",
  "parameter",
  "counter",
  "alarm",
  "state",
  "material",
  "operation",
  "product",
];

export const PREDICATES = ["hasPart", "hasParameter", "produces", "consumes", "precedes", "locatedIn"];

export const QUANTITIES = ["temperature", "pressure", "speed", "count", "boolean", "generic"];

// kinds that carry readings
export const VALUE_KINDS = ["parameter", "counter", "alarm", "state"];

// analytics api
export type MachineHealth = {
  id: string;
  label: string;
  area: string;
  line: string;
  score: number;
  status: "ok" | "watch" | "risk";
  parameters: number;
  worst_id: string;
  worst_label: string;
  worst_score: number;
  eta_ms: number | null;
  recent_anomalies: number;
};

export type HealthReport = {
  plant_score: number;
  ok: number;
  watch: number;
  risk: number;
  formula: string;
  machines: MachineHealth[];
};

export type ParameterRow = {
  id: string;
  label: string;
  machine: string;
  unit: string;
  min: number | null;
  max: number | null;
  step_ms: number;
  eta_ms: number | null;
  points: number;
  mean: number;
  sigma: number;
  last: number;
  trend_per_step: number;
  trend_t: number;
  drifting: boolean;
  anomaly_count: number;
  recent_anomalies: number;
  shift_index: number | null;
  steps_to_limit: number | null;
  score: number;
};

export type SeriesView = {
  concept: string;
  label: string;
  unit: string;
  min: number | null;
  max: number | null;
  step_ms: number;
  timestamps: number[];
  values: number[];
  anomalies: number[];
  shift_index: number | null;
  forecast: { forecast: number[]; low: number[]; high: number[]; sigma: number; alpha: number; beta: number; trend: number } | null;
  forecast_timestamps: number[];
  report: ParameterRow | null;
};
