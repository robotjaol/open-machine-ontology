use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use ontology_server::{build_router, new_store};
use serde_json::{json, Value};
use tower::ServiceExt;

async fn send(router: &axum::Router, method: &str, uri: &str, body: Value) -> (StatusCode, String) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = router.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

fn temp_rule() -> Value {
    json!({
        "pattern": "Filler1_Temp*",
        "concept_id": "filler1.temp",
        "quantity": "temperature",
        "unit_in": "F",
        "unit_out": "C",
        "min": 0.0,
        "max": 100.0
    })
}

#[tokio::test]
async fn health_is_ok() {
    let router = build_router(new_store());
    let (status, body) = send(&router, "GET", "/healthz", json!(null)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "ok");
}

#[tokio::test]
async fn mapping_needs_known_concept() {
    let router = build_router(new_store());
    let mut rule = temp_rule();
    rule["concept_id"] = json!("missing");
    let (status, _) = send(&router, "POST", "/v1/mappings", rule).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn ingest_maps_and_normalizes() {
    let router = build_router(new_store());
    let (status, _) = send(&router, "POST", "/v1/mappings", temp_rule()).await;
    assert_eq!(status, StatusCode::CREATED);

    let readings = json!([
        { "source": "plc1", "tag": "Filler1_Temp_PV", "value": { "type": "float", "value": 212.0 }, "timestamp_ms": 5 },
        { "source": "plc1", "tag": "Other_Tag", "value": { "type": "int", "value": 1 }, "timestamp_ms": 5 }
    ]);
    let (status, body) = send(&router, "POST", "/v1/readings", readings).await;
    assert_eq!(status, StatusCode::OK);
    let result: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(result["accepted"], 1);
    assert_eq!(result["unmapped"][0], "Other_Tag");

    let (_, latest) = send(&router, "GET", "/v1/readings/latest", json!(null)).await;
    let items: Value = serde_json::from_str(&latest).unwrap();
    let value = items[0]["value"].as_f64().unwrap();
    assert!((value - 100.0).abs() < 1e-9);
}

#[tokio::test]
async fn turtle_export_works() {
    let router = build_router(new_store());
    let (status, body) = send(&router, "GET", "/v1/ontology.ttl", json!(null)).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("forta:filler1 a forta:Machine"));
}

#[tokio::test]
async fn suggest_returns_hint() {
    let router = build_router(new_store());
    let (_, body) = send(&router, "POST", "/v1/mappings/suggest", json!({ "tag": "F1_Temp" })).await;
    let items: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(items[0]["quantity"], "temperature");
}

fn parse(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

#[tokio::test]
async fn concept_rename_and_delete_rules() {
    let router = build_router(new_store());
    let (status, _) = send(&router, "PATCH", "/v1/concepts/filler1", json!({ "label": "Filler A" })).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, body) = send(&router, "GET", "/v1/ontology", json!(null)).await;
    assert!(body.contains("Filler A"));

    // has children
    let (status, _) = send(&router, "DELETE", "/v1/concepts/filler1", json!(null)).await;
    assert_eq!(status, StatusCode::CONFLICT);

    // used by mapping
    send(&router, "POST", "/v1/mappings", temp_rule()).await;
    let (status, _) = send(&router, "DELETE", "/v1/concepts/filler1.temp", json!(null)).await;
    assert_eq!(status, StatusCode::CONFLICT);

    // free leaf goes
    let (status, _) = send(&router, "DELETE", "/v1/concepts/filler1.pressure", json!(null)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = send(&router, "DELETE", "/v1/concepts/filler1.pressure", json!(null)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn concept_input_is_checked() {
    let router = build_router(new_store());
    let bad_id = json!({ "id": "bad id!", "kind": "machine", "label": "X", "parent": null });
    let (status, _) = send(&router, "POST", "/v1/concepts", bad_id).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let no_label = json!({ "id": "m2", "kind": "machine", "label": " ", "parent": null });
    let (status, _) = send(&router, "POST", "/v1/concepts", no_label).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn relation_can_be_added_and_removed() {
    let router = build_router(new_store());
    let relation = json!({ "from": "filler1", "predicate": "precedes", "to": "filler1.temp" });
    let (status, _) = send(&router, "POST", "/v1/relations", relation.clone()).await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, _) = send(&router, "DELETE", "/v1/relations", relation.clone()).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = send(&router, "DELETE", "/v1/relations", relation).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn mapping_update_and_delete() {
    let router = build_router(new_store());
    send(&router, "POST", "/v1/mappings", temp_rule()).await;
    let (status, _) = send(&router, "POST", "/v1/mappings", temp_rule()).await;
    assert_eq!(status, StatusCode::CONFLICT);

    let mut changed = temp_rule();
    changed["max"] = json!(120.0);
    let (status, _) = send(&router, "PUT", "/v1/mappings?pattern=Filler1_Temp*", changed).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, body) = send(&router, "GET", "/v1/mappings", json!(null)).await;
    assert_eq!(parse(&body)[0]["max"], 120.0);

    let mut backwards = temp_rule();
    backwards["min"] = json!(50.0);
    backwards["max"] = json!(10.0);
    let (status, _) = send(&router, "PUT", "/v1/mappings?pattern=Filler1_Temp*", backwards).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, _) = send(&router, "DELETE", "/v1/mappings?pattern=Filler1_Temp*", json!(null)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = send(&router, "DELETE", "/v1/mappings?pattern=Filler1_Temp*", json!(null)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

fn raw(tag: &str, value: f64, at: u64) -> Value {
    json!({ "source": "plc1", "tag": tag, "value": { "type": "float", "value": value }, "timestamp_ms": at })
}

#[tokio::test]
async fn unmapped_tags_are_counted_then_cleared_by_mapping() {
    let router = build_router(new_store());
    let batch = json!([raw("Filler1_Temp_PV", 100.0, 1), raw("Filler1_Temp_PV", 101.0, 2)]);
    send(&router, "POST", "/v1/readings", batch).await;
    let (_, body) = send(&router, "GET", "/v1/tags/unmapped", json!(null)).await;
    let items = parse(&body);
    assert_eq!(items[0]["tag"], "Filler1_Temp_PV");
    assert_eq!(items[0]["count"], 2);

    send(&router, "POST", "/v1/mappings", temp_rule()).await;
    send(&router, "POST", "/v1/readings", json!([raw("Filler1_Temp_PV", 100.0, 3)])).await;
    let (_, body) = send(&router, "GET", "/v1/tags/unmapped", json!(null)).await;
    assert_eq!(parse(&body).as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn history_keeps_points_in_order() {
    let router = build_router(new_store());
    send(&router, "POST", "/v1/mappings", temp_rule()).await;
    let batch = json!([raw("Filler1_Temp_PV", 50.0, 1), raw("Filler1_Temp_PV", 59.0, 2)]);
    send(&router, "POST", "/v1/readings", batch).await;
    let (status, body) = send(&router, "GET", "/v1/readings/history?concept=filler1.temp", json!(null)).await;
    assert_eq!(status, StatusCode::OK);
    let points = parse(&body);
    assert_eq!(points.as_array().unwrap().len(), 2);
    assert_eq!(points[0]["timestamp_ms"], 1);
    let (_, empty) = send(&router, "GET", "/v1/readings/history?concept=none", json!(null)).await;
    assert_eq!(parse(&empty).as_array().unwrap().len(), 0);
}

fn sim_source(id: &str) -> Value {
    json!({
        "id": id, "kind": "sim", "name": "simulator", "interval_ms": 100,
        "tags": [{ "tag": "Filler1_Temp_PV", "mode": "wave", "base": 150.0, "amplitude": 5.0, "period": 20 }]
    })
}

#[tokio::test]
async fn source_crud_and_validation() {
    let router = build_router(new_store());
    let (status, _) = send(&router, "POST", "/v1/sources", sim_source("sim1")).await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, _) = send(&router, "POST", "/v1/sources", sim_source("sim1")).await;
    assert_eq!(status, StatusCode::CONFLICT);

    let mut invalid = sim_source("sim2");
    invalid["interval_ms"] = json!(5);
    let (status, _) = send(&router, "POST", "/v1/sources", invalid).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let mut update = sim_source("sim1");
    update["name"] = json!("renamed");
    let (status, _) = send(&router, "PUT", "/v1/sources/sim1", update).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = send(&router, "PUT", "/v1/sources/other", sim_source("sim1")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = send(&router, "PUT", "/v1/sources/ghost", sim_source("ghost")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (_, body) = send(&router, "GET", "/v1/sources", json!(null)).await;
    let items = parse(&body);
    assert_eq!(items[0]["name"], "renamed");
    assert!(items[0]["status"]["state"].is_string());

    let (status, _) = send(&router, "DELETE", "/v1/sources/sim1", json!(null)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = send(&router, "DELETE", "/v1/sources/sim1", json!(null)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn mqtt_password_is_masked_and_kept() {
    let store = new_store();
    let router = build_router(store.clone());
    let source = json!({
        "id": "broker", "kind": "mqtt", "name": "broker", "address": "127.0.0.1:1",
        "topics": ["plant/#"], "interval_ms": 1000, "username": "u", "password": "secret-pass"
    });
    send(&router, "POST", "/v1/sources", source.clone()).await;
    let (_, body) = send(&router, "GET", "/v1/sources", json!(null)).await;
    assert!(!body.contains("secret-pass"));
    assert!(body.contains("********"));

    // save with masked value
    let mut masked = source;
    masked["password"] = json!("********");
    masked["name"] = json!("broker2");
    let (status, _) = send(&router, "PUT", "/v1/sources/broker", masked).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let data = store.read().unwrap();
    match &data.sources[0].kind {
        ontology_acquire::SourceKind::Mqtt(config) => {
            assert_eq!(config.password.as_deref(), Some("secret-pass"));
        }
        _ => panic!("wrong kind"),
    }
}

#[tokio::test]
async fn simulator_feeds_readings_end_to_end() {
    let router = build_router(new_store());
    send(&router, "POST", "/v1/mappings", temp_rule()).await;
    send(&router, "POST", "/v1/sources", sim_source("sim1")).await;
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    let (_, body) = send(&router, "GET", "/v1/readings/latest", json!(null)).await;
    let items = parse(&body);
    assert_eq!(items[0]["concept_id"], "filler1.temp");
    let (_, body) = send(&router, "GET", "/v1/sources", json!(null)).await;
    let status = &parse(&body)[0]["status"];
    assert_eq!(status["state"], "running");
    assert!(status["readings"].as_u64().unwrap() >= 1);
    send(&router, "DELETE", "/v1/sources/sim1", json!(null)).await;
}
