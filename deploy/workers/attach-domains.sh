#!/bin/sh
# Gives two Workers a custom domain on hoi4factory.app. It changes no Worker code, secret or workers.dev address, and
# it touches no existing DNS record: a name that is already in use stops it.
# Needs CLOUDFLARE_API_TOKEN, and CF_ACCOUNT and CF_ZONE from workers-dev.sh. Safe to run again.
set -eu
api=https://api.cloudflare.com/client/v4
call() {
  method=$1; path=$2; shift 2
  curl -s --max-time 30 -X "$method" -H "Authorization: Bearer $CLOUDFLARE_API_TOKEN" -H "Content-Type: application/json" "$api$path" "$@"
}
ok() { [ "$(printf '%s' "$1" | jq -r '.success')" = true ]; }
stop() { echo "::error::$1: $(printf '%s' "$2" | jq -c '.errors')"; exit 1; }

attach() {
  host=$1; service=$2
  have=$(call GET "/accounts/$CF_ACCOUNT/workers/domains?hostname=$host")
  ok "$have" || stop "Reading the Workers domains failed (Workers Scripts Read)" "$have"
  now=$(printf '%s' "$have" | jq -r --arg h "$host" '[.result[] | select(.hostname == $h) | .service][0] // empty')
  if [ "$now" = "$service" ]; then echo "$host already belongs to $service."; return; fi
  if [ -n "$now" ]; then echo "::error::$host belongs to another Worker, $now."; exit 1; fi
  dns=$(call GET "/zones/$CF_ZONE/dns_records?name=$host")
  ok "$dns" || stop "Reading the DNS records failed (DNS Read)" "$dns"
  if [ "$(printf '%s' "$dns" | jq '.result | length')" != 0 ]; then
    echo "::error::$host already has a DNS record. Nothing was changed."; exit 1
  fi
  body=$(jq -nc --arg h "$host" --arg s "$service" --arg z "$CF_ZONE" '{hostname: $h, service: $s, zone_id: $z, environment: "production"}')
  put=$(call PUT "/accounts/$CF_ACCOUNT/workers/domains" --data "$body")
  ok "$put" || stop "Attaching $host failed (Workers Scripts Edit, Workers Routes Edit or DNS Edit)" "$put"
  echo "$host now belongs to $service."
}

attach records.hoi4factory.app hoi4-improvement-loop
attach assistant.hoi4factory.app hoi4-mod-setup-free
