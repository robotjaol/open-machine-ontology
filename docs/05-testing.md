# Testing

Version 0.2

## Run everything

    cargo test --workspace
    cd web && npm run build
    python3 e2e/ontology.py

The browser test needs `pip install playwright`, `playwright install chromium` and a built UI. It starts its own server on port 8793 with a temporary data file and the debug binary (`cargo build -p ontology-server` first).

## Layers

| Layer | Where | What it proves |
| --- | --- | --- |
| Unit | `crates/*/src` | Codecs, units, matching, hierarchy rules, snapshot save and load |
| API | `crates/ontology-server/tests/api.rs` | Routes, status codes, validation, ingest, history |
| Auth | `tests/auth.rs` | Token and read only rules |
| Source | `tests/sources.rs` | Modbus and MQTT sources against fake devices, status values |
| Browser | `e2e/ontology.py` | Screens, dialogs, refusals, restart persistence, start rules |

Results and gaps: TEST-REPORT.md.

## Rule for new work

A route or screen is not done until a test covers success, bad input and a missing or read only token.

## Insights and heavy data (version 0.3)

| Layer | What is checked | Where |
| --- | --- | --- |
| Statistics | 16 tests: spikes, shift, drift, forecast band, ETA, health score bounds | `ontology-core/src/analytics.rs` |
| Demo | heavy plant size, demo rules point at real concepts, mode text parsing | `ontology-server/src/demo.rs` |
| API | planted faults rank first, nearest limit ranks worst, list sorted, series with forecast and spikes, shift found at index 140 to 170, bad requests, small demo has no analytics | `ontology-server/tests/analytics.rs` (7 tests) |
| Simulator | drift mode moves by slope per tick | `ontology-acquire` |
| Browser | Insights page and charts with heavy data | `python3 e2e/insights.py` (starts its own server with heavy data, needs a built web and `cargo build`) |

Timing, release build, heavy data, single run: `/v1/analytics/health` about 7.4 ms, `/v1/analytics/concepts?limit=50` about 7.6 ms, `/v1/analytics/series` about 0.6 ms, resident memory about 6.7 MB.
