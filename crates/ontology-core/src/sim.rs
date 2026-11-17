use crate::reading::{RawReading, RawValue};

// fake machine source
pub fn demo_batch(tick: u64) -> Vec<RawReading> {
    let timestamp_ms = 1_700_000_000_000 + tick * 1000;
    let temp_f = 140.0 + (tick % 20) as f64;
    let pressure_psi = 29.0 + (tick % 5) as f64 * 0.2;
    vec![
        RawReading {
            source: "plc1".to_string(),
            tag: "Filler1_Temp_PV".to_string(),
            value: RawValue::Float(temp_f),
            timestamp_ms,
        },
        RawReading {
            source: "plc1".to_string(),
            tag: "Filler1_Press_PV".to_string(),
            value: RawValue::Float(pressure_psi),
            timestamp_ms,
        },
        RawReading {
            source: "plc1".to_string(),
            tag: "Filler1_GoodCount".to_string(),
            value: RawValue::Registers(vec![0, (tick * 12) as u16]),
            timestamp_ms,
        },
        RawReading {
            source: "plc1".to_string(),
            tag: "Filler1_Alarm".to_string(),
            value: RawValue::Bool(tick % 30 == 29),
            timestamp_ms,
        },
        RawReading {
            source: "plc1".to_string(),
            tag: "Unknown_Tag_7".to_string(),
            value: RawValue::Int(7),
            timestamp_ms,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_has_five_readings() {
        assert_eq!(demo_batch(0).len(), 5);
    }
}
