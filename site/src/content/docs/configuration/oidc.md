---
title: OpenID Connect (OIDC)
description: Optional browser sign-in for the self-hosted server.
sidebar:
  order: 3
---

OIDC lets you sign in with your identity provider, next to username and
password. It's disabled by default.

OIDC signs you in to the Wyrm account your identity is linked to. You can link
it when you set up the instance or sign up, or later from the **Account**
section of **Settings**. An identity that isn't linked to an account can't sign
in.

Set `oidc_allowed_subjects` to restrict sign-in to specific provider subject
identifiers (`sub` claims).

1. In your identity provider (Authentik, Authelia, Keycloak, etc.), create an
   OIDC client for Wyrm that uses the authorization code flow with PKCE (S256).
   If the provider gives you a client secret, Wyrm sends it using
   `client_secret_basic`. For a public client with no secret, leave
   `oidc_client_secret` out.
2. Register the callback URL `{public_url}/api/v1/auth/oidc/callback`, where
   `public_url` is the HTTPS origin you reach Wyrm on, such as
   `https://rss.example.com/api/v1/auth/oidc/callback`. Wyrm requests the `openid` scope.
   With OIDC, `public_url` and the issuer URL must use HTTPS. Plain HTTP only
   works with `localhost`, `127.0.0.1` or `[::1]`, for local development.
3. Configure the backend using environment variables or these equivalent keys in
   `config/wyrm.toml`:

   ```toml
   public_url = "https://rss.example.com"
   oidc_issuer_url = "https://sso.example.com/realms/wyrm"
   oidc_client_id = "wyrm"
   oidc_client_secret = "replace-me" # omit for a public client
   # oidc_allowed_subjects = "subject-id-1,subject-id-2" # optional access restriction
   ```

   Environment equivalents are `WYRM_PUBLIC_URL`, `WYRM_OIDC_ISSUER_URL`,
   `WYRM_OIDC_CLIENT_ID`, `WYRM_OIDC_CLIENT_SECRET`, and
   `WYRM_OIDC_ALLOWED_SUBJECTS`. These are backend settings; do not put client
   secrets in frontend build configuration.
4. Restart the server. The public URL, issuer URL, and client ID are required.
   If you configure a subject allowlist, it must contain at least one subject.
   The server discovers the provider when a user starts OIDC sign-in. If the
   provider is unavailable, accounts with a password can still sign in with it,
   unless you've [turned off password login](#turn-off-password-login).

## Turn off password login

Once OIDC works, you can make it the only way to sign in by turning off **Allow
password login** in the instance settings.

- You need to have signed in with OIDC in the last 10 minutes. If you haven't,
  sign out, sign back in with OIDC and save again.
- Accounts without a linked identity can't sign in until you turn password login
  back on. **Users** in **Settings** shows how each account signs in, so link
  everyone who needs access first.
- Anyone signed in with a password is sent back to the sign-in screen.
- If sign-up is open, new users sign up with **Sign up and link OpenID
  Connect**. They pick a username and password, then link their identity. The
  password only works if you turn password login back on.

The setting only applies while OIDC is configured. If you lock yourself out,
for example because your provider is down, remove the OIDC settings and restart
the server. Password login works again.
