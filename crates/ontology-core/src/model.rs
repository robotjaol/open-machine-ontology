use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConceptKind {
    Site,
    Area,
    ProductionLine,
    Workstation,
    Machine,
    Parameter,
    Counter,
    Alarm,
    State,
    Material,
    Operation,
    Product,
}

impl ConceptKind {
    // class name in turtle
    pub fn class_name(&self) -> &'static str {
        match self {
            ConceptKind::Site => "Site",
            ConceptKind::Area => "Area",
            ConceptKind::ProductionLine => "ProductionLine",
            ConceptKind::Workstation => "Workstation",
            ConceptKind::Machine => "Machine",
            ConceptKind::Parameter => "Parameter",
            ConceptKind::Counter => "Counter",
            ConceptKind::Alarm => "Alarm",
            ConceptKind::State => "State",
            ConceptKind::Material => "Material",
            ConceptKind::Operation => "Operation",
            ConceptKind::Product => "Product",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Concept {
    pub id: String,
    pub kind: ConceptKind,
    pub label: String,
    pub parent: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Relation {
    pub from: String,
    pub predicate: String,
    pub to: String,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum OntologyError {
    #[error("concept already exists: {0}")]
    DuplicateConcept(String),
    #[error("concept not found: {0}")]
    UnknownConcept(String),
    #[error("predicate not allowed: {0}")]
    BadPredicate(String),
    #[error("parent kind not allowed for {0}")]
    BadParentKind(String),
    #[error("concept has children: {0}")]
    HasChildren(String),
    #[error("relation not found")]
    UnknownRelation,
}

// allowed relation names
pub const PREDICATES: [&str; 6] = [
    "hasPart",
    "hasParameter",
    "produces",
    "consumes",
    "precedes",
    "locatedIn",
];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Ontology {
    pub concepts: Vec<Concept>,
    pub relations: Vec<Relation>,
}

impl Ontology {
    pub fn new() -> Self {
        Ontology::default()
    }

    pub fn get(&self, id: &str) -> Option<&Concept> {
        self.concepts.iter().find(|concept| concept.id == id)
    }

    pub fn add_concept(&mut self, concept: Concept) -> Result<(), OntologyError> {
        if self.get(&concept.id).is_some() {
            return Err(OntologyError::DuplicateConcept(concept.id));
        }
        if let Some(parent_id) = &concept.parent {
            let parent = self
                .get(parent_id)
                .ok_or_else(|| OntologyError::UnknownConcept(parent_id.clone()))?;
            if !parent_allowed(parent.kind, concept.kind) {
                return Err(OntologyError::BadParentKind(concept.id));
            }
        }
        self.concepts.push(concept);
        Ok(())
    }

    pub fn add_relation(&mut self, relation: Relation) -> Result<(), OntologyError> {
        if !PREDICATES.contains(&relation.predicate.as_str()) {
            return Err(OntologyError::BadPredicate(relation.predicate));
        }
        if self.get(&relation.from).is_none() {
            return Err(OntologyError::UnknownConcept(relation.from));
        }
        if self.get(&relation.to).is_none() {
            return Err(OntologyError::UnknownConcept(relation.to));
        }
        self.relations.push(relation);
        Ok(())
    }

    // children must go first
    pub fn remove_concept(&mut self, id: &str) -> Result<(), OntologyError> {
        if self.get(id).is_none() {
            return Err(OntologyError::UnknownConcept(id.to_string()));
        }
        if !self.children(id).is_empty() {
            return Err(OntologyError::HasChildren(id.to_string()));
        }
        self.concepts.retain(|concept| concept.id != id);
        self.relations
            .retain(|relation| relation.from != id && relation.to != id);
        Ok(())
    }

    pub fn rename_concept(&mut self, id: &str, label: &str) -> Result<(), OntologyError> {
        match self.concepts.iter_mut().find(|concept| concept.id == id) {
            Some(concept) => {
                concept.label = label.to_string();
                Ok(())
            }
            None => Err(OntologyError::UnknownConcept(id.to_string())),
        }
    }

    pub fn remove_relation(&mut self, relation: &Relation) -> Result<(), OntologyError> {
        let before = self.relations.len();
        self.relations.retain(|item| item != relation);
        if self.relations.len() == before {
            return Err(OntologyError::UnknownRelation);
        }
        Ok(())
    }

    pub fn children(&self, id: &str) -> Vec<&Concept> {
        let mut found = Vec::new();
        for concept in &self.concepts {
            if concept.parent.as_deref() == Some(id) {
                found.push(concept);
            }
        }
        found
    }

    // ids from root down
    pub fn path(&self, id: &str) -> Vec<String> {
        let mut path = Vec::new();
        let mut current = self.get(id);
        while let Some(concept) = current {
            path.push(concept.id.clone());
            current = match &concept.parent {
                Some(parent_id) => self.get(parent_id),
                None => None,
            };
        }
        path.reverse();
        path
    }

    pub fn to_turtle(&self) -> String {
        let mut text = String::new();
        text.push_str("@prefix forta: <urn:forta:ontology#> .\n");
        text.push_str("@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\n");
        for concept in &self.concepts {
            text.push_str(&format!(
                "forta:{} a forta:{} ;\n    rdfs:label \"{}\"",
                safe_name(&concept.id),
                concept.kind.class_name(),
                escape_text(&concept.label)
            ));
            if let Some(parent_id) = &concept.parent {
                text.push_str(&format!(" ;\n    forta:partOf forta:{}", safe_name(parent_id)));
            }
            text.push_str(" .\n");
        }
        for relation in &self.relations {
            text.push_str(&format!(
                "forta:{} forta:{} forta:{} .\n",
                safe_name(&relation.from),
                relation.predicate,
                safe_name(&relation.to)
            ));
        }
        text
    }

    // small demo plant
    pub fn demo_plant() -> Ontology {
        let mut ontology = Ontology::new();
        let items = [
            ("site1", ConceptKind::Site, "Plant One", None),
            ("area1", ConceptKind::Area, "Packaging Area", Some("site1")),
            ("line1", ConceptKind::ProductionLine, "Line 1", Some("area1")),
            ("ws1", ConceptKind::Workstation, "Filling Station", Some("line1")),
            ("filler1", ConceptKind::Machine, "Filler 1", Some("ws1")),
            ("filler1.temp", ConceptKind::Parameter, "Product Temperature", Some("filler1")),
            ("filler1.pressure", ConceptKind::Parameter, "Line Pressure", Some("filler1")),
            ("filler1.count", ConceptKind::Counter, "Good Count", Some("filler1")),
            ("filler1.alarm", ConceptKind::Alarm, "Main Alarm", Some("filler1")),
            ("filler1.state", ConceptKind::State, "Run State", Some("filler1")),
        ];
        for (id, kind, label, parent) in items {
            let concept = Concept {
                id: id.to_string(),
                kind,
                label: label.to_string(),
                parent: parent.map(|value| value.to_string()),
            };
            ontology.add_concept(concept).expect("demo concept");
        }
        ontology
    }
}

// simple hierarchy check
fn parent_allowed(parent: ConceptKind, child: ConceptKind) -> bool {
    use ConceptKind::*;
    match child {
        Area => parent == Site,
        ProductionLine => parent == Area,
        Workstation => parent == ProductionLine,
        Machine => parent == Workstation || parent == ProductionLine,
        Parameter | Counter | Alarm | State => parent == Machine || parent == Workstation,
        Site | Material | Operation | Product => true,
    }
}

fn safe_name(id: &str) -> String {
    let mut name = String::new();
    for character in id.chars() {
        if character.is_ascii_alphanumeric() || character == '_' {
            name.push(character);
        } else {
            name.push('_');
        }
    }
    name
}

fn escape_text(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_plant_builds() {
        let ontology = Ontology::demo_plant();
        assert_eq!(ontology.concepts.len(), 10);
    }

    #[test]
    fn duplicate_is_rejected() {
        let mut ontology = Ontology::demo_plant();
        let again = Concept {
            id: "site1".to_string(),
            kind: ConceptKind::Site,
            label: "Again".to_string(),
            parent: None,
        };
        assert_eq!(
            ontology.add_concept(again),
            Err(OntologyError::DuplicateConcept("site1".to_string()))
        );
    }

    #[test]
    fn bad_parent_kind_is_rejected() {
        let mut ontology = Ontology::demo_plant();
        let line = Concept {
            id: "line2".to_string(),
            kind: ConceptKind::ProductionLine,
            label: "Line 2".to_string(),
            parent: Some("site1".to_string()),
        };
        assert!(ontology.add_concept(line).is_err());
    }

    #[test]
    fn path_goes_root_first() {
        let ontology = Ontology::demo_plant();
        let path = ontology.path("filler1.temp");
        assert_eq!(path.first().unwrap(), "site1");
        assert_eq!(path.last().unwrap(), "filler1.temp");
        assert_eq!(path.len(), 6);
    }

    #[test]
    fn relation_needs_known_predicate() {
        let mut ontology = Ontology::demo_plant();
        let relation = Relation {
            from: "line1".to_string(),
            predicate: "owns".to_string(),
            to: "ws1".to_string(),
        };
        assert!(ontology.add_relation(relation).is_err());
    }

    #[test]
    fn turtle_has_machine() {
        let turtle = Ontology::demo_plant().to_turtle();
        assert!(turtle.contains("forta:filler1 a forta:Machine"));
        assert!(turtle.contains("forta:partOf forta:ws1"));
    }

    #[test]
    fn remove_needs_empty_branch() {
        let mut ontology = Ontology::demo_plant();
        assert!(matches!(
            ontology.remove_concept("filler1"),
            Err(OntologyError::HasChildren(_))
        ));
        assert!(ontology.remove_concept("filler1.temp").is_ok());
        assert!(ontology.get("filler1.temp").is_none());
    }

    #[test]
    fn remove_drops_its_relations() {
        let mut ontology = Ontology::demo_plant();
        ontology
            .add_relation(Relation {
                from: "filler1.temp".to_string(),
                predicate: "locatedIn".to_string(),
                to: "line1".to_string(),
            })
            .unwrap();
        ontology.remove_concept("filler1.temp").unwrap();
        assert!(ontology.relations.iter().all(|item| item.from != "filler1.temp"));
    }

    #[test]
    fn rename_and_unknown_cases() {
        let mut ontology = Ontology::demo_plant();
        ontology.rename_concept("filler1", "Filler A").unwrap();
        assert_eq!(ontology.get("filler1").unwrap().label, "Filler A");
        assert!(ontology.rename_concept("nope", "x").is_err());
        let missing = Relation {
            from: "a".to_string(),
            predicate: "hasPart".to_string(),
            to: "b".to_string(),
        };
        assert_eq!(ontology.remove_relation(&missing), Err(OntologyError::UnknownRelation));
    }
}
