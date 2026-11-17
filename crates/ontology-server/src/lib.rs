use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Extension, Json, Router};
use ontology_acquire::{SourceKind, SourceSpec};
use ontology_core::suggest::{suggest, Suggestion};
use ontology_core::{
    glob_match, normalize, Concept, NormalizedReading, Ontology, RawReading, Relation, TagRule,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub mod analytics;
pub mod auth;
pub mod demo;
pub mod sources;
pub mod store;

pub use auth::{Auth, Role};
pub use sources::Runner;
pub use demo::DemoMode;
pub use store::{new_store, store_from_file, store_from_file_mode, HistoryPoint, SharedStore, SourceStatus, Store, UnmappedTag};

pub struct ApiError(StatusCode, String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = serde_json::json!({ "error": self.1 });
        (self.0, Json(body)).into_response()
    }
}

fn bad(text: impl ToString) -> ApiError {
    ApiError(StatusCode::BAD_REQUEST, text.to_string())
}

fn missing(text: impl ToString) -> ApiError {
    ApiError(StatusCode::NOT_FOUND, text.to_string())
}

fn conflict(text: impl ToString) -> ApiError {
    ApiError(StatusCode::CONFLICT, text.to_string())
}

#[derive(Clone)]
pub struct AppState {
    pub store: SharedStore,
    pub runner: Arc<Runner>,
}

// open access, for tests
pub fn build_router(store: SharedStore) -> Router {
    let runner = Runner::new(store.clone());
    build_app(store, runner, Auth::open())
}

pub fn build_app(store: SharedStore, runner: Arc<Runner>, auth: Auth) -> Router {
    let api = Router::new()
        .route("/v1/me", get(whoami))
        .route("/v1/ontology", get(get_ontology))
        .route("/v1/ontology.ttl", get(get_turtle))
        .route("/v1/concepts", post(add_concept))
        .route("/v1/concepts/{id}", axum::routing::patch(patch_concept).delete(delete_concept))
        .route("/v1/relations", post(add_relation).delete(delete_relation))
        .route(
            "/v1/mappings",
            get(list_mappings).post(add_mapping).put(replace_mapping).delete(delete_mapping),
        )
        .route("/v1/mappings/suggest", post(suggest_mapping))
        .route("/v1/readings", post(ingest_readings))
        .route("/v1/readings/latest", get(latest_readings))
        .route("/v1/readings/history", get(reading_history))
        .route("/v1/analytics/concepts", get(analytics::concepts))
        .route("/v1/analytics/health", get(analytics::health))
        .route("/v1/analytics/series", get(analytics::series))
        .route("/v1/tags/unmapped", get(list_unmapped).delete(clear_unmapped))
        .route("/v1/sources", get(list_sources).post(add_source))
        .route("/v1/sources/{id}", put(replace_source).delete(delete_source))
        .layer(middleware::from_fn_with_state(auth, auth::guard));
    Router::new()
        .route("/healthz", get(health))
        .merge(api)
        .with_state(AppState { store, runner })
}

async fn health() -> &'static str {
    "ok"
}

async fn whoami(Extension(role): Extension<Role>) -> Json<serde_json::Value> {
    let name = match role {
        Role::Writer => "writer",
        Role::Reader => "reader",
        Role::Open => "open",
    };
    Json(serde_json::json!({ "role": name }))
}

async fn get_ontology(State(state): State<AppState>) -> Json<Ontology> {
    let data = state.store.read().unwrap();
    Json(data.ontology.clone())
}

async fn get_turtle(State(state): State<AppState>) -> impl IntoResponse {
    let data = state.store.read().unwrap();
    ([(header::CONTENT_TYPE, "text/turtle")], data.ontology.to_turtle())
}

fn check_id(id: &str) -> Result<(), ApiError> {
    let ok = !id.is_empty()
        && id.len() <= 80
        && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_');
    if ok {
        Ok(())
    } else {
        Err(bad("id may use letters, digits, dot, dash and underscore"))
    }
}

async fn add_concept(
    State(state): State<AppState>,
    Json(concept): Json<Concept>,
) -> Result<StatusCode, ApiError> {
    check_id(&concept.id)?;
    if concept.label.trim().is_empty() {
        return Err(bad("label is required"));
    }
    let mut data = state.store.write().unwrap();
    data.ontology.add_concept(concept).map_err(bad)?;
    data.save();
    Ok(StatusCode::CREATED)
}

#[derive(Deserialize)]
struct ConceptPatch {
    label: String,
}

async fn patch_concept(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(patch): Json<ConceptPatch>,
) -> Result<StatusCode, ApiError> {
    if patch.label.trim().is_empty() {
        return Err(bad("label is required"));
    }
    let mut data = state.store.write().unwrap();
    data.ontology
        .rename_concept(&id, patch.label.trim())
        .map_err(missing)?;
    data.save();
    Ok(StatusCode::NO_CONTENT)
}

async fn delete_concept(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let mut data = state.store.write().unwrap();
    if data.ontology.get(&id).is_none() {
        return Err(missing(format!("concept not found: {}", id)));
    }
    if data.rules.iter().any(|rule| rule.concept_id == id) {
        return Err(conflict("concept is used by a mapping"));
    }
    data.ontology.remove_concept(&id).map_err(conflict)?;
    data.latest.remove(&id);
    data.history.remove(&id);
    data.save();
    Ok(StatusCode::NO_CONTENT)
}

async fn add_relation(
    State(state): State<AppState>,
    Json(relation): Json<Relation>,
) -> Result<StatusCode, ApiError> {
    let mut data = state.store.write().unwrap();
    data.ontology.add_relation(relation).map_err(bad)?;
    data.save();
    Ok(StatusCode::CREATED)
}

async fn delete_relation(
    State(state): State<AppState>,
    Json(relation): Json<Relation>,
) -> Result<StatusCode, ApiError> {
    let mut data = state.store.write().unwrap();
    data.ontology.remove_relation(&relation).map_err(missing)?;
    data.save();
    Ok(StatusCode::NO_CONTENT)
}

async fn list_mappings(State(state): State<AppState>) -> Json<Vec<TagRule>> {
    let data = state.store.read().unwrap();
    Json(data.rules.clone())
}

fn check_rule(data: &Store, rule: &TagRule) -> Result<(), ApiError> {
    if rule.pattern.trim().is_empty() {
        return Err(bad("pattern is required"));
    }
    if data.ontology.get(&rule.concept_id).is_none() {
        return Err(bad(format!("concept not found: {}", rule.concept_id)));
    }
    if let (Some(min), Some(max)) = (rule.min, rule.max) {
        if min > max {
            return Err(bad("min must not be above max"));
        }
    }
    Ok(())
}

async fn add_mapping(
    State(state): State<AppState>,
    Json(rule): Json<TagRule>,
) -> Result<StatusCode, ApiError> {
    let mut data = state.store.write().unwrap();
    check_rule(&data, &rule)?;
    if data.rules.iter().any(|item| item.pattern == rule.pattern) {
        return Err(conflict("a mapping with this pattern exists"));
    }
    data.rules.push(rule);
    data.save();
    Ok(StatusCode::CREATED)
}

#[derive(Deserialize)]
struct PatternQuery {
    pattern: String,
}

async fn replace_mapping(
    State(state): State<AppState>,
    Query(query): Query<PatternQuery>,
    Json(rule): Json<TagRule>,
) -> Result<StatusCode, ApiError> {
    let mut data = state.store.write().unwrap();
    check_rule(&data, &rule)?;
    let Some(index) = data.rules.iter().position(|item| item.pattern == query.pattern) else {
        return Err(missing("mapping not found"));
    };
    if rule.pattern != query.pattern && data.rules.iter().any(|item| item.pattern == rule.pattern) {
        return Err(conflict("a mapping with this pattern exists"));
    }
    data.rules[index] = rule;
    data.save();
    Ok(StatusCode::NO_CONTENT)
}

async fn delete_mapping(
    State(state): State<AppState>,
    Query(query): Query<PatternQuery>,
) -> Result<StatusCode, ApiError> {
    let mut data = state.store.write().unwrap();
    let before = data.rules.len();
    data.rules.retain(|item| item.pattern != query.pattern);
    if data.rules.len() == before {
        return Err(missing("mapping not found"));
    }
    data.save();
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct SuggestRequest {
    tag: String,
}

async fn suggest_mapping(Json(request): Json<SuggestRequest>) -> Json<Vec<Suggestion>> {
    Json(suggest(&request.tag))
}

#[derive(Serialize)]
pub struct IngestResult {
    pub accepted: usize,
    pub unmapped: Vec<String>,
    pub errors: Vec<String>,
}

// exact rule wins first
fn find_rule<'a>(rules: &'a [TagRule], tag: &str) -> Option<&'a TagRule> {
    for rule in rules {
        if rule.pattern == tag {
            return Some(rule);
        }
    }
    rules.iter().find(|rule| glob_match(&rule.pattern, tag))
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|value| value.as_millis() as u64)
        .unwrap_or(0)
}

// shared by api and sources
pub fn ingest(store: &SharedStore, readings: Vec<RawReading>) -> IngestResult {
    ingest_from(store, "api", readings)
}

pub fn ingest_from(store: &SharedStore, origin: &str, readings: Vec<RawReading>) -> IngestResult {
    let mut data = store.write().unwrap();
    let mut result = IngestResult {
        accepted: 0,
        unmapped: Vec::new(),
        errors: Vec::new(),
    };
    for raw in readings {
        let rule = find_rule(&data.rules, &raw.tag).cloned();
        match rule {
            None => {
                let entry = data.unmapped.entry(raw.tag.clone()).or_insert(UnmappedTag {
                    tag: raw.tag.clone(),
                    count: 0,
                    last_ms: 0,
                    source: origin.to_string(),
                });
                entry.count += 1;
                entry.last_ms = now_ms();
                entry.source = origin.to_string();
                result.unmapped.push(raw.tag);
            }
            Some(rule) => match normalize(&raw, &rule) {
                Ok(reading) => {
                    data.unmapped.remove(&raw.tag);
                    data.remember(reading);
                    result.accepted += 1;
                }
                Err(error) => result.errors.push(format!("{}: {}", raw.tag, error)),
            },
        }
    }
    result
}

async fn ingest_readings(
    State(state): State<AppState>,
    Json(readings): Json<Vec<RawReading>>,
) -> Result<Json<IngestResult>, ApiError> {
    if readings.len() > 5000 {
        return Err(bad("at most 5000 readings per call"));
    }
    Ok(Json(ingest(&state.store, readings)))
}

async fn latest_readings(State(state): State<AppState>) -> Json<Vec<NormalizedReading>> {
    let data = state.store.read().unwrap();
    let mut items: Vec<NormalizedReading> = data.latest.values().cloned().collect();
    items.sort_by(|left, right| left.concept_id.cmp(&right.concept_id));
    Json(items)
}

#[derive(Deserialize)]
struct HistoryQuery {
    concept: String,
}

async fn reading_history(
    State(state): State<AppState>,
    Query(query): Query<HistoryQuery>,
) -> Json<Vec<HistoryPoint>> {
    let data = state.store.read().unwrap();
    let points = data
        .history
        .get(&query.concept)
        .map(|items| items.iter().cloned().collect())
        .unwrap_or_default();
    Json(points)
}

async fn list_unmapped(State(state): State<AppState>) -> Json<Vec<UnmappedTag>> {
    let data = state.store.read().unwrap();
    let mut items: Vec<UnmappedTag> = data.unmapped.values().cloned().collect();
    items.sort_by(|left, right| right.count.cmp(&left.count).then(left.tag.cmp(&right.tag)));
    Json(items)
}

async fn clear_unmapped(State(state): State<AppState>) -> StatusCode {
    state.store.write().unwrap().unmapped.clear();
    StatusCode::NO_CONTENT
}

#[derive(Serialize)]
struct SourceView {
    #[serde(flatten)]
    spec: SourceSpec,
    status: SourceStatus,
}

async fn list_sources(State(state): State<AppState>) -> Json<Vec<SourceView>> {
    let data = state.store.read().unwrap();
    let items = data
        .sources
        .iter()
        .map(|spec| SourceView {
            spec: spec.redacted(),
            status: data.status.get(&spec.id).cloned().unwrap_or_default(),
        })
        .collect();
    Json(items)
}

async fn add_source(
    State(state): State<AppState>,
    Json(spec): Json<SourceSpec>,
) -> Result<StatusCode, ApiError> {
    spec.validate().map_err(bad)?;
    {
        let mut data = state.store.write().unwrap();
        if data.sources.iter().any(|item| item.id == spec.id) {
            return Err(conflict("source id exists"));
        }
        data.sources.push(spec.clone());
        data.save();
    }
    state.runner.start(&spec);
    Ok(StatusCode::CREATED)
}

// keep stored secret when masked
fn keep_secret(mut spec: SourceSpec, old: &SourceSpec) -> SourceSpec {
    if let (SourceKind::Mqtt(next), SourceKind::Mqtt(previous)) = (&mut spec.kind, &old.kind) {
        if next.password.as_deref() == Some("********") {
            next.password = previous.password.clone();
        }
    }
    spec
}

async fn replace_source(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(spec): Json<SourceSpec>,
) -> Result<StatusCode, ApiError> {
    if spec.id != id {
        return Err(bad("id in body must match the path"));
    }
    let spec = {
        let mut data = state.store.write().unwrap();
        let Some(index) = data.sources.iter().position(|item| item.id == id) else {
            return Err(missing("source not found"));
        };
        let spec = keep_secret(spec, &data.sources[index]);
        spec.validate().map_err(bad)?;
        data.sources[index] = spec.clone();
        data.save();
        spec
    };
    state.runner.start(&spec);
    Ok(StatusCode::NO_CONTENT)
}

async fn delete_source(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    {
        let mut data = state.store.write().unwrap();
        let before = data.sources.len();
        data.sources.retain(|item| item.id != id);
        if data.sources.len() == before {
            return Err(missing("source not found"));
        }
        data.save();
    }
    state.runner.remove(&id);
    Ok(StatusCode::NO_CONTENT)
}
