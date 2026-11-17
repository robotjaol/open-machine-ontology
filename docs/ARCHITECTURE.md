# Architecture

Version 0.2

## Crates

    ontology-core      pure logic, no network
      model            concepts, relations, hierarchy rules, add, remove, rename, Turtle
      normalize        value to number, scale, offset, units, range check
      rules            star pattern match
      suggest          name based hints
      modbus           Modbus TCP frame build and parse
      mqtt             MQTT 3.1.1 packet build and parse (CONNECT, SUBSCRIBE, PUBLISH, PINGREQ)
      sim              demo readings
    ontology-acquire   Source trait, SourceSpec config, Modbus, MQTT and simulator sources
    ontology-server    axum routes, auth, store, source runner, static files
    web                React screens

## Data flow

    source loop --poll--> RawReading[] --ingest_from--> find rule --> normalize --> Store.remember
    POST /v1/readings ---------------^                       |
                                                             +--> no rule: Store.unmapped counter

1. A source loop polls on its interval. `POST /v1/readings` feeds the same function.
2. `ingest_from` takes the write lock once per batch. An exact pattern wins over a star pattern.
3. A good reading updates `latest[concept]` and appends to a ring buffer of 200 points per concept.
4. A tag with no rule increments `unmapped[tag]` with source name and time. Creating a rule that matches removes it from the list on the next reading.

## Shared state

`Store` sits behind one `RwLock`. Handlers hold the lock for short, non blocking work only. Source loops never hold it across a network call.

| Field | Persisted | Content |
| --- | --- | --- |
| ontology | yes | concepts and relations |
| rules | yes | tag rules |
| sources | yes | source specs (MQTT password included) |
| latest, history, status, unmapped | no | runtime values, rebuilt after restart |

## Source runner

`Runner` keeps one tokio task per enabled source. `start` aborts any old task for the id, then spawns the loop. `remove` aborts and forgets status. Status values:

| State | Meaning |
| --- | --- |
| starting | task spawned, no poll finished |
| running | last poll succeeded and every reading normalized |
| degraded | last poll succeeded but at least one reading failed to normalize |
| error | last poll failed (connection, timeout, bad frame, broker refusal) |
| disabled | spec has `enabled: false`, no task |

The MQTT source connects, subscribes, collects publishes for one interval, then returns them. It reconnects on the next poll. Each Modbus poll opens a TCP connection with a 2 second timeout.

## Security model

- Every `/v1` route passes `auth::guard`. `/healthz` is open for container checks.
- `API_TOKEN` (min 16 characters) grants read and write. `READ_TOKEN` grants GET only.
- Token compare does not stop at the first different byte.
- The server exits at start when `API_TOKEN` is missing, unless `AUTH_DISABLED=1`. It also exits for a short token or a `READ_TOKEN` without `API_TOKEN`.
- `GET /v1/sources` masks the MQTT password. A PUT that sends the mask keeps the stored password.
- The browser keeps the token in `sessionStorage` and sends it as a bearer header.

## Persistence

`DATA_FILE` holds a JSON snapshot. Each change writes `file.tmp`, then renames it over the file, so a crash leaves the old or the new file. A broken file stops start with an error rather than starting empty. Without `DATA_FILE` the server runs in memory.

## Decisions

| Decision | Reason | Cost |
| --- | --- | --- |
| Hand written Modbus and MQTT codecs | No dependency, bytes testable | QoS 0 only for MQTT, no TLS, no retained message handling beyond normal publish |
| JSON snapshot, not a database | Single binary, no setup | One writer, whole file rewrite per change |
| Ring buffer history | Bounded memory | 200 points per concept, lost on restart |
| One RwLock | Simple and correct for the load | Not meant for thousands of tags per second |

## Analytics layer (version 0.3)

- `ontology-core/src/analytics.rs`: pure functions, no I/O, 16 unit tests.
- `ontology-server/src/analytics.rs`: three handlers read the shared store under its lock, copy the series, release the lock, then compute.
- `ontology-acquire`: new `SimMode::Drift` so the live demo continues the planted drift.
- `ontology-server/src/demo.rs`: `DemoMode {Off, Small, Heavy}` from `SEED_DEMO` (`1` small, `heavy` heavy). Fixed seed (mulberry32, 20260).

Decisions:

- Robust statistics (median, MAD) instead of mean and standard deviation, because one spike should not hide the next.
- No model training here. Machine data has few labels, so rules with printed formulas are easier to check on site than a model.
- Compute per request. Heavy data (160 series) answers in about 7 ms in the release build, so no cache is needed yet.
