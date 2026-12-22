#!/bin/sh
# Sends the same harmless requests to the old and the new address of both Workers and compares status and body.
# No request stores a record or reaches a model: they are refused by design. READ_SECRET is optional.
set -eu
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
failed=0
ask() {
  out=$1; url=$2; shift 2
  curl -s -o "$out" -w '%{http_code}' --max-time 15 "$@" "$url" || true
}
same() {
  label=$1; want=$2; old=$3; new=$4; shift 4
  a=$(ask "$tmp/a" "$old" "$@"); b=$(ask "$tmp/b" "$new" "$@")
  if [ "$a" = "$want" ] && [ "$b" = "$want" ] && cmp -s "$tmp/a" "$tmp/b"; then
    echo "ok    $label: $a on both, same body"
  else
    echo "FAIL  $label: old $a, new $b, want $want"; failed=1
  fi
}
records_old="https://hoi4-improvement-loop.$WORKERS_DEV/v1/records"
records_new=https://records.hoi4factory.app/v1/records
relay_old="https://hoi4-mod-setup-free.$WORKERS_DEV/v1/chat/completions"
relay_new=https://assistant.hoi4factory.app/v1/chat/completions
# A new name and its certificate can take a few minutes.
tries=0
for url in "$records_new" "$relay_new"; do
  until [ "$(ask /dev/null "$url")" != 000 ] || [ "$tries" -ge 60 ]; do tries=$((tries + 1)); sleep 5; done
done
same "records, read without the secret" 401 "$records_old?after=0&limit=1" "$records_new?after=0&limit=1"
# Answers 200 with accepted 0: the report is refused and nothing is stored.
same "records, an empty report from the Python client" 200 "$records_old" "$records_new" \
  -X POST -H 'content-type: application/json' -A 'hoi4-usage-record/1.0.0' --data '{}'
if [ -n "${READ_SECRET:-}" ]; then
  same "records, read with the secret" 200 "$records_old?after=0&limit=1" "$records_new?after=0&limit=1" -H "authorization: Bearer $READ_SECRET"
fi
same "assistant, wrong method" 405 "$relay_old" "$relay_new"
same "assistant, an empty request" 400 "$relay_old" "$relay_new" -X POST -H 'content-type: application/json' -A '' --data '{}'
exit "$failed"
