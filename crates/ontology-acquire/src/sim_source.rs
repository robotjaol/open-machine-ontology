use crate::config::{SimConfig, SimMode};
use crate::source::{AcquireError, Source};
use ontology_core::{RawReading, RawValue};
use std::time::{SystemTime, UNIX_EPOCH};

// fake machine values
pub struct SimSource {
    config: SimConfig,
    tick: u64,
}

impl SimSource {
    pub fn new(config: SimConfig) -> Self {
        SimSource { config, tick: 0 }
    }

    fn value_at(mode: SimMode, base: f64, amplitude: f64, period: u64, tick: u64) -> RawValue {
        match mode {
            SimMode::Wave => {
                let phase = (tick % period) as f64 / period as f64 * std::f64::consts::TAU;
                // small repeatable jitter
                let jitter = amplitude * 0.03 * ((tick as f64) * 7.3).sin();
                RawValue::Float(base + amplitude * phase.sin() + jitter)
            }
            SimMode::Counter => RawValue::Int((base * tick as f64) as i64),
            SimMode::Flag => RawValue::Bool(tick % period == period - 1),
            SimMode::Drift => {
                // amplitude is slope
                let jitter = 0.05 * ((tick as f64) * 3.7).sin();
                RawValue::Float(base + amplitude * tick as f64 + jitter)
            }
        }
    }
}

impl Source for SimSource {
    fn name(&self) -> &str {
        &self.config.name
    }

    async fn poll(&mut self) -> Result<Vec<RawReading>, AcquireError> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|time| time.as_millis() as u64)
            .unwrap_or(0);
        let tick = self.tick;
        self.tick += 1;
        let readings = self
            .config
            .tags
            .iter()
            .map(|item| RawReading {
                source: self.config.name.clone(),
                tag: item.tag.clone(),
                value: Self::value_at(item.mode, item.base, item.amplitude, item.period, tick),
                timestamp_ms: now,
            })
            .collect();
        Ok(readings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::SimTag;

    fn config() -> SimConfig {
        SimConfig {
            name: "sim".to_string(),
            interval_ms: 100,
            tags: vec![
                SimTag { tag: "T".to_string(), mode: SimMode::Wave, base: 60.0, amplitude: 5.0, period: 40 },
                SimTag { tag: "C".to_string(), mode: SimMode::Counter, base: 12.0, amplitude: 0.0, period: 1 },
                SimTag { tag: "A".to_string(), mode: SimMode::Flag, base: 0.0, amplitude: 0.0, period: 3 },
            ],
        }
    }

    #[tokio::test]
    async fn wave_stays_near_base() {
        let mut source = SimSource::new(config());
        for _ in 0..80 {
            let batch = source.poll().await.unwrap();
            if let RawValue::Float(value) = batch[0].value {
                assert!((value - 60.0).abs() <= 5.0 * 1.03 + 0.001);
            } else {
                panic!("wave must be float");
            }
        }
    }

    #[tokio::test]
    async fn counter_grows_and_flag_pulses() {
        let mut source = SimSource::new(config());
        let first = source.poll().await.unwrap();
        let second = source.poll().await.unwrap();
        let third = source.poll().await.unwrap();
        assert_eq!(first[1].value, RawValue::Int(0));
        assert_eq!(second[1].value, RawValue::Int(12));
        assert_eq!(first[2].value, RawValue::Bool(false));
        assert_eq!(third[2].value, RawValue::Bool(true));
    }

    #[test]
    fn drift_rises_every_tick() {
        let first = SimSource::value_at(SimMode::Drift, 10.0, 0.5, 1, 0);
        let later = SimSource::value_at(SimMode::Drift, 10.0, 0.5, 1, 20);
        match (first, later) {
            (RawValue::Float(a), RawValue::Float(b)) => assert!((b - a - 10.0).abs() < 0.2),
            _ => panic!("expected floats"),
        }
    }
}
