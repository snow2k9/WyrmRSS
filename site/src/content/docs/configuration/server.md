---
title: Server configuration
description: Startup settings for the Wyrm server and web UI.
sidebar:
  order: 1
---

## Server

Startup settings can be configured via environment variables (prefixed `WYRM_`) or `config/wyrm.toml`.

| Variable | Default | Description |
| --- | --- | --- |
| `WYRM_BIND` | `0.0.0.0` | IP address to bind to |
| `WYRM_PORT` | `3001` | Port to listen on |
| `WYRM_DATABASE_CONNECTION` | `postgres://wyrm:wyrm@localhost/wyrm` | PostgreSQL connection URI |
| `WYRM_DATABASE_POOL_SIZE` | `30` | Max database connection pool size |
| `WYRM_PUBLIC_URL` | _(required)_ | URL you open Wyrm on, e.g. `https://rss.example.com`. The server won't start without it, since sign-in uses it for secure cookies and CSRF checks. For OIDC it must use HTTPS, see [OIDC](/configuration/oidc/) |
| `WYRM_OIDC_ISSUER_URL` | _(none)_ | Enable optional OIDC using this provider's issuer URL |
| `WYRM_OIDC_CLIENT_ID` | _(none)_ | Registered OIDC client ID |
| `WYRM_OIDC_CLIENT_SECRET` | _(none)_ | OIDC client secret; omit for public clients |
| `WYRM_OIDC_ALLOWED_SUBJECTS` | _(none)_ | Optional comma-separated `sub` allowlist; unset allows any user authenticated by the provider |

OIDC is disabled by default. See [OpenID Connect (OIDC)](/configuration/oidc/) for provider registration, configuration, and session behavior.

## Web UI

| Variable | Default | Description |
| --- | --- | --- |
| `WYRM_BACKEND_URL` | `http://localhost:3001` | Backend URL, must match where the backend is running |
