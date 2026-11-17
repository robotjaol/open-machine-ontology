use crate::store::{SharedStore, SourceStatus};
use crate::ingest_from;
use ontology_acquire::{Source, SourceSpec};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::task::JoinHandle;

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|value| value.as_millis() as u64)
        .unwrap_or(0)
}

fn set_status(store: &SharedStore, id: &str, change: impl FnOnce(&mut SourceStatus)) {
    let mut data = store.write().unwrap();
    let status = data.status.entry(id.to_string()).or_default();
    change(status);
}

// starts and stops source loops
pub struct Runner {
    store: SharedStore,
    tasks: Mutex<HashMap<String, JoinHandle<()>>>,
}

impl Runner {
    pub fn new(store: SharedStore) -> Arc<Runner> {
        Arc::new(Runner {
            store,
            tasks: Mutex::new(HashMap::new()),
        })
    }

    // run every enabled source
    pub fn start_all(&self) {
        let specs = self.store.read().unwrap().sources.clone();
        for spec in specs {
            self.start(&spec);
        }
    }

    // replaces a running loop
    pub fn start(&self, spec: &SourceSpec) {
        self.stop(&spec.id);
        if !spec.enabled {
            set_status(&self.store, &spec.id, |status| *status = disabled_status());
            return;
        }
        set_status(&self.store, &spec.id, |status| {
            *status = SourceStatus {
                state: "starting".to_string(),
                ..SourceStatus::default()
            }
        });
        let handle = tokio::spawn(run_loop(self.store.clone(), spec.clone()));
        self.tasks.lock().unwrap().insert(spec.id.clone(), handle);
    }

    pub fn stop(&self, id: &str) {
        if let Some(handle) = self.tasks.lock().unwrap().remove(id) {
            handle.abort();
        }
    }

    // stop and forget status
    pub fn remove(&self, id: &str) {
        self.stop(id);
        self.store.write().unwrap().status.remove(id);
    }

    pub fn stop_all(&self) {
        let mut tasks = self.tasks.lock().unwrap();
        for (_, handle) in tasks.drain() {
            handle.abort();
        }
    }
}

fn disabled_status() -> SourceStatus {
    SourceStatus {
        state: "disabled".to_string(),
        ..SourceStatus::default()
    }
}

async fn run_loop(store: SharedStore, spec: SourceSpec) {
    let interval = Duration::from_millis(spec.interval_ms().max(50));
    let mut source = spec.build();
    loop {
        match source.poll().await {
            Ok(readings) => {
                let count = readings.len() as u64;
                let result = ingest_from(&store, spec.name(), readings);
                let problem = result.errors.first().cloned();
                set_status(&store, &spec.id, |status| {
                    status.polls += 1;
                    status.readings += count;
                    status.errors += result.errors.len() as u64;
                    status.last_ok_ms = Some(now_ms());
                    match problem {
                        Some(text) => {
                            status.state = "degraded".to_string();
                            status.last_error = Some(text);
                        }
                        None => status.state = "running".to_string(),
                    }
                });
            }
            Err(error) => {
                set_status(&store, &spec.id, |status| {
                    status.polls += 1;
                    status.errors += 1;
                    status.state = "error".to_string();
                    status.last_error = Some(error.to_string());
                });
            }
        }
        tokio::time::sleep(interval).await;
    }
}
