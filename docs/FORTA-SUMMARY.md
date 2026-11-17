# FORTA open source MVPs: technical summary

Version 0.2. Three projects, each in its own folder with its own README, LICENSE, install guide, API, database or architecture notes, test report and roadmap.

Labels: [fact] checked in code or in a test run, [inference] reading of facts, [opinion] a choice.

## 1. What is in the three packs

| Pack | Folder | Stack | Port | Purpose |
| --- | --- | --- | --- | --- |
| Open ERP, Feedback, MES | FORTA-ERP-MES | TypeScript, Hono, PostgreSQL, React | 8082 | Items, BOM, stock ledger, production orders with approval, quality, machines, OEE, feedback |
| Open CRM, Lead Hunter | FORTA-OPEN-CRM | TypeScript, Hono, PostgreSQL, React | 8081 | Companies, contacts, deals, tasks, interactions, lead import with scoring, dedupe, convert |
| Machine Data to Ontology | FORTA-MACHINE-ONTOLOGY | Rust (axum, tokio), React | 8080 | Equipment registry, tag mapping, Modbus TCP, MQTT, simulator, live values, Turtle export |

## 2. Architecture

    Machines / PLC / gateways
        | Modbus TCP, MQTT, simulator
        v
    FORTA-MACHINE-ONTOLOGY  (registry, mapping, units, live store)
        | HTTP JSON (POST /v1/mes/readings, script today)
        v
    FORTA-ERP-MES  (orders, stock, OEE, feedback)

    FORTA-OPEN-CRM  (standalone, shares the same auth and UI approach)

[fact] The ontology pack does not push to the ERP. `scripts/send-ontology-readings.sh` in the ERP pack does the copy by polling. A built in poller is on the roadmap.

## 3. Technical decisions

| Decision | Reason | Cost |
| --- | --- | --- |
| TypeScript and Hono for ERP and CRM | One language for server and web, small code, easy to change | Slower than Rust, not a problem at CRUD scale |
| PostgreSQL with plain SQL migrations | Standard, no ORM lock in | Hand written queries |
| PGlite for tests and for the no `DATABASE_URL` mode | Real Postgres SQL without a server | Not the same as a server, untested on one |
| Stock as a ledger, OEE computed on read | History cannot drift from a stored total | Cost grows with data size, not measured |
| Own auth: scrypt, HMAC signed 12 hour tokens, 5 failure lockout | No external service needed | No SSO, no email reset |
| Roles checked on the server | Hidden buttons are not security | Fixed role sets |
| Rust for the ontology pack | Protocol code and a long running process | Longer build, hand written Modbus and MQTT codecs |
| Hand written Modbus TCP and MQTT 3.1.1 | No heavy dependency, small and testable | Modbus function 3 only. MQTT subscribe at QoS 0, no TLS, no QoS 1 or 2 acknowledgements, no MQTT 5 |
| JSON snapshot file for ontology state | Simple, no database to run | One writer, history not stored |
| Bearer tokens for the ontology API | Write token and optional read token | Shared secret, no user accounts |

## 4. Protocol and standard evaluation (Project C)

| Item | Decision | State |
| --- | --- | --- |
| ISA 95 hierarchy | Adopt | Five levels with parent rules |
| Modbus TCP | Adopt | Implemented, tested on a fake device |
| MQTT 3.1.1 | Adopt | Implemented, tested on a fake broker |
| OPC UA | Adopt next | Not implemented |
| RDF and Turtle | Adopt for export | Export only, individuals without axioms |
| OWL and reasoning | Defer | Not implemented |
| Knowledge graph store | Defer | Not implemented |

Detail and risks are in FORTA-MACHINE-ONTOLOGY/docs/PROTOCOL-EVALUATION.md. [fact] No external source was fetched for that evaluation, so check the standards text before a design freeze. Where hardware is not available the simulator source (`kind: sim`) produces readings, and the fake Modbus device and fake MQTT broker in the tests exercise the real codecs.

## 5. Test evidence

[fact] From the run that produced these packs.

| Pack | Server tests | Web tests | Browser checks | Build and typecheck |
| --- | --- | --- | --- | --- |
| ERP and MES | 57 passed | 7 passed | 20 passed | passed |
| CRM | 54 passed | none | 23 passed | passed |
| Ontology | 78 Rust tests passed (39 core, 15 acquire, 6 server unit, 14 API, 4 auth, 4 sources) | none | 31 passed | passed |

Case by case tables are in each `docs/TEST-REPORT.md`.

## 6. Known limitations

| Limit | Effect |
| --- | --- |
| Docker image and compose files were never built (no Docker daemon in the build environment) | Build once and run `/healthz` before relying on them |
| Tests never ran against a PostgreSQL server | A SQL difference between PGlite and Postgres is possible |
| No real PLC, gateway or broker was tested | Word order, unit id and broker behavior need a check on site |
| OPC UA not implemented | Plants that expose only OPC UA need the adapter first |
| ERP order numbers come from a row count | Two parallel creates collide and the second fails, retry works |
| ERP output reporting may drive stock negative | Reply lists the items, no hard stop setting yet |
| CRM web has no unit tests | Browser test is the only UI guard |
| No accessibility audit tool was run | Labels, native dialogs and focus handling exist, WCAG not verified |
| MQTT password is stored in plain text in the ontology data file | Protect the file, or use a broker account with low rights |
| Ontology to ERP link is a script | No push, no retry queue |
| Audit logs store actions, not before and after values | Old values cannot be restored from the log |
| No compliance claim | Nothing here is certified for ISA 95, IEC 62443, ISO 27001 or any regulation |

## 7. Recommended next milestones

| # | Milestone | Done when |
| --- | --- | --- |
| 1 | Trial setup on real PostgreSQL and Docker for ERP and CRM | Both containers pass `/healthz`, acceptance tests in each `05-testing.md` pass |
| 2 | One real machine through the ontology pack | A real Modbus register shows on the Live page with the right unit |
| 3 | Ontology poller into ERP | A temperature from the simulator shows on a machine page without a script |
| 4 | Sequence based order numbers in ERP | 20 parallel creates give 20 distinct numbers |
| 5 | OPC UA adapter | A browse and read against an open62541 test server works |
| 6 | Accessibility pass | Automated audit and keyboard pass on all three web apps |
| 7 | CRM scoring weights per profile | Two profiles score one lead differently |

## 8. How to run

Each pack has `docs/INSTALL.md`. Short form:

| Pack | Command |
| --- | --- |
| ERP, CRM | `cd server && npm install && ADMIN_PASSWORD=<10+ chars> AUTH_SECRET=<random> SEED_DEMO=1 WEB_DIR=../web/dist npm start`, after `cd web && npm install && npm run build` |
| Ontology | `API_TOKEN=<16+ chars> cargo run -p ontology-server` after `cd web && npm install && npm run build` |
| Any pack with Docker | `docker compose up --build` after copying `.env.example` to `.env` |

## Insights (version 0.3)

Rust analytics (spike, level shift, drift, forecast, time to limit, health score) with three routes and an Insights page. Heavy demo of 32 machines with five planted faults: `SEED_DEMO=heavy`. About 7 ms per health call in the release build.
