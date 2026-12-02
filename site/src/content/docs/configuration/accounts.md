---
title: Accounts
description: Sign-up, passwords, OIDC and deleting your account.
sidebar:
  order: 4
---

Each account on a Wyrm instance has its own feeds, posts, folders, webhooks,
settings, shortcuts and host credentials. You sign in with a username and
password, or with [OIDC](/configuration/oidc/) if it's configured. The first
account is the admin, created during [first-run setup](/getting-started/setup/).

The desktop app has no accounts. It signs you in automatically.

## Sign-up

By default, only the admin can sign in. Admins can open sign-up under
**Instance** in **Settings**, which lets anyone who can reach the instance
create an account with **Sign up** on the sign-in screen. New accounts aren't
admins. If [password login is turned off](/configuration/oidc/#turn-off-password-login),
new users can only sign up through **Sign up and link OpenID Connect**.

If you open sign-up, consider keeping
[private addresses](/configuration/runtime-settings/#private-addresses) blocked.

## Managing users

Admins see every account under **Users** in **Settings**, with its role, how it
signs in, and when it joined. From there you can make other users admins or
remove their admin role, and delete accounts along with everything in them.
You can also remove your own admin role, as long as another admin is left.

## Your account

The **Account** section of **Settings** shows who you're signed in as, and lets
you:

- **Change your password.** This signs you out everywhere else. If your account
  only uses OIDC, you can set a first password here.
- **Link OpenID Connect** to your account, if OIDC is configured.
- **Delete your account** and everything in it. You confirm with your password,
  or by typing your username if your account has no password. An instance always
  keeps at least one admin, so the only admin can't delete their account.
