# Heavy jobs

Every session on the Windows PC, in any repository, runs Blender, the game, a large Rust build, a video render or a benchmark in a slot of the shared pool (D-113). The header of `scripts/heavy-slot.sh` explains the pool, the memory and disk lines, the reserves and the exit codes.

```bash
scripts/heavy-slot.sh status
scripts/heavy-slot.sh take "<what, which session>"      # --exclusive for a Windows game launch or a quiet benchmark
scripts/heavy-slot.sh release "<same text>"
```

- Take a slot only when the job is ready, from the script that runs it (or set `HEAVY_OWNER_PID`), because a slot whose recorded pid is gone for 5 minutes is cleared. Check the exit code directly, never through a pipe, and release in a trap on EXIT.
- A job of several steps that a game run must not split keeps one take across all of them. An exclusive take lands in the gap between two takes.
- A 3D run takes no slot itself, because each `gated.sh` step takes one. Such a step cannot hold a reserve, so a job that starves runs under a plain take whose text matches a group in `.work/tripo-round4/reserves`. The counts in that file never sum to more than the pool size.
- Never write or delete a hold or a slot by hand.
- Stopping a waiting take: kill its whole process tree by PID, then check `status`. Stopping the background task alone leaves the take's child, which can still take the slot. On Windows a Git Bash `kill` reaches a shell that waits on `python.exe` or `blender.exe` only once that program ends, so stop the native child first by its Windows PID (`Stop-Process`, found through `Get-CimInstance Win32_Process`).
- A smaller pool stops no running job, and `status` then lists only the slots up to the new size. `HEAVY_SLOTS=4 scripts/heavy-slot.sh status` shows all.
- An exclusive take for a fixed hour is announced: 15 minutes before, ask the owner of every slot that will still run to finish or release. A long job that can stop and resume gives way to a build the maintainer waits for.
- A headless agent run (`claude -p`, a benchmark) takes no slot. Run one per lane, with 8 GB of RAM free, and let each heavy step inside it take its own.
- A search, test or check outside a slot starts with `nice -n 10` in Git Bash. Search with `git grep` or the search tool, never with `grep` over whole folders.
- Wait for a slot, memory or CI with one background command, not with check-in turns.
- After changing the script, run `scripts/test_heavy_slot.sh`.
