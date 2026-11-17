use serde::{Deserialize, Serialize};

// value as machine sends
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum RawValue {
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    Registers(Vec<u16>),
}

// one raw sample
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RawReading {
    pub source: String,
    pub tag: String,
    pub value: RawValue,
    pub timestamp_ms: u64,
}
