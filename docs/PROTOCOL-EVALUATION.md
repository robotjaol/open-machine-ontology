# Protocol and standard evaluation

Version 0.2. Labels: [fact] checked in a source or in this code, [inference] reading of facts, [opinion] a choice.
No external source was fetched for this document. Check the standards text before a design freeze.

## Summary

| Item | Role | Decision | State in code |
| --- | --- | --- | --- |
| ISA 95 equipment hierarchy | Structure of the registry | Adopt | Implemented as parent rules |
| Modbus TCP | Register reads from PLCs and meters | Adopt, first source | Implemented, fake device tested |
| MQTT 3.1.1 | Event feed from gateways | Adopt | Implemented, fake broker tested |
| OPC UA | Typed variables, units, browse | Adopt next, adapter | Not implemented |
| RDF, Turtle | Interchange of the registry | Adopt for export | Export only |
| OWL and reasoning | Inference over the registry | Defer | Not implemented |
| Knowledge graph store | Query over many plants | Defer | Not implemented |

## ISA 95

[fact] The hierarchy in `model.rs` uses Site, Area, Production Line, Workstation, Machine. Equipment parts (Parameter, Counter, Alarm, State) attach under Machine or Workstation.
[inference] ISA 95 part 2 defines more levels and many attributes. This registry uses only the five levels and a generic set of parts.
[opinion] Strict parent rules catch most mapping mistakes early, for example a Parameter placed under a Site.

## Modbus TCP

[fact] Reads holding registers with function 3. One request per point, 2 second timeout, device exception codes are reported as errors.
[inference] Register meaning (type, word order, scale) is not in the protocol. This pack handles it with `scale`, `offset` and the 1 or 2 register rule in `normalize`. A float32 split over two registers needs a rule extension.
Risk: no real PLC was tested. Test word order and unit id on the target device.

## MQTT

[fact] MQTT 3.1.1 client built from packet codecs. CONNECT with optional user and password, SUBSCRIBE at QoS 0, PUBLISH parsed (QoS above 0 packet ids are skipped), PINGREQ for keep alive.
[fact] The topic becomes the tag. The payload becomes a number, boolean, text, or the `value` field of a JSON object.
[inference] Sparkplug B payloads are protobuf and are not decoded. A bridge that republishes plain values is needed.
Not covered: TLS, QoS 1 and 2 acknowledgements, persistent sessions, MQTT 5.

## OPC UA

[inference] OPC UA is the best source for meaning because variables carry data type and engineering unit, and nodes can be browsed. It would shorten mapping work a lot.
[opinion] Build it as one more `SourceKind` using a maintained Rust client, after Modbus and MQTT proved themselves on a real plant. Needed: endpoint URL, security policy, certificate handling, node id list or browse, subscription instead of polling.
Why not now: certificate trust and security policy setup cannot be tested without a server, and a simulated server would not prove the hard parts.
Acceptance for the adapter: read 3 typed variables with units from an OPC UA test server, map them with zero manual unit typing, survive a server restart.

## RDF, OWL and knowledge graphs

[fact] `to_turtle` writes each concept as an individual typed by its kind (for example `forta:filler1 a forta:Machine`) with `rdfs:label`, `forta:partOf` for the parent, and one triple per relation, under one `forta:` prefix. There is no class hierarchy or axioms.
[inference] For one plant, a typed graph with strict rules gives most of the value. OWL reasoning (class inference, consistency checks) pays off when several models are merged, for example equipment from different vendors.
[opinion] Keep Turtle export as the interchange point. Add SHACL style validation before OWL reasoning, because shape checks are simpler and give the same guard against bad data. A graph database is useful when queries cross plants or time, which needs the time series work first.

## Simulation when hardware is missing

[fact] The `sim` source produces wave, counter and flag values on any tag name. The demo seed runs it. Fake Modbus and MQTT devices exist in `tests/sources.rs` and can be reused as test servers.
Limit: a simulator proves the data path, not device behavior such as word order, disconnects and slow answers.

## Open items

- [x] Number of tags per machine and update rate in the target plant
- [x] Real PLC model for a Modbus test
- [x] OPC UA server available for adapter tests
