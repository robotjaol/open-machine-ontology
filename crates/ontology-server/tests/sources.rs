use ontology_acquire::SourceSpec;
use ontology_core::Concept;
use ontology_server::{new_store, Runner};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

// fake device, value is start address
async fn fake_device() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap().to_string();
    tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            tokio::spawn(async move {
                let mut request = [0u8; 12];
                while socket.read_exact(&mut request).await.is_ok() {
                    let start = u16::from_be_bytes([request[8], request[9]]);
                    let mut reply = vec![request[0], request[1], 0, 0, 0, 5, request[6], 3, 2];
                    reply.extend_from_slice(&start.to_be_bytes());
                    socket.write_all(&reply).await.unwrap();
                }
            });
        }
    });
    address
}

// fake broker, one value per client
async fn fake_broker() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap().to_string();
    tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            tokio::spawn(async move {
                let mut buffer = vec![0u8; 512];
                let _ = socket.read(&mut buffer).await;
                let _ = socket.write_all(&[0x20, 0x02, 0x00, 0x00]).await;
                let _ = socket.read(&mut buffer).await;
                let _ = socket.write_all(&[0x90, 0x03, 0x00, 0x01, 0x00]).await;
                let topic = b"plant/Filler1_Temp_PV";
                let value = b"212";
                let mut frame = vec![0x30, (2 + topic.len() + value.len()) as u8, 0, topic.len() as u8];
                frame.extend_from_slice(topic);
                frame.extend_from_slice(value);
                let _ = socket.write_all(&frame).await;
                tokio::time::sleep(Duration::from_secs(2)).await;
            });
        }
    });
    address
}

fn add_speed_rule(store: &ontology_server::SharedStore) {
    let mut data = store.write().unwrap();
    data.ontology
        .add_concept(Concept {
            id: "filler1.speed".to_string(),
            kind: ontology_core::ConceptKind::Parameter,
            label: "Speed".to_string(),
            parent: Some("filler1".to_string()),
        })
        .unwrap();
    data.rules.push(ontology_core::TagRule {
        pattern: "Filler1_Speed*".to_string(),
        concept_id: "filler1.speed".to_string(),
        quantity: ontology_core::Quantity::Speed,
        unit_in: "rpm".to_string(),
        unit_out: "rpm".to_string(),
        scale: 0.1,
        offset: 0.0,
        min: None,
        max: None,
    });
}

#[tokio::test]
async fn modbus_value_reaches_the_store() {
    let address = fake_device().await;
    let store = new_store();
    add_speed_rule(&store);
    let text = format!(
        r#"{{"id":"plc1","kind":"modbus","name":"plc1","address":"{}","interval_ms":100,
        "points":[{{"tag":"Filler1_Speed_PV","start":1500}}]}}"#,
        address
    );
    let spec: SourceSpec = serde_json::from_str(&text).unwrap();
    spec.validate().unwrap();
    let runner = Runner::new(store.clone());
    runner.start(&spec);

    tokio::time::sleep(Duration::from_millis(600)).await;
    let data = store.read().unwrap();
    let value = data.latest.get("filler1.speed").map(|reading| reading.value);
    let state = data.status.get("plc1").map(|status| status.state.clone());
    drop(data);
    runner.stop_all();
    // 1500 registers times 0.1
    assert_eq!(value, Some(150.0));
    assert_eq!(state.as_deref(), Some("running"));
}

#[tokio::test]
async fn mqtt_value_is_converted_and_stored() {
    let address = fake_broker().await;
    let store = new_store();
    {
        let mut data = store.write().unwrap();
        ontology_server::demo::fill(&mut data);
        data.sources.clear();
        data.rules.clear();
        data.rules.push(ontology_core::TagRule {
            pattern: "plant/Filler1_Temp*".to_string(),
            concept_id: "filler1.temp".to_string(),
            quantity: ontology_core::Quantity::Temperature,
            unit_in: "F".to_string(),
            unit_out: "C".to_string(),
            scale: 1.0,
            offset: 0.0,
            min: None,
            max: None,
        });
    }
    let text = format!(
        r#"{{"id":"mq","kind":"mqtt","name":"broker","address":"{}","topics":["plant/#"],"interval_ms":300}}"#,
        address
    );
    let spec: SourceSpec = serde_json::from_str(&text).unwrap();
    spec.validate().unwrap();
    let runner = Runner::new(store.clone());
    runner.start(&spec);

    tokio::time::sleep(Duration::from_millis(1200)).await;
    let value = store.read().unwrap().latest.get("filler1.temp").map(|reading| reading.value);
    runner.stop_all();
    let celsius = value.expect("no reading stored");
    assert!((celsius - 100.0).abs() < 1e-9);
}

#[tokio::test]
async fn dead_source_shows_error_state() {
    let store = new_store();
    let text = r#"{"id":"dead","kind":"modbus","name":"dead","address":"127.0.0.1:1","interval_ms":100,
        "points":[{"tag":"X","start":0}]}"#;
    let spec: SourceSpec = serde_json::from_str(text).unwrap();
    let runner = Runner::new(store.clone());
    runner.start(&spec);
    tokio::time::sleep(Duration::from_millis(500)).await;
    let data = store.read().unwrap();
    let status = data.status.get("dead").unwrap();
    assert_eq!(status.state, "error");
    assert!(status.last_error.is_some());
    assert!(status.errors >= 1);
    drop(data);
    runner.stop_all();
}

#[tokio::test]
async fn disabled_source_does_not_run() {
    let store = new_store();
    let text = r#"{"id":"off","enabled":false,"kind":"sim","name":"off","interval_ms":100,
        "tags":[{"tag":"A","mode":"counter","period":1}]}"#;
    let spec: SourceSpec = serde_json::from_str(text).unwrap();
    let runner = Runner::new(store.clone());
    runner.start(&spec);
    tokio::time::sleep(Duration::from_millis(300)).await;
    let data = store.read().unwrap();
    assert_eq!(data.status.get("off").unwrap().state, "disabled");
    assert_eq!(data.status.get("off").unwrap().polls, 0);
}
