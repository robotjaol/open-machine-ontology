# Features

Status words: done means built and covered by a test named in docs/TEST-REPORT.md. Partial means a gap is listed.

| Feature | Status | Where | Note |
| --- | --- | --- | --- |
| Concept CRUD | done | Registry | Delete refused with children or mapping use |
| Relation add and delete | done | Registry | Six allowed predicates |
| ISA 95 parent rules | done | core `model.rs` | Site, Area, Line, Workstation, Machine, then values |
| Turtle export | done | Registry, `/v1/ontology.ttl` | Export only, no import |
| Modbus TCP source | partial | Sources | Holding registers. Fake device tested. No real PLC test. |
| MQTT 3.1.1 source | partial | Sources | QoS 0, user and password, no TLS. Fake broker tested. |
| Simulator source | done | Sources | Wave, counter and flag modes |
| Source add, edit, enable, delete | done | Sources | Restart of the loop on every save |
| Source health | done | Sources, Overview | State, counts, last error |
| Mapping CRUD | done | Tag mapping | Scale, offset, units, valid range |
| Name hints | done | Tag mapping dialog | Needs a person to accept |
| Unmapped tag workflow | done | Tag mapping | Count, source, Map action |
| Unit conversion | partial | core `normalize.rs` | Temperature C, F, K. Pressure kPa, bar, psi. Other quantities need equal units. Anything else is an error. |
| Live values and trends | done | Live values | Polls every 2 seconds |
| Graph | done | Graph | Static layout, no drag |
| Token auth, read only token | done | all `/v1` | Shared tokens, not per user |
| Persistence | done | `DATA_FILE` | Ontology, rules, sources |
| Light and dark theme | done | sidebar | Saved in browser |
| Keyboard use and focus | partial | all dialogs | Native dialog, visible focus. No screen reader audit. |
| Audit log | not built | | See ROADMAP |
| Time series store | not built | | Ring buffer only |
| OPC UA | not built | | See PROTOCOL-EVALUATION |
| Forward to ERP | not built | | MES pulls from the read API today |

## Insights (version 0.3)

Rust code in `ontology-core/src/analytics.rs`, no extra crate.

| Detector | Rule |
| --- | --- |
| Spike | Residual = value minus median of 4 neighbours. Flag when residual is above the limit in robust sigma (MAD based) |
| Level shift | Median of next 5 points minus median of previous 5, robust z above 6 |
| Drift | OLS slope over the last 60 points, drifting when the t value is above 8 in absolute value |
| Forecast | Holt linear trend, grid search of alpha and beta, 80 percent band (z = 1.2816) |
| Time to limit | Steps until the forecast crosses the range limit, shown only when drifting |
| Health score | 100 minus spikes in last 40 points (10 each, max 50), minus 25 for a shift in last 60, minus 25 for significant drift, minus up to 40 as the ETA falls inside 15 minutes. Machine = 0.75 x lowest parameter + 0.25 x mean. Bands: ok at 80 or more, watch at 60 or more, risk below 60 |

Demo data: `SEED_DEMO=heavy` loads 32 machines (4 areas, 2 lines, 2 stations, 2 machines), 5 parameters each, 317 concepts, 224 rules, 200 history points per parameter and a plant simulator. Five faults are planted: two temperature drifts, vibration spikes, a pressure step and a current drift. The simulator keeps drifting live (`drift` mode).

The graph page folds big trees (more than 60 concepts) and shows +N toggles with Expand all and Collapse all.

## Interface (version 0.4)

| Feature | Status |
| --- | --- |
| Design tokens, light and dark | Done |
| Command palette (Ctrl K) | Done |
| Animated numbers, stagger entry, skeleton loading | Done |
| Reduced motion support | Done |
| Mobile top bar with scrolling nav | Done |
| Screen reader and full axe audit | Not done |
