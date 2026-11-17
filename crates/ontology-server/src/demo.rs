use crate::store::Store;
use ontology_acquire::{SimConfig, SimMode, SimTag, SourceKind, SourceSpec};
use ontology_core::{Concept, ConceptKind, NormalizedReading, Ontology, Quality, Quantity, TagRule};

fn rule(pattern: &str, concept: &str, quantity: Quantity, from: &str, to: &str, min: f64, max: f64) -> TagRule {
    TagRule {
        pattern: pattern.to_string(),
        concept_id: concept.to_string(),
        quantity,
        unit_in: from.to_string(),
        unit_out: to.to_string(),
        scale: 1.0,
        offset: 0.0,
        min: Some(min),
        max: Some(max),
    }
}

// plant, rules and simulator
pub fn fill(store: &mut Store) {
    store.ontology = Ontology::demo_plant();
    store.rules = vec![
        rule("Filler1_Temp*", "filler1.temp", Quantity::Temperature, "F", "C", 0.0, 100.0),
        rule("Filler1_Press*", "filler1.pressure", Quantity::Pressure, "psi", "bar", 0.0, 6.0),
    ];
    store.sources = vec![SourceSpec {
        id: "sim-filler".to_string(),
        enabled: true,
        kind: SourceKind::Sim(SimConfig {
            name: "simulator".to_string(),
            interval_ms: 1000,
            tags: vec![
                SimTag { tag: "Filler1_Temp_PV".to_string(), mode: SimMode::Wave, base: 150.0, amplitude: 12.0, period: 60 },
                SimTag { tag: "Filler1_Press_PV".to_string(), mode: SimMode::Wave, base: 29.0, amplitude: 1.5, period: 45 },
                SimTag { tag: "Filler1_Spare_7".to_string(), mode: SimMode::Counter, base: 3.0, amplitude: 0.0, period: 1 },
            ],
        }),
    }];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DemoMode {
    Off,
    Small,
    Heavy,
}

// from SEED_DEMO text
pub fn mode_from_text(text: &str) -> DemoMode {
    match text {
        "1" | "true" => DemoMode::Small,
        "heavy" => DemoMode::Heavy,
        _ => DemoMode::Off,
    }
}

pub fn fill_mode(store: &mut Store, mode: DemoMode) {
    match mode {
        DemoMode::Off => {}
        DemoMode::Small => fill(store),
        DemoMode::Heavy => {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|time| time.as_millis() as u64)
                .unwrap_or(0);
            fill_heavy(store, now);
        }
    }
}

// repeatable random numbers
struct Rng(u32);

impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B79F5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        ((t ^ (t >> 14)) as f64) / 4294967296.0
    }

    fn range(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.next()
    }

    // about unit spread
    fn noise(&mut self) -> f64 {
        let total = self.next() + self.next() + self.next() + self.next();
        (total - 2.0) * 1.732
    }
}

struct ParamKind {
    key: &'static str,
    label: &'static str,
    tag: &'static str,
    base: f64,
    amp: f64,
    min: f64,
    max: f64,
    quantity: Quantity,
    unit_in: &'static str,
    unit_out: &'static str,
}

const PARAMS: [ParamKind; 5] = [
    ParamKind { key: "temp", label: "Temperature", tag: "Temp_PV", base: 62.0, amp: 2.5, min: 0.0, max: 100.0, quantity: Quantity::Temperature, unit_in: "F", unit_out: "C" },
    ParamKind { key: "pressure", label: "Line Pressure", tag: "Press_PV", base: 5.0, amp: 0.25, min: 0.0, max: 6.5, quantity: Quantity::Pressure, unit_in: "bar", unit_out: "bar" },
    ParamKind { key: "vibration", label: "Vibration", tag: "Vib_PV", base: 2.4, amp: 0.3, min: 0.0, max: 7.1, quantity: Quantity::Generic, unit_in: "mm/s", unit_out: "mm/s" },
    ParamKind { key: "current", label: "Motor Current", tag: "Amp_PV", base: 21.0, amp: 1.5, min: 5.0, max: 32.0, quantity: Quantity::Generic, unit_in: "A", unit_out: "A" },
    ParamKind { key: "speed", label: "Speed", tag: "Rpm_PV", base: 1450.0, amp: 20.0, min: 1200.0, max: 1600.0, quantity: Quantity::Speed, unit_in: "rpm", unit_out: "rpm" },
];

// planted trouble
#[derive(Clone, Copy)]
enum Fault {
    // slope per point, start index
    Drift(f64, usize),
    // spike size, positions
    Spikes(f64),
    // level step, start index
    Shift(f64, usize),
}

const SPIKE_POINTS: [usize; 6] = [150, 162, 171, 183, 192, 197];
const POINTS: usize = 200;
const STEP_MS: u64 = 2000;

fn fault_for(machine: &str, key: &str) -> Option<Fault> {
    match (machine, key) {
        ("a2l1w1m1", "temp") => Some(Fault::Drift(0.12, 100)),
        ("a2l2w2m2", "temp") => Some(Fault::Drift(0.06, 60)),
        ("a3l2w1m2", "vibration") => Some(Fault::Spikes(4.5)),
        ("a1l2w2m1", "pressure") => Some(Fault::Shift(0.9, 140)),
        ("a4l1w1m2", "current") => Some(Fault::Drift(-0.08, 80)),
        _ => None,
    }
}

fn to_raw(kind: &ParamKind, value: f64) -> f64 {
    if kind.unit_in == "F" {
        value * 1.8 + 32.0
    } else {
        value
    }
}

fn add_concept(store: &mut Store, id: &str, kind: ConceptKind, label: &str, parent: Option<&str>) {
    let concept = Concept {
        id: id.to_string(),
        kind,
        label: label.to_string(),
        parent: parent.map(|value| value.to_string()),
    };
    store.ontology.add_concept(concept).expect("heavy concept");
}

// large plant, 32 machines
pub fn fill_heavy(store: &mut Store, now_ms: u64) {
    let area_names = ["Blow Molding", "Filling", "Packaging", "Utilities"];
    let machine_names = ["Blower", "Filler", "Packer", "Compressor"];
    let mut rng = Rng(20260);
    store.ontology = Ontology::new();
    store.history.clear();
    store.latest.clear();
    add_concept(store, "site1", ConceptKind::Site, "Plant One", None);
    store.rules = Vec::new();
    let mut sim_tags: Vec<SimTag> = Vec::new();
    let first_time = now_ms.saturating_sub(STEP_MS * (POINTS as u64 - 1));

    for area in 1..=4usize {
        let area_id = format!("a{}", area);
        add_concept(store, &area_id, ConceptKind::Area, area_names[area - 1], Some("site1"));
        for line in 1..=2usize {
            let line_id = format!("a{}l{}", area, line);
            add_concept(store, &line_id, ConceptKind::ProductionLine, &format!("Line {}.{}", area, line), Some(&area_id));
            for station in 1..=2usize {
                let station_id = format!("a{}l{}w{}", area, line, station);
                let station_label = format!("Station {}.{}.{}", area, line, station);
                add_concept(store, &station_id, ConceptKind::Workstation, &station_label, Some(&line_id));
                for unit in 1..=2usize {
                    let machine_id = format!("a{}l{}w{}m{}", area, line, station, unit);
                    let machine_label = format!("{} {}.{}.{}.{}", machine_names[area - 1], area, line, station, unit);
                    add_concept(store, &machine_id, ConceptKind::Machine, &machine_label, Some(&station_id));
                    let tag_prefix = machine_id.to_uppercase();
                    let scale = rng.range(0.94, 1.06);

                    for kind in PARAMS.iter() {
                        let concept_id = format!("{}.{}", machine_id, kind.key);
                        add_concept(store, &concept_id, ConceptKind::Parameter, kind.label, Some(&machine_id));
                        let tag = format!("{}_{}", tag_prefix, kind.tag);
                        store.rules.push(TagRule {
                            pattern: tag.clone(),
                            concept_id: concept_id.clone(),
                            quantity: kind.quantity,
                            unit_in: kind.unit_in.to_string(),
                            unit_out: kind.unit_out.to_string(),
                            scale: 1.0,
                            offset: 0.0,
                            min: Some(kind.min),
                            max: Some(kind.max),
                        });

                        let fault = fault_for(&machine_id, kind.key);
                        let base = kind.base * scale;
                        let calm = if fault.is_some() { 0.4 } else { 1.0 };
                        let amp = kind.amp * calm;
                        let period = rng.range(20.0, 40.0);
                        let phase = rng.range(0.0, 6.28);
                        let noise_sd = kind.amp * 0.12;
                        let mut last = base;
                        for index in 0..POINTS {
                            let wave = amp * (std::f64::consts::TAU * index as f64 / period + phase).sin();
                            let mut value = base + wave + noise_sd * rng.noise();
                            match fault {
                                Some(Fault::Drift(slope, start)) if index >= start => {
                                    value += slope * (index - start) as f64;
                                }
                                Some(Fault::Spikes(size)) if SPIKE_POINTS.contains(&index) => {
                                    value += size;
                                }
                                Some(Fault::Shift(step, start)) if index >= start => {
                                    value += step;
                                }
                                _ => {}
                            }
                            last = value;
                            let quality = if value < kind.min || value > kind.max {
                                Quality::OutOfRange
                            } else {
                                Quality::Good
                            };
                            store.remember(NormalizedReading {
                                concept_id: concept_id.clone(),
                                tag: tag.clone(),
                                value,
                                unit: kind.unit_out.to_string(),
                                timestamp_ms: first_time + index as u64 * STEP_MS,
                                quality,
                            });
                        }

                        // live values follow
                        let tick_period = period as u64;
                        sim_tags.push(match fault {
                            Some(Fault::Drift(slope, _)) => SimTag {
                                tag,
                                mode: SimMode::Drift,
                                base: to_raw(kind, last),
                                amplitude: if kind.unit_in == "F" { slope * 1.8 } else { slope },
                                period: 1,
                            },
                            Some(Fault::Shift(step, _)) => SimTag {
                                tag,
                                mode: SimMode::Wave,
                                base: to_raw(kind, base + step),
                                amplitude: if kind.unit_in == "F" { amp * 1.8 } else { amp },
                                period: tick_period,
                            },
                            _ => SimTag {
                                tag,
                                mode: SimMode::Wave,
                                base: to_raw(kind, base),
                                amplitude: if kind.unit_in == "F" { amp * 1.8 } else { amp },
                                period: tick_period,
                            },
                        });
                    }

                    // counter, alarm, state
                    let count_id = format!("{}.count", machine_id);
                    let alarm_id = format!("{}.alarm", machine_id);
                    add_concept(store, &count_id, ConceptKind::Counter, "Good Count", Some(&machine_id));
                    add_concept(store, &alarm_id, ConceptKind::Alarm, "Main Alarm", Some(&machine_id));
                    add_concept(store, &format!("{}.state", machine_id), ConceptKind::State, "Run State", Some(&machine_id));
                    for (suffix, concept_id, quantity, unit) in [
                        ("Cnt", count_id, Quantity::Count, "pcs"),
                        ("Alm", alarm_id, Quantity::Boolean, "bool"),
                    ] {
                        let tag = format!("{}_{}", tag_prefix, suffix);
                        store.rules.push(TagRule {
                            pattern: tag.clone(),
                            concept_id,
                            quantity,
                            unit_in: unit.to_string(),
                            unit_out: unit.to_string(),
                            scale: 1.0,
                            offset: 0.0,
                            min: None,
                            max: None,
                        });
                        sim_tags.push(if suffix == "Cnt" {
                            SimTag { tag, mode: SimMode::Counter, base: rng.range(1.0, 5.0).round(), amplitude: 0.0, period: 1 }
                        } else {
                            SimTag { tag, mode: SimMode::Flag, base: 0.0, amplitude: 0.0, period: rng.range(90.0, 400.0) as u64 }
                        });
                    }
                }
            }
        }
    }

    store.sources = vec![SourceSpec {
        id: "sim-plant".to_string(),
        enabled: true,
        kind: SourceKind::Sim(SimConfig {
            name: "plant simulator".to_string(),
            interval_ms: STEP_MS,
            tags: sim_tags,
        }),
    }];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_rules_point_at_real_concepts() {
        let mut store = Store::empty();
        fill(&mut store);
        for item in &store.rules {
            assert!(store.ontology.get(&item.concept_id).is_some());
        }
        assert!(store.sources[0].validate().is_ok());
    }

    #[test]
    fn heavy_plant_has_expected_size() {
        let mut store = Store::empty();
        fill_heavy(&mut store, 1_800_000_000_000);
        let machines = store
            .ontology
            .concepts
            .iter()
            .filter(|item| item.kind == ConceptKind::Machine)
            .count();
        assert_eq!(machines, 32);
        assert_eq!(store.ontology.concepts.len(), 1 + 4 + 8 + 16 + 32 + 32 * 8);
        assert_eq!(store.rules.len(), 32 * 7);
        for item in &store.rules {
            assert!(store.ontology.get(&item.concept_id).is_some());
        }
        assert!(store.sources[0].validate().is_ok());
        let points = store.history.get("a1l1w1m1.temp").expect("history");
        assert_eq!(points.len(), 200);
    }

    #[test]
    fn mode_text_is_parsed() {
        assert_eq!(mode_from_text("1"), DemoMode::Small);
        assert_eq!(mode_from_text("heavy"), DemoMode::Heavy);
        assert_eq!(mode_from_text(""), DemoMode::Off);
    }
}
