#!/usr/bin/env sh
# Run a repository Python script with Python 3.11 or newer and UTF-8 I/O, on Windows (Git Bash),
# macOS and Linux. The Windows locale encoding is cp1252, so plain `python` breaks the validator.
#
# It follows rule R4 of the shared resolver (setup-1-0 spec, 18 Dec 2026): try candidates until one
# passes, never stop at the first one found, and run at most 8. A candidate passes when a one-line
# probe shows Python 3.11 or newer with the modules of scripts/toolchain.json (tomllib, json,
# sqlite3), and it is not the Windows app execution alias. Order: the interpreter that passed last
# time (.work/python-path), then per version 3.13, 3.12, 3.11: `py -3.x`, `python3.x`, the
# uv-managed copy and the installers' folders. Then `python3` and `python`, then a plain `py -3`
# last, because it picks the newest Python, which may be a new empty one. With none, `uv run`
# downloads a managed 3.13. Set PY_SH_TRACE=1 to see why each candidate was skipped.
#
# Usage: scripts/py.sh scripts/validate_package.py --root . --working-tree
#
# It refuses to start an interactive interpreter. Python 3.13's REPL started without a console
# prints the same traceback forever, and one background task filled C: with a 50 GB log that way.
set -eu
export PYTHONUTF8=1
export PYTHON_BASIC_REPL=1
if [ "$#" -eq 0 ]; then
  echo "scripts/py.sh: give a script, -c or -m. It does not start an interactive interpreter." >&2
  exit 2
fi
cache=${PY_SH_CACHE:-${0%[/\\]*}/../.work/python-path}
probe='import sys, importlib.util as u
v = "%d.%d" % sys.version_info[:2]
e = sys.executable.replace("\\", "/")
m = [n for n in ("tomllib", "json", "sqlite3") if sys.version_info >= (3, 11) and u.find_spec(n) is None]
r = "too old" if sys.version_info < (3, 11) else "app execution alias" if "/WindowsApps/" in e else m and m[0] + " missing"
print(v + ": " + r if r else e)
sys.exit(1 if r else 0)'
runs=0
skipped=""
chosen=""
# try <how> <command...>: probe one candidate, set $chosen to its interpreter path when it passes.
try() {
  how=$1
  shift
  [ -z "$chosen" ] && [ "$runs" -lt 8 ] || return 0
  case "$1" in
    */*) [ -f "$1" ] || return 0 ;;
    *) w=$(command -v "$1" 2>/dev/null) || return 0
       case "$w" in */WindowsApps/*) skipped="$skipped
  $how: app execution alias"; return 0 ;; esac ;;
  esac
  runs=$((runs + 1))
  if out=$("$@" -I -c "$probe" 2>/dev/null); then chosen=$out; return 0; fi
  skipped="$skipped
  $how: ${out:-did not start}"
}
last=""
[ -f "$cache" ] && IFS= read -r last < "$cache"
last=${last%"$(printf '\r')"}
[ -n "$last" ] && try "last used $last" "$last"
for v in 3.13 3.12 3.11; do
  try "py -$v" py "-$v"
  try "python$v" "python$v"
  if [ -z "$chosen" ] && [ "$runs" -lt 8 ] && command -v uv >/dev/null 2>&1; then
    uvp=$(uv python find --managed-python "$v" 2>/dev/null) && try "uv $v" "$uvp"
  fi
  n=${v%.*}${v#*.}
  try "folder $v" "${LOCALAPPDATA:-/none}/Python/pythoncore-$v-64/python.exe"
  try "folder $v" "${LOCALAPPDATA:-/none}/Programs/Python/Python$n/python.exe"
  try "folder $v" "${ProgramFiles:-/none}/Python$n/python.exe"
  try "folder $v" "/opt/homebrew/bin/python$v"
  try "folder $v" "/Library/Frameworks/Python.framework/Versions/$v/bin/python3"
done
try python3 python3
try python python
try "py -3" py -3
if [ -n "$chosen" ]; then
  [ -n "${PY_SH_TRACE:-}" ] && printf 'scripts/py.sh: %s, skipped:%s\n' "$chosen" "${skipped:- none}" >&2
  if [ -d "${cache%[/\\]*}" ] && [ "$chosen" != "${last:-}" ]; then printf '%s\n' "$chosen" > "$cache" || true; fi
  exec "$chosen" "$@"
fi
if command -v uv >/dev/null 2>&1; then exec uv run --quiet --no-project --python 3.13 python "$@"; fi
echo "scripts/py.sh: no Python 3.11 or newer with tomllib, json and sqlite3 found. Install Python 3.13" \
  "(Windows: the python.org installer; macOS: 'brew install python@3.13' or 'uv python install 3.13')." \
  "Skipped:$skipped" >&2
exit 127
