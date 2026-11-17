use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use ontology_server::demo::fill_heavy;
use ontology_server::{build_router, Store};
use serde_json::Value;
use std::sync::{Arc, RwLock};
use tower::ServiceExt;

fn heavy_router() -> axum::Router {
    let mut store = Store::empty();
    fill_heavy(&mut store, 1_800_000_000_000);
    build_router(Arc::new(RwLock::new(store)))
}

async fn get(router: &axum::Router, uri: &str) -> (StatusCode, Value) {
    let request = Request::builder().method("GET").uri(uri).body(Body::empty()).unwrap();
    let response = router.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, value)
}

fn machine_score(health: &Value, id: &str) -> f64 {
    health["machines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == id)
        .unwrap_or_else(|| panic!("missing {}", id))["score"]
        .as_f64()
        .unwrap()
}

#[tokio::test]
async fn health_ranks_planted_faults_first() {
    let router = heavy_router();
    let (status, health) = get(&router, "/v1/analytics/health").await;
    assert_eq!(status, StatusCode::OK);
    let machines = health["machines"].as_array().unwrap();
    assert_eq!(machines.len(), 32);
    // five planted faults
    let planted = ["a2l1w1m1", "a2l2w2m2", "a3l2w1m2", "a1l2w2m1", "a4l1w1m2"];
    let worst: Vec<&str> = machines.iter().take(5).map(|item| item["id"].as_str().unwrap()).collect();
    for id in planted {
        assert!(worst.contains(&id), "{} not in worst five: {:?}", id, worst);
    }
    // calm machines stay healthy
    let calm_ok = machines
        .iter()
        .skip(5)
        .filter(|item| item["status"] == "ok")
        .count();
    assert!(calm_ok >= 26, "only {} calm machines ok", calm_ok);
    assert!(health["formula"].as_str().unwrap().contains("0.75"));
}

#[tokio::test]
async fn nearest_limit_is_worst_machine() {
    // current falls toward its minimum
    let router = heavy_router();
    let (_, health) = get(&router, "/v1/analytics/health").await;
    assert!(machine_score(&health, "a2l1w1m1") < 70.0);
    assert!(machine_score(&health, "a4l1w1m2") < 60.0);
    let first = &health["machines"][0];
    assert_eq!(first["id"], "a4l1w1m2");
    assert_eq!(first["worst_id"], "a4l1w1m2.current");
    assert_eq!(first["status"], "risk");
    let eta = first["eta_ms"].as_u64().expect("eta");
    // about 80 steps of 2 s
    assert!(eta > 100_000 && eta < 250_000, "eta {}", eta);
}

#[tokio::test]
async fn concepts_list_is_sorted_and_limited() {
    let router = heavy_router();
    let (status, body) = get(&router, "/v1/analytics/concepts?limit=10").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 160);
    let items = body["items"].as_array().unwrap();
    assert_eq!(items.len(), 10);
    let scores: Vec<f64> = items.iter().map(|item| item["score"].as_f64().unwrap()).collect();
    assert!(scores.windows(2).all(|pair| pair[0] <= pair[1]));
    assert_eq!(items[0]["id"], "a4l1w1m2.current");
    assert_eq!(items[0]["unit"], "A");
    let top: Vec<&str> = items.iter().take(5).map(|item| item["id"].as_str().unwrap()).collect();
    assert!(top.contains(&"a2l1w1m1.temp"), "{:?}", top);
}

#[tokio::test]
async fn series_has_forecast_and_spikes() {
    let router = heavy_router();
    let (status, body) = get(&router, "/v1/analytics/series?concept=a3l2w1m2.vibration&horizon=20").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["values"].as_array().unwrap().len(), 200);
    assert_eq!(body["forecast"]["forecast"].as_array().unwrap().len(), 20);
    assert_eq!(body["forecast_timestamps"].as_array().unwrap().len(), 20);
    let spikes = body["anomalies"].as_array().unwrap().len();
    assert!(spikes >= 4, "found {} spikes", spikes);
    assert_eq!(body["step_ms"], 2000);
}

#[tokio::test]
async fn shift_is_detected() {
    let router = heavy_router();
    let (_, body) = get(&router, "/v1/analytics/series?concept=a1l2w2m1.pressure").await;
    let index = body["shift_index"].as_u64().expect("shift");
    assert!(index >= 140 && index < 170, "shift at {}", index);
}

#[tokio::test]
async fn bad_requests_are_rejected() {
    let router = heavy_router();
    let (status, _) = get(&router, "/v1/analytics/series?concept=nope").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = get(&router, "/v1/analytics/series?concept=a1l1w1m1.temp&horizon=0").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = get(&router, "/v1/analytics/series?concept=a1l1w1m1.temp&horizon=500").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn small_demo_has_no_machine_report() {
    let router = build_router(ontology_server::new_store());
    let (status, health) = get(&router, "/v1/analytics/health").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(health["machines"].as_array().unwrap().len(), 0);
    assert_eq!(health["plant_score"], 0.0);
}
