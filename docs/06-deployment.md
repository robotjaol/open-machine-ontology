# Deployment

Version 0.2. Install, settings, Docker, backup and troubleshooting are in INSTALL.md.

## Checklist before a trial

- [ ] `API_TOKEN` and `READ_TOKEN` set to long random values, different from each other
- [ ] `DATA_FILE` on a persistent volume, copy scheduled
- [ ] TLS terminated by a reverse proxy, port 8080 not public
- [ ] One real device tested, see ROADMAP.md milestone M1
- [ ] `docker compose ps` shows healthy (not yet run by the authors)
