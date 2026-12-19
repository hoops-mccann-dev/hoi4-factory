#!/bin/sh
# Installs or updates the HOI4 accounts service (setup-accounts) on one small Linux VPS
# (Debian 12 or Ubuntu 22.04 and newer, x86_64 or aarch64). Run it as root on the VPS:
#
#   ACCOUNTS_SMTP_HOST=<mail provider's SMTP host> sudo -E sh install.sh
#
# Non-interactive except one hidden prompt for the mailbox password on the first run (or with
# ACCOUNTS_RESET_MAIL=1). Safe to run again: every step checks what is already there.
#
# Edge: ACCOUNTS_EDGE=tunnel (default) serves ACCOUNTS_DOMAIN (default api.hoi4factory.app)
# through a Cloudflare Tunnel: no open port, no certificate on this machine. The tunnel's token
# is asked once at a hidden prompt (or kept from an earlier run) and its public hostname must
# point at http://localhost:$ACCOUNTS_PORT in the Cloudflare dashboard.
# ACCOUNTS_EDGE=caddy instead serves through Caddy with its own certificate: ACCOUNTS_DOMAIN
# when its DNS already points here, otherwise <ip-with-dashes>.sslip.io. Set ACCOUNTS_HOST to
# force a name.
#
# Mail: SMTP submission of the sending mailbox. ACCOUNTS_SMTP_HOST is required for mail,
# ACCOUNTS_SMTP_PORT is 465 (TLS) or 587 (STARTTLS), default 465, ACCOUNTS_SMTP_USER and
# ACCOUNTS_MAIL_FROM default to the support mailbox. The login is tested before it is saved.
# Without ACCOUNTS_SMTP_HOST the service runs with reset mail off, and the clients say so.
#
# What it does, idempotently:
# - installs PostgreSQL from the distribution, tuned small for a 1 GB machine, listening on
#   localhost only, with a table-owner role (migrations) and an application role under
#   row-level security. Their passwords are generated here and never printed.
# - downloads the release binary (ACCOUNTS_VERSION) and checks its SHA-256.
# - writes the SMTP settings only to /etc/hoi4-accounts (mode 0640, root and the service).
# - runs the service under its own user and systemd unit with a memory cap, on 127.0.0.1 only.
# - serves it over HTTPS through Caddy, or prints the reverse proxy block when another
#   program already holds port 443.
# - installs a nightly database dump kept for ACCOUNTS_BACKUP_DAYS days.
set -eu

ACCOUNTS_DOMAIN="${ACCOUNTS_DOMAIN:-api.hoi4factory.app}"
ACCOUNTS_EDGE="${ACCOUNTS_EDGE:-tunnel}"
# Where reset links and the GitHub callback land (the panel serves those pages).
ACCOUNTS_PUBLIC_URL="${ACCOUNTS_PUBLIC_URL:-https://panel.hoi4factory.app}"
# Comma-separated emails allowed to register. Unset keeps what an earlier run saved,
# "open" opens sign-up to everyone.
if [ -z "${ACCOUNTS_SIGNUP_ALLOWLIST+x}" ] && [ -f /etc/hoi4-accounts/env ]; then
  ACCOUNTS_SIGNUP_ALLOWLIST="$(sed -n 's/^FACTORY_SIGNUP_ALLOWLIST=//p' /etc/hoi4-accounts/env)"
fi
[ "${ACCOUNTS_SIGNUP_ALLOWLIST:-}" = open ] && ACCOUNTS_SIGNUP_ALLOWLIST=""
ACCOUNTS_SIGNUP_ALLOWLIST="${ACCOUNTS_SIGNUP_ALLOWLIST:-}"
ACCOUNTS_SMTP_PORT="${ACCOUNTS_SMTP_PORT:-465}"
ACCOUNTS_SMTP_USER="${ACCOUNTS_SMTP_USER:-support@hoi4factory.app}"
ACCOUNTS_MAIL_FROM="${ACCOUNTS_MAIL_FROM:-HOI4 Factory <support@hoi4factory.app>}"
ACCOUNTS_VERSION="${ACCOUNTS_VERSION:-0.1.0}"
ACCOUNTS_PORT="${ACCOUNTS_PORT:-8788}"
ACCOUNTS_BACKUP_DAYS="${ACCOUNTS_BACKUP_DAYS:-7}"
ACCOUNTS_ORIGINS="${ACCOUNTS_ORIGINS:-https://hoi4factory.app,https://panel.hoi4factory.app,https://hoi4-factory-panel.klimpaskov1-3892.workers.dev,tauri://localhost,http://tauri.localhost,https://tauri.localhost}"
REPO="klimPaskov/hoi4-factory"
ETC=/etc/hoi4-accounts
ENV_FILE="$ETC/env"
BIN=/usr/local/bin/setup-accounts
BACKUP_DIR=/var/backups/hoi4-accounts

[ "$(id -u)" = 0 ] || { echo "Run as root (sudo sh install.sh)." >&2; exit 1; }

case "$(uname -m)" in
  x86_64|amd64) TARGET=x86_64-unknown-linux-gnu ;;
  aarch64|arm64) TARGET=aarch64-unknown-linux-gnu ;;
  *) echo "Unsupported CPU $(uname -m)." >&2; exit 1 ;;
esac

echo "== this machine"
uname -m
free -m
df -h / | tail -1
ss -ltnp 2>/dev/null | sed 's/^/  /' || true
if ss -ltnH "( sport = :$ACCOUNTS_PORT )" | grep -q . && ! systemctl is-active --quiet hoi4-accounts; then
  echo "Port $ACCOUNTS_PORT is taken by another program. Rerun with ACCOUNTS_PORT=<free port>." >&2
  exit 1
fi
SWAP_MB="$(free -m | awk '/^Swap:/ {print $2}')"
AVAIL_MB="$(free -m | awk '/^Mem:/ {print $7}')"
if [ "${ACCOUNTS_ADD_SWAP:-0}" = 1 ] && [ "$SWAP_MB" -lt 512 ] && [ ! -f /swapfile-hoi4 ]; then
  echo "Adding a 1 GB swap file (/swapfile-hoi4) so a peak cannot stop the other services."
  fallocate -l 1G /swapfile-hoi4 || dd if=/dev/zero of=/swapfile-hoi4 bs=1M count=1024
  chmod 600 /swapfile-hoi4
  mkswap /swapfile-hoi4 >/dev/null
  swapon /swapfile-hoi4
  grep -q swapfile-hoi4 /etc/fstab || echo '/swapfile-hoi4 none swap sw 0 0' >> /etc/fstab
  SWAP_MB=1024
fi
# PostgreSQL, the service and Caddy are capped at about 350 MB together and use far less at rest.
if [ "$AVAIL_MB" -lt 350 ] && [ "$SWAP_MB" -lt 512 ]; then
  echo "Only ${AVAIL_MB} MB is available and there is no swap. To protect what already runs here," >&2
  echo "rerun with ACCOUNTS_ADD_SWAP=1 to add a 1 GB swap file first." >&2
  exit 1
fi

echo "== packages"
export DEBIAN_FRONTEND=noninteractive
apt-get update -q
apt-get install -y -q postgresql curl ca-certificates openssl python3

echo "== PostgreSQL, small"
PGVER="$(ls /etc/postgresql | sort -n | tail -1)"
CONF_DIR="/etc/postgresql/$PGVER/main/conf.d"
mkdir -p "$CONF_DIR"
cat > "$CONF_DIR/hoi4-accounts.conf" <<'EOF'
# Small settings for a 1 GB VPS shared with other services.
listen_addresses = 'localhost'
max_connections = 12
shared_buffers = 16MB
work_mem = 2MB
maintenance_work_mem = 16MB
effective_cache_size = 64MB
wal_buffers = 1MB
max_wal_size = 256MB
min_wal_size = 32MB
huge_pages = off
EOF
mkdir -p /etc/systemd/system/postgresql@.service.d
cat > /etc/systemd/system/postgresql@.service.d/memory.conf <<'EOF'
[Service]
MemoryHigh=128M
MemoryMax=160M
EOF
systemctl daemon-reload
systemctl enable postgresql >/dev/null
systemctl restart postgresql

mkdir -p "$ETC"
chmod 0750 "$ETC"
if ! id hoi4-accounts >/dev/null 2>&1; then
  useradd --system --home /nonexistent --shell /usr/sbin/nologin hoi4-accounts
fi
chgrp hoi4-accounts "$ETC"

if [ ! -f "$ETC/db.secrets" ]; then
  OWNER_PW="$(openssl rand -hex 24)"
  APP_PW="$(openssl rand -hex 24)"
  umask 077
  printf 'OWNER_PW=%s\nAPP_PW=%s\n' "$OWNER_PW" "$APP_PW" > "$ETC/db.secrets"
  umask 022
  su postgres -c "psql -q -v ON_ERROR_STOP=1" <<EOF
CREATE ROLE accounts_owner LOGIN PASSWORD '$OWNER_PW' NOSUPERUSER NOCREATEDB NOCREATEROLE;
CREATE ROLE factory_app NOLOGIN NOSUPERUSER NOBYPASSRLS NOCREATEDB NOCREATEROLE;
CREATE ROLE accounts_app LOGIN PASSWORD '$APP_PW' NOSUPERUSER NOBYPASSRLS NOCREATEDB NOCREATEROLE;
GRANT factory_app TO accounts_app;
CREATE DATABASE hoi4_accounts OWNER accounts_owner;
REVOKE ALL ON DATABASE hoi4_accounts FROM PUBLIC;
GRANT CONNECT ON DATABASE hoi4_accounts TO accounts_app;
EOF
fi
# shellcheck disable=SC1091
. "$ETC/db.secrets"

echo "== host name"
PUBLIC_IP="$(curl -4fsS --max-time 10 https://api.ipify.org || true)"
if [ -z "${ACCOUNTS_HOST:-}" ] && [ "$ACCOUNTS_EDGE" = tunnel ]; then
  ACCOUNTS_HOST="$ACCOUNTS_DOMAIN"
fi
if [ -z "${ACCOUNTS_HOST:-}" ]; then
  DOMAIN_IP="$(getent ahostsv4 "$ACCOUNTS_DOMAIN" 2>/dev/null | awk 'NR==1 {print $1}')"
  if [ -n "$PUBLIC_IP" ] && [ "$DOMAIN_IP" = "$PUBLIC_IP" ]; then
    ACCOUNTS_HOST="$ACCOUNTS_DOMAIN"
  elif [ -n "$PUBLIC_IP" ]; then
    ACCOUNTS_HOST="$(echo "$PUBLIC_IP" | tr . -).sslip.io"
  else
    echo "Could not find this machine's public address. Set ACCOUNTS_HOST." >&2
    exit 1
  fi
fi
echo "Serving at https://$ACCOUNTS_HOST"

echo "== mail"
# Percent-encodes stdin for a URL user or password part.
urlencode() { python3 -c 'import sys,urllib.parse; print(urllib.parse.quote(sys.stdin.read().rstrip("\n"), safe=""))'; }
if [ -n "${ACCOUNTS_SMTP_HOST:-}" ] && { [ ! -f "$ETC/mail.env" ] || grep -q MAIL_DISABLED "$ETC/mail.env" || [ "${ACCOUNTS_RESET_MAIL:-0}" = 1 ]; }; then
  printf 'Password of %s at %s (hidden, not saved anywhere else): ' "$ACCOUNTS_SMTP_USER" "$ACCOUNTS_SMTP_HOST"
  stty -echo 2>/dev/null || true
  read -r SMTP_PW || SMTP_PW=""
  stty echo 2>/dev/null || true
  echo
  [ -n "$SMTP_PW" ] || { echo "No password given. Mail stays off." >&2; }
  if [ -n "$SMTP_PW" ]; then
    case "$ACCOUNTS_SMTP_PORT" in
      465) SCHEME=smtps; QUERY=""; CURL_TLS="" ;;
      *) SCHEME=smtp; QUERY="?tls=required"; CURL_TLS="--ssl-reqd" ;;
    esac
    NETRC="$(mktemp)"
    chmod 600 "$NETRC"
    printf 'machine %s login %s password %s\n' "$ACCOUNTS_SMTP_HOST" "$ACCOUNTS_SMTP_USER" "$SMTP_PW" > "$NETRC"
    # Log in and say NOOP: proves host, port, TLS and credentials without sending mail.
    # shellcheck disable=SC2086
    if curl -sS --max-time 30 $CURL_TLS --netrc-file "$NETRC" -X NOOP "$SCHEME://$ACCOUNTS_SMTP_HOST:$ACCOUNTS_SMTP_PORT" >/dev/null 2>"$NETRC.err"; then
      echo "SMTP login works."
      U="$(printf '%s' "$ACCOUNTS_SMTP_USER" | urlencode)"
      P="$(printf '%s' "$SMTP_PW" | urlencode)"
      umask 077
      printf 'FACTORY_SMTP_URL=%s://%s:%s@%s:%s%s\nFACTORY_MAIL_FROM=%s\n' \
        "$SCHEME" "$U" "$P" "$ACCOUNTS_SMTP_HOST" "$ACCOUNTS_SMTP_PORT" "$QUERY" "$ACCOUNTS_MAIL_FROM" > "$ETC/mail.env"
      umask 022
      unset U P
    else
      echo "SMTP login failed: $(sed 's/password[^ ]*/***/g' "$NETRC.err" | head -2)" >&2
      echo "Nothing saved. Check host, port and password, then rerun with ACCOUNTS_RESET_MAIL=1." >&2
    fi
    rm -f "$NETRC" "$NETRC.err"
  fi
  unset SMTP_PW
fi
if [ ! -f "$ETC/mail.env" ]; then
  umask 077
  printf 'FACTORY_MAIL_DISABLED=true\n' > "$ETC/mail.env"
  umask 022
fi
if grep -q MAIL_DISABLED "$ETC/mail.env"; then MAIL_STATE=off; else MAIL_STATE=on; fi

umask 077
cat > "$ENV_FILE" <<EOF
FACTORY_ENV=production
FACTORY_PUBLIC_URL=${ACCOUNTS_PUBLIC_URL:-https://$ACCOUNTS_HOST}
FACTORY_ALLOWED_ORIGINS=$ACCOUNTS_ORIGINS
FACTORY_LISTEN=127.0.0.1:$ACCOUNTS_PORT
FACTORY_TRUST_FORWARDED_FOR=true
FACTORY_DB_MAX_CONNECTIONS=5
FACTORY_SIGNUP_ALLOWLIST=$ACCOUNTS_SIGNUP_ALLOWLIST
DATABASE_URL=postgres://accounts_app:$APP_PW@localhost/hoi4_accounts
DATABASE_MIGRATION_URL=postgres://accounts_owner:$OWNER_PW@localhost/hoi4_accounts
EOF
cat "$ETC/mail.env" >> "$ENV_FILE"
umask 022
chgrp hoi4-accounts "$ENV_FILE" "$ETC/mail.env"
chmod 0640 "$ENV_FILE"

echo "== binary $ACCOUNTS_VERSION ($TARGET)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
BASE="https://github.com/$REPO/releases/download/setup-accounts-v$ACCOUNTS_VERSION"
curl -fsSL -o "$TMP/setup-accounts" "$BASE/setup-accounts-$TARGET"
curl -fsSL -o "$TMP/sum" "$BASE/setup-accounts-$TARGET.sha256"
( cd "$TMP" && echo "$(cut -d' ' -f1 sum)  setup-accounts" | sha256sum -c - >/dev/null )
install -m 0755 "$TMP/setup-accounts" "$BIN"

echo "== service"
cat > /etc/systemd/system/hoi4-accounts.service <<EOF
[Unit]
Description=HOI4 accounts service (Setup sign-in and sync)
After=network-online.target postgresql.service
Wants=network-online.target
Requires=postgresql.service

[Service]
User=hoi4-accounts
Group=hoi4-accounts
EnvironmentFile=$ENV_FILE
ExecStart=$BIN
Restart=on-failure
RestartSec=5
MemoryHigh=64M
MemoryMax=96M
CPUQuota=50%
TasksMax=64
NoNewPrivileges=true
ProtectSystem=strict
ProtectHome=true
PrivateTmp=true
PrivateDevices=true
ProtectKernelTunables=true
ProtectControlGroups=true
RestrictSUIDSGID=true
LockPersonality=true

[Install]
WantedBy=multi-user.target
EOF
systemctl daemon-reload
systemctl enable hoi4-accounts >/dev/null
systemctl restart hoi4-accounts

echo "== backups"
mkdir -p "$BACKUP_DIR"
chown postgres:postgres "$BACKUP_DIR"
chmod 0700 "$BACKUP_DIR"
cat > /etc/systemd/system/hoi4-accounts-backup.service <<EOF
[Unit]
Description=Nightly dump of the HOI4 accounts database

[Service]
Type=oneshot
User=postgres
MemoryMax=128M
ExecStart=/bin/sh -c 'pg_dump -Fc hoi4_accounts > $BACKUP_DIR/hoi4_accounts-\$\$(date -u +%%Y%%m%%d).dump.part && mv $BACKUP_DIR/hoi4_accounts-\$\$(date -u +%%Y%%m%%d).dump.part $BACKUP_DIR/hoi4_accounts-\$\$(date -u +%%Y%%m%%d).dump && ln -sfn $BACKUP_DIR/hoi4_accounts-\$\$(date -u +%%Y%%m%%d).dump $BACKUP_DIR/latest.dump && find $BACKUP_DIR -name "hoi4_accounts-*.dump" -mtime +$ACCOUNTS_BACKUP_DAYS -delete'
EOF
cat > /etc/systemd/system/hoi4-accounts-backup.timer <<'EOF'
[Unit]
Description=Nightly dump of the HOI4 accounts database

[Timer]
OnCalendar=*-*-* 03:30:00
RandomizedDelaySec=15m
Persistent=true

[Install]
WantedBy=timers.target
EOF
systemctl daemon-reload
systemctl enable --now hoi4-accounts-backup.timer >/dev/null

echo "== HTTPS"
EDGE_MEM=caddy
if [ "$ACCOUNTS_EDGE" = tunnel ]; then
  EDGE_MEM=hoi4-accounts-tunnel
  if ! command -v cloudflared >/dev/null 2>&1; then
    mkdir -p --mode=0755 /usr/share/keyrings
    curl -fsSL https://pkg.cloudflare.com/cloudflare-main.gpg -o /usr/share/keyrings/cloudflare-main.gpg
    echo "deb [signed-by=/usr/share/keyrings/cloudflare-main.gpg] https://pkg.cloudflare.com/cloudflared any main" > /etc/apt/sources.list.d/cloudflared.list
    apt-get update -q
    apt-get install -y -q cloudflared
  fi
  if [ ! -s "$ETC/tunnel.env" ] || [ "${ACCOUNTS_RESET_TUNNEL:-0}" = 1 ]; then
    printf 'Cloudflare Tunnel token for %s (hidden, not saved anywhere else): ' "$ACCOUNTS_DOMAIN"
    stty -echo 2>/dev/null || true
    read -r TUNNEL_TOKEN || TUNNEL_TOKEN=""
    stty echo 2>/dev/null || true
    echo
    if [ -n "$TUNNEL_TOKEN" ]; then
      umask 077
      printf 'TUNNEL_TOKEN=%s\n' "$TUNNEL_TOKEN" > "$ETC/tunnel.env"
      umask 022
    fi
    unset TUNNEL_TOKEN
  fi
  if [ -s "$ETC/tunnel.env" ]; then
    cat > /etc/systemd/system/hoi4-accounts-tunnel.service <<EOF
[Unit]
Description=Cloudflare Tunnel for the HOI4 accounts service
After=network-online.target hoi4-accounts.service
Wants=network-online.target

[Service]
EnvironmentFile=$ETC/tunnel.env
ExecStart=$(command -v cloudflared) --no-autoupdate tunnel run
Restart=on-failure
RestartSec=5
DynamicUser=yes
MemoryHigh=64M
MemoryMax=96M
NoNewPrivileges=true
ProtectSystem=strict
ProtectHome=true

[Install]
WantedBy=multi-user.target
EOF
    systemctl daemon-reload
    systemctl enable hoi4-accounts-tunnel >/dev/null
    systemctl restart hoi4-accounts-tunnel
  else
    echo "No tunnel token yet: the service runs locally only. Rerun to enter it." >&2
  fi
elif ss -ltnH '( sport = :443 )' | grep -q . && ! systemctl is-active --quiet caddy; then
  echo "Port 443 is already served by another program. Add this to its configuration:"
  echo "  $ACCOUNTS_HOST -> http://127.0.0.1:$ACCOUNTS_PORT (pass X-Forwarded-For)"
else
  if ! command -v caddy >/dev/null 2>&1; then
    if ! apt-get install -y -q caddy; then
      # Not packaged in this release (Ubuntu 22.04): Caddy's own signed apt repository.
      apt-get install -y -q debian-keyring debian-archive-keyring apt-transport-https gnupg
      curl -fsSL https://dl.cloudsmith.io/public/caddy/stable/gpg.key | gpg --dearmor -o /usr/share/keyrings/caddy-stable-archive-keyring.gpg
      curl -fsSL https://dl.cloudsmith.io/public/caddy/stable/debian.deb.txt > /etc/apt/sources.list.d/caddy-stable.list
      apt-get update -q
      apt-get install -y -q caddy
    fi
  fi
  mkdir -p /etc/caddy/sites
  cat > /etc/caddy/sites/hoi4-accounts.caddy <<EOF
$ACCOUNTS_HOST {
	encode gzip
	reverse_proxy 127.0.0.1:$ACCOUNTS_PORT
}
EOF
  if ! grep -q 'import sites/\*' /etc/caddy/Caddyfile 2>/dev/null; then
    if grep -q ':80 {' /etc/caddy/Caddyfile 2>/dev/null && [ "$(grep -c . /etc/caddy/Caddyfile)" -lt 30 ]; then
      # The packaged default page only: replace it.
      printf 'import sites/*\n' > /etc/caddy/Caddyfile
    else
      printf '\nimport sites/*\n' >> /etc/caddy/Caddyfile
    fi
  fi
  mkdir -p /etc/systemd/system/caddy.service.d
  printf '[Service]\nMemoryMax=96M\n' > /etc/systemd/system/caddy.service.d/memory.conf
  systemctl daemon-reload
  systemctl enable caddy >/dev/null
  systemctl reload caddy 2>/dev/null || systemctl restart caddy
  if command -v ufw >/dev/null 2>&1 && ufw status | grep -q "Status: active"; then
    ufw allow 80/tcp >/dev/null
    ufw allow 443/tcp >/dev/null
  fi
fi

echo "== check"
LOCAL=fail
for _ in 1 2 3 4 5 6 7 8 9 10; do
  if curl -fsS "http://127.0.0.1:$ACCOUNTS_PORT/readyz" >/dev/null 2>&1; then LOCAL=ok; break; fi
  sleep 2
done
PUBLIC=fail
for _ in 1 2 3 4 5 6 7 8 9 10 11 12; do
  if curl -fsS --max-time 10 "https://$ACCOUNTS_HOST/readyz" >/dev/null 2>&1; then PUBLIC=ok; break; fi
  sleep 5
done
mem() { v="$(systemctl show -p MemoryCurrent --value "$1" 2>/dev/null)"; case "$v" in ''|'[not set]') echo "?";; *) echo "$((v / 1048576)) MB";; esac; }

echo
echo "RESULT"
echo "  service local:  $LOCAL (127.0.0.1:$ACCOUNTS_PORT)"
echo "  public https:   $PUBLIC (https://$ACCOUNTS_HOST)"
echo "  reset mail:     $MAIL_STATE"
if [ -n "$ACCOUNTS_SIGNUP_ALLOWLIST" ]; then echo "  sign-up:        invite-only ($(echo "$ACCOUNTS_SIGNUP_ALLOWLIST" | tr , "\n" | grep -c .) addresses)"; else echo "  sign-up:        open"; fi
echo "  memory at rest: service $(mem hoi4-accounts), postgresql $(mem "postgresql@$PGVER-main"), $EDGE_MEM $(mem "$EDGE_MEM")"
echo "  free now:       $(free -m | awk '/^Mem:/ {print $7}') MB available"
echo "  backups:        nightly in $BACKUP_DIR, kept $ACCOUNTS_BACKUP_DAYS days"
if [ "$ACCOUNTS_EDGE" = caddy ] && [ "$ACCOUNTS_HOST" != "$ACCOUNTS_DOMAIN" ] && [ -n "$PUBLIC_IP" ]; then
  echo "  proper name:    add DNS A record ${ACCOUNTS_DOMAIN%%.*} -> $PUBLIC_IP (DNS only), then rerun"
fi
if [ "$PUBLIC" != ok ]; then
  if [ "$ACCOUNTS_EDGE" = tunnel ]; then
    echo "  If public https failed: check the tunnel's public hostname points at http://localhost:$ACCOUNTS_PORT."
  else
    echo "  If public https failed: open ports 80 and 443 in the provider's firewall, then rerun."
  fi
fi
[ "$LOCAL" = ok ] || { echo "See: journalctl -u hoi4-accounts -n 50" >&2; exit 1; }
