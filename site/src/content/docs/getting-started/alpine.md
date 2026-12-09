---
title: "Example: Alpine Linux with nginx and OpenRC"
description: Build Wyrm from source and run it with PostgreSQL, nginx and OpenRC on Alpine Linux.
sidebar:
  hidden: true
---

## Install the required packages

Run these commands as `root`:

```sh
apk add --no-cache rust cargo postgresql19 postgresql19-contrib \
  libpq-dev pnpm nginx git nodejs-current

adduser -D wyrm
mkdir -p /opt/wyrm/config
chown -R wyrm /opt/wyrm

rc-update add postgresql default
rc-update add nginx default
service postgresql start
```

## Create the database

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

## Build and configure the backend

Switch to the `wyrm` user and build the backend:

```sh
su - wyrm
git clone https://github.com/wyrmrss/WyrmRSS.git ~/WyrmRSS
cd ~/WyrmRSS
git checkout tags/v0.43.0
cargo build --release -p wyrm_server

mv target/release/wyrm-server /opt/wyrm/wyrm-server
cp config/wyrm-example.toml /opt/wyrm/config/wyrm.toml
chmod 600 /opt/wyrm/config/wyrm.toml
vi /opt/wyrm/config/wyrm.toml
```

Set these values in `wyrm.toml`. Use the same database password you set when you created the database. If it contains characters reserved in URLs, percent-encode them in `database_connection`.

```toml
bind = "127.0.0.1"
database_connection = "postgres://wyrm:PASSWORD_CHANGE_ME@localhost/wyrm"
# The URL you open Wyrm on: your domain or IP, plus the port if it isn't 80 or 443
public_url = "http://rss.example.com"
```

For OIDC and other settings, see [Server configuration](/configuration/server/).

## Build the web interface

Run these commands as `wyrm`, then return to `root`:

```sh
cd ~/WyrmRSS/web
pnpm install
pnpm build
cp -r dist /opt/wyrm/web
exit
```

## Configure Nginx

As `root`, replace the contents of `/etc/nginx/http.d/default.conf` with:

```nginx
server {
    listen 80 default_server;
    listen [::]:80 default_server;

    # Replace rss.example.com with your own ip or domain
    server_name rss.example.com;

    root /opt/wyrm/web;
    index index.html;

    location /api/ {
        # wyrm-server backend
        proxy_pass http://127.0.0.1:3001;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
    }

    location / {
        try_files $uri $uri/ /index.html;
    }
}
```

## Set up and start the OpenRC service

As `root`, create `/etc/init.d/wyrmrss`:

```sh
#!/sbin/openrc-run

name="wyrmrss"
description="WyrmRSS backend service"

command="/opt/wyrm/wyrm-server"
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

start_pre() {
    checkpath -f -o wyrm /var/log/wyrmrss.log
}
```

Enable and start the services:

```sh
chmod +x /etc/init.d/wyrmrss
rc-update add wyrmrss default
service wyrmrss start
nginx -t && service nginx start
```

Open your domain or IP in the browser. The first time, Wyrm asks for a setup token, which you can find in `/var/log/wyrmrss.log`. See [First-run setup](/getting-started/setup/).

This is an example setup only. Set up HTTPS before you expose Wyrm to the internet.
