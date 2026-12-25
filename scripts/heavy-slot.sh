#!/bin/sh
# Heavy jobs on this machine (Blender, the game, a large build, a benchmark) share a small pool of slots (D-113).
#   .work/tripo-round4/slots/s<N>/  one directory per running heavy job (mkdir is atomic), with an owner file
#   .work/tripo-round4/hold         an exclusive hold: while it exists no new heavy job starts
#   .work/tripo-round4/blender.lock the old single Blender lock, still counted as one busy slot while it exists
# The 3D lanes' gated.sh takes a slot from the same pool for each Blender step, so a 3D run never takes a slot itself.
# Usage:
#   scripts/heavy-slot.sh status
#   scripts/heavy-slot.sh take "<what runs, which session>" [max_wait_seconds]              one slot of the pool
#   scripts/heavy-slot.sh take --exclusive "<what runs, which session>" [max_wait_seconds]  every slot (a Windows game launch, a quiet benchmark)
#   scripts/heavy-slot.sh release "<same text or a unique part of it>"
# Take only when the job is ready to start, check the exit code directly (never through a pipe), and release in a trap on EXIT.
# To stop a waiting take, kill only your own take's recorded PID and its children, never a process matched by a command-line
# pattern: on 2026-11-23 a pattern kill ended eight other lanes' waiting takes. Record the PID when your script starts, send
# TERM to the script first so its EXIT trap releases what it holds, then end its children, then check `status` for your text.
# Tests: HEAVY_STATE_DIR moves the whole pool to another folder, HEAVY_MACHINE_FAKE, HEAVY_POLL_SECONDS and HEAVY_SETTLE_SECONDS fake
# the machine lines and the clocks (scripts/test_heavy_slot.sh).
# Pool size: HEAVY_SLOTS, default 4. Every start also needs the machine lines: on Windows free RAM at least 6 GB and at least 8 GB of
# free commit (commit limit minus used), on every machine at least 30 GB free disk. An exclusive take first writes the hold (so nothing new starts), then waits until
# every slot is free. A take prints TAKEN and exits 0. Exit codes: 0 done, 2 usage, 3 timed out waiting, 4 release refused.
set -u
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
dir="${HEAVY_STATE_DIR:-$root/.work/tripo-round4}"
poll_s=${HEAVY_POLL_SECONDS:-30}
settle_s=${HEAVY_SETTLE_SECONDS:-2}
dead_min=${HEAVY_DEAD_AFTER_MIN:-5}
hold="$dir/hold"
legacy="$dir/blender.lock"
slots="$dir/slots"
# Every program a shell script starts costs a new process, and Windows Defender checks each one, so this script reads files
# with shell builtins and does all the group work in one awk call per look (22 Dec 2026).
uname_s=$(uname -s)
# The pool size is read again on every loop: HEAVY_SLOTS if set, else the number in .work/tripo-round4/pool-size, else 4.
# A take that waits keeps up with a change of size this way. Sets n.
set_pool() {
  if [ -n "${HEAVY_SLOTS:-}" ]; then n=$HEAVY_SLOTS
  elif [ -f "$dir/pool-size" ]; then pv=""; { IFS= read -r pv < "$dir/pool-size"; } 2>/dev/null; n=${pv%%[!0-9]*}; [ -n "$n" ] || n=0
  else n=4; fi
}
set_pool
# Reads the first line of file $1 into the variable line (empty when there is none).
first_line() { line=""; { IFS= read -r line < "$1"; } 2>/dev/null; return 0; }

# Reserves: a group of takes keeps slots for itself while one of its takes waits. Each line of .work/tripo-round4/reserves
# is "<name> <count> <pattern>", and a take belongs to the first group whose pattern (an extended regular expression, case
# ignored) matches its text, so list the narrow patterns first. Without that file, HEAVY_RUST_RESERVE or rust-reserve gives
# the old Rust group ("rust" or "cargo"). A waiting take touches a ticket in .work/tripo-round4/<name>-wait every loop. A
# ticket older than 2 minutes is ignored, so a group's unfilled slots go back to everyone as soon as none of its takes waits.
# Priority of a group when the free slots are fewer than the slots kept for waiting groups (D-153): a lower number goes first.
# The order is separate from the pattern order. .work/tripo-round4/reserve-priority holds lines "<name> <number>"; a group not
# listed there gets tutorial 1, rust 2, anything else (3D, ZIN) 3. Groups of one level go by the oldest waiting take (a ticket
# holds the time its take started; an empty ticket counts as starting now).
#
# survey "<own take text>" sets own_grp (the group of that text), kept ("<slots> <names>": the unfilled reserved slots of
# waiting groups that go before it, so this taker must leave them free. Groups that go after it do not hold it back, so two
# groups can never keep the last free slot from each other, 2026-11-28 01:45. A taker with no group, or whose group has
# filled its reserve, leaves every waiting group's slots free) and reserve_lines (the text `status` prints).
survey() {
  survey_text=$1
  res=""
  if [ -f "$dir/reserves" ]; then
    while IFS= read -r line || [ -n "$line" ]; do
      case "$line" in \#*) continue ;; *[![:space:]]*) res="$res$line
" ;; esac
    done < "$dir/reserves"
  else
    r=0
    if [ -n "${HEAVY_RUST_RESERVE:-}" ]; then r=$HEAVY_RUST_RESERVE
    elif [ -f "$dir/rust-reserve" ]; then first_line "$dir/rust-reserve"; r=${line%%[!0-9]*}; fi
    [ "${r:-0}" -gt 0 ] && res="rust $r rust|cargo
"
  fi
  own_grp=""; kept=0; reserve_lines=""
  [ -n "$res" ] || return 0
  prios=""
  if [ -f "$dir/reserve-priority" ]; then
    while IFS= read -r line || [ -n "$line" ]; do prios="$prios$line
"; done < "$dir/reserve-priority"
  fi
  held=""; i=1
  while [ "$i" -le "$n" ]; do
    if [ -f "$slots/s$i/owner" ]; then
      first_line "$slots/s$i/owner"; t=${line#* * }; t=${t% (pid *)}
      held="$held$t
"
    fi
    i=$((i + 1))
  done
  tickets=""
  set -- "$dir"/*-wait
  [ -d "$1" ] && tickets=$(find "$@" -type f -mmin -2 2>/dev/null)
  out=$(HS_RES="$res" HS_PRIO="$prios" HS_HELD="$held" HS_TICKETS="$tickets" HS_TEXT="$survey_text" awk '
    function group(text,   k) { for (k = 1; k <= ng; k++) if (tolower(text) ~ tolower(pat[k])) return k; return 0 }
    BEGIN {
      srand(); now = srand()
      m = split(ENVIRON["HS_RES"], L, "\n")
      for (j = 1; j <= m; j++) {
        line = L[j]; sub(/\r$/, "", line); sub(/^[ \t]+/, "", line); if (line == "") continue
        split(line, f, /[ \t]+/); ng++; name[ng] = f[1]; cnt[ng] = f[2] + 0
        sub(/^[^ \t]+[ \t]+[^ \t]+[ \t]*/, "", line); sub(/[ \t]+$/, "", line); pat[ng] = line
      }
      m = split(ENVIRON["HS_PRIO"], L, "\n")
      for (j = 1; j <= m; j++) { split(L[j], f, /[ \t\r]+/); if (f[1] != "" && f[2] ~ /^[0-9]+$/ && !(f[1] in pr)) pr[f[1]] = f[2] }
      m = split(ENVIRON["HS_HELD"], L, "\n")
      for (j = 1; j <= m; j++) if (L[j] != "") { g = group(L[j]); if (g) used[g]++ }
      m = split(ENVIRON["HS_TICKETS"], L, "\n")
      for (j = 1; j <= m; j++) {
        p = L[j]; if (p == "") continue
        c = split(p, part, "/"); d = part[c - 1]; sub(/-wait$/, "", d)
        v = ""; if ((getline v < p) < 0) v = ""; close(p)
        if (v !~ /^[0-9]+$/) v = now
        if (!(d in start) || v + 0 < start[d]) start[d] = v + 0
      }
      for (k = 1; k <= ng; k++) {
        p = (name[k] in pr) ? pr[name[k]] + 0 : (name[k] == "tutorial" ? 1 : (name[k] == "rust" ? 2 : 3))
        prio[k] = p
      }
      og = ENVIRON["HS_TEXT"] != "" ? group(ENVIRON["HS_TEXT"]) : 0
      own = og ? name[og] : ""
      total = 0; names = ""
      while (1) {
        best = 0
        for (k = 1; k <= ng; k++) {
          if (done[k] || !(name[k] in start) || cnt[k] - used[k] <= 0) continue
          if (!best || prio[k] < prio[best] || (prio[k] == prio[best] && (start[name[k]] < start[name[best]] || (start[name[k]] == start[name[best]] && name[k] < name[best])))) best = k
        }
        if (!best || name[best] == own) break
        done[best] = 1; total += cnt[best] - used[best]; names = names " " name[best]
      }
      print own; print total names
      for (k = 1; k <= ng; k++)
        printf "Reserve %s: %d slot(s) for takes matching \047%s\047, priority %d, %d in use, %s\n", name[k], cnt[k], pat[k], prio[k], used[k], ((name[k] in start) ? "a take is waiting" : "none waiting, so its slots are open")
    }')
  {
    IFS= read -r own_grp; IFS= read -r kept
    while IFS= read -r line; do reserve_lines="$reserve_lines$line
"; done
  } <<EOF
$out
EOF
  return 0
}

# First come, first served among the 3D lanes' gated steps (.work/tripo-round4/gated.sh). Before it claims a slot, gated.sh
# asks `kept`. When the asking step is not among the oldest waiting steps that fit in the free slots, `kept` answers with the
# free slots, so the step keeps waiting and runs no memory check of its own. Without this, every waiting step raced for each
# slot that opened and started its own PowerShell check every 15 s, and a step could wait for hours behind newer ones
# (2026-11-23). Order is the gated.sh process start time. The list of waiting steps is cached for 15 s in
# .work/tripo-round4/queue.cache, so the waiters do not each scan the processes. Only where /proc exists (Git Bash, Linux).
# gated.sh asks `kept` from a command substitution, so the nearest matching ancestor is a forked subshell with the same command
# line. Take the topmost of the matching ancestors, which is the gated.sh process itself (2026-11-24: taking the fork made every
# waiter "not yet listed" and blocked the queue for hours).
is_gated() {
  gc=""; { IFS= read -r gc < "/proc/$1/cmdline"; } 2>/dev/null
  case "$gc" in sh*/tripo-round4/gated.sh*) return 0 ;; esac
  return 1
}
gated_caller() {
  gp=$PPID; gk=0; gfound=""
  while [ "$gk" -lt 8 ] && [ -n "$gp" ] && [ "$gp" != 1 ]; do
    if is_gated "$gp"; then gfound=$gp
    elif [ -n "$gfound" ]; then break
    fi
    gq=""; { IFS= read -r gq < "/proc/$gp/ppid"; } 2>/dev/null
    gp=$gq; gk=$((gk + 1))
  done
  [ -n "$gfound" ] && { echo "$gfound"; return 0; }
  return 1
}
queue_build() {
  ps 2>/dev/null | awk '$NF ~ /\/sh$/ { print $1 }' | while read -r qp; do
    is_gated "$qp" || continue
    qpp=""; { IFS= read -r qpp < "/proc/$qp/ppid"; } 2>/dev/null
    [ -n "$qpp" ] && is_gated "$qpp" && continue
    grep -qs "(pid $qp)" "$slots"/s*/owner && continue
    qs=""; { IFS= read -r qs < "/proc/$qp/stat"; } 2>/dev/null
    set -- $qs
    [ "$#" -ge 22 ] || continue
    eval "qst=\${22}"
    echo "$qst $qp"
  done | sort -n
}
queue_list() {
  qcache="$dir/queue.cache"; qnow=$(date +%s); qt=0
  [ -f "$qcache" ] && { IFS= read -r qt < "$qcache"; } 2>/dev/null
  case "$qt" in ''|*[!0-9]*) qt=0 ;; esac
  [ -d "$dir/.queue.lock" ] && [ -n "$(find "$dir/.queue.lock" -mmin +2 2>/dev/null)" ] && rmdir "$dir/.queue.lock" 2>/dev/null
  if [ $((qnow - qt)) -ge 15 ] && mkdir "$dir/.queue.lock" 2>/dev/null; then
    { echo "$qnow"; queue_build; } > "$qcache.$$" && mv -f "$qcache.$$" "$qcache"
    rmdir "$dir/.queue.lock" 2>/dev/null
  fi
  [ -f "$qcache" ] && tail -n +2 "$qcache"
  return 0
}

# Memory lines on Windows: free RAM at least 6 GB and free commit (limit minus used) at least 8 GB. The limit moves with the page file,
# so no fixed number of used commit works. The maintainer may approve looser lines for a set time:
# .work/tripo-round4/mem-lines holds "<free RAM GB> <free commit GB> <until, epoch seconds>" and is ignored once that time has passed.
mem_lines() {
  mlf=6; mlc=8
  if [ -f "$dir/mem-lines" ]; then
    mo=""; { IFS= read -r mo < "$dir/mem-lines"; } 2>/dev/null
    set -- $mo
    if [ "$#" -ge 3 ]; then
      case "$1$2$3" in *[!0-9.]*) ;; *) [ "$(date +%s)" -lt "$3" ] && { mlf=$1; mlc=$2; } ;; esac
    fi
  fi
  echo "$mlf $mlc"
}

# Test hook: HEAVY_MACHINE_FAKE=ok passes the machine lines, any other text fails them with that text as the reason.
# Sets reason and returns 1 when a line blocks a start.
machine_ok() {
  reason=""
  if [ -n "${HEAVY_MACHINE_FAKE:-}" ]; then
    [ "$HEAVY_MACHINE_FAKE" = ok ] && return 0
    reason=$HEAVY_MACHINE_FAKE; return 1
  fi
  # The disk line is 30 GB. A number of GB in .work/tripo-round4/disk-line-gb (10 to 100) replaces it while the
  # file exists, for a night the maintainer allows it. Remove the file to get the 30 GB line back.
  disk_gb=30
  if [ -f "$dir/disk-line-gb" ]; then
    first_line "$dir/disk-line-gb"; v=${line%%[!0-9]*}
    if [ -n "$v" ] && [ "$v" -ge 10 ] && [ "$v" -le 100 ]; then disk_gb=$v; fi
  fi
  case "$uname_s" in
    MINGW*|MSYS*|CYGWIN*)
      # Memory lines on Windows: free RAM at least 6 GB and free commit (limit minus used) at least 8 GB. Looser lines for a set time:
      # .work/tripo-round4/mem-lines holds "<free RAM GB> <free commit GB> <until, epoch seconds>", ignored once that time has passed.
      ml=""; [ -f "$dir/mem-lines" ] && { first_line "$dir/mem-lines"; ml=$line; }
      reason=$(HS_DIR="$dir" HS_DISK="$disk_gb" HS_ML="$ml" powershell -NoProfile -Command '
        $inv = [Globalization.CultureInfo]::InvariantCulture
        $drive = New-Object IO.DriveInfo ([IO.Path]::GetPathRoot((Get-Item -LiteralPath $env:HS_DIR).FullName))
        if ($drive.AvailableFreeSpace -lt [int]$env:HS_DISK * 1GB) { [Console]::Out.Write("disk: under $($env:HS_DISK) GB free"); exit }
        $lf = 6.0; $lc = 8.0; $m = "$($env:HS_ML)".Trim() -split "\s+"
        if ($m.Count -ge 3 -and ($m[0..2] -join "") -match "^[0-9.]+$") {
          if ([DateTimeOffset]::UtcNow.ToUnixTimeSeconds() -lt [double]::Parse($m[2], $inv)) { $lf = [double]::Parse($m[0], $inv); $lc = [double]::Parse($m[1], $inv) }
        }
        $os = Get-CimInstance Win32_OperatingSystem
        $free = [math]::Round($os.FreePhysicalMemory / 1MB, 1); $commit = [math]::Round($os.FreeVirtualMemory / 1MB, 1)
        if ($free -lt $lf -or $commit -lt $lc) { [Console]::Out.Write([string]::Format($inv, "memory: free RAM {0:0.0} GB, free commit {1:0.0} GB (need {2} GB free RAM and {3} GB free commit)", $free, $commit, $lf, $lc)) }
        else { [Console]::Out.Write("ok") }')
      case "$reason" in
        ok) reason=""; return 0 ;;
        "") reason="memory: the machine reading failed"; return 1 ;;
        *) return 1 ;;
      esac ;;
  esac
  free_kb=$(df -k "$dir" | tail -1 | awk '{print $4}')
  if [ "$free_kb" -lt $((disk_gb * 1048576)) ]; then reason="disk: under $disk_gb GB free"; return 1; fi
  return 0
}

# Counts the busy slots into u.
used() {
  u=0
  [ -d "$legacy" ] && u=1
  i=1
  while [ "$i" -le "$n" ]; do
    [ -d "$slots/s$i" ] && u=$((u + 1))
    i=$((i + 1))
  done
}

list() {
  [ -f "$hold" ] && { first_line "$hold"; echo "EXCLUSIVE hold: $line"; }
  [ -d "$legacy" ] && { first_line "$legacy/owner"; echo "slot (old blender.lock): $line"; }
  i=1
  while [ "$i" -le "$n" ]; do
    [ -d "$slots/s$i" ] && { first_line "$slots/s$i/owner"; echo "slot s$i: $line"; }
    i=$((i + 1))
  done
  return 0
}

# The recorded pid is the shell that called take, so a take must be made by the script that runs the job (or by a long-lived
# shell). A caller that cannot be that shell sets HEAVY_OWNER_PID to the pid of the process that lives as long as the job.
stamp() { printf '%s %s (pid %s)\n' "$(date '+%Y-%m-%d %H:%M')" "$1" "${HEAVY_OWNER_PID:-$PPID}"; }

# Plain takes have no heartbeat, so a job that dies without its EXIT trap would hold its slot forever (2026-11-28: two dead slots
# for almost three hours). A slot is cleared when its owner file is older than HEAVY_DEAD_AFTER_MIN minutes (default 5) and the
# pid it records is gone, or when its folder has had no owner file for that long. A slot with no pid in its owner text, or with
# pid 1 or less, is never cleared this way. The pid is an MSYS pid under Git Bash, where kill -0 checks it. A native Windows
# parent shows its Windows pid instead, so on Windows a pid that kill cannot see is also looked up with ps -W (a match there
# keeps the slot). Each cleared slot is logged in .work/tripo-round4/cleared.log, and printed unless the caller is quiet.
pid_alive() {
  kill -0 "$1" 2>/dev/null && return 0
  case "$uname_s" in
    MINGW*|MSYS*|CYGWIN*) ps -W 2>/dev/null | awk -v p="$1" '$1 == p || $4 == p { f = 1 } END { exit !f }' && return 0 ;;
  esac
  return 1
}
sweep_dead() {
  [ -d "$slots" ] || return 0
  stale=$(find "$slots" -mindepth 1 -maxdepth 2 -mmin +"$dead_min" 2>/dev/null)
  [ -n "$stale" ] || return 0
  si=1
  while [ "$si" -le "$n" ]; do
    sd="$slots/s$si"; si=$((si + 1))
    [ -d "$sd" ] || continue
    if [ -f "$sd/owner" ]; then sf="$sd/owner"; else sf="$sd"; fi
    case "
$stale
" in *"
$sf
"*) ;; *) continue ;; esac
    so=""; [ -f "$sd/owner" ] && { first_line "$sd/owner"; so=$line; }
    sp=""
    case "$so" in *"(pid "*")") sp=${so##*"(pid "}; sp=${sp%")"}; case "$sp" in *[!0-9]*) sp="" ;; esac ;; esac
    if [ -n "$so" ]; then
      [ -n "$sp" ] && [ "$sp" -gt 1 ] || continue
      pid_alive "$sp" && continue
    fi
    line=""; [ -f "$sd/owner" ] && first_line "$sd/owner"
    [ "$line" = "$so" ] || continue
    rm -rf "$sd"
    sm="CLEARED dead slot ${sd##*/}: owner pid ${sp:-none} is gone, older than $dead_min min: ${so:-no owner file}"
    printf '%s %s\n' "$(date '+%Y-%m-%d %H:%M')" "$sm" >> "$dir/cleared.log"
    [ "${1:-}" = quiet ] || echo "$sm" >&2
  done
  return 0
}

cmd=${1:-}
# A take sets the caller's tree to BelowNormal priority (Windows only), the level the Claude app gives background commands, so
# slot jobs and searches share fairly and the maintainer's own programs come first (22 Dec 2026). Never Idle: an Idle job
# starves. HEAVY_NORMAL=1 sets Normal for one take. HEAVY_LOWER_CMD replaces the command (tests).
lower_prio() {
  [ -n "${HEAVY_KEEP_PRIO:-}" ] && return 0
  cls=BelowNormal; [ "${HEAVY_NORMAL:-}" = 1 ] && cls=Normal
  op=${HEAVY_OWNER_PID:-$PPID}
  if [ -n "${HEAVY_LOWER_CMD:-}" ]; then $HEAVY_LOWER_CMD "$op" "$cls"; return 0; fi
  case "$uname_s" in MINGW*|MSYS*|CYGWIN*) ;; *) return 0 ;; esac
  wp=$(ps -W 2>/dev/null | awk -v p="$op" '$1 == p || $4 == p { print $4; exit }')
  [ -n "$wp" ] || return 0
  ps1="$(dirname -- "$0")/lower-priority.ps1"
  [ -f "$ps1" ] && powershell -NoProfile -ExecutionPolicy Bypass -File "$ps1" -RootPid "$wp" -Priority "$cls" >/dev/null 2>&1
  return 0
}
# Rust takes print the shared build folder and warn about large per-repository target folders.
rust_hint() {
  case "$1" in *[Rr]ust*|*[Cc]argo*) ;; *) return 0 ;; esac
  common=$(git rev-parse --git-common-dir 2>/dev/null) && main=$(cd "$common/.." 2>/dev/null && pwd) || main=""
  shared=${HEAVY_SHARED_TARGET:-${main:+$main/target}}
  [ -n "$shared" ] && echo "RUST: build into the shared folder: CARGO_TARGET_DIR=$shared (local builds are a pre-check, CI runs the real ones)"
  base=$(dirname "${main:-.}")
  for r in hoi4-agent-tools hoi4-mod-setup hoi4-imagegen-mcp hoi4-live-tools; do
    for t in target engine/target; do
      [ -d "$base/$r/$t" ] || continue
      mb=$(du -sm "$base/$r/$t" 2>/dev/null | cut -f1)
      [ "${mb:-0}" -gt 1024 ] && echo "RUST WARNING: $base/$r/$t holds $mb MB, delete it when your build ends and use the shared folder"
    done
  done
  return 0
}
case "$cmd" in
  status)
    sweep_dead
    used
    survey ""
    if [ -f "$hold" ]; then echo "BUSY exclusive, $u of $n slots used"
    elif [ "$u" -ge "$n" ]; then echo "BUSY $u of $n slots used"
    elif machine_ok; then echo "FREE $u of $n slots used"
    else echo "FREE $u of $n slots used, but WAIT $reason"; fi
    list
    printf '%s' "$reserve_lines"
    exit 0 ;;
  kept)
    # Prints "<slots> <groups>": the slots other takers must leave free for waiting groups. gated.sh asks this before it
    # claims a slot. With a take text, that text's own group is left out.
    # With no take text and a gated.sh step as the caller, the first-come queue applies too (see gated_caller).
    sweep_dead quiet
    survey "${2:-}"
    kout=$kept
    if [ -z "${2:-}" ] && [ -r "/proc/$$/cmdline" ] && me=$(gated_caller); then
      used; free=$(( n - u - ${kout%% *} ))
      if [ "$free" -gt 0 ]; then
        qall=$(queue_list)
        rank=$(printf '%s\n' "$qall" | awk -v me="$me" '$2 == me { print NR - 1; f = 1; exit } END { if (!f) print -1 }')
        total=$(printf '%s\n' "$qall" | grep -c .)
        if [ "$rank" -lt 0 ] || [ "$rank" -ge "$free" ]; then
          if [ "$rank" -lt 0 ]; then place="not yet listed"; else place="place $((rank + 1)) of $total"; fi
          echo "$free first-come-queue($place)"; exit 0
        fi
      fi
    fi
    echo "$kout"; exit 0 ;;
  take)
    shift
    excl=0
    if [ "${1:-}" = "--exclusive" ]; then excl=1; shift; fi
    what=${1:-}
    [ -n "$what" ] || { echo "usage: heavy-slot.sh take [--exclusive] \"<what runs, which session>\" [max_wait_seconds]" >&2; exit 2; }
    max=${2:-3600}; waited=0
    case "$max" in ''|*[!0-9]*) echo "heavy-slot.sh take: max_wait_seconds must be a whole number of seconds, got '$max'" >&2; exit 2 ;; esac
    mkdir -p "$slots"
    # One line per finished take in takes.log: asked and ended (epoch seconds), taken or gave-up, label.
    asked=$(date +%s)
    log_take() { printf '%s\t%s\t%s\t%s\n' "$asked" "$(date +%s)" "$1" "$what" 2>/dev/null >> "$dir/takes.log"; return 0; }
    mine=""
    ticket=""; grp=""
    if [ "$excl" -eq 0 ]; then
      survey "$what"; grp=$own_grp
      if [ -n "$grp" ]; then
        mkdir -p "$dir/$grp-wait"; ticket="$dir/$grp-wait/$$"
        tstart=$(date +%s); echo "$tstart" > "$ticket"
        trap 'rm -f "$ticket"' EXIT
      fi
    fi
    while :; do
      set_pool
      sweep_dead
      [ -n "$ticket" ] && echo "$tstart" > "$ticket"
      used
      if [ "$excl" -eq 1 ]; then
        if [ -z "$mine" ]; then
          if [ -f "$hold" ]; then first_line "$hold"; reason="exclusive hold: $line"
          elif ( set -C; stamp "$what" > "$hold" ) 2>/dev/null; then mine=1; reason="waiting for the running slots to finish"
          else reason="another exclusive hold was written first"; fi
        fi
        if [ -n "$mine" ]; then
          used
          if [ "$u" -eq 0 ]; then
            if machine_ok; then first_line "$hold"; log_take taken; echo "TAKEN (exclusive): $line"; exit 0; fi
          else reason="waiting for $u running slot(s) to finish"; fi
        fi
      else
        if [ -f "$hold" ]; then first_line "$hold"; reason="exclusive hold: $line"
        elif [ "$u" -ge "$n" ]; then reason="all $n slots used"
        elif survey "$what"; [ $(( u + ${kept%% *} )) -ge "$n" ]; then
          reason="${kept%% *} slot(s) are kept for waiting group(s):${kept#* }"
        elif ! machine_ok; then :
        else
          i=1; got=""
          while [ "$i" -le "$n" ]; do
            if mkdir "$slots/s$i" 2>/dev/null; then got=$i; break; fi
            i=$((i + 1))
          done
          if [ -n "$got" ]; then
            stamp "$what" > "$slots/s$got/owner"
            sleep "$settle_s"
            used
            if [ -f "$hold" ] || [ "$u" -gt "$n" ]; then
              rm -rf "$slots/s$got"; reason="an exclusive hold or another taker appeared at the same moment, backing off"
            else
              log_take taken; echo "TAKEN: slot s$got: $(cat "$slots/s$got/owner")"; rust_hint "$what"; lower_prio; exit 0
            fi
          else reason="all $n slots used"; fi
        fi
      fi
      if [ "$waited" -ge "$max" ]; then
        if [ -n "$mine" ]; then rm -f "$hold"; fi
        log_take gave-up; echo "TIMEOUT after ${max}s: $reason"; exit 3
      fi
      [ $((waited % 300)) -eq 0 ] && echo "waiting: $reason"
      sleep "$poll_s"; waited=$((waited + poll_s))
    done ;;
  release)
    what=${2:-}
    [ -n "$what" ] || { echo "usage: heavy-slot.sh release \"<text from your take>\"" >&2; exit 2; }
    if [ -f "$hold" ] && grep -qF -- "$what" "$hold"; then rm -f "$hold"; echo "RELEASED exclusive"; exit 0; fi
    i=1
    while [ "$i" -le "$n" ]; do
      if [ -f "$slots/s$i/owner" ] && grep -qF -- "$what" "$slots/s$i/owner"; then rm -rf "$slots/s$i"; echo "RELEASED slot s$i"; exit 0; fi
      i=$((i + 1))
    done
    used
    if [ ! -f "$hold" ] && [ "$u" -eq 0 ]; then echo "nothing held, nothing to release"; exit 0; fi
    echo "REFUSED: no hold or slot contains that text"; list; exit 4 ;;
  *)
    echo "usage: heavy-slot.sh status | take [--exclusive] \"<what>\" [max_wait_seconds] | release \"<what>\"" >&2; exit 2 ;;
esac
