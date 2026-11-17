# Install and run

Version 0.2. Audience: a developer or plant IT person with a Linux or macOS shell.

## Requirements

| Item | Version |
| --- | --- |
| Rust | 1.80 or newer |
| Node | 22 (only to build the UI) |
| Browser for tests | Chromium via Playwright (optional) |

## Run from source

1. `cd web && npm install && npm run build && cd ..`
2. `API_TOKEN=<16+ chars> DATA_FILE=./data/ontology.json cargo run --release -p ontology-server`
3. Check: `curl http://localhost:8080/healthz` returns `ok`.
4. Check: `curl -H "Authorization: Bearer <token>" http://localhost:8080/v1/me` returns `{"role":"writer"}`.

## Settings

| Variable | Default | Meaning |
| --- | --- | --- |
| API_TOKEN | none | Write token, at least 16 characters. Required unless AUTH_DISABLED=1. |
| READ_TOKEN | none | Read only token. Needs API_TOKEN. |
| AUTH_DISABLED | none | `1` turns the token check off. Local use only. |
| SEED_DEMO | 0 | `1` loads demo plant, two rules and a simulator when the data file is new or absent |
| DATA_FILE | none | Snapshot path. Without it everything is in memory. |
| PORT | 8080 | Listen port |
| WEB_DIR | web/dist | Built UI folder |

Start failures are explicit: missing token, short token, read token without write token, unreadable or broken data file.

## Docker

    cp .env.example .env
    docker compose up --build
    docker compose ps          # state should become healthy

[fact] Not run in the authoring environment. The image uses `ontology-server --healthcheck`, which was run locally.

## Backup

Copy `DATA_FILE` while the server runs. The file is replaced atomically, so a copy is always complete. Restore by stopping the server, putting the file back and starting.

## Behind a reverse proxy

The server speaks plain HTTP. Terminate TLS in nginx, Caddy or a similar proxy and keep the token header intact. Do not publish port 8080 to the internet.

## Troubleshooting

| Symptom | Cause | Action |
| --- | --- | --- |
| Server exits at start with "API_TOKEN is not set" | No token | Set the variable or AUTH_DISABLED=1 for local work |
| UI shows the token form again | Wrong or changed token | Enter the current token |
| Source state `error`, last error "connection refused" | Wrong address or device off | Check host, port and firewall |
| Tags stay in the unmapped list | No rule matches | Use Map tag, check the pattern with a star |
| Reading quality `out_of_range` | Value outside the rule range | Check units and the range |
