# Research notes

Version 0.1. Owner: project maintainer. Labels: [fact] checked in a source, [inference] my reading, [opinion] a choice.

## Question

How can mixed machine data be identified, standardized and mapped to an industrial ontology that a MES can use?

## Reference projects

| Project | License | Finding | Use here |
| --- | --- | --- | --- |
| Carbon (robotjaol/carbon) | AGPL-3.0, commercial files in packages/ee | [fact] Has an `apps/mes` shop floor app and `apps/erp` with production, quality, inventory modules | Learn the ERP and MES split. Do not copy. |
| Open-MES | [x] not reviewed yet | The brief names it. It was not in the repository list given for this build. | Review before the SDD is frozen |
| sales-crm and Kaneo | MIT | [fact] Table patterns and a Hono API layout | Copy UI table code only (reference folder) |

## Standards

| Standard | Role in this project | Status in code |
| --- | --- | --- |
| ISA-95 equipment hierarchy | Site, Area, Production Line, Workstation, Machine levels | Used as the parent rules in `model.rs` |
| OPC UA information models | Source of typed variables and engineering units | Not implemented. Evaluated in PROTOCOL-EVALUATION.md. |
| RDF and OWL | Export and reasoning | Turtle export only. No reasoner. |
| Modbus TCP | Register reads | Client done, fake device tested |
| MQTT 3.1.1 | Event feed | Client done, fake broker tested. Sparkplug B not decoded. |

[inference] A small typed graph with strict parent rules gives most of the value before any OWL reasoning is needed.

## Findings that shape the design

1. [fact] Raw tags carry no meaning. Names differ per vendor. A mapping rule is the unit of work.
2. [inference] Name based hints cut manual typing but cannot be trusted alone. A person must accept each rule.
3. [fact] Units differ across machines (F or C, psi or bar). Normalization must happen before MES use.
4. [opinion] Keep the core free of network code so rules can be tested without a plant.

## Open items

- [x] Number of tags per machine in the target plant
- [x] Required update rate per tag
- Persistent store: JSON snapshot chosen for 0.2, database in ROADMAP M2
