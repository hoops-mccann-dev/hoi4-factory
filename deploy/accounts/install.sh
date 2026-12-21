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
# The secret asked for is the SMTP secret: many providers (Polpo included) refuse the webmail
# password over SMTP and want an access token or app password made in the mailbox settings.
# Without ACCOUNTS_SMTP_HOST the service runs with reset mail off, and the clients say so.
#
# Discord: linking a Discord user to an account (scope identify) needs a Discord application.
# Its Client ID and Client Secret are asked once (Enter skips), the secret at a hidden prompt,
# and tested against Discord before they are saved. ACCOUNTS_RESET_DISCORD=1 asks again.
# Sign-in with Discord, Google and GitHub: Discord sign-in reuses the saved Discord application.
# Google and GitHub each ask once for a Client ID (visible) and a Client Secret (hidden), Enter
# skips, and are tested against the provider before they are saved. A rerun asks only for what
# is not saved yet. ACCOUNTS_RESET_GOOGLE=1 or ACCOUNTS_RESET_GITHUB=1 asks again. Register the
# callbacks the RESULT block prints at each provider.
# Support bot: a service token is generated once into /etc/hoi4-accounts-bot/token, readable by
# root and ACCOUNTS_BOT_GROUP (default ubuntu), the user the community bot runs as. The service
# keeps only its SHA-256. The assistant routes forward to the bot's API at
# ACCOUNTS_ASSISTANT_URL (default http://127.0.0.1:8789/v1/assistant) with the same token.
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
# Mail links open the site's sign-in page, which reads the token from the address, whichever
# client the person registered with. Set a variable to the link up to the token: the token goes
# at the end. Unset, a rerun keeps the link already saved on this machine.
saved_link() { [ -f /etc/hoi4-accounts/env ] || return 0; sed -n "s/^$1=\(.*\){token}\$/\1/p" /etc/hoi4-accounts/env; }
[ -n "${ACCOUNTS_RESET_LINK+x}" ] || ACCOUNTS_RESET_LINK="$(saved_link FACTORY_RESET_LINK)"
[ -n "${ACCOUNTS_VERIFY_LINK+x}" ] || ACCOUNTS_VERIFY_LINK="$(saved_link FACTORY_VERIFY_LINK)"
ACCOUNTS_RESET_LINK="${ACCOUNTS_RESET_LINK:-https://hoi4factory.app/signin?reset_token=}{token}"
ACCOUNTS_VERIFY_LINK="${ACCOUNTS_VERIFY_LINK:-https://hoi4factory.app/signin?verify_token=}{token}"
# The public site. A sign-in provider stays off until its client id and secret are saved.
ACCOUNTS_PUBLIC_URL="${ACCOUNTS_PUBLIC_URL:-https://hoi4factory.app}"
# The list is checked against the address typed, so register an invited address right after the
# install, before anyone else can guess it.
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
ACCOUNTS_VERSION="${ACCOUNTS_VERSION:-0.6.1}"
ACCOUNTS_PORT="${ACCOUNTS_PORT:-8788}"
ACCOUNTS_BACKUP_DAYS="${ACCOUNTS_BACKUP_DAYS:-7}"
ACCOUNTS_ORIGINS="${ACCOUNTS_ORIGINS:-https://hoi4factory.app,https://app.hoi4factory.app,https://panel.hoi4factory.app,https://docs.hoi4factory.app,https://hoi4-factory-panel.hoops-mccann-dev1-3892.workers.dev,tauri://localhost,http://tauri.localhost,https://tauri.localhost}"
REPO="hoops-mccann-dev/hoi4-factory"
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
if ! dpkg -s postgresql >/dev/null 2>&1; then
  # PostgreSQL is new on this machine: do not create the default "main" cluster, only ours.
  apt-get install -y -q postgresql-common
  if [ ! -d /etc/postgresql ] || [ -z "$(ls -A /etc/postgresql 2>/dev/null)" ]; then
    mkdir -p /etc/postgresql-common
    if grep -q '^#\?create_main_cluster' /etc/postgresql-common/createcluster.conf 2>/dev/null; then
      sed 's/^#\?create_main_cluster.*/create_main_cluster = false/' /etc/postgresql-common/createcluster.conf > /etc/postgresql-common/createcluster.conf.new
      mv /etc/postgresql-common/createcluster.conf.new /etc/postgresql-common/createcluster.conf
    else
      echo 'create_main_cluster = false' >> /etc/postgresql-common/createcluster.conf
    fi
  fi
fi
apt-get install -y -q postgresql curl ca-certificates openssl python3

echo "== PostgreSQL: our own small cluster, other clusters untouched"
PGVER="$(ls /usr/lib/postgresql | sort -n | tail -1)"
PGPORT="${ACCOUNTS_PG_PORT:-5433}"
CLUSTER=hoi4
PGUNIT="postgresql@$PGVER-$CLUSTER"
if ! pg_lsclusters -h | awk '{print $1" "$2}' | grep -qx "$PGVER $CLUSTER"; then
  pg_createcluster "$PGVER" "$CLUSTER" --port "$PGPORT" >/dev/null
fi
CONF_DIR="/etc/postgresql/$PGVER/$CLUSTER/conf.d"
mkdir -p "$CONF_DIR"
NEW_CONF="$(mktemp)"
cat > "$NEW_CONF" <<EOF
# Small settings for a 1 GB VPS shared with other services. This cluster only.
listen_addresses = 'localhost'
port = $PGPORT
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
PG_CHANGED=0
if ! cmp -s "$NEW_CONF" "$CONF_DIR/hoi4-accounts.conf"; then
  mv "$NEW_CONF" "$CONF_DIR/hoi4-accounts.conf"
  chmod 0644 "$CONF_DIR/hoi4-accounts.conf"
  PG_CHANGED=1
else
  rm -f "$NEW_CONF"
fi
mkdir -p "/etc/systemd/system/$PGUNIT.service.d"
NEW_CAP='[Service]
MemoryHigh=128M
MemoryMax=160M'
if [ "$(cat "/etc/systemd/system/$PGUNIT.service.d/memory.conf" 2>/dev/null)" != "$NEW_CAP" ]; then
  printf '%s\n' "$NEW_CAP" > "/etc/systemd/system/$PGUNIT.service.d/memory.conf"
  PG_CHANGED=1
fi
systemctl daemon-reload
systemctl enable "$PGUNIT" >/dev/null 2>&1 || true
if [ "$PG_CHANGED" = 1 ] || ! systemctl is-active --quiet "$PGUNIT"; then
  systemctl restart "$PGUNIT"
fi
psql_hoi4() { su postgres -c "psql -q -X -p $PGPORT -v ON_ERROR_STOP=1 $*"; }

mkdir -p "$ETC"
chmod 0750 "$ETC"
if ! id hoi4-accounts >/dev/null 2>&1; then
  useradd --system --home /nonexistent --shell /usr/sbin/nologin hoi4-accounts
fi
chgrp hoi4-accounts "$ETC"

# Roles and database. Passwords come from db.secrets when it exists, and are applied every run
# (ALTER ROLE), so the roles always match the file. A new file is written only after success.
if [ -f "$ETC/db.secrets" ]; then
  # shellcheck disable=SC1091
  . "$ETC/db.secrets"
else
  OWNER_PW="$(openssl rand -hex 24)"
  APP_PW="$(openssl rand -hex 24)"
fi
psql_hoi4 <<EOF
DO \$\$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'accounts_owner') THEN
    CREATE ROLE accounts_owner LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE;
  END IF;
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'factory_app') THEN
    CREATE ROLE factory_app NOLOGIN NOSUPERUSER NOBYPASSRLS NOCREATEDB NOCREATEROLE;
  END IF;
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'accounts_app') THEN
    CREATE ROLE accounts_app LOGIN NOSUPERUSER NOBYPASSRLS NOCREATEDB NOCREATEROLE;
  END IF;
END
\$\$;
ALTER ROLE accounts_owner PASSWORD '$OWNER_PW';
ALTER ROLE accounts_app PASSWORD '$APP_PW';
GRANT factory_app TO accounts_app;
EOF
if [ "$(su postgres -c "psql -X -p $PGPORT -tAc \"SELECT 1 FROM pg_database WHERE datname = 'hoi4_accounts'\"")" != 1 ]; then
  psql_hoi4 -c "'CREATE DATABASE hoi4_accounts OWNER accounts_owner'"
fi
psql_hoi4 <<'EOF'
REVOKE ALL ON DATABASE hoi4_accounts FROM PUBLIC;
GRANT CONNECT ON DATABASE hoi4_accounts TO accounts_app;
EOF
if [ ! -f "$ETC/db.secrets" ]; then
  umask 077
  printf 'OWNER_PW=%s\nAPP_PW=%s\n' "$OWNER_PW" "$APP_PW" > "$ETC/db.secrets.new"
  mv "$ETC/db.secrets.new" "$ETC/db.secrets"
  umask 022
fi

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
  printf 'SMTP access token or mailbox password of %s at %s (hidden, not saved anywhere else). Many providers want an access token or app password from the mailbox settings, not the webmail password: ' "$ACCOUNTS_SMTP_USER" "$ACCOUNTS_SMTP_HOST"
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
      echo "Nothing saved. Check host, port and secret (an SMTP access token or app password, not the webmail password, at most providers), then rerun with ACCOUNTS_RESET_MAIL=1." >&2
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

echo "== discord"
if [ ! -s "$ETC/discord.env" ] || [ "${ACCOUNTS_RESET_DISCORD:-0}" = 1 ]; then
  printf 'Discord application Client ID (digits, Enter to skip): '
  read -r DC_ID || DC_ID=""
  case "$DC_ID" in *[!0-9]*) echo "A Client ID has digits only. Discord linking stays off." >&2; DC_ID="" ;; esac
  if [ -n "$DC_ID" ]; then
    printf 'Discord application Client Secret (hidden, not saved anywhere else): '
    stty -echo 2>/dev/null || true
    read -r DC_SECRET || DC_SECRET=""
    stty echo 2>/dev/null || true
    echo
    NETRC="$(mktemp)"
    chmod 600 "$NETRC"
    printf 'machine discord.com login %s password %s\n' "$DC_ID" "$DC_SECRET" > "$NETRC"
    # A client-credentials grant proves the id and secret without involving any user.
    if [ -n "$DC_SECRET" ] && curl -fsS --max-time 20 --netrc-file "$NETRC" \
        -d grant_type=client_credentials -d scope=identify https://discord.com/api/oauth2/token >/dev/null 2>&1; then
      echo "Discord accepted the client id and secret."
      umask 077
      printf 'FACTORY_DISCORD_CLIENT_ID=%s\nFACTORY_DISCORD_CLIENT_SECRET=%s\nFACTORY_DISCORD_REDIRECT_URI=https://%s/api/v1/account/discord/callback\nFACTORY_DISCORD_RETURN_URL=%s/account\n' \
        "$DC_ID" "$DC_SECRET" "$ACCOUNTS_HOST" "$ACCOUNTS_PUBLIC_URL" > "$ETC/discord.env"
      umask 022
    else
      echo "Discord refused the client id or secret. Nothing saved: rerun with ACCOUNTS_RESET_DISCORD=1." >&2
    fi
    rm -f "$NETRC"
    unset DC_SECRET
  fi
fi
if [ -s "$ETC/discord.env" ]; then DISCORD_STATE=on; else DISCORD_STATE=off; fi

# Asks for the OAuth client of a sign-in provider and saves it once the provider accepted it.
# Enter skips. $1 label, $2 setting prefix, $3 file, $4 check. The secret reaches curl through a
# private file, never the command line.
ask_client() {
  printf '%s sign-in Client ID (Enter to skip): ' "$1"
  read -r CL_ID || CL_ID=""
  case "$CL_ID" in *[!A-Za-z0-9._-]*) echo "That is not a $1 Client ID. $1 sign-in stays off." >&2; CL_ID="" ;; esac
  [ -n "$CL_ID" ] || return 0
  printf '%s sign-in Client Secret (hidden, not saved anywhere else): ' "$1"
  # Echo comes back even when the prompt is interrupted.
  trap 'stty echo 2>/dev/null || true' EXIT INT TERM
  stty -echo 2>/dev/null || true
  read -r CL_SECRET || CL_SECRET=""
  stty echo 2>/dev/null || true
  trap - EXIT INT TERM
  echo
  if [ -z "$CL_SECRET" ]; then echo "No secret given. $1 sign-in stays off." >&2; return 0; fi
  # The secret goes into a systemd EnvironmentFile: anything but these characters would be misread.
  case "$CL_SECRET" in *[!A-Za-z0-9._~-]*) echo "That is not a $1 Client Secret. Nothing saved: rerun to try again." >&2; unset CL_SECRET; return 0 ;; esac
  SECFILE="$(mktemp)"
  chmod 600 "$SECFILE"
  printf '%s' "$CL_SECRET" > "$SECFILE"
  CHECK="$("$4" "$CL_ID" "$SECFILE")"
  case "$CHECK" in
    ok)
      echo "$1 accepted the client id and secret."
      umask 077
      printf '%s_CLIENT_ID=%s\n%s_CLIENT_SECRET=%s\n' "$2" "$CL_ID" "$2" "$CL_SECRET" > "$3"
      umask 022 ;;
    refused) echo "$1 refused the client id or secret. Nothing saved: rerun to try again." >&2 ;;
    *) echo "$1 could not be reached to check them. Nothing saved: rerun to try again." >&2 ;;
  esac
  rm -f "$SECFILE"
  unset CL_SECRET
}
# A made-up code with valid credentials is refused as a bad code, with wrong ones as a bad
# client. No user is involved.
check_google() {
  out="$(curl -sS --max-time 20 -d grant_type=authorization_code -d code=install-check \
    -d "redirect_uri=https://$ACCOUNTS_HOST/api/v1/auth/google/callback" -d "client_id=$1" \
    --data-urlencode "client_secret@$2" https://oauth2.googleapis.com/token 2>/dev/null || true)"
  case "$out" in
    *invalid_client*|*unauthorized_client*) echo refused ;;
    *'"error"'*) echo ok ;;
    *) echo unreachable ;;
  esac
}
check_github() {
  out="$(curl -sS --max-time 20 -H 'Accept: application/json' -d code=install-check -d "client_id=$1" \
    --data-urlencode "client_secret@$2" https://github.com/login/oauth/access_token 2>/dev/null || true)"
  case "$out" in
    *bad_verification_code*) echo ok ;;
    *'"error"'*) echo refused ;;
    *) echo unreachable ;;
  esac
}

echo "== sign-in providers"
if [ ! -s "$ETC/google.env" ] || [ "${ACCOUNTS_RESET_GOOGLE:-0}" = 1 ]; then
  ask_client Google FACTORY_GOOGLE "$ETC/google.env" check_google
fi
if [ ! -s "$ETC/github.env" ] || [ "${ACCOUNTS_RESET_GITHUB:-0}" = 1 ]; then
  ask_client GitHub FACTORY_GITHUB "$ETC/github.env" check_github
fi
SIGNIN_ON=""
[ "$DISCORD_STATE" = on ] && SIGNIN_ON="discord"
[ -s "$ETC/google.env" ] && SIGNIN_ON="${SIGNIN_ON:+$SIGNIN_ON }google"
[ -s "$ETC/github.env" ] && SIGNIN_ON="${SIGNIN_ON:+$SIGNIN_ON }github"

echo "== support bot token"
BOT_DIR=/etc/hoi4-accounts-bot
ACCOUNTS_BOT_GROUP="${ACCOUNTS_BOT_GROUP:-ubuntu}"
mkdir -p "$BOT_DIR"
if [ ! -s "$BOT_DIR/token" ]; then
  umask 077
  head -c 32 /dev/urandom | base64 | tr '+/' '-_' | tr -d '=\n' > "$BOT_DIR/token"
  umask 022
fi
if getent group "$ACCOUNTS_BOT_GROUP" >/dev/null 2>&1; then
  chgrp "$ACCOUNTS_BOT_GROUP" "$BOT_DIR" "$BOT_DIR/token"
else
  echo "No group $ACCOUNTS_BOT_GROUP: the bot token is readable by root only." >&2
fi
chmod 0750 "$BOT_DIR"
chmod 0640 "$BOT_DIR/token"
BOT_SHA="$(tr -d '\n' < "$BOT_DIR/token" | sha256sum | cut -d' ' -f1)"

umask 077
cat > "$ENV_FILE" <<EOF
FACTORY_ENV=production
FACTORY_PUBLIC_URL=${ACCOUNTS_PUBLIC_URL:-https://$ACCOUNTS_HOST}
FACTORY_ALLOWED_ORIGINS=$ACCOUNTS_ORIGINS
FACTORY_LISTEN=127.0.0.1:$ACCOUNTS_PORT
FACTORY_TRUST_FORWARDED_FOR=true
FACTORY_DB_MAX_CONNECTIONS=5
FACTORY_SIGNUP_ALLOWLIST=$ACCOUNTS_SIGNUP_ALLOWLIST
FACTORY_RESET_LINK=$ACCOUNTS_RESET_LINK
FACTORY_VERIFY_LINK=$ACCOUNTS_VERIFY_LINK
FACTORY_SKIP_MIGRATIONS=true
DATABASE_URL=postgres://accounts_app:$APP_PW@localhost:$PGPORT/hoi4_accounts
EOF
cat "$ETC/mail.env" >> "$ENV_FILE"
[ -s "$ETC/discord.env" ] && cat "$ETC/discord.env" >> "$ENV_FILE"
[ -s "$ETC/google.env" ] && cat "$ETC/google.env" >> "$ENV_FILE"
[ -s "$ETC/github.env" ] && cat "$ETC/github.env" >> "$ENV_FILE"
# The provider callbacks are on this API's host. A finished sign-in lands on the site's account
# page and a failed one on its sign-in page, which names the reason.
printf 'FACTORY_API_URL=https://%s\nFACTORY_SIGNIN_URL=%s/signin\nFACTORY_POST_LOGIN_REDIRECT=%s/account\n' \
  "$ACCOUNTS_HOST" "$ACCOUNTS_PUBLIC_URL" "$ACCOUNTS_PUBLIC_URL" >> "$ENV_FILE"
printf 'FACTORY_SUPPORT_TOKEN_SHA256=%s\n' "$BOT_SHA" >> "$ENV_FILE"
# The assistant routes forward to the bot's API on this machine with the same token.
printf 'FACTORY_ASSISTANT_URL=%s\nFACTORY_ASSISTANT_TOKEN=%s\n' "${ACCOUNTS_ASSISTANT_URL:-http://127.0.0.1:8789/v1/assistant}" "$(tr -d '\n' < "$BOT_DIR/token")" >> "$ENV_FILE"
umask 022
chgrp hoi4-accounts "$ENV_FILE" "$ETC/mail.env"
chmod 0640 "$ENV_FILE"

echo "== binary $ACCOUNTS_VERSION ($TARGET)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
BASE="https://github.com/$REPO/releases/download/setup-accounts-v$ACCOUNTS_VERSION"
if [ -n "${ACCOUNTS_BINARY_FILE:-}" ]; then
  # A local build, for tests of this script.
  cp "$ACCOUNTS_BINARY_FILE" "$TMP/setup-accounts"
else
  curl -fsSL -o "$TMP/setup-accounts" "$BASE/setup-accounts-$TARGET"
  curl -fsSL -o "$TMP/sum" "$BASE/setup-accounts-$TARGET.sha256"
  ( cd "$TMP" && echo "$(cut -d' ' -f1 sum)  setup-accounts" | sha256sum -c - >/dev/null )
fi
if systemctl is-active --quiet hoi4-accounts && cmp -s "$TMP/setup-accounts" "$BIN"; then
  BIN_SAME=1
else
  BIN_SAME=0
fi
install -m 0755 "$TMP/setup-accounts" "$BIN"

echo "== migrations (as the table owner, apart from the service)"
# The owner password reaches the binary only through this process's environment.
( DATABASE_MIGRATION_URL="postgres://accounts_owner:$OWNER_PW@localhost:$PGPORT/hoi4_accounts" \
  DATABASE_URL="postgres://accounts_app:$APP_PW@localhost:$PGPORT/hoi4_accounts" \
  FACTORY_ENV=production FACTORY_PUBLIC_URL="${ACCOUNTS_PUBLIC_URL:-https://$ACCOUNTS_HOST}" \
  "$BIN" migrate )

echo "== service"
cat > /etc/systemd/system/hoi4-accounts.service <<EOF
[Unit]
Description=HOI4 accounts service (Setup sign-in and sync)
After=network-online.target $PGUNIT.service
Wants=network-online.target
Requires=$PGUNIT.service

[Service]
User=hoi4-accounts
Group=hoi4-accounts
EnvironmentFile=$ENV_FILE
ExecStart=$BIN
Restart=on-failure
RestartSec=5
MemoryHigh=96M
MemoryMax=128M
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
ExecStart=/bin/sh -c 'pg_dump -p $PGPORT -Fc hoi4_accounts > $BACKUP_DIR/hoi4_accounts-\$\$(date -u +%%Y%%m%%d).dump.part && mv $BACKUP_DIR/hoi4_accounts-\$\$(date -u +%%Y%%m%%d).dump.part $BACKUP_DIR/hoi4_accounts-\$\$(date -u +%%Y%%m%%d).dump && ln -sfn $BACKUP_DIR/hoi4_accounts-\$\$(date -u +%%Y%%m%%d).dump $BACKUP_DIR/latest.dump && find $BACKUP_DIR -name "hoi4_accounts-*.dump" -mtime +$ACCOUNTS_BACKUP_DAYS -delete'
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
  CADDY_NEW=0
  if ! command -v caddy >/dev/null 2>&1; then
    CADDY_NEW=1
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
  # Never rewrite an existing Caddyfile: only append our import line, then validate.
  if ! grep -q 'import sites/\*' /etc/caddy/Caddyfile 2>/dev/null; then
    cp /etc/caddy/Caddyfile /etc/caddy/Caddyfile.before-hoi4-accounts 2>/dev/null || true
    printf '\nimport sites/*\n' >> /etc/caddy/Caddyfile
  fi
  if ! caddy validate --config /etc/caddy/Caddyfile --adapter caddyfile >/dev/null 2>&1; then
    rm -f /etc/caddy/sites/hoi4-accounts.caddy
    echo "Caddy refused the combined configuration. Our site file was removed and Caddy was not" >&2
    echo "reloaded, so the other sites keep running. Check: caddy validate --config /etc/caddy/Caddyfile" >&2
    exit 1
  fi
  [ "$CADDY_NEW" = 1 ] && mkdir -p /etc/systemd/system/caddy.service.d
  if [ "$CADDY_NEW" = 1 ] && [ ! -f /etc/systemd/system/caddy.service.d/memory.conf ]; then
    printf '[Service]\nMemoryMax=96M\n' > /etc/systemd/system/caddy.service.d/memory.conf
    systemctl daemon-reload
  fi
  systemctl enable caddy >/dev/null
  if systemctl is-active --quiet caddy; then
    systemctl reload caddy
  else
    systemctl start caddy
  fi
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
# Resident memory of a unit's processes, summed from ps (cgroup counters differ between hosts).
mem() {
  pids="$(systemctl show -p MainPID --value "$1" 2>/dev/null)"
  cg="$(systemctl show -p ControlGroup --value "$1" 2>/dev/null)"
  if [ -n "$cg" ] && [ -r "/sys/fs/cgroup$cg/cgroup.procs" ]; then pids="$(cat "/sys/fs/cgroup$cg/cgroup.procs")"; fi
  kb=0
  for pid in $pids; do
    [ "$pid" -gt 0 ] 2>/dev/null || continue
    r="$(ps -o rss= -p "$pid" 2>/dev/null | tr -d ' ')"
    [ -n "$r" ] && kb=$((kb + r))
  done
  if [ "$kb" -gt 0 ]; then echo "$((kb / 1024)) MB"; else echo "not running"; fi
}

echo
echo "RESULT"
echo "  service local:  $LOCAL (127.0.0.1:$ACCOUNTS_PORT)"
echo "  public https:   $PUBLIC (https://$ACCOUNTS_HOST)"
echo "  reset mail:     $MAIL_STATE"
echo "  discord link:   $DISCORD_STATE"
echo "  sign-in:        ${SIGNIN_ON:-none} (email and password always)"
for p in $SIGNIN_ON; do
  echo "    $p callback: https://$ACCOUNTS_HOST/api/v1/auth/$p/callback (register it at $p)"
done
echo "  bot token:      $BOT_DIR/token (group $ACCOUNTS_BOT_GROUP)"
if [ -n "$ACCOUNTS_SIGNUP_ALLOWLIST" ]; then echo "  sign-up:        invite-only ($(echo "$ACCOUNTS_SIGNUP_ALLOWLIST" | tr , "\n" | grep -c .) addresses)"; else echo "  sign-up:        open"; fi
echo "  memory at rest: service $(mem hoi4-accounts), postgresql $(mem "$PGUNIT"), $EDGE_MEM $(mem "$EDGE_MEM")"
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
