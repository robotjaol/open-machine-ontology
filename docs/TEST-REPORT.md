# Test report: FORTA Machine Ontology

Version 0.2. Run on the authoring machine (Linux, Rust debug build, Chromium via Playwright). Every row below was executed in that run. Nothing was run against real hardware or Docker.

## Summary

| Suite | Command | Result |
| --- | --- | --- |
| Core unit tests | `cargo test -p ontology-core` | 55 passed (16 are analytics) |
| Acquire unit tests | `cargo test -p ontology-acquire` | 16 passed |
| Server unit tests | `cargo test -p ontology-server --lib` | 8 passed |
| Server analytics tests | `tests/analytics.rs` | 7 passed |
| Server API tests | `tests/api.rs` | 14 passed |
| Server auth tests | `tests/auth.rs` | 4 passed |
| Server source tests | `tests/sources.rs` | 4 passed |
| Web typecheck and build | `npm run build` | passed |
| Browser end to end | `python3 e2e/ontology.py` | 31 checks, 0 failed |
| Browser Insights page, heavy data | `python3 e2e/insights.py` | 12 checks, 0 failed |

Total automated: 108 Rust tests (release build run) and 43 browser checks.

## Test cases

| # | Case | Expected | Actual | Result |
| --- | --- | --- | --- | --- |
| 1 | Health route without token | 200 `ok` | 200 `ok` | pass |
| 2 | No token, wrong token, empty token on `/v1` | 401 | 401 | pass |
| 3 | Read token on GET | 200 | 200 | pass |
| 4 | Read token on POST and DELETE | 403 | 403 | pass |
| 5 | Write token on `/v1/me` | 200 | 200 | pass |
| 6 | Server start without token | exit code not 0 | not 0 | pass |
| 7 | Server start with 5 character token | exit code not 0 | not 0 | pass |
| 8 | Token compare, equal, different, longer, empty | only equal is true | as expected | pass |
| 9 | Rename concept | 204 and new label in ontology | as expected | pass |
| 10 | Delete concept with children | 409 | 409 | pass |
| 11 | Delete concept used by mapping | 409 | 409 | pass |
| 12 | Delete free concept, then again | 204, then 404 | 204, 404 | pass |
| 13 | Concept id with a space, empty label | 400 | 400 | pass |
| 14 | Add and delete relation, delete again | 201, 204, 404 | 201, 204, 404 | pass |
| 15 | Duplicate mapping pattern | 409 | 409 | pass |
| 16 | Replace mapping, min above max | 204, then 400 | 204, 400 | pass |
| 17 | Delete mapping, then again | 204, 404 | 204, 404 | pass |
| 18 | Ingest 212 F with Celsius rule | 100.0 C | 100.0 within 1e-9 | pass |
| 19 | Unknown tag counted, later cleared by a new rule | count 2, then empty | as expected | pass |
| 20 | History keeps order, unknown concept returns empty | ordered list, empty list | as expected | pass |
| 21 | History ring buffer cap | 200 points, oldest dropped | 200, first timestamp 50 | pass |
| 22 | Source CRUD and validation | 201, 409, 400, 204, 404 | as expected | pass |
| 23 | MQTT password masked, kept on save with mask | no secret in output, stored value kept | as expected | pass |
| 24 | Simulator source to latest reading | reading for `filler1.temp`, state running | as expected | pass |
| 25 | Modbus source, fake device | 1500 registers x 0.1 = 150 | 150 | pass |
| 26 | MQTT source, fake broker, 212 F | 100 C stored | 100 within 1e-9 | pass |
| 27 | Unreachable Modbus source | state `error`, last error set | as expected | pass |
| 28 | Disabled source | state `disabled`, 0 polls | as expected | pass |
| 29 | Snapshot survives restart (unit) | renamed concept and rules back | as expected | pass |
| 30 | Broken data file | error, not an empty start | error | pass |
| 31 | Browser: token form, wrong token, right token | alert, then Overview | as expected | pass |
| 32 | Browser: add, disable, delete source | rows change | as expected | pass |
| 33 | Browser: invalid source id | server message in a toast | as expected | pass |
| 34 | Browser: map unmapped tag, edit range, delete mapping | list updates each step | as expected | pass |
| 35 | Browser: add, rename, delete concept, refused delete with children | list updates, error toast | as expected | pass |
| 36 | Browser: add and delete relation | table updates | as expected | pass |
| 37 | Browser: graph node details | side panel shows id | as expected | pass |
| 38 | Browser: live trend line | trend svg appears | as expected | pass |
| 39 | Browser: dark theme, reload keeps page and token, sign out | as named | as expected | pass |
| 40 | Browser: read token hides edit buttons | no Add or Delete buttons | none found | pass |
| 41 | Browser: restart keeps mappings, sources, concept edits | data present after restart | present | pass |

## Defects found during testing and fixed

| Defect | Found by | Fix |
| --- | --- | --- |
| UI parsed an empty 201 body as JSON, so a saved item looked like a failure and the dialog stayed open | browser test | `api()` reads text and parses only when not empty |
| Graph was wider than its panel, so the deepest nodes (equipment parts) sat off screen until scrolled | screenshot review | SVG now scales to the panel width with a viewBox. Text is smaller on deep trees. |
| Two test assertions matched text inside dropdown options | browser test | assertions limited to table cells (test fix, not product) |

## Not tested

| Item | Why | Risk |
| --- | --- | --- |
| Real Modbus device | no hardware | word order and timing unknown |
| Real MQTT broker (Mosquitto, EMQX) | none available offline | CONNACK, keep alive and large payload behavior unknown |
| Docker build and compose | no Docker daemon | image or health check may fail |
| Load and soak | one timed run on heavy data (see docs/05-testing.md), no soak | single run numbers only, not a capacity claim |
| Accessibility audit | no tool run | keyboard path checked only on dialogs and graph nodes by design, not by audit |
| Other browsers | only Chromium | layout or dialog differences |
| Reconnect after broker restart | not scripted | source shows `error` then relies on next poll |

## Remaining issues

1. MQTT password is stored in plain text in the data file.
2. History is lost on restart.
3. One lock around the store, no measured limit.

## Insights and heavy data

| Item | Result |
| --- | --- |
| First detector version | 14 recent anomalies on healthy waves, 32 of 32 machines in risk or watch, planted drift not ranked first. Rebuilt with neighbour median residuals, a step statistic and an OLS t test. |
| Final result on heavy demo | 28 ok, 2 watch, 2 risk. Lowest machine `a4l1w1m2` (current drift). Vibration spikes on `a3l2w1m2` in risk. Temperature drift on `a2l1w1m1` in watch. |
| Test fix | A +6 step on a strong wave is not detectable. The unit test uses a gentle wave and the limit is documented. |
| Timing | See docs/05-testing.md. Release build, single run. |

Known limits of this evidence: planted faults on synthetic data, no real plant, no false alarm rate on real data.

## UI redesign (version 0.4)

| Item | Result |
| --- | --- |
| Type check, build | Pass. JS 332.11 kB (101.66 kB gzip) |
| Tests after redesign | Pass: Rust workspace tests, 31 browser checks and 12 Insights checks |
| Overflow at 375 px | 0 px on all 7 pages |
| Reduced motion | Remaining animations last 0.001 ms |
| Contrast | Lowest pair 4.83:1, all pass WCAG AA for normal text |
| E2E change | Theme and sign out buttons are icon buttons now. Tests find them by aria label. |

Not tested: screen reader, Firefox, Safari, full axe audit, chart color blind simulation. Count up of numbers changes text for about 600 ms after load.
