---
title: Fever
description: Read your Wyrm feeds in apps that support the Fever API.
---

Wyrm implements the Fever API, so you can read your feeds in apps that support
it instead of the web interface. Wyrm follows the spec as described in
[tinytinyrss-fever-plugin](https://github.com/dasmurphy/tinytinyrss-fever-plugin/blob/master/fever-api.md),
which keeps a copy since the original site went offline. Thanks to its authors
for preserving it.

The Fever API isn't available in the desktop app.

Apps don't all read the spec the same way. If one doesn't work with Wyrm,
please [open an issue](https://github.com/wyrmrss/WyrmRSS/issues).

## Setup

Admins turn on **Fever** in the **Integrations** section of **Settings**. Then
you can set your Fever password there, and the username is your Wyrm username.

## Tested clients

| App                                                  | Platform   |
| ---------------------------------------------------- | ---------- |
| [ReadKit](https://readkit.app)                       | iOS, macOS |
| [Unread](https://www.goldenhillsoftware.com/unread/) | iOS, macOS |

## What syncs

Feeds, folders, posts, read state and saved items (Read later). Add and remove
feeds and folders in Wyrm, since Fever apps can't. Radar feeds are left out
since those would mix in with non-Radar feeds and add noise, except for Radar
posts you've added to Read later. Wyrm includes those in the `saved_item_ids`
response.
