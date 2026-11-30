---
title: First-run setup
description: Set up the admin account the first time you open Wyrm.
sidebar:
  order: 5
---

The first time you open a new or upgraded instance, Wyrm asks you to set up the
admin account. You need the setup token from the server logs, which prevents
whoever reaches the instance first from claiming it:

```
No owner account yet. Open Wyrm and enter this setup token: ...
```

With Docker Compose, run `docker compose logs wyrm-server` to find it. Then choose a username
and password. Usernames can't be changed later. If
[OIDC](/configuration/oidc/) is configured, you can link your identity to the
admin account at the same time.

The desktop app skips this step, since it has no accounts.

## Upgrading from a version without accounts

Your existing feeds, posts and settings belong to the admin account you create
during setup. If you used OIDC before, link your identity during setup or later
in the Account section in Settings, so you can keep signing in with it.
