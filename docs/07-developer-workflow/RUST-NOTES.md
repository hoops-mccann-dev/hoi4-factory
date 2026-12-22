# Rust notes

What the server, the agent loop and their tests need beyond the code itself. The toolchain is pinned by `rust-toolchain.toml`.

## Running tests

- Run them with a timeout and a memory cap, and with `--no-fail-fast`, because the default stops at the first failing binary and hides every later crate. [Developer setup](DEVELOPER-SETUP.md#5-run-the-checks) has the disposable PostgreSQL command.
- Tests that apply a Setup plan run on Linux, the server's platform: `scripts/linux-tests.sh -p factory-server --test setup_gates`. The script builds its image and starts its own PostgreSQL. On Windows, Setup blocks readiness on the uninstalled MCP route, and its Linux Node check accepts only Debian's `/usr/bin/node`.
- Code that touches the host filesystem or Git can pass on one machine and fail on the other. Run the workspace tests through `scripts/linux-tests.sh` or on the other machine before you trust such a change, and keep fixture paths short.
- On a busy Windows machine run the lease-timing suite with `cargo test -j 2 -p factory-server --test agent -- --test-threads=2`.
- On Windows start the PostgreSQL container with `MSYS_NO_PATHCONV=1`, `--tmpfs /var/lib/postgresql/data` and `-c fsync=off`. That data counts against the memory cap, so give it at least 3 GB for a full run. Many failures at once with "failed to lookup address information" mean the database container died.
- Tests assert against `SETUP_PIN` (for example `contains_pr_105_fix`), not a fixed value. Rerun the workspace after every pin change.
- Never pair a mock object with a real clock in a loop. Give the test a fake clock that every sleep advances and a cap on iterations.
- Git over HTTP stalls after a `401`. A test that only needs a failed Git request makes the fake GitHub answer `500` (`git_error_after`). Keep `401` for revocation.
- Live model calls use real providers. A fault that a live API cannot produce on demand is injected into a recorded real response and labelled as recorded-real replay.
- Worker faults go through `WorkerLauncher::env`, never the test process's environment, because tests in one binary run in parallel. They exist only in debug builds.
- A test that kills the host in the middle of a turn waits until the replay server has counted the request, because `model_request` is recorded before the request is sent.
- A child started after `env_clear()` needs `SystemRoot` on Windows, or its sockets fail.

## Runtime rules

- Anthropic refuses some JSON Schema features in tool definitions: top-level `anyOf`, `oneOf` and `allOf`, and in strict mode also length, size, pattern and numeric bounds and nested combinators or `not`. The adapter sends a conditioned schema (`anthropic::provider_schema`) and drops `strict` for tools that need combinators. The host validates the full closed schema, so keep bounds there.
- A model turn can outlive the lease TTL, so the runner renews the lease from a background heartbeat. Tie such a task to its owner with an abort-on-drop guard.
- `tokio::select!` polls branches in random order. When one branch sends a request and another reacts to a cancel, use `biased` with the request first.
- A route that answers from several tables reads them in one `REPEATABLE READ` snapshot (`AgentRuntime::snapshot`). Commit an attempt's end and its task's next state in one transaction. Set a lease expiry with `clock_timestamp()`, never `now()`.
- Pause defers a turn's tool calls. They stay pending in the saved conversation and run after resume.
- Ledger hash fields hold real SHA-256 values. A missing file is `None` in the receipt and `"absent"` in the artifact.
- A dropped `write_all` leaves part of a frame on the pipe. The supervisor queues each whole frame to a writer task that owns the worker's stdin. Write any new length-prefixed stream the same way.
- The worker ignores a new `RunTurn` while a turn runs, so a caller that drops `run_turn` calls `cancel` first.
- A container whose PID 1 is our binary never reaps orphans, and a zombie still answers `kill(pid, 0)`. The server runs with `init: true`, `scripts/linux-tests.sh` with `--init`, and tests treat a zombie as gone.
- Setup's source client wraps a blocking HTTP client. Build and drop it off the async runtime (`DetachedDrop`, `spawn_blocking`), or tokio panics.
- Read untrusted repository configuration without discovery (`GitRepo::config_findings`), because Git follows `include.path` while discovering.
- Text a model wrote is bounded before a page shows it: ask for one plain opening sentence and show only that under a length limit.
- Reconcile an uncertain outside effect by reading state, never by trusting a status code.

## HOI4 Agent Tools inside the server

- A rewrite can be refused without an error: any status other than `ok`, or an unchanged source file, is a refusal (for example `FOCUS_GAMEPLAY_REFERENCE_MISSING` with `status: "blocked"`).
- A call without a file or tree scope covers the whole workspace, the game folder included. Scope it to a file (`relativePath`) or a tree.
- The stdio server lists only its core profile unless `HOI4_AGENT_TOOLS_PROFILES=all` is set. The host sets it and decides from its reviewed profile what the model sees.
- It needs Node 22 or 24, while Setup accepts only Debian's `/usr/bin/node` (18). The image carries both, with Agent Tools under `/opt`. It refuses a state directory reached through a symlink, so pass it through `prepare_state_dir`.
- By hand, set `HOME`, `USERPROFILE`, `APPDATA`, `LOCALAPPDATA` and the `XDG_*` folders to a scratch folder, or it finds the real mod folders. `scripts/mcp-call.mjs` is a small client.
- To re-pin, change these together: `AGENT_TOOLS_VERSION` and `AGENT_TOOLS_SHA256` (from the release's `release-identity.json`) in `docker/server.Dockerfile`, `AGENT_TOOLS_REV` and `AGENT_TOOLS_VERSION` in `crates/hoi4-tools/src/profile.rs`, `ENGINE_REV` in `crates/engine-check` and the `hoi4-engine` rev in `Cargo.toml`. Put every new tool into a profile or into `AGENT_TOOLS_WITHHELD` with a reason, and replace `PINNED_TOOL_LIST` from the real server's `tools/list`. Then run the whole `factory-hoi4-tools` crate against the real server and `scripts/t-eng-01.sh`.
