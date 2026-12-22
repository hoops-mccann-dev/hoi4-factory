# Machine notes

Quirks of the two development machines: Windows 11 with Git Bash, PowerShell and Docker Desktop on WSL2, and macOS on Apple Silicon with zsh and Homebrew. `uname -s` prints `MINGW64_NT-*` or `Darwin`. Installation is in [developer setup](DEVELOPER-SETUP.md).

## Committed scripts

- Write POSIX `sh` that runs in Git Bash and zsh, without GNU-only or BSD-only flags (`sed -i`, `readlink -f`, `grep -P`). Set the executable bit with `git update-index --chmod=+x <file>`, because macOS refuses to run a script without it.
- Convert host paths for `docker run` with `cygpath -m` when it exists and set `MSYS_NO_PATHCONV=1`, as `scripts/linux-tests.sh` does.
- `.env` works on both machines, because `scripts/compose.sh` ignores an `HOI4_GAME_DIR` that does not exist. For secrets, point the maintainer to `scripts/setup-local.sh`.

## Git

- Git for Windows sets `core.autocrlf=true`. A worktree or sparse checkout made under it has CRLF working copies, and a later commit stages them all. Pass `-c core.autocrlf=false` to the checkout, `git worktree add` and `git sparse-checkout` as well as to the commit, and compare `git diff --stat` with `git diff --ignore-cr-at-eol --stat` before you commit in another repository.
- Git Bash's `grep` hides CR bytes. Count them with `tr -cd '\r' | wc -c`.
- Git Bash rewrites `rev:path` arguments such as `origin/master:dir/file`. Set `MSYS_NO_PATHCONV=1` for those.
- The scratchpad path is long, so a deep repository (the kit) fails there with "Filename too long". Mount the checkout read-only into a Linux container and clone it inside.

## Windows shell and Python

- Python writes cp1252 and CRLF by default. `scripts/py.sh` sets `PYTHONUTF8=1`. Write files in binary mode or with `newline="\n"`.
- Python without a script, `-c` or `-m` loops in its REPL until the disk is full. When C: suddenly fills, look for large `*.output` files under `%TEMP%\claude` first.
- A heredoc with an apostrophe can fail in the Bash tool, and heredocs can alter backslashes. Write such scripts with the Write tool and make such changes with the Edit tool.
- Git Bash corrupts non-ASCII text on a command line. Send such payloads from a UTF-8 file with `--data-binary @file`.
- A script that stops processes reads each command line and parent first and skips headless modes: the installed HOI4 Agentic Setup binary also serves `--run-verified-meshy-mcp`, the Meshy tool server of running sessions. Test it with a renamed stand-in. In PowerShell compare paths with `-like`, because `-match` reads backslashes as escapes.
- npm 12 on the host refuses `npm ci` for a package that ships only `npm-shrinkwrap.json`. Copy it to `package-lock.json` first.
- Windows Update can restart the PC at night. Before a night left to agents, the coordinator checks `Test-Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired'` and tells the maintainer to restart or to pause updates, which is his setting. A job that must survive the night records its progress.

## Disk and cleanup

- C: is nearly full. Share one build cache through `CARGO_TARGET_DIR` (the main checkout's `target/`), and check `df -h .` before a heavy build. A full disk makes tests fail with misleading errors.
- The cache keeps a copy of every crate per worktree path. After removing worktrees, delete `target/release` if unused and every entry in `target/debug/{deps,build,incremental}` older than two hours.
- Before you report a task done, remove your merged worktrees and their build copies, renders, probe output, logs, extracted archives, WSL clones and caches, test containers and any image you built for one check. Keep the evidence first.
- A work folder that holds unit files (`.mesh`, `.anim`, `.dds`, `.glb`) stays until each one is in `.work/3d-library/`, a mod or the kit (D-254). A finished model goes into the library with its game files, source GLB and reference picture, and its Tripo model id goes into the library's `INDEX.md`.

## WSL and Docker

- Space freed inside WSL or Docker returns to C: only after the maintainer compacts `ext4.vhdx` or `docker_data.vhdx`, so avoid filling them.
- WSL keeps its file cache after a large copy, a game run, an image build or a container run (`vmmemWSL` at 7 GB with nothing running). A job that reads large files releases them as the ordinary user when it ends, with `dd if=<file> iflag=nocache count=0 status=none` per file, and checks that `vmmemWSL` is small again.
- When memory blocks a heavy job and nothing runs in WSL, an agent may, as root, run a `sync` and write `3` to `/proc/sys/vm/drop_caches`, and logs it (D-96). Any other use of root needs the maintainer's yes.
- A `docker desktop stop` can leave a socket under `%LOCALAPPDATA%\Docker\run` that Windows refuses to delete, and the next start crashes. On the Mac, Docker can hang while `docker desktop status` says running. Only a restart helps, and that is the maintainer's.
- The Vite dev server polls for edits on Windows (`FACTORY_DEV_POLL`, set by `web/scripts/docker-npm.sh run dev`). Stop it while client tests run on a loaded machine.
- When Docker is down, copy `web/` into the WSL home with `rsync`, run `npm run check` there with Node 22 and delete the copy. `tsc` and `eslint` also run on the host.

## macOS

- `sed`, `grep` and `find` are BSD versions. Homebrew is at `/opt/homebrew`. Python 3.13 comes from `uv` or `brew install python@3.13`.
- `ANTHROPIC_API_KEY` is exported from `~/.zshrc` by `scripts/setup-local.sh`. Sessions started before that do not have it.
