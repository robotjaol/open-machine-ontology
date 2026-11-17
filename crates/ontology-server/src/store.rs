use crate::demo::DemoMode;
use ontology_acquire::SourceSpec;
use ontology_core::{NormalizedReading, Ontology, TagRule};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

const HISTORY_LIMIT: usize = 200;

#[derive(Debug, Clone, Serialize, Default)]
pub struct SourceStatus {
    pub state: String,
    pub polls: u64,
    pub readings: u64,
    pub errors: u64,
    pub last_ok_ms: Option<u64>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct HistoryPoint {
    pub timestamp_ms: u64,
    pub value: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct UnmappedTag {
    pub tag: String,
    pub count: u64,
    pub last_ms: u64,
    pub source: String,
}

// shared server data
pub struct Store {
    pub ontology: Ontology,
    pub rules: Vec<TagRule>,
    pub sources: Vec<SourceSpec>,
    pub latest: HashMap<String, NormalizedReading>,
    pub history: HashMap<String, VecDeque<HistoryPoint>>,
    pub status: HashMap<String, SourceStatus>,
    pub unmapped: HashMap<String, UnmappedTag>,
    pub data_file: Option<PathBuf>,
}

pub type SharedStore = Arc<RwLock<Store>>;

// what survives a restart
#[derive(Serialize, Deserialize)]
pub struct Snapshot {
    pub ontology: Ontology,
    pub rules: Vec<TagRule>,
    #[serde(default)]
    pub sources: Vec<SourceSpec>,
}

impl Store {
    pub fn empty() -> Store {
        Store {
            ontology: Ontology::new(),
            rules: Vec::new(),
            sources: Vec::new(),
            latest: HashMap::new(),
            history: HashMap::new(),
            status: HashMap::new(),
            unmapped: HashMap::new(),
            data_file: None,
        }
    }

    pub fn remember(&mut self, reading: NormalizedReading) {
        let points = self.history.entry(reading.concept_id.clone()).or_default();
        points.push_back(HistoryPoint {
            timestamp_ms: reading.timestamp_ms,
            value: reading.value,
        });
        while points.len() > HISTORY_LIMIT {
            points.pop_front();
        }
        self.latest.insert(reading.concept_id.clone(), reading);
    }

    // write snapshot to disk
    pub fn save(&self) {
        let Some(path) = &self.data_file else {
            return;
        };
        let snapshot = Snapshot {
            ontology: self.ontology.clone(),
            rules: self.rules.clone(),
            sources: self.sources.clone(),
        };
        if let Err(error) = write_snapshot(path, &snapshot) {
            eprintln!("cannot save {}: {}", path.display(), error);
        }
    }
}

// temp file then rename
fn write_snapshot(path: &Path, snapshot: &Snapshot) -> std::io::Result<()> {
    let text = serde_json::to_string_pretty(snapshot).map_err(std::io::Error::other)?;
    let temp = path.with_extension("tmp");
    std::fs::write(&temp, text)?;
    std::fs::rename(&temp, path)
}

pub fn read_snapshot(path: &Path) -> Result<Snapshot, String> {
    let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
    serde_json::from_str(&text).map_err(|error| error.to_string())
}

// demo data, tests rely on it
pub fn new_store() -> SharedStore {
    let mut store = Store::empty();
    store.ontology = Ontology::demo_plant();
    Arc::new(RwLock::new(store))
}

// empty or from file
pub fn store_from_file(path: PathBuf, demo: bool) -> Result<SharedStore, String> {
    let mode = if demo { DemoMode::Small } else { DemoMode::Off };
    store_from_file_mode(path, mode)
}

// same, with demo size
pub fn store_from_file_mode(path: PathBuf, mode: DemoMode) -> Result<SharedStore, String> {
    let mut store = Store::empty();
    if path.exists() {
        let snapshot = read_snapshot(&path)?;
        store.ontology = snapshot.ontology;
        store.rules = snapshot.rules;
        store.sources = snapshot.sources;
    } else {
        crate::demo::fill_mode(&mut store, mode);
    }
    store.data_file = Some(path);
    store.save();
    Ok(Arc::new(RwLock::new(store)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> PathBuf {
        let mut path = std::env::temp_dir();
        path.push(format!("forta-{}-{}.json", name, std::process::id()));
        path
    }

    #[test]
    fn history_is_capped() {
        let mut store = Store::empty();
        for index in 0..(HISTORY_LIMIT as u64 + 50) {
            store.remember(NormalizedReading {
                concept_id: "a".to_string(),
                tag: "t".to_string(),
                value: index as f64,
                unit: "C".to_string(),
                timestamp_ms: index,
                quality: ontology_core::Quality::Good,
            });
        }
        let points = &store.history["a"];
        assert_eq!(points.len(), HISTORY_LIMIT);
        assert_eq!(points.front().unwrap().timestamp_ms, 50);
    }

    #[test]
    fn snapshot_survives_restart() {
        let path = temp_path("snap");
        let _ = std::fs::remove_file(&path);
        {
            let shared = store_from_file(path.clone(), true).unwrap();
            let mut data = shared.write().unwrap();
            data.ontology.rename_concept("filler1", "Filler A").unwrap();
            data.save();
        }
        let again = store_from_file(path.clone(), false).unwrap();
        let data = again.read().unwrap();
        assert_eq!(data.ontology.get("filler1").unwrap().label, "Filler A");
        assert!(!data.rules.is_empty());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn broken_file_is_an_error() {
        let path = temp_path("broken");
        std::fs::write(&path, "{not json").unwrap();
        assert!(store_from_file(path.clone(), false).is_err());
        let _ = std::fs::remove_file(&path);
    }
}
