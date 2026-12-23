# HOI4 Factory instructions

HOI4 Factory is a free, open-source hosted web app where people and AI agents build Hearts of Iron IV mods. It reuses HOI4 Agentic Setup and the existing domain tools, keeps native mod files and Git as the source of truth, and runs its own Rust agent loop. The current tools come first and stay usable on their own (D-291). HOI4 Factory is the long-term destination.

The users are hobbyist modders. Prefer simple features over enterprise practice: no MFA, lockouts, extra sign-up steps or compliance programs unless the maintainer asks. Protect mod source and data, isolation between accounts, secrets, cost and the core flows.

## Read this when you start that kind of work

| Work | Page |
|---|---|
| Where any kind of knowledge lives, current plan, open problems | [Knowledge map](docs/07-developer-workflow/KNOWLEDGE-MAP.md) |
| What the maintainer decided on a subject, how to record a decision | [Decisions in force](docs/decisions/README.md), then one topic page |
| Starting the game, checks in the game, windows on his desktop | [Game and window runs](docs/07-developer-workflow/GAME-RUNS.md) |
| Shell, Python, Git, Docker, WSL or disk trouble, committed scripts, cleanup | [Machine notes](docs/07-developer-workflow/MACHINE-NOTES.md) |
| Rust code, Rust tests, tests that need Linux, the Agent Tools pin | [Rust notes](docs/07-developer-workflow/RUST-NOTES.md) |
| Blender, the game, a large build, a benchmark | [Heavy jobs](docs/07-developer-workflow/HEAVY-JOBS.md) |
| Pull requests, CI, releases, the kit, Setup and Agent Tools repositories | [GitHub and releases](docs/07-developer-workflow/GITHUB-AND-RELEASES.md) |
| API keys, headless runs, Tripo and 3D units, images, downloads, Reddit | [Providers and keys](docs/07-developer-workflow/PROVIDERS-AND-KEYS.md) |
| Trailers and videos | [Video standard](docs/07-developer-workflow/VIDEO-STANDARD.md) |
| A new machine | [Developer setup](docs/07-developer-workflow/DEVELOPER-SETUP.md) |
| A repeated workflow | The skills in `.claude/skills/`. `validate-stage` holds the definition of done and the review of visual work |
| The story behind a rule | [Engineering lessons](docs/07-developer-workflow/ENGINEERING-LESSONS.md) |

The private state of the work is in the git-ignored `.work/` folder of the main checkout, with `.work/coordinator-notes/STATE.md` as its start.

## Commands and formats

Every script and command works on Windows 11 (Git Bash, PowerShell) and on macOS (Apple Silicon, zsh). Docker Desktop runs the server.

```bash
scripts/compose.sh up -d --build --wait          # the whole stack
cargo test --no-fail-fast -p <crate>             # set CARGO_TARGET_DIR to the main checkout's target/
scripts/linux-tests.sh -p factory-server --test setup_gates   # tests that need Linux, in Docker
web/scripts/docker-npm.sh run check              # browser client
scripts/py.sh <script>                           # Python 3.11+ on both machines
scripts/py.sh scripts/validate_package.py --root . --working-tree
scripts/py.sh scripts/sync_skills.py --check     # --write after editing CLAUDE.md, a skill or a worker
```

- Edit CLAUDE.md, never AGENTS.md, which is its generated copy. Skill sources are `docs/07-developer-workflow/skill-workflows/<name>/BODY.md`.
- The validator rejects semicolons and em dashes in Markdown outside code fences, inline code included.
- Do not run `cargo fmt` on a crate, because the code is not rustfmt-clean. Format only your own new files with `rustfmt --edition 2024 <file>`.
- Text files are LF. On Windows pass `-c core.autocrlf=false` to every Git command that checks out or commits another repository or a fixture, and write files from Python with `newline="\n"`.
- Work in your own worktree: `git worktree add -b <branch> ../hoi4-factory-wt-<name> main`.

## What the maintainer decides

- Work on HOI4 Factory needs his authorization for exactly one stage. The next stage is a proposal. Start no new project, large new capability or rebuild of a working system before the public release (D-222, D-292), unless he decides it by name, as for the script extender (D-420).
- Decide technical choices, the order of work and the amount of testing yourself. Ask him only about money, his accounts and devices, taste and scope, after you checked the decisions and the notes of your lane. Ask everything at once with the question tool, and from about five items on with the `review-panel` skill (D-410). Only his own message is an approval.
- An answer or correction from him goes to its home in the same turn: a decision file for a project rule, `.work/coordinator-notes/OWNER-PREFERENCES.md` for a personal preference. In a lane, tell the coordinator too.
- Keep designs, assets, texts and requirements as detailed as asked. Without his consent nothing is simplified, and a simplified result is never reported as done (D-88).
- Look at visual work yourself at the size the player sees and have a fresh reviewer look at it. He never sees a known fault (D-144).
- Messages to him have at most five lines: a release, a blocker or a decision (D-335).

## Boundaries

**Game and desktop**

- The Windows game starts only after his own word in chat that the PC is free, or that word relayed by the Mac Live Tools coordinator, through the one named runner and HOI4 Live Tools (D-411, D-165, D-169). "PC is mine" from anyone stops it. There is no night window. Never ask about nights.
- No agent plays on Windows or Linux (D-385, tests for the live stream in D-416), and the game never starts only to check or capture a 3D model (D-384). The isolated WSL copy and the Mac have their own rules in [game and window runs](docs/07-developer-workflow/GAME-RUNS.md). Read a mod's own rules before you load it.
- Never start HOI4 Agentic Setup, its installer or any test that opens a window on the Windows PC (D-220). A window started in WSL also opens on his desktop, so it needs a virtual display.
- Never run a real sign-in command of an outside service on his machines, WSL included. It completes by itself in his browser.

**Money, accounts and secrets**

- Spend nothing without his approval. The standing exception is a cheap API task under about $2, and only when the subscription cannot do it. Log it in `.work/coordinator-notes/anthropic-api-spend.md` (D-142, D-204).
- Every paid Tripo step needs approval and a ledger line, and Tripo in his Chrome needs the turn from `scripts/tripo-turn.sh` (D-114, D-261).
- The ChatGPT sign-in is for images only, never for Codex (D-234). HOI4 game assets are made with hoi4-imagegen, never the general `gptimage` server.
- Never read `.env`. It is his to change: give him the exact line. Never echo, log or commit a key, and never commit private paths or trust settings.
- Never change user-level or system-level agent configuration. The one exception is the `hoi4_agent_tools` entry after an Agent Tools release (D-146, [how](docs/07-developer-workflow/GITHUB-AND-RELEASES.md#after-an-agent-tools-release)). The project MCP servers stay disabled until reviewed, and a user-scope server gives no stage evidence unless it is pinned and reviewed.
- Downloads the work needs are fine without asking. Read them, never run them (D-112).

**Publishing**

- Agents never post, upload, list the tools or contact anyone (R-12). Answering issues on his own public repositories is allowed (D-181).
- Merge after green required checks and push finished, authorized work without asking, in every repository the work touches (D-18, D-23). A stage result is pushed when he approves it. Never skip a failing check or force push. Before a push of `main`, check that every commit in `git log origin/main..main` is yours.
- Automated tests write only to `hoopsmc/hoi4-factory-test-mod`. In HOI4-Mod-Setup and hoi4-agent-tools push feature branches only.
- Always pass `--repo <owner>/<repo> --base main` to `gh pr create`.
- Public text, videos, fixtures, issues and commit messages hold no private paths or user data, no words from an unreleased mod, and none of his ratings or review verdicts. State the resulting rule instead.

**Deleting and other people's work**

- Never reset, clean, stash or overwrite changes that are not yours, delete a branch with unmerged work, or remove a worktree with uncommitted work.
- Before you report, remove your own merged worktrees, temporary output and test containers. The disk is nearly full.
- Never delete anything under `.work/3d-library/`, and copy a model there the moment it passes (D-254). Move or delete another `.work` folder only when `.work/INDEX.md` names you as its owner and no script, RESUME or STATUS file names its path.
- No `rm -rf` or `rmtree` on a path from a variable or an argument unless it is checked to lie under `.work/`, the scratchpad or your worktree. `.claude/hooks/pre_bash.py` refuses it otherwise.
- Never prune Docker images, build cache, containers, networks or volumes, and never restart or stop Docker Desktop. It runs his other projects, so ask him.
- Stop only processes and containers you started, by PID or name, never by a command-line pattern.
- Never start Python on Windows without a script, `-c` or `-m`. Its REPL fills the disk.
- Never use `git commit -a` in another repository. It stages CRLF copies of every file.
- Use root in WSL only for the one cache command in the [machine notes](docs/07-developer-workflow/MACHINE-NOTES.md#wsl-and-docker) (D-96).

**Models and evidence**

- No session or worker runs on Fable or above high effort (D-409, D-53). Opus at medium effort leads, judges, designs and reviews video and public text. Sonnet takes bounded packets and Haiku mechanical work. Art assets are never reviewed on Opus (D-318, D-332, D-337). Use the workers in `.claude/agents/`, and set model and effort on every new session.
- Never invent model output, test results or evidence. What could not run is reported as not run, with the reason. An injected fault is labelled as recorded-real replay.
- Heavy jobs on the Windows PC run in a slot of `scripts/heavy-slot.sh` (D-113).

## Changing these instructions

Put a lesson where the next agent meets it: a tool default or check first, then the skill or page of that work (D-90). A line belongs in this file only when nearly every task needs it. A guidance change never widens authority, access, spending, data transfer, product scope or game canon without a maintainer decision. Note it in the [knowledge changelog](docs/07-developer-workflow/KNOWLEDGE-CHANGELOG.md). A problem you cannot fix now becomes a GitHub issue (`track-issues`).
