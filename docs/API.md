# API

Version 0.2. Base path `/v1`. Bodies are JSON. Errors reply `{"error": "text"}`.

## Authentication

Send `Authorization: Bearer <token>` on every `/v1` call.

| Token | Allowed |
| --- | --- |
| `API_TOKEN` | all methods |
| `READ_TOKEN` | GET only, other methods reply 403 |
| none or wrong | 401 `token needed` |

With `AUTH_DISABLED=1` no header is needed and `GET /v1/me` replies role `open`.

## Routes

| Method and path | Role | Purpose | Replies |
| --- | --- | --- | --- |
| GET /healthz | none | liveness | 200 `ok` |
| GET /v1/me | any | role of the token | `{"role":"writer"\|"reader"\|"open"}` |
| GET /v1/ontology | any | concepts and relations | object |
| GET /v1/ontology.ttl | any | Turtle export | text/turtle |
| POST /v1/concepts | writer | add concept `{id,kind,label,parent}` | 201, 400 bad id, label or parent rule, 400 duplicate |
| PATCH /v1/concepts/{id} | writer | rename `{label}` | 204, 404, 400 empty label |
| DELETE /v1/concepts/{id} | writer | remove concept and its relations | 204, 404, 409 has children, 409 used by a mapping |
| POST /v1/relations | writer | add `{from,predicate,to}` | 201, 400 unknown concept or predicate |
| DELETE /v1/relations | writer | remove, same body | 204, 404 |
| GET /v1/mappings | any | list rules | array |
| POST /v1/mappings | writer | add rule | 201, 400 unknown concept or min above max, 409 pattern exists |
| PUT /v1/mappings?pattern=P | writer | replace rule with pattern P | 204, 400, 404, 409 new pattern exists |
| DELETE /v1/mappings?pattern=P | writer | remove | 204, 404 |
| POST /v1/mappings/suggest | writer | `{tag}` to hints | array of `{kind,quantity,unit,score,reason}` |
| POST /v1/readings | writer | push raw readings, max 5000 | `{accepted,unmapped[],errors[]}` |
| GET /v1/readings/latest | any | newest value per concept | array of normalized readings |
| GET /v1/readings/history?concept=ID | any | up to 200 points, oldest first | array `{timestamp_ms,value}` |
| GET /v1/tags/unmapped | any | tags with no rule, most seen first | array `{tag,count,last_ms,source}` |
| DELETE /v1/tags/unmapped | writer | clear the list | 204 |
| GET /v1/sources | any | specs with status, MQTT password masked | array |
| POST /v1/sources | writer | add and start | 201, 400 validation, 409 id exists |
| PUT /v1/sources/{id} | writer | replace and restart | 204, 400 id mismatch or validation, 404 |
| DELETE /v1/sources/{id} | writer | stop and remove | 204, 404 |

## Bodies

Concept kinds: `site, area, production_line, workstation, machine, parameter, counter, alarm, state, material, operation, product`.
Predicates: `hasPart, hasParameter, produces, consumes, precedes, locatedIn`.

Tag rule:

    {"pattern":"Filler1_Temp*","concept_id":"filler1.temp","quantity":"temperature",
     "unit_in":"F","unit_out":"C","scale":1.0,"offset":0.0,"min":0,"max":100}

Quantities: `temperature, pressure, speed, count, boolean, generic`. `min` and `max` are optional. A value outside the range is stored with quality `out_of_range`.

Raw reading:

    {"source":"plc1","tag":"Filler1_Temp_PV","value":{"type":"float","value":150.0},"timestamp_ms":1700000000000}

Value types: `bool, int, float, text, registers`.

Source specs share `id` (letters, digits, dash, underscore, max 64), `enabled` (default true), `kind`, `name`, `interval_ms` (100 to 3600000).

| Kind | Extra fields |
| --- | --- |
| modbus | `address` host:port, `unit_id` (default 1), `points[{tag,start,count}]` count 1 to 125 |
| mqtt | `address`, `topics[]`, `client_id`, `username`, `password` |
| sim | `tags[{tag,mode,base,amplitude,period}]`, mode `wave`, `counter` or `flag` |

Status object: `{state,polls,readings,errors,last_ok_ms,last_error}`.

## Example for a MES client

    curl -H "Authorization: Bearer $READ_TOKEN" http://host:8080/v1/readings/latest

Expected: an array like `[{"concept_id":"filler1.temp","tag":"Filler1_Temp_PV","value":65.5,"unit":"C","timestamp_ms":1700000000000,"quality":"good"}]`.

## Analytics (read only, version 0.3)

Read token or write token. Numbers come from the in memory history (200 points per concept).

| Method and path | Query | Purpose |
| --- | --- | --- |
| GET /v1/analytics/health | none | Plant score, counts per band, every machine with score, status, worst parameter and time to limit (`eta_ms`) |
| GET /v1/analytics/concepts | `limit` (default 25) | Parameters ranked by score with trend, spikes, shift and ETA |
| GET /v1/analytics/series | `concept` (required), `horizon` (1 to 200) | History, forecast with 80 percent band, anomaly indexes, shift index, limits. 404 for an unknown concept, 400 for a bad horizon |

Example: `curl -H "Authorization: Bearer $READ_TOKEN" "http://localhost:8080/v1/analytics/series?concept=a2l1w1m1.temp&horizon=60"`.
