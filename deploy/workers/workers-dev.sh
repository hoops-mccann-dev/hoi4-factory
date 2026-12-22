#!/bin/sh
# Writes the account's workers.dev name to GITHUB_ENV as WORKERS_DEV. The name holds the account's own name, so it is
# never written in the repository and is masked in the log, including in wrangler's output.
# Needs CLOUDFLARE_API_TOKEN, curl and jq. Runs only in GitHub Actions.
set -eu
api=https://api.cloudflare.com/client/v4
get() { curl -s --max-time 20 -H "Authorization: Bearer $CLOUDFLARE_API_TOKEN" "$api$1"; }
zone=$(get "/zones?name=hoi4factory.app")
account=$(printf '%s' "$zone" | jq -r '.result[0].account.id // empty')
zone_id=$(printf '%s' "$zone" | jq -r '.result[0].id // empty')
if [ -z "$account" ]; then
  echo "::error::The token does not see the zone hoi4factory.app (Zone Read)."
  exit 1
fi
echo "::add-mask::$account"
answer=$(get "/accounts/$account/workers/subdomain")
name=$(printf '%s' "$answer" | jq -r '.result.subdomain // empty')
if [ -z "$name" ]; then
  echo "::error::The token cannot read the workers.dev name: $(printf '%s' "$answer" | jq -c '.errors')"
  exit 1
fi
echo "::add-mask::$name"
{
  echo "WORKERS_DEV=$name.workers.dev"
  echo "CF_ACCOUNT=$account"
  echo "CF_ZONE=$zone_id"
} >> "$GITHUB_ENV"
