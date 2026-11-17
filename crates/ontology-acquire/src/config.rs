use crate::modbus_source::ModbusSource;
use crate::mqtt_source::MqttSource;
use crate::sim_source::SimSource;
use serde::{Deserialize, Serialize};

fn one() -> u16 {
    1
}

fn default_interval() -> u64 {
    1000
}

fn default_unit() -> u8 {
    1
}

fn yes() -> bool {
    true
}

fn default_client() -> String {
    "forta-ontology".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ModbusPointConfig {
    pub tag: String,
    pub start: u16,
    #[serde(default = "one")]
    pub count: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ModbusConfig {
    pub name: String,
    pub address: String,
    #[serde(default = "default_unit")]
    pub unit_id: u8,
    #[serde(default = "default_interval")]
    pub interval_ms: u64,
    pub points: Vec<ModbusPointConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MqttConfig {
    pub name: String,
    pub address: String,
    #[serde(default = "default_client")]
    pub client_id: String,
    pub topics: Vec<String>,
    // listen window per poll
    #[serde(default = "default_interval")]
    pub interval_ms: u64,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum SimMode {
    Wave,
    Counter,
    Flag,
    // base plus slope per tick
    Drift,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SimTag {
    pub tag: String,
    pub mode: SimMode,
    // wave center or counter step
    #[serde(default)]
    pub base: f64,
    #[serde(default)]
    pub amplitude: f64,
    // ticks per cycle
    #[serde(default = "default_period")]
    pub period: u64,
}

fn default_period() -> u64 {
    60
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SimConfig {
    pub name: String,
    #[serde(default = "default_interval")]
    pub interval_ms: u64,
    pub tags: Vec<SimTag>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SourceKind {
    Modbus(ModbusConfig),
    Mqtt(MqttConfig),
    Sim(SimConfig),
}

// one configured source
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SourceSpec {
    pub id: String,
    #[serde(default = "yes")]
    pub enabled: bool,
    #[serde(flatten)]
    pub kind: SourceKind,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SourcesConfig {
    #[serde(default)]
    pub sources: Vec<SourceSpec>,
}

// running source of any kind
pub enum AnySource {
    Modbus(ModbusSource),
    Mqtt(MqttSource),
    Sim(SimSource),
}

impl SourceSpec {
    pub fn name(&self) -> &str {
        match &self.kind {
            SourceKind::Modbus(config) => &config.name,
            SourceKind::Mqtt(config) => &config.name,
            SourceKind::Sim(config) => &config.name,
        }
    }

    pub fn interval_ms(&self) -> u64 {
        match &self.kind {
            SourceKind::Modbus(config) => config.interval_ms,
            SourceKind::Mqtt(config) => config.interval_ms,
            SourceKind::Sim(config) => config.interval_ms,
        }
    }

    pub fn kind_name(&self) -> &'static str {
        match &self.kind {
            SourceKind::Modbus(_) => "modbus",
            SourceKind::Mqtt(_) => "mqtt",
            SourceKind::Sim(_) => "sim",
        }
    }

    // reject bad input early
    pub fn validate(&self) -> Result<(), String> {
        let id_ok = !self.id.is_empty()
            && self.id.len() <= 64
            && self.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !id_ok {
            return Err("id must use letters, digits, dash or underscore".to_string());
        }
        if self.name().trim().is_empty() {
            return Err("name is required".to_string());
        }
        if !(100..=3_600_000).contains(&self.interval_ms()) {
            return Err("interval_ms must be between 100 and 3600000".to_string());
        }
        match &self.kind {
            SourceKind::Modbus(config) => {
                check_address(&config.address)?;
                if config.points.is_empty() {
                    return Err("at least one point is needed".to_string());
                }
                for point in &config.points {
                    if point.tag.trim().is_empty() {
                        return Err("point tag is required".to_string());
                    }
                    if point.count == 0 || point.count > 125 {
                        return Err("point count must be 1 to 125".to_string());
                    }
                }
            }
            SourceKind::Mqtt(config) => {
                check_address(&config.address)?;
                if config.topics.is_empty() || config.topics.iter().any(|topic| topic.trim().is_empty()) {
                    return Err("at least one topic is needed".to_string());
                }
            }
            SourceKind::Sim(config) => {
                if config.tags.is_empty() {
                    return Err("at least one tag is needed".to_string());
                }
                if config.tags.iter().any(|tag| tag.tag.trim().is_empty() || tag.period == 0) {
                    return Err("tag name and period are required".to_string());
                }
            }
        }
        Ok(())
    }

    pub fn build(&self) -> AnySource {
        match &self.kind {
            SourceKind::Modbus(config) => AnySource::Modbus(ModbusSource::new(config.clone())),
            SourceKind::Mqtt(config) => AnySource::Mqtt(MqttSource::new(config.clone())),
            SourceKind::Sim(config) => AnySource::Sim(SimSource::new(config.clone())),
        }
    }

    // hide secrets for api output
    pub fn redacted(&self) -> SourceSpec {
        let mut copy = self.clone();
        if let SourceKind::Mqtt(config) = &mut copy.kind {
            if config.password.is_some() {
                config.password = Some("********".to_string());
            }
        }
        copy
    }
}

fn check_address(address: &str) -> Result<(), String> {
    match address.rsplit_once(':') {
        Some((host, port)) if !host.is_empty() && port.parse::<u16>().is_ok() => Ok(()),
        _ => Err("address must look like host:port".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn modbus_text() -> &'static str {
        r#"{"id":"plc1","kind":"modbus","name":"plc1","address":"10.0.0.5:502",
            "points":[{"tag":"Filler1_Temp_PV","start":100}]}"#
    }

    #[test]
    fn reads_json_with_defaults() {
        let spec: SourceSpec = serde_json::from_str(modbus_text()).unwrap();
        assert!(spec.enabled);
        match spec.kind {
            SourceKind::Modbus(config) => {
                assert_eq!(config.unit_id, 1);
                assert_eq!(config.interval_ms, 1000);
                assert_eq!(config.points[0].count, 1);
            }
            _ => panic!("wrong kind"),
        }
    }

    #[test]
    fn empty_json_means_no_sources() {
        let config: SourcesConfig = serde_json::from_str("{}").unwrap();
        assert!(config.sources.is_empty());
    }

    #[test]
    fn roundtrip_keeps_kind() {
        let spec: SourceSpec = serde_json::from_str(modbus_text()).unwrap();
        let text = serde_json::to_string(&spec).unwrap();
        let back: SourceSpec = serde_json::from_str(&text).unwrap();
        assert_eq!(spec, back);
        assert!(text.contains("\"kind\":\"modbus\""));
    }

    #[test]
    fn validation_rejects_bad_input() {
        let mut spec: SourceSpec = serde_json::from_str(modbus_text()).unwrap();
        assert!(spec.validate().is_ok());
        spec.id = "bad id!".to_string();
        assert!(spec.validate().is_err());
        spec.id = "plc1".to_string();
        if let SourceKind::Modbus(config) = &mut spec.kind {
            config.address = "no-port".to_string();
        }
        assert!(spec.validate().is_err());
    }

    #[test]
    fn password_is_hidden() {
        let text = r#"{"id":"m","kind":"mqtt","name":"m","address":"b:1883","topics":["a/#"],"password":"secret"}"#;
        let spec: SourceSpec = serde_json::from_str(text).unwrap();
        let out = serde_json::to_string(&spec.redacted()).unwrap();
        assert!(!out.contains("secret"));
    }

    #[test]
    fn mqtt_needs_topics() {
        let text = r#"{"id":"m","kind":"mqtt","name":"m","address":"b:1883","topics":[]}"#;
        let spec: SourceSpec = serde_json::from_str(text).unwrap();
        assert!(spec.validate().is_err());
    }
}
