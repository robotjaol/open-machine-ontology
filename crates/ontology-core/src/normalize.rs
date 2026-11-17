use crate::reading::{RawReading, RawValue};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quantity {
    Temperature,
    Pressure,
    Speed,
    Count,
    Boolean,
    Generic,
}

// rule from tag to concept
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TagRule {
    pub pattern: String,
    pub concept_id: String,
    pub quantity: Quantity,
    pub unit_in: String,
    pub unit_out: String,
    #[serde(default = "default_scale")]
    pub scale: f64,
    #[serde(default)]
    pub offset: f64,
    pub min: Option<f64>,
    pub max: Option<f64>,
}

fn default_scale() -> f64 {
    1.0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quality {
    Good,
    OutOfRange,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NormalizedReading {
    pub concept_id: String,
    pub tag: String,
    pub value: f64,
    pub unit: String,
    pub timestamp_ms: u64,
    pub quality: Quality,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum NormalizeError {
    #[error("value is not numeric")]
    NotNumeric,
    #[error("cannot convert {0} to {1}")]
    UnknownUnit(String, String),
}

pub fn normalize(raw: &RawReading, rule: &TagRule) -> Result<NormalizedReading, NormalizeError> {
    let number = to_number(&raw.value)?;
    let scaled = number * rule.scale + rule.offset;
    let converted = convert_unit(scaled, &rule.unit_in, &rule.unit_out, rule.quantity)?;

    let mut quality = Quality::Good;
    if let Some(min) = rule.min {
        if converted < min {
            quality = Quality::OutOfRange;
        }
    }
    if let Some(max) = rule.max {
        if converted > max {
            quality = Quality::OutOfRange;
        }
    }

    Ok(NormalizedReading {
        concept_id: rule.concept_id.clone(),
        tag: raw.tag.clone(),
        value: converted,
        unit: rule.unit_out.clone(),
        timestamp_ms: raw.timestamp_ms,
        quality,
    })
}

fn to_number(value: &RawValue) -> Result<f64, NormalizeError> {
    match value {
        RawValue::Bool(flag) => Ok(if *flag { 1.0 } else { 0.0 }),
        RawValue::Int(number) => Ok(*number as f64),
        RawValue::Float(number) => Ok(*number),
        RawValue::Text(text) => text.trim().parse::<f64>().map_err(|_| NormalizeError::NotNumeric),
        RawValue::Registers(registers) => match registers.len() {
            1 => Ok(registers[0] as f64),
            // high word first
            2 => Ok((((registers[0] as u32) << 16) | registers[1] as u32) as f64),
            _ => Err(NormalizeError::NotNumeric),
        },
    }
}

fn convert_unit(
    value: f64,
    from: &str,
    to: &str,
    quantity: Quantity,
) -> Result<f64, NormalizeError> {
    if from == to {
        return Ok(value);
    }
    let fail = || NormalizeError::UnknownUnit(from.to_string(), to.to_string());
    match quantity {
        Quantity::Temperature => {
            let celsius = match from {
                "C" => value,
                "F" => (value - 32.0) / 1.8,
                "K" => value - 273.15,
                _ => return Err(fail()),
            };
            match to {
                "C" => Ok(celsius),
                "F" => Ok(celsius * 1.8 + 32.0),
                "K" => Ok(celsius + 273.15),
                _ => Err(fail()),
            }
        }
        Quantity::Pressure => {
            let kilopascal = match from {
                "kPa" => value,
                "bar" => value * 100.0,
                "psi" => value * 6.894757,
                _ => return Err(fail()),
            };
            match to {
                "kPa" => Ok(kilopascal),
                "bar" => Ok(kilopascal / 100.0),
                "psi" => Ok(kilopascal / 6.894757),
                _ => Err(fail()),
            }
        }
        _ => Err(fail()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_rule() -> TagRule {
        TagRule {
            pattern: "F1_TEMP".to_string(),
            concept_id: "filler1.temp".to_string(),
            quantity: Quantity::Temperature,
            unit_in: "F".to_string(),
            unit_out: "C".to_string(),
            scale: 1.0,
            offset: 0.0,
            min: Some(0.0),
            max: Some(100.0),
        }
    }

    fn raw(value: RawValue) -> RawReading {
        RawReading {
            source: "plc1".to_string(),
            tag: "F1_TEMP".to_string(),
            value,
            timestamp_ms: 1000,
        }
    }

    #[test]
    fn fahrenheit_to_celsius() {
        let result = normalize(&raw(RawValue::Float(212.0)), &temp_rule()).unwrap();
        assert!((result.value - 100.0).abs() < 1e-9);
        assert_eq!(result.quality, Quality::Good);
    }

    #[test]
    fn range_is_checked() {
        let result = normalize(&raw(RawValue::Float(300.0)), &temp_rule()).unwrap();
        assert_eq!(result.quality, Quality::OutOfRange);
    }

    #[test]
    fn scale_and_offset_apply() {
        let mut rule = temp_rule();
        rule.unit_in = "C".to_string();
        rule.scale = 0.1;
        rule.offset = 5.0;
        let result = normalize(&raw(RawValue::Registers(vec![250])), &rule).unwrap();
        assert!((result.value - 30.0).abs() < 1e-9);
    }

    #[test]
    fn two_registers_make_u32() {
        let mut rule = temp_rule();
        rule.unit_in = "C".to_string();
        rule.max = None;
        let result = normalize(&raw(RawValue::Registers(vec![1, 0])), &rule).unwrap();
        assert_eq!(result.value, 65536.0);
    }

    #[test]
    fn text_must_be_numeric() {
        let result = normalize(&raw(RawValue::Text("abc".to_string())), &temp_rule());
        assert_eq!(result, Err(NormalizeError::NotNumeric));
    }

    #[test]
    fn pressure_psi_to_bar() {
        let mut rule = temp_rule();
        rule.quantity = Quantity::Pressure;
        rule.unit_in = "psi".to_string();
        rule.unit_out = "bar".to_string();
        rule.max = None;
        let result = normalize(&raw(RawValue::Float(14.5038)), &rule).unwrap();
        assert!((result.value - 1.0).abs() < 1e-3);
    }

    #[test]
    fn unknown_unit_fails() {
        let mut rule = temp_rule();
        rule.unit_in = "X".to_string();
        assert!(normalize(&raw(RawValue::Float(1.0)), &rule).is_err());
    }
}
