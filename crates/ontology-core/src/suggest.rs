use crate::model::ConceptKind;
use crate::normalize::Quantity;
use serde::{Deserialize, Serialize};

// mapping hint for one tag
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Suggestion {
    pub kind: ConceptKind,
    pub quantity: Quantity,
    pub unit: String,
    pub score: f64,
    pub reason: String,
}

struct Keyword {
    word: &'static str,
    kind: ConceptKind,
    quantity: Quantity,
    unit: &'static str,
}

const KEYWORDS: [Keyword; 12] = [
    Keyword { word: "temp", kind: ConceptKind::Parameter, quantity: Quantity::Temperature, unit: "C" },
    Keyword { word: "press", kind: ConceptKind::Parameter, quantity: Quantity::Pressure, unit: "kPa" },
    Keyword { word: "rpm", kind: ConceptKind::Parameter, quantity: Quantity::Speed, unit: "rpm" },
    Keyword { word: "speed", kind: ConceptKind::Parameter, quantity: Quantity::Speed, unit: "rpm" },
    Keyword { word: "count", kind: ConceptKind::Counter, quantity: Quantity::Count, unit: "pcs" },
    Keyword { word: "qty", kind: ConceptKind::Counter, quantity: Quantity::Count, unit: "pcs" },
    Keyword { word: "pieces", kind: ConceptKind::Counter, quantity: Quantity::Count, unit: "pcs" },
    Keyword { word: "alarm", kind: ConceptKind::Alarm, quantity: Quantity::Boolean, unit: "" },
    Keyword { word: "fault", kind: ConceptKind::Alarm, quantity: Quantity::Boolean, unit: "" },
    Keyword { word: "run", kind: ConceptKind::State, quantity: Quantity::Boolean, unit: "" },
    Keyword { word: "status", kind: ConceptKind::State, quantity: Quantity::Generic, unit: "" },
    Keyword { word: "mode", kind: ConceptKind::State, quantity: Quantity::Generic, unit: "" },
];

// keyword based hints
pub fn suggest(tag: &str) -> Vec<Suggestion> {
    let lower = tag.to_lowercase();
    let mut found = Vec::new();
    for keyword in KEYWORDS.iter() {
        if lower.contains(keyword.word) {
            found.push(Suggestion {
                kind: keyword.kind,
                quantity: keyword.quantity,
                unit: keyword.unit.to_string(),
                score: 0.8,
                reason: format!("tag contains '{}'", keyword.word),
            });
        }
    }
    // more hits lower score
    if found.len() > 1 {
        for item in found.iter_mut() {
            item.score = 0.5;
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temperature_tag() {
        let result = suggest("Filler1_Temp_PV");
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].quantity, Quantity::Temperature);
    }

    #[test]
    fn unknown_tag_has_no_hint() {
        assert!(suggest("XYZ_001").is_empty());
    }

    #[test]
    fn mixed_tag_lowers_score() {
        let result = suggest("Pump_Speed_Alarm");
        assert_eq!(result.len(), 2);
        assert!(result.iter().all(|item| item.score < 0.8));
    }
}
