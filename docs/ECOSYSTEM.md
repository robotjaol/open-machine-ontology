# FORTA ecosystem map

Three separate products. Each runs alone. They meet at the API.

    Machine Ontology (Rust, port 8080)     names and cleans machine values
            |  POST /v1/mes/readings
            v
    Open ERP and MES (TypeScript, port 8082)   orders, stock, machines, OEE, feedback
            |  company and order facts
            v
    Open CRM and Lead Hunter (TypeScript, port 8081)   leads, deals, funnel

| From | To | Contract | Status |
| --- | --- | --- | --- |
| Machine Ontology | ERP and MES | Normalized readings: concept_id, value, unit, timestamp_ms. The ERP machine field `ontology_id` matches the concept id prefix. | Works. Tested by hand with the demo scripts. |
| ERP and MES | CRM | Won deal to sales order, shipped order to company history | Not built |
| CRM | ERP and MES | Company id shared as customer id | Not built |

Shared parts still to build: one sign in service with roles, one event bus, one analytics store.
Until then each product has its own database and its own role list.

Ports: ontology 8080, CRM 8081, ERP and MES 8082.
