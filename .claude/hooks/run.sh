#!/usr/bin/env sh
# Run one hook of .claude/hooks with a single Python start. Usage: run.sh <hook name>, the event on stdin.
# scripts/py.sh probes each candidate first (rule R4 of the shared resolver), too slow for a hook on every
# call, so a hook takes the interpreter py.sh last passed (.work/python-path), then python3 or python that
# is not the Windows app execution alias, and a plain `py -3` last, because it picks the newest Python.
# The hooks need only the standard library of Python 3.9 or newer. With no Python, a hook lets everything through.
hook="$1"
input=$(cat)
if [ "$hook" = pre_bash ]; then
  case "$input" in
    *python*|*py\ -*|*py.sh*|*\"py\"*|*docker*|*rm\ -*|*commit*) ;;
    *) exit 0 ;;
  esac
fi
here=${0%[/\\]*}
cache=${PY_SH_CACHE:-$here/../../.work/python-path}
last=""
[ -f "$cache" ] && IFS= read -r last < "$cache"
last=${last%"$(printf '\r')"}
if [ -n "$last" ] && [ -f "$last" ]; then set -- "$last"; else
  for p in python3 python; do
    w=$(command -v "$p" 2>/dev/null) || continue
    case "$w" in */WindowsApps/*) continue ;; esac
    set -- "$p"
    break
  done
  [ "$1" = "$hook" ] && command -v py >/dev/null 2>&1 && set -- py -3
fi
[ "$#" -gt 0 ] && [ "$1" != "$hook" ] || exit 0
printf '%s' "$input" | "$@" -X utf8 -I -S -B "$here/$hook.py"
