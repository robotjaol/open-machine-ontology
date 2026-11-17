# Software Design Document

Version 0.1

## Decision: Rust, web UI

| Option | For | Against |
| --- | --- | --- |
| Rust core, web UI (chosen) | Single binary near the machines, strong types for unit logic, web needs no install | Fewer plant engineers know Rust |
| TypeScript everywhere | One language | Heavier runtime on edge boxes |
| Tauri desktop app | Local file access | Install per PC, no shared mapping |

[opinion] Mapping rules are shared team data, so a web UI on one server fits better than a desktop app.

## Structure

    ontology-core   pure logic, no network
      model         concepts, relations, rules of hierarchy, turtle
      normalize     value to number, scale, offset, units, range
      rules         star pattern match
      suggest       name based hints
      modbus        frame build and parse
      mqtt          MQTT 3.1.1 packet build and parse
      sim           demo readings
    ontology-acquire Source trait, SourceSpec config, Modbus, MQTT and simulator sources
    ontology-server axum routes, token auth, store with persistence, source runner, static files
    web             React screens

## Data flow

1. A source sends `RawReading` items to `POST /v1/readings`.
2. The server finds a `TagRule` for each tag.
3. `normalize` returns a `NormalizedReading` or an error text.
4. The newest value per concept is kept for `GET /v1/readings/latest`.

## Source adapters

| Adapter | Plan | Crate to evaluate |
| --- | --- | --- |
| Modbus TCP | Done. `ModbusSource` in ontology-acquire, holding registers, 2 second timeout | tokio TcpStream |
| OPC UA | Browse nodes, read engineering units and map to quantity. Not built, see PROTOCOL-EVALUATION.md | [x] choose a client crate |
| MQTT | Done. `MqttSource` with own MQTT 3.1.1 codec, QoS 0, topic becomes tag | none |
| Simulator | Done. `SimSource` wave, counter, flag | none |

Each adapter implements the `Source` trait, which yields `RawReading` items per poll. Sources are created through `POST /v1/sources`, stored in the snapshot and run by `Runner`. They call the same `ingest_from` function used by `POST /v1/readings`. See ARCHITECTURE.md. A failed poll is printed and retried on the next interval.

## Storage

Version 0.2 writes a JSON snapshot (`DATA_FILE`) of ontology, rules and sources after every change. Readings and history stay in memory. Next step: a database and a time series store, see ROADMAP.md milestone M2.

## Ontology model

Kinds: Site, Area, ProductionLine, Workstation, Machine, Parameter, Counter, Alarm, State, Material, Operation, Product.
Parent rules: Area under Site, Line under Area, Workstation under Line, Machine under Workstation or Line, Parameter, Counter, Alarm and State under Machine or Workstation.
Predicates: hasPart, hasParameter, produces, consumes, precedes, locatedIn.

## Known risks

| Risk | Effect | Action |
| --- | --- | --- |
| Hint picks wrong quantity | Wrong unit conversion | A person saves each rule. Range limits flag odd values. |
| JSON snapshot | One writer, history lost on restart | Database in milestone M2 |
| Shared tokens | No per user trace of changes | Per user login and audit in milestone M3 |
