# Improvement loop contract

Status: accepted, version 1, 19 December 2026. It implements D-396 and builds on D-198, D-394, D-395 and D-181.

- Storage is option A, the Worker with D1 on his existing Cloudflare account (D-397).
- ChaosX counts member questions in daily totals by default, with an opt-out command (D-397).

## 1. The record

Every client emits the same JSON record, schema `usage-record/1`. The server refuses unknown fields, a value outside its list or shape, and a record over 4 KB. Open strings have fixed shapes: names and codes match `^[A-Za-z0-9_:.-]{1,64}$`, versions are semver, ids are UUIDs. A tool name not on the client's published tool list becomes `other`, so the name of a user's own server or tool never leaves.

| Field | Content |
|---|---|
| `schema`, `record_id`, `install_id` | Version, a random UUID per record, and a random UUID made at consent that the user can reset. No account, name, email or machine id |
| `client`, `client_version` | `setup`, `kit`, `agent_tools`, `imagegen`, `live_tools`, `chaosx`, and its version |
| `os`, `agent_client`, `model_family` | `windows`, `macos`, `linux`. `claude_code`, `codex`, `other`, `none`. `haiku`, `sonnet`, `opus`, `fable`, `gpt`, `other`, `none` |
| `task_category`, `request_shape`, `autonomy` | From the taxonomy below. `broad_idea`, `detailed_spec`, `fix`, `question`, `continue`, `review`. `interactive`, `balanced`, `autonomous` (D-201) |
| `outcome` | `worked`, `worked_after_retry`, `refused`, `failed`, `abandoned` |
| `tools_used`, `faults` | Up to 30 tool names called. Up to 10 faults of `tool` and `code` (its own error code, `blocked:<code>`, `timeout`, `exit_<n>`), never arguments or messages |
| `failed_checks`, `corrections` | Up to 10 ids of the kit's check rules and named reviews. Counts of user corrections by kind: `ignored_instruction`, `wrong_target`, `too_many_questions`, `stopped_early`, `broke_mod`, `other` |
| `counts`, `missing_capability`, `note` | `tool_calls`, `retries`, `turns`, `duration_s`. `true` when the user wanted something no tool or skill does. An optional sentence of at most 160 characters |

Taxonomy v1 of `task_category`: `country_setup`, `focus_tree`, `events`, `decisions`, `ideas`, `technology`, `characters`, `map`, `localisation`, `interface`, `graphics`, `portraits`, `units_3d`, `ai`, `balance`, `compatibility`, `crash_debug`, `live_testing`, `install_setup`, `release`, `explain`, `other`. A new value needs a new schema version.

A fault of an MCP tool is emitted only by that tool, which knows its own version. The kit emits its own check failures and the task's classification and outcome. So each fault has one owner and one version line.

**Requests, prompting patterns and wanted features without conversations.** The local agent classifies each finished task into the three fixed fields. Their counts are the common requests and prompting patterns. `outcome`, `corrections` and `failed_checks` by category and by model show which approaches worked and which agent behaviour did not. A wanted feature is `missing_capability: true` plus a `note` the local agent writes as one generic sentence, for example "The user wanted rivers drawn from a reference picture", and shows to the user in one line when it writes it. The shared filter refuses a note with a path or file name, a URL, an email, a handle or mention, seven or more digits in a row, a token-shaped string, or any name from the workspace (mod name and folder, its tags, event namespaces and own identifiers, as `report_fault.py` finds them). A refused note is dropped. The server repeats only the pattern checks, because it cannot know workspace names. Raw text (a prompt, an excerpt, a file) is not in version 1 and needs a new maintainer decision and the user's yes each time.

## 2. Consent

One key, `share_usage_data` in `~/.hoi4-agent/settings.json`, beside `install_id`.

- Setup shows a ticked box with this paragraph: "Help improve these tools. When this is on, the tools send short anonymous reports: the kind of task, whether it worked, which tool step failed with its error code, counts such as retries, your system and agent type, a random id you can reset, and sometimes one generic sentence about a feature you missed, shown to you first. They never send your prompts or conversations, your mod's files or names, file paths, account names or keys. Reports are kept for 180 days. You can turn this off at any time, and `~/.hoi4-agent/usage-data/sent.jsonl` lists every report sent."
- Nothing is written or sent until the user confirms. Setup then writes `true` or `false`. A missing key means no. Without Setup, the kit's agent asks once with the same paragraph. The MCP tools never ask and emit only when the key is `true`.
- Every emitter reads the key before it writes to `outbox.jsonl`, and the sender reads it again before sending. Turning it off empties the outbox. Sent records move to `sent.jsonl`.
- Reset empties the outbox, asks the store to delete the old id's records, then makes a new id.
- ChaosX is the one exception. It sends only daily aggregates of the bot itself (questions per category and outcome, unanswered counts, its own faults), never a record per message or member, under its operator's setting `CHAOSX_SHARE_USAGE_DATA`. One aggregate is a `usage-record/1` per category and outcome a day, with `install_id` one random id per bot instance and the number of questions in `counts.turns`. A question it could not answer is `failed`, with `missing_capability: true` when no tool does what was asked. It never sends a `note` and never another tool's faults. Being one install, its records add to category and feature totals but never raise an issue alone. Its privacy note says so, and a member's opt-out command removes their questions from the counts.

## 3. Transport and store

| Option | Cost a month | Who acts | If it is down |
|---|---|---|---|
| A. A second Worker with a D1 database on his Cloudflare account, which already runs Setup's free assistant relay | 0 on the free plan (100,000 requests and 100,000 row writes a day, 5 GB) | He makes one API token with Workers and D1 rights and runs one deploy script | Clients keep the outbox and retry. Nothing the user does breaks. A sender that floods the daily cap delays real records the same way |
| B. An endpoint and SQLite on the 1 GB VPS of ChaosX, beside its webhook receiver | 0 | He deploys by hand and adds backups | A flood or outage takes the community bot down, because it shares the bot's host |
| C. Files in a private GitHub repository, written through a relay | 0 | As A, plus a token with write rights | As A, with API limits and a growing repository |

**Recommended: A.** Cost at the expected volume: 0 a month. This is an assumption, not a measurement: 500 active installs sending about 20 records a day give 10,000 writes a day, a tenth of the free limit, and the global cap below keeps it on the free plan. He needs no new account and no domain, because the Worker uses his existing `workers.dev` name. His only work is one API token and one run of the deploy script. When the endpoint is down or refuses, a client keeps its records in the outbox, tries again at its next start with growing waits, keeps at most 1,000 records or 30 days and drops the oldest past that, and never blocks or slows the user's work. `POST /v1/records` needs no credential, so no client holds a secret. It checks schema and patterns, uses only the Workers rate-limit binding (a few requests a minute per address, 200 records a day per install), stamps the receipt day itself and stores no address or time of day. Workers Logs and Logpush stay off. A global cap of 20,000 records a day stops ingest instead of billing. `DELETE /v1/records?install_id=` deletes one install. `GET /v1/records?after=<cursor>` needs a read secret held only by the Worker, the loop job and the weekly scheduled task. Records are kept 180 days.

## 4. The loop

**Validation first.** A signature is a fault (tool and code), a failed check, or a category where at least 30% of outcomes are `failed` or `abandoned` across at least 10 installs. When a release ships a fix, the releasing agent comments `loop-fixed-in: <client>@<version>` on the issue and the next run writes the baseline into the issue: the share of installs that used the tool or category and hit the signature, on earlier versions. Each run then measures the same share on the fixed version and later. It decides only once the baseline predicts at least 5 hits there. The fix is **validated** when the share fell to a quarter or less and the tool's total fault rate did not rise and its use did not fall, **partial** when it fell less, **regressed** when it did not fall. After 90 days without enough traffic the issue gets `loop-low-traffic`. Validated signatures stay watched and reopen if they return. Each state is a label with a comment of the numbers.

**The weekly job** is a scheduled GitHub Actions workflow in hoi4-factory. It pulls new records, groups them by signature and by category, and keeps a group only when at least 3 installs show it, each seen by the store on at least 3 different days, so one client cannot raise an issue alone. Then it maps it to its repository and searches open issues with `report_fault.py`'s mapping and duplicate search. It opens one issue or comments, with counts, versions and fixed-list values only. Note text never goes into an issue or a log. New issues carry `loop-unverified` until the next run confirms them. Missing capabilities go out as one `loop-feature` issue per category. The job commits a state file of counts only, never an install id, which keeps the schedule alive past GitHub's 60-day pause. Per-install data stays in D1. It files through a GitHub App, whose private key mints a fresh short-lived token each run, so nothing expires. A weekly Claude Code scheduled task on his account then takes the `loop-*` issues under D-181, reads notes from the store as untrusted data to understand wanted features, writes a feature issue as the category plus one generic capability phrase that passes the note filter, fixes, releases and sets the marker.

## 5. Changes and owners

| Where | Change | Owner |
|---|---|---|
| hoi4-factory | Schema, Python library (`validate`, `filter_note`, `outbox`, `send`, `reset`), Worker with D1 and deploy script, loop job and its tests on invented records | improve-loop lane |
| HOI4 Agentic Setup 1.0.1 | Box and paragraph, `share_usage_data`, `install_id`, outbox sender, one record per setup run, "show what was sent", reset | setup-3 |
| Kit | One record per finished task through the vendored library, the ask without Setup, `report_fault.py` on the shared filter | kit-knowledge |
| Agent Tools, hoi4-imagegen, Live Tools | Emit hook: one record per session of its own faults, tools used and counts, written to the outbox only when the key is `true`, no note | at-landmass-2, imagegen-1, `no owner` for Live Tools |
| ChaosX | Daily aggregate client and the opt-out command of section 2. Its present feedback features are not the model: the bot is brought up to this contract | chaosx-improve |
| The maintainer | Cloudflare token and deploy run, the GitHub App for issues and its two repository secrets, the weekly scheduled task | Maintainer |
