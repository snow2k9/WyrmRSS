---
title: Runtime settings
description: Settings you can change from the Settings page without restarting.
sidebar:
  order: 2
---

The following settings are stored in the database and can be changed at runtime from **Settings** without restarting the server.

## User settings

Each account has its own, under **General** in **Settings**.

| Setting | Default | Description |
| --- | --- | --- |
| Page size | `100` | Feed entries returned per page |
| Mark as read | `On open` | When posts are marked read: `On open`, `On scroll` (when you scroll past them in the list, or open them), `Manually`, or `Disabled` (no read tracking) |
| Mark as read delay | `0` | Seconds before a post is marked read: how long it stays open, or in `On scroll` mode also how long after you scroll past it; `0` marks it immediately |
| Delete read posts after | _(never)_ | Days before read posts are deleted; Read Later and archived posts are kept |
| Delete unread posts after | _(never)_ | Days before unread posts are deleted; Read Later and archived posts are kept |

## Instance settings

These apply to every account. Admins change them under **Instance** in **Settings**.

| Setting | Default | Description |
| --- | --- | --- |
| Sign-up | `Closed` | Whether anyone who can reach the instance can create an account. Not shown in the desktop app |
| Poll interval | `900` | Seconds between automatic feed polls |
| Manual refresh limit | `60` (`0` in the desktop app) | Seconds each account has to wait between manual refreshes, `0` for no limit |
| Allow private addresses | Off (on in the desktop app) | Lets feeds, icons and webhooks reach this machine and your local network, see [Private addresses](#private-addresses) |
| HTTP timeout | `30` | Response timeout in seconds |
| HTTP connect timeout | `10` | Connection timeout in seconds |
| HTTP retries | `3` | Max retries for failed feed fetches |
| HTTP user agent | `wyrm-rss/<version>` | User agent sent with feed requests |

The [RSSHub](/integrations/rsshub/) instance is an instance setting too. Admins set it under **Integrations**, and everyone else sees it there read-only.

## How polling works

Each poll asks the publisher whether the feed has changed since the last fetch,
using the `ETag` and `Last-Modified` headers. If nothing changed, the publisher
answers "not modified". Wyrm counts the feed as refreshed without downloading
or parsing it, and no webhooks fire.

Changing a feed's URL or filters, or your RSSHub instance, makes the next poll
download the full feed again.

## Private addresses

By default, Wyrm doesn't fetch feeds, icons or send webhooks to private
addresses: `localhost`, `127.0.0.1`, `192.168.x.x`, `10.x.x.x` and other
loopback, private and link-local addresses. Otherwise anyone with an account
could use your server to reach services on your local network.

This applies to the address a URL actually connects to, so a public hostname
that resolves to a private address is blocked too, and so is a redirect to one.
Adding a feed or webhook with a blocked address fails with "private address
blocked". A feed that starts redirecting to one shows the same error.

Admins can turn on **Allow private addresses** under **HTTP** in the
**Instance** section of **Settings**. Leave it off unless you trust everyone
with an account. In the desktop app it's on by default, since only you use it.

Your [RSSHub](/integrations/rsshub/) instance is always reachable, even with
this setting off. Only its exact address and port is allowed, not other
services on the same machine.
