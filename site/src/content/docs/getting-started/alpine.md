---
title: "Example: Alpine Linux with nginx and OpenRC"
description: Build Wyrm from source and run it with PostgreSQL, nginx and OpenRC on Alpine Linux.
sidebar:
  hidden: true
---

## 1. Install the required packages

Run these commands as `root`:

```sh
apk add --no-cache rust cargo postgresql19 postgresql19-contrib \
  postgresql19-dev pnpm nginx git nodejs-current

adduser wyrm
mkdir -p /opt/wyrm/config
chown -R wyrm /opt/wyrm

rc-update add postgresql default
rc-update add nginx default
service postgresql start
```

## 2. Create the database

Switch to the `postgres` user and open PostgreSQL:

```sh
su - postgres
psql
```

Replace `PASSWORD_CHANGE_ME` with a strong password before running:

```sql
CREATE ROLE wyrm WITH LOGIN PASSWORD 'PASSWORD_CHANGE_ME';
CREATE DATABASE wyrm OWNER wyrm;
\q
```

Run `exit` to return to `root`.

## 3. Build and configure the backend

Switch to the `wyrm` user and build the backend:

```sh
su - wyrm
git clone https://github.com/wyrmrss/WyrmRSS.git ~/WyrmRSS
cd ~/WyrmRSS
git checkout tags/v0.43.0
cargo build --release

mv target/release/wyrmrss-server /opt/wyrm/wyrmrss-server
cp config/wyrm-example.toml /opt/wyrm/config/wyrm.toml
chmod 600 /opt/wyrm/config/wyrm.toml
vi /opt/wyrm/config/wyrm.toml
```

Set these values in `wyrm.toml`. Use the same database password as in step 2. If it contains characters reserved in URLs, percent-encode them in `database_connection`.

```toml
bind = "127.0.0.1"
port = 3001
database_connection = "postgres://wyrm:PASSWORD_CHANGE_ME@localhost/wyrm"
database_pool_size = 30
public_url = "http://wyrmrss.local"

## Optional OpenID Connect sign-in, alongside password sign-in. Register
## {public_url}/api/v1/auth/oidc/callback as the callback URL at the provider.
## OIDC needs an https public_url and issuer, plain http only works on localhost.
##
## oidc_issuer_url = "https://sso.example.com/realms/wyrm"
## oidc_client_id = "wyrm"
## oidc_client_secret = "replace-me"  # omit for a public client
## oidc_allowed_subjects = "provider-subject-id-1,provider-subject-id-2" # optional, restricts who can sign in
```

## 4. Build the web interface

Run these commands as `wyrm`, then return to `root`:

```sh
cd ~/WyrmRSS/web
export WYRM_BACKEND_URL="http://127.0.0.1:3001"
pnpm install
pnpm build
cp -r dist /opt/wyrm/web
exit
```

## 5. Configure Nginx

As `root`, replace the contents of `/etc/nginx/http.d/default.conf` with:

```nginx
server {
    listen 80 default_server;
    listen [::]:80 default_server;
    server_name wyrmrss.local;

    root /opt/wyrm/web;
    index index.html;

    location /api/ {
        # wyrmrss-server backend
        proxy_pass http://127.0.0.1:3001;
    }
}
```

## 6. Set up and start the OpenRC service

As `root`, create `/etc/init.d/wyrmrss`:

```sh
##!/sbin/openrc-run

name="wyrmrss"
description="WyrmRSS backend service"

command="/opt/wyrm/wyrmrss-server"
command_user="wyrm"
directory="/opt/wyrm"
command_background=true
pidfile="/run/${RC_SVCNAME}.pid"

output_log="/var/log/wyrmrss.log"
error_log="/var/log/wyrmrss.log"

depend() {
    need postgresql
    after networking
}
```

Enable and start the services:

```sh
chmod +x /etc/init.d/wyrmrss
rc-update add wyrmrss default
service wyrmrss start
nginx -t && service nginx start
```

Open http://wyrmrss.local in your browser. If the hostname does not resolve, point `wyrmrss.local` to the server’s IP address in your local DNS or in the hosts file on the device running the browser.