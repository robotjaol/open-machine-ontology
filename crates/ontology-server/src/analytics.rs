// analytics endpoints
use crate::store::Store;
use crate::{bad, missing, ApiError, AppState};
use axum::extract::{Query, State};
use axum::Json;
use ontology_core::analytics::{detect_shift, holt_forecast, median, report, robust_anomalies, SeriesReport};
use ontology_core::ConceptKind;
use serde::{Deserialize, Serialize};

// points needed for a report
const MIN_POINTS: usize = 20;
// look ahead, 15 minutes
const WATCH_MS: u64 = 900_000;

fn values_of(store: &Store, id: &str) -> (Vec<u64>, Vec<f64>) {
    match store.history.get(id) {
        Some(points) => (
            points.iter().map(|point| point.timestamp_ms).collect(),
            points.iter().map(|point| point.value).collect(),
        ),
        None => (Vec::new(), Vec::new()),
    }
}

// typical gap between points
fn step_of(times: &[u64]) -> u64 {
    if times.len() < 2 {
        return 1000;
    }
    let start = times.len().saturating_sub(60);
    let gaps: Vec<f64> = times[start..]
        .windows(2)
        .map(|pair| pair[1].saturating_sub(pair[0]) as f64)
        .collect();
    (median(&gaps) as u64).max(1)
}

fn limits_of(store: &Store, id: &str) -> (Option<f64>, Option<f64>) {
    match store.rules.iter().find(|rule| rule.concept_id == id) {
        Some(rule) => (rule.min, rule.max),
        None => (None, None),
    }
}

fn unit_of(store: &Store, id: &str) -> String {
    store.latest.get(id).map(|item| item.unit.clone()).unwrap_or_default()
}

#[derive(Serialize)]
pub struct ConceptRow {
    id: String,
    label: String,
    machine: String,
    unit: String,
    min: Option<f64>,
    max: Option<f64>,
    step_ms: u64,
    eta_ms: Option<u64>,
    #[serde(flatten)]
    report: SeriesReport,
}

#[derive(Deserialize)]
pub struct ListQuery {
    limit: Option<usize>,
}

fn rows_of(store: &Store) -> Vec<ConceptRow> {
    let mut rows = Vec::new();
    for concept in &store.ontology.concepts {
        if concept.kind != ConceptKind::Parameter {
            continue;
        }
        let (times, values) = values_of(store, &concept.id);
        if values.len() < MIN_POINTS {
            continue;
        }
        let (min, max) = limits_of(store, &concept.id);
        let step_ms = step_of(&times);
        let watch_steps = (WATCH_MS / step_ms).max(30) as f64;
        let Some(item) = report(&values, min, max, watch_steps) else {
            continue;
        };
        let eta_ms = item.steps_to_limit.map(|steps| (steps * step_ms as f64) as u64);
        rows.push(ConceptRow {
            id: concept.id.clone(),
            label: concept.label.clone(),
            machine: concept.parent.clone().unwrap_or_default(),
            unit: unit_of(store, &concept.id),
            min,
            max,
            step_ms,
            eta_ms,
            report: item,
        });
    }
    rows.sort_by(|left, right| {
        left.report
            .score
            .partial_cmp(&right.report.score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    rows
}

// worst parameters first
pub async fn concepts(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Json<serde_json::Value> {
    let store = state.store.read().unwrap();
    let rows = rows_of(&store);
    let total = rows.len();
    let limit = query.limit.unwrap_or(50).min(500);
    let shown: Vec<ConceptRow> = rows.into_iter().take(limit).collect();
    Json(serde_json::json!({ "total": total, "items": shown }))
}

#[derive(Serialize)]
struct MachineRow {
    id: String,
    label: String,
    area: String,
    line: String,
    score: f64,
    status: &'static str,
    parameters: usize,
    worst_id: String,
    worst_label: String,
    worst_score: f64,
    eta_ms: Option<u64>,
    recent_anomalies: usize,
}

fn status_of(score: f64) -> &'static str {
    if score >= 80.0 {
        "ok"
    } else if score >= 60.0 {
        "watch"
    } else {
        "risk"
    }
}

// score per machine
pub async fn health(State(state): State<AppState>) -> Json<serde_json::Value> {
    let store = state.store.read().unwrap();
    let rows = rows_of(&store);
    let mut machines = Vec::new();
    for concept in &store.ontology.concepts {
        if concept.kind != ConceptKind::Machine {
            continue;
        }
        let mine: Vec<&ConceptRow> = rows.iter().filter(|row| row.machine == concept.id).collect();
        if mine.is_empty() {
            continue;
        }
        let scores: Vec<f64> = mine.iter().map(|row| row.report.score).collect();
        let lowest = scores.iter().cloned().fold(f64::MAX, f64::min);
        let average = scores.iter().sum::<f64>() / scores.len() as f64;
        // worst part drives it
        let score = 0.75 * lowest + 0.25 * average;
        let worst = mine
            .iter()
            .min_by(|left, right| left.report.score.partial_cmp(&right.report.score).unwrap())
            .unwrap();
        let eta_ms = mine.iter().filter_map(|row| row.eta_ms).min();
        let path = store.ontology.path(&concept.id);
        let name_at = |position: usize| -> String {
            path.get(position)
                .and_then(|id| store.ontology.get(id))
                .map(|item| item.label.clone())
                .unwrap_or_default()
        };
        machines.push(MachineRow {
            id: concept.id.clone(),
            label: concept.label.clone(),
            area: name_at(1),
            line: name_at(2),
            score,
            status: status_of(score),
            parameters: mine.len(),
            worst_id: worst.id.clone(),
            worst_label: worst.label.clone(),
            worst_score: worst.report.score,
            eta_ms,
            recent_anomalies: mine.iter().map(|row| row.report.recent_anomalies).sum(),
        });
    }
    machines.sort_by(|left, right| left.score.partial_cmp(&right.score).unwrap());
    let count = |name: &str| machines.iter().filter(|row| row.status == name).count();
    let plant = if machines.is_empty() {
        0.0
    } else {
        machines.iter().map(|row| row.score).sum::<f64>() / machines.len() as f64
    };
    Json(serde_json::json!({
        "plant_score": plant,
        "ok": count("ok"),
        "watch": count("watch"),
        "risk": count("risk"),
        "formula": "machine = 0.75 * lowest parameter + 0.25 * mean parameter; parameter = 100 - spikes in last 40 points (10 each, max 50) - level shift in last 60 points 25 - significant drift 25 - limit ETA inside 15 minutes (up to 40)",
        "machines": machines,
    }))
}

#[derive(Deserialize)]
pub struct SeriesQuery {
    concept: String,
    horizon: Option<usize>,
}

// one series with forecast
pub async fn series(
    State(state): State<AppState>,
    Query(query): Query<SeriesQuery>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let store = state.store.read().unwrap();
    let concept = store
        .ontology
        .get(&query.concept)
        .ok_or_else(|| missing("unknown concept"))?;
    let horizon = query.horizon.unwrap_or(30);
    if horizon == 0 || horizon > 200 {
        return Err(bad("horizon must be 1 to 200"));
    }
    let (times, values) = values_of(&store, &concept.id);
    let (min, max) = limits_of(&store, &concept.id);
    let step_ms = step_of(&times);
    let last_time = times.last().copied().unwrap_or(0);
    let anomalies = robust_anomalies(&values, 4.0);
    let shift = detect_shift(&values, 6.0);
    let fit = holt_forecast(&values, horizon);
    let future: Vec<u64> = (1..=horizon as u64).map(|step| last_time + step * step_ms).collect();
    let watch_steps = (WATCH_MS / step_ms).max(30) as f64;
    let summary = report(&values, min, max, watch_steps);
    Ok(Json(serde_json::json!({
        "concept": concept.id,
        "label": concept.label,
        "unit": unit_of(&store, &concept.id),
        "min": min,
        "max": max,
        "step_ms": step_ms,
        "timestamps": times,
        "values": values,
        "anomalies": anomalies,
        "shift_index": shift,
        "forecast": fit,
        "forecast_timestamps": future,
        "report": summary,
    })))
}
