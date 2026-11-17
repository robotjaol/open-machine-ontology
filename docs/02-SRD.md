# System Requirements Document

Version 0.1. Follows the shape of IEEE 29148: one statement per requirement, each testable.

## Functional

| ID | Requirement | Test |
| --- | --- | --- |
| F1 | The system shall reject a concept whose id already exists | model::duplicate_is_rejected |
| F2 | The system shall reject a concept whose parent kind breaks the plant hierarchy | model::bad_parent_kind_is_rejected |
| F3 | The system shall reject a relation with a predicate outside the allowed list | model::relation_needs_known_predicate |
| F4 | The system shall match a tag to a rule, exact pattern first, then star pattern | api::ingest_maps_and_normalizes |
| F5 | The system shall convert temperature (C, F, K) and pressure (kPa, bar, psi) | normalize tests |
| F6 | The system shall mark a value OutOfRange when outside min or max | normalize::range_is_checked |
| F7 | The system shall list tags without a rule in the ingest reply | api::ingest_maps_and_normalizes |
| F8 | The system shall decode a Modbus read holding registers reply and report device exceptions | modbus tests |
| F9 | The system shall export the ontology as Turtle | api::turtle_export_works |
| F10 | The system shall return hints from tag names | suggest tests |

## Non functional

| ID | Requirement | Status |
| --- | --- | --- |
| N1 | One static binary plus a web folder | Met |
| N2 | Ingest latency under [x] ms for [x] readings per batch | Not measured |
| N3 | Authentication on every route | Not met in 0.1 |
| N4 | Data survives restart | Not met in 0.1 |

## Interfaces

REST JSON, see docs/API.md. Turtle export at `/v1/ontology.ttl`.
