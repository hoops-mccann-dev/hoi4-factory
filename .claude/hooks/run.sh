#!/usr/bin/env sh
# Run one hook of .claude/hooks with a single Python start. Usage: run.sh <hook name>, the event on stdin.
# scripts/py.sh starts Python twice (a version probe, then the run), too slow for a hook on every call.
# The hooks need only the standard library of Python 3.9 or newer. With no Python, a hook lets everything through.
hook="$1"
input=$(cat)
if [ "$hook" = pre_bash ]; then
  case "$input" in
    *python*|*py\ -*|*py.sh*|*\"py\"*|*docker*|*rm\ -*|*commit*) ;;
    *) exit 0 ;;
  esac
fi
here=$(dirname "$0")
if command -v py >/dev/null 2>&1; then set -- py -3; else
  for p in python3 python; do command -v "$p" >/dev/null 2>&1 && { set -- "$p"; break; }; done
fi
[ "$#" -gt 0 ] && [ "$1" != "$hook" ] || exit 0
printf '%s' "$input" | "$@" -X utf8 -I -S -B "$here/$hook.py"
