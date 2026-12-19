#!/bin/sh
# Copies the latest nightly dump of the HOI4 accounts database from the VPS to this machine.
#
#   ACCOUNTS_SSH=<user>@<vps address> scripts/accounts-backup-pull.sh
#
# Uses your own SSH key (no secret lives in this repository). The remote user needs
# passwordless sudo (the default user on most VPS images has it). Keeps the newest
# ACCOUNTS_KEEP dumps (default 14) in ACCOUNTS_BACKUP_DEST (default ~/Backups/hoi4-accounts).
# Restore one with: pg_restore --clean --if-exists -d hoi4_accounts <file> (as postgres).
set -eu

: "${ACCOUNTS_SSH:?set ACCOUNTS_SSH to user@host of the VPS}"
DEST="${ACCOUNTS_BACKUP_DEST:-$HOME/Backups/hoi4-accounts}"
KEEP="${ACCOUNTS_KEEP:-14}"
# Dumps hold emails and password hashes: readable by this user only.
umask 077
mkdir -p "$DEST"

stamp="$(date -u +%Y%m%d-%H%M%S)"
part="$DEST/hoi4_accounts-$stamp.dump.part"
if ! ssh -o BatchMode=yes "$ACCOUNTS_SSH" 'sudo -n cat /var/backups/hoi4-accounts/latest.dump' > "$part"; then
  rm -f "$part"
  echo "Could not read the dump. Check the SSH key and that sudo needs no password there." >&2
  exit 1
fi
# A pg_dump custom-format file starts with PGDMP.
if [ "$(head -c 5 "$part")" != "PGDMP" ]; then
  rm -f "$part"
  echo "The file copied is not a database dump. Nothing kept." >&2
  exit 1
fi
mv "$part" "$DEST/hoi4_accounts-$stamp.dump"
echo "Saved $DEST/hoi4_accounts-$stamp.dump ($(wc -c < "$DEST/hoi4_accounts-$stamp.dump") bytes)."

# Keep the newest KEEP dumps. Names sort by time; the glob is in ascending order.
total=0
for f in "$DEST"/hoi4_accounts-*.dump; do
  [ -e "$f" ] && total=$((total + 1))
done
drop=$((total - KEEP))
for f in "$DEST"/hoi4_accounts-*.dump; do
  [ "$drop" -gt 0 ] || break
  [ -e "$f" ] || continue
  rm -f "$f"
  drop=$((drop - 1))
done
