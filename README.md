# FORTA Machine Ontology

Turns raw machine tags into named, typed, unit checked values that a MES can read.
A tag like `Filler1_Temp_PV` in Fahrenheit becomes `filler1.temp` in Celsius,
placed inside a Site, Area, Line, Workstation, Machine tree.

Status: version 0.2 MVP. Version 0.1 was a starter. Every screen and every API route below is wired and tested (see docs/TEST-REPORT.md).
Not yet proven on a real plant device (see docs/ROADMAP.md).

## Screenshots

Taken from the running app with heavy synthetic data (`SEED_DEMO=heavy`), Chromium, 1440 by 900. Light and dark for every page are in `docs/screenshots/`.

Heavy demo data (`SEED_DEMO=heavy`): 32 machines in 4 areas, 317 concepts, 224 mapping rules, 160 parameter series with 200 history points each, one plant simulator running at 2 second ticks. Five faults are planted so the detectors have something to find. All synthetic.

![Animated tour of the Insights page](docs/screenshots/insights.gif)

![Insights, light theme: plant health, status by area, forecast](docs/screenshots/light-insights.png)

![Insights, dark theme](docs/screenshots/dark-insights.png)

![Overview, light theme](docs/screenshots/light-overview.png)

![ISA 95 hierarchy graph, folded at 317 concepts](docs/screenshots/light-graph.png)

![Live values with trend](docs/screenshots/light-live-values.png)

![Tag mapping rules](docs/screenshots/light-tag-mapping.png)

Mobile width (390 px):

![Dashboard at phone width](docs/screenshots/mobile-dashboard.png)

![Insights at phone width](docs/screenshots/mobile-insights.png)

## What you can do

| Area | Capability |
| --- | --- |
| Insights | Health per machine and plant, built into the binary: spike detection, level shift detection, drift test, Holt forecast with an 80 percent band and time to limit. Endpoints `/v1/analytics/health`, `/v1/analytics/concepts`, `/v1/analytics/series`. |
| Registry | Add, rename and delete concepts (ISA 95 levels, parameters, counters, alarms, states). Add and delete relations. Export Turtle. |
| Data sources | Add, edit, enable, disable and delete Modbus TCP, MQTT and simulator sources. Live state, counters and last error per source. |
| Tag mapping | Pattern to concept rules with scale, offset, units and valid range. Name based hints. Unmapped tag list with a one click Map action. |
| Live values | Latest normalized value per concept with a trend line from the last 200 points. |
| Graph | Hierarchy and relations drawn as a diagram. Select a node for details. |
| MES API | `GET /v1/readings/latest`, `GET /v1/readings/history`, `GET /v1/ontology`, `GET /v1/ontology.ttl` with a read only token. |
| Security | Bearer tokens (write and read only), constant time compare, server refuses to start without a token. |
| Persistence | JSON snapshot of ontology, mappings and sources survives restart. |

## Interface

Light and dark themes, Geist font, command palette (Ctrl K), animated numbers, skeleton loading, and chart tooltips with a table view. Motion uses 100 to 300 ms and respects `prefers-reduced-motion`. No horizontal overflow at 375 px on any page. Details and check results: docs/UI-DESIGN.md.

## Stack decision

| Part | Choice | Reason |
| --- | --- | --- |
| Core and server | Rust (axum, tokio) | One binary near the machines, strong types for unit logic |
| Protocol clients | Hand written Modbus TCP and MQTT 3.1.1 codecs | No client dependency, small and testable against fake devices |
| UI | Web (React, Vite, Tailwind) | Mapping is table and tree work. Served by the same binary. |
| Desktop app | Not used | A browser on the plant network is enough |

## Quick start (no hardware needed)

1. Install Rust 1.80 or newer and Node 22.
2. Build the UI: `cd web && npm install && npm run build && cd ..`
3. Run the server with a demo plant and a simulator:

       API_TOKEN=change-me-write-token SEED_DEMO=1 DATA_FILE=./data/ontology.json cargo run -p ontology-server

4. Open http://localhost:8080 and paste the token.
5. Expected: Overview shows 10 concepts, 2 mappings and 1 source running. Live values shows temperature and pressure with trend lines. Tag mapping lists `Filler1_Spare_7` as unmapped.

For local work without a token set `AUTH_DISABLED=1` instead of `API_TOKEN`. Never do this on a shared network.

Heavy demo for charts and detectors: replace `SEED_DEMO=1` with `SEED_DEMO=heavy`. Expected on the Insights page: 32 machines, 28 ok, 2 watch, 2 risk. The lowest score is `a4l1w1m2` (motor current drifting toward its lower limit, about 52). `a3l2w1m2` (vibration spikes) is also in the risk band and the planted temperature drift on `a2l1w1m1` is in the watch band. The release build answered `/v1/analytics/health` in about 7 ms with about 6.7 MB resident memory on the authoring machine.

## Test

    cargo test --workspace
    cd web && npm run build
    python3 e2e/ontology.py        # needs playwright and a built UI
    python3 e2e/insights.py        # Insights page, starts own heavy server

## Docker

    cp .env.example .env           # edit values
    docker compose up --build

Docker files were written but not run in the authoring environment (no Docker daemon). Run once and confirm the health check turns healthy.

## Documents

| File | Content |
| --- | --- |
| docs/INSTALL.md | Install, run, configure |
| docs/ARCHITECTURE.md | Crates, data flow, concurrency, persistence |
| docs/API.md | Every route with role, body and replies |
| docs/UI-DESIGN.md | Tokens, motion rules, components, UI checks |
| docs/FEATURES.md | Feature list with where to find each |
| docs/PROTOCOL-EVALUATION.md | ISA 95, OPC UA, MQTT, Modbus, RDF, OWL, knowledge graph |
| docs/TEST-REPORT.md | Executed tests with results and remaining issues |
| docs/ROADMAP.md | Known limitations and next milestones |
| CONTRIBUTING.md | How to work on the code |

## Limits (short)

- UI checks ran in Chromium only. No screen reader run, no full axe audit, no Safari or Firefox pass.
- Modbus and MQTT clients were tested against fake devices only. Test on a real device before a trial.
- OPC UA is not implemented. It is evaluated in docs/PROTOCOL-EVALUATION.md.
- Storage is a JSON file, one writer. Not a database and not a time series store.
- One shared token pair. No per user accounts and no audit log in this pack.
- No TLS in the binary. Put a reverse proxy in front outside a trusted network.
- Insights are statistical rules on synthetic data with planted faults. A weak level shift inside a strong cycle is not detected, and the health score is a heuristic: 100 minus penalties for spikes, a shift, drift and a short time to limit. It is not a failure probability. Tune the limits on your own history.
- The heavy demo keeps its history in memory and the JSON snapshot. It is a demo, not a time series store.
