# Known limitations and roadmap

Version 0.2

## Known limitations

| Area | Limitation | Effect |
| --- | --- | --- |
| Hardware | Modbus and MQTT tested with fake devices only | Word order, timing and reconnect behavior unproven |
| Protocols | No OPC UA, no MQTT TLS, no Sparkplug B | See PROTOCOL-EVALUATION |
| Storage | JSON file, one writer, history in memory | No query by time range, history lost on restart |
| Security | Two shared tokens, no per user accounts, no audit log, no TLS in the binary | Cannot tell who changed a rule |
| Secrets | MQTT password is stored in plain text in the data file | Protect the file with OS permissions |
| Scale | One lock around the store | Not sized for thousands of tags per second. Not measured. |
| ERP link | MES reads the API. The server does not push to the ERP. | The ERP pack needs a small poller |
| UI | Graph has a fixed layout. No screen reader audit. | Large trees need scrolling |
| Docker | Image not built in the authoring environment | Confirm once |

## Roadmap

| Milestone | Content | Done when |
| --- | --- | --- |
| M1 plant trial | Real Modbus PLC and MQTT broker, tag list of one machine, word order options for 32 bit values | 24 hours without a lost source, values match the HMI within the rule range |
| M2 storage | PostgreSQL or SQLite for rules, sources and an audit table. Time series table for readings. | Restart keeps 7 days of history, every change has actor and time |
| M3 users | Per user login and roles like the ERP pack | Reader, editor and admin roles tested |
| M4 OPC UA | Adapter with browse and subscription | 3 typed variables with units mapped without manual units |
| M5 validation | Shape checks on the registry (required parts per machine type) | A machine without a state concept is reported |
| M6 ERP link | Forward normalized readings to the ERP `/v1/mes/readings` | A machine temperature shows in the ERP machine page |

## Added in version 0.3

- Insights page and three analytics routes, heavy demo plant, drift simulator mode, graph folding, `e2e/insights.py`.

## Insights limits and next steps

- Detectors were tuned on synthetic data with planted faults. A first version raised 14 false anomalies on healthy waves and marked 32 of 32 machines as risk or watch, so the rules were rebuilt. Expect to retune thresholds on real plant data.
- A weak level shift inside a strong cycle is not detected. This is documented in `analytics.rs`.
- History lives in memory (200 points) and is lost on restart.
- Next: alert rules and a push to the ERP pack, a store for longer history, per machine thresholds.
