#!/usr/bin/env bash
# send sample data
set -e
HOST="${HOST:-http://localhost:8080}"
AUTH=()
if [ -n "$API_TOKEN" ]; then
  AUTH=(-H "authorization: Bearer $API_TOKEN")
fi

# add temperature rule
curl -sf -X POST "$HOST/v1/mappings" "${AUTH[@]}" -H 'content-type: application/json' -d '{
  "pattern": "Filler1_Temp*", "concept_id": "filler1.temp", "quantity": "temperature",
  "unit_in": "F", "unit_out": "C", "min": 0, "max": 100 }' || echo "temp rule exists"

# add pressure rule
curl -sf -X POST "$HOST/v1/mappings" "${AUTH[@]}" -H 'content-type: application/json' -d '{
  "pattern": "Filler1_Press*", "concept_id": "filler1.pressure", "quantity": "pressure",
  "unit_in": "psi", "unit_out": "bar", "min": 0, "max": 6 }' || echo "pressure rule exists"

# send readings
curl -sf -X POST "$HOST/v1/readings" "${AUTH[@]}" -H 'content-type: application/json' -d '[
  {"source":"plc1","tag":"Filler1_Temp_PV","value":{"type":"float","value":150.0},"timestamp_ms":1},
  {"source":"plc1","tag":"Filler1_Press_PV","value":{"type":"float","value":29.5},"timestamp_ms":1},
  {"source":"plc1","tag":"Unknown_Tag_7","value":{"type":"int","value":7},"timestamp_ms":1}
]'
echo
