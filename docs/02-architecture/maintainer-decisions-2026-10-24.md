# Maintainer decisions, 2026-10-24

**History record.** Since 2026-11-08 new decisions are recorded per project in [decisions in force](../decisions/README.md) (D-35), which also lists which entries below still hold. This file is kept as written, and its statement below that no stage is authorized is historical.

Status: **Recorded maintainer decisions**. Approving owner: the project maintainer, in a Claude Code planning session on 2026-10-24. Evidence base: the v02 planning package, imported as the first commit of this repository. These are product direction decisions, not experimental results. No probe, build, container or model call was run to support them.

Implementation remains deferred. The maintainer stated that the application will be developed later. No stage is authorized by this record. The planning documents were revised in the same change so a future session can begin from a consistent baseline.

## Summary

| ADR | Decision | Replaces |
|---|---|---|
| ADR-011 | Native Rust agent runtime, React with TypeScript user interface | Pi or OpenCode Node worker in ADR-002 |
| ADR-012 | Public hosted web application with accounts | Local desktop application in ADR-002 and deployment |
| ADR-013 | Docker images and Compose as the deployment unit, portable across Linux hosts | Per-platform desktop installers |
| ADR-014 | Native GitHub integration for sign-in, import, publication and pull requests | Generic Git remotes only |
| ADR-015 | Server-held full game reference copy, latest build with all DLC | Game files read only from the user's machine |
| ADR-016 | Free use with bring-your-own model keys and an operator credit allowance | Local credentials only |
| ADR-017 | AGPL-3.0 open-source license with attribution terms | No license chosen |
| ADR-018 | GitHub issues, pull requests, reviews and merges fully inside the app | Opening GitHub for collaboration |
| ADR-019 | Claude and OpenAI adapters, monthly allowance on any model, Stripe for credits | Unchosen providers and payments |
| ADR-020 | gVisor runtime for per-task tool containers | Unchosen sandbox runtime |
| ADR-021 | Verified email, 30-day deletion grace, private or public projects, license-respecting copies, English with translatable strings | Unchosen account policies |
| ADR-022 | Automatic personal, project and global memory with verified lessons and no authority | Review-every-lesson runtime learning |
| ADR-023 | Automatic engineering learning gated by regression tests | Review-every-lesson engineering learning |
| ADR-024 | Agent edits canonical CLAUDE.md and the skills directly, AGENTS.md is a generated identical copy | Test-gated guidance promotion and the AGENTS import |
| ADR-025 | A separate UI design track chosen from live previews | Visual design inside each stage |
| ADR-026 | A later desktop companion app for macOS, Linux and Windows, always synced with the web app, which stays the priority | Web-only client |
| ADR-027 | New users first in the queue, higher plans later get more priority and credits, full Agent Tools on the server plus an optional local MCP | Unordered admission |
| ADR-028 | Expansion research outcomes: Rust HOI4 engine, autonomy presets, notes, local companion, Hagane harvest, image MCP, phase scope (2026-10-31) | Parts of ADR-007 timing, ADR-010 for Hagane material, ADR-015 for opt-in reference images |

ADR-001 and ADR-003 through ADR-010 remain in force, with the scope changes noted below. ADR-002 is superseded by ADR-011 and ADR-012.

## ADR-011: native Rust agent runtime

**Decision.** Write the model loop in Rust inside the same Cargo workspace as the server. That covers provider adapters, stream assembly, tool-call parsing, final argument validation, cancellation, usage accounting and retry classification. Do not package a Node worker. Do not embed Pi, pi-durable or OpenCode. The browser user interface is React with TypeScript.

**Why.** Maintainer preference. It also removes the Rust/Node process boundary, two-language debugging and Node packaging that the [candidate comparison](options-and-decisions.md#comparison) listed as Candidate A costs. Host-side revalidation of final tool arguments was already required for every candidate, so the runtime library never held that authority.

**Alternatives preserved.** Candidate A (Pi worker), Candidate B (OpenCode) and the OpenHands Python service remain documented reference designs. Their source and tests stay useful as behavioral references, for example Pi's mutable pre-tool hooks and OpenCode's at-least-once restart behavior. They are no longer planned dependencies.

**Costs accepted.** The [small custom loop](options-and-decisions.md#other-approaches-considered) warning now applies directly. The project owns stream assembly, malformed tool calls, provider error classes, context conditioning, cancellation, usage accounting and recovery. Each provider adapter must be probed and maintained by this project.

**Constraints.** Prefer vetted Rust crates for HTTP, server-sent events, JSON Schema validation and serialization over hand-written substitutes, following master goal principle 1. The agent crate holds no filesystem, Git or grant authority. It requests effects through the host tool broker exactly as [SPEC-002](../03-subsystem-specs/002-native-runtime-and-models.md) requires of any runtime. Keep the provider adapter boundary narrow so a different runtime can still replace it.

**Unresolved.** Whether a third-party Rust provider abstraction is adopted or thin project adapters are written. Whether the loop runs inside the server process or in a supervised worker process or container, which affects the worker-generation fencing tests in SPEC-002. S01 measures both questions.

**Reconsideration trigger.** Probe evidence shows that adapter maintenance or fault handling costs materially more than an adapted library, or a required provider capability cannot be supported at reasonable cost.

## ADR-012: public hosted web application

**Decision.** Deliver the product as a public web service used in a browser, not as an installed desktop application. Anyone may sign up. The backend is a Rust web server. Tauri and Electron shells are dropped.

**Accounts.** Sign-in uses GitHub or email. GitHub sign-in also offers repository linking under ADR-014. Email accounts can link GitHub later. Each account owns its projects, secrets, budgets and agent runs. Users, workspaces, tasks and secrets are isolated per account and per project.

**Collaboration.** A project owner can invite collaborators into the same server workspace from the first public release. Invited members receive explicit project roles. All existing ownership, lease, fencing and review rules in SPEC-003 and SPEC-005 apply between human collaborators and agents. Real-time co-editing of one file remains deferred. Concurrent work still uses owned branches or worktrees and reviewed integration.

**Source of truth.** Native mod files and Git history remain the creative source, now held in server-side workspaces. The escape hatch (REQ-044) becomes download as ZIP, clone or push to the user's GitHub repository. The application never stores mod content only in a proprietary format.

**Mod Setup reuse.** ADR-001 stands with a narrower binding. The portable Rust planning core runs on the server against server workspaces. The desktop scanner and native transaction services are adapted to operate on server paths. Launcher integration and the user's local Documents folder are out of scope. Installing a finished mod for play happens on the user's machine through normal HOI4 means, outside this application. EXP-01 verifies this binding.

**Model endpoints.** Hosted API providers and any OpenAI-compatible endpoint URL the server can reach are supported. A user's own localhost is not reachable and is not promised. Custom endpoint URLs are an outbound request risk, so the server blocks private, loopback and link-local destinations by default. A self-hosting operator may allow them explicitly.

**Why.** Maintainer requirement.

**Consequences.** A public multi-tenant service adds authentication, tenant isolation, abuse and rate limits, privacy obligations, data retention, backups and operations work that the desktop plan did not have. Agent tool execution now runs on shared infrastructure, so RISK-06 containment becomes a server security requirement before public launch.

## ADR-013: Docker deployment

**Decision.** Ship the Rust server and its bundled tool adapters as Docker images. Development, self-hosting and the public service start from the same images. Docker Compose describes the service set. The design stays portable to any Linux host. No hosting provider is chosen yet.

**Defaults chosen in this record.** PostgreSQL replaces local SQLite for multi-user operational state. Artifact bytes go to an S3-compatible object store or a mounted volume behind one interface. Git repositories live on a persistent volume. These defaults may be revised by S01 evidence.

**Constraints.** A container shares the host kernel and is not proof of isolation by itself, in the same way the baseline already says a Git worktree or separate process is not a sandbox. If containers separate users' workspaces or agent tools, that containment needs its own evidence under SPEC-011 and EXP-07. A public service running model-directed tools should evaluate a stronger runtime boundary than plain containers. Images must not contain game or DLC files, credentials or user mod data. Pin base images and record their digests.

**Unresolved.** Whether each workspace or task gets its own container, and the production orchestrator.

**Reconsideration trigger.** A chosen hosting platform cannot run the images, or measured startup and isolation costs make per-task containers impractical.

## ADR-014: native GitHub integration

**Decision.** A user can connect a factory project to GitHub. That covers signing in with GitHub, granting access to chosen repositories, importing an existing mod from a GitHub repository, pushing owned branches, opening pull requests for review and creating a new repository for a mod that has none. A mod with no repository can also be uploaded as a ZIP or folder into a server workspace with server-side Git history, and published to GitHub later.

**Coverage in the existing package.** [SPEC-005](../03-subsystem-specs/005-git-collaboration-and-review.md) already defined generic Git remotes. Publication there is an explicit, separately authorized operation with a remote receipt, and a lost push response is reconciled before any retry (GIT-09). It did not define GitHub accounts, repository import, pull requests or repository creation. Those parts are new scope recorded as REQ-047.

**Constraints.** Approval to edit files does not grant push, pull request creation or repository creation, matching SPEC-005. Request only the repositories the user selects. Prefer a GitHub App with short-lived installation tokens over long-lived personal tokens. Tokens live in the server secret store, never in mod history, evidence or logs. Pushing to a shared default branch stays a separately authorized action. Pull request and repository creation, like push, reconcile an uncertain outcome before retrying.

**Defaults chosen in this record.** GitHub is the only forge in the first release. Other forges are a backlog item.

**Extended by ADR-018**, which makes GitHub issues, pull requests and reviews fully usable inside the application.

**Reconsideration trigger.** GitHub terms or rate limits block the intended flow, or users need a forge GitHub cannot represent.

## ADR-015: server-held game reference

**Decision.** The server holds a full copy of Hearts of Iron IV, the latest build with all DLC, as a shared read-only reference. Validation, reference lookups, previews and asset resolution read it. Mods targeting an older game version get a visible compatibility warning rather than a matching older build.

**Constraints.** Game files are mounted read-only into the processes that need them. They are never baked into images, never included in user exports or pull requests, and never served to users as raw files. Only derived results such as diagnostics, rendered previews of a user's own mod and reference excerpts needed for a check leave the server. Each evidence record names the exact game build and DLC set used.

**Rights.** The maintainer deferred the game-rights review. It is a release gate. The review must be completed and recorded before the service is exposed on a public domain. The maintainer expects free use, with optional paid credits, to fit the publisher's terms. This record does not decide that question.

**Game verification.** The server reference copy supports source, static and rendering evidence. Running the game on the server is not planned. Actual game observations remain user-operated and are labeled as such.

## ADR-016: free use, bring-your-own keys and credits

**Decision.** The application is free to use. A user can bring their own model API key, stored encrypted in the server secret store and used only for that user's requests. The operator can also fund model use through a credit allowance. Buying additional credits from the operator is a later monetization feature recorded in the backlog.

**Constraints.** Budgets, metering and the unknown-cost rules in SPEC-002 apply per user and per task regardless of who pays. A user's key is never used for another user. A consumer chat subscription is still not assumed to grant API access.

## ADR-017: open-source license

**Decision.** Publish the repository as open source under the GNU Affero General Public License version 3. Under its section 7, add two terms. Modified versions must preserve the author attributions in the NOTICE file. Modified versions must be marked as different from the original and must not misrepresent their origin.

**Why.** The maintainer wants to prevent others from taking the project, modifying it and presenting it as their own. No open-source license can forbid modified versions. The AGPL comes closest to this intent. Anyone who runs a modified version as a network service must offer its source under the same license, keep the notices and identify the change. Trademark protection of the project name is separate from the license and is not established by this record. This is not legal advice.

**Compatibility.** Reused components are Apache-2.0 (HOI4-Mod-Setup, hoi4-agent-tools, HOI4-Live-Tools, HOIIVUtils) and MIT (CWTools, its HOI4 rules, hoi4-modmaker). Both are compatible with inclusion in an AGPL-3.0 work, and their own notices must be retained. The S08 dependency inventory still verifies every transitive license. Nova remains comparison only.

## Follow-up decisions

The maintainer answered the remaining product questions later on 2026-10-24.

### ADR-018: GitHub as the in-app collaboration hub

**Decision.** Users never need to open GitHub. Everything the project needs from GitHub is available inside the application: issues, pull requests, reviews, comments, labels, assignees, branches, check results and merges. All collaboration on a project happens in one place.

**Scope.** Issues can be listed, filtered, created, edited, commented on, labeled, assigned, closed and reopened, and linked to factory tasks. Pull requests can be opened, viewed with the factory's semantic and raw diff, reviewed with line comments, approved or sent back with requested changes, updated and merged. Check and status results from GitHub are shown beside the factory's own evidence. A member can turn any issue or review comment into an agent task with one click. The task still needs normal approval before an agent edits anything.

**Source of truth.** GitHub remains authoritative for issues, pull requests, reviews and comments. The application mirrors them through GitHub App webhooks with signature verification, plus periodic reconciliation for missed deliveries. It never keeps a second, divergent copy of a discussion. Actions taken in the app are performed on GitHub as the acting user where GitHub supports user-to-server tokens, so authorship stays correct on GitHub.

**Constraints.** Merging, closing, and changing labels or assignees are effects with grants, like push. Merges respect branch protection and required checks and are never forced. Each GitHub write reconciles an uncertain outcome before retrying. App permissions widen to issues and pull requests read and write, checks and statuses read, and metadata, requested only for repositories the user selects. A project without a GitHub repository gets local tasks and reviews until it is published.

**Supersedes.** The narrower operation list in ADR-014 and the open question about mapping review comments to tasks.

### ADR-019: model providers, allowance and payments

**Decision.** The first release ships native adapters for Anthropic (Claude) and OpenAI. The OpenAI-compatible adapter also serves self-hosted endpoints. Each verified user receives a small monthly operator-funded allowance that can be spent on any supported model, after which they bring their own key or later buy credits. Credit purchases will use Stripe. The operator then handles tax registration and compliance, which the backlog item must cover.

### ADR-020: gVisor tool sandbox

**Decision.** Model-directed tools and allowlisted commands on the public service run in per-task containers under the gVisor runtime. EXP-07 still has to demonstrate the boundary with escape and cross-tenant tests before public launch. Plain Docker is acceptable for local development only.

### ADR-021: account and project policies

**Decision.**

| Policy | Rule |
|---|---|
| Sign-up abuse | Email must be verified, and GitHub sign-in counts as verified. Rate, task and spend limits apply per account. The free allowance starts only after verification |
| Account deletion | The account is disabled at once and permanently deleted after a 30-day grace period unless restored. The user's GitHub repositories are never touched. Projects that also have other owners are kept for them |
| Project visibility | Projects are private by default. An owner may make one public, giving a read-only view of its source, previews and evidence |
| Copying public projects | Another user may copy a public project into their account only when the project declares a license that permits it. Attribution is kept |
| Interface language | English at launch, with all interface text in translatable strings so languages can be added later |

### ADR-022: automatic memory, feedback and self-improvement

**Decision.** The agent learns automatically from feedback and outcomes so it becomes personal to each user and stops repeating mistakes. Three memory scopes exist. Learning runs in four lanes decided by fixed Rust rules, never by the model. Memory carries no authority.

| Scope | Holds | Visible to |
|---|---|---|
| Personal | Portable preferences and habits of one user, such as verbosity, explanation depth, review style and visual or hybrid mode. Never project names, paths, tags or lore | That user only |
| Project | Conventions, mistake-avoidance lessons and project facts, shared by all members | Project members by role. Not part of a public project view or a public copy |
| Global | General HOI4 scripting and tool lessons that help every user | Every task, as product knowledge |

| Lane | What | How it activates |
|---|---|---|
| A | Personal preferences stated by the user, or repeated in the same direction at least twice | Immediately. A single inferred signal is applied on probation and dropped on contradiction or a thumbs-down |
| B | Project conventions, mistake-avoidance lessons and facts | Automatically after verification: a convention must be observable in the accepted source, and a lesson must pass the replay gate below |
| C | A lesson that conflicts with another member's active item, or one member's preference that would bind the whole project | Owner review. Until then it applies only to its author's tasks if portable |
| D | Canon or lore changes, grants, permissions, tools, endpoints, budgets, statements about another user, secrets | Never stored as memory. Canon changes become design proposals. Permission changes appear at most as a settings suggestion the user applies |

**Verification gate.** A lesson from a failed validation followed by a working fix first tries a deterministic check: if it can be compiled into a validator rule or source query, that rule must flag the original failure and pass the fix. Otherwise the original case is replayed with and without the lesson (at least three samples each), the lesson-free run must still reproduce the failure, and the lesson must improve the outcome. A do-no-harm sample of recent successful tasks must not regress. After activation every use is attributed, and repeated harm pauses the lesson automatically. Thresholds are starting values that EXP-05 calibrates.

**Global lessons.** Learned automatically, with strict checks and no human review. Only de-identified signals of the form "validator rule R failed, then fix pattern F passed" are used, never raw user text, and a candidate needs the same signal from at least five unrelated projects. It must pass the verification gate across those projects' frozen cases plus a do-no-harm sample before it ships as versioned product knowledge. The maintainer can pause or remove any global lesson. A user's contribution of de-identified signals follows their learning switch.

**Feedback signals.** Thumbs up or down, "remember this", "don't do that again" and "forget that", user edits to an agent proposal before accepting it, rejected proposals with a reason, reverted commits, closed agent pull requests and requested changes, failed validations followed by fixes, user-reported game errors, repeated corrections and stopped runs.

**Writer and safety.** A background reflection job with a budget and a single tool that proposes memory. It never copies text from imported mods, game files, the web, uploads or GitHub content by non-members, and refers to those by ID. Memory reaches the model as a labelled, attributed data block that states it grants nothing, and the host still checks every action against grants. Writes and loads are scanned for injection patterns. Every write has a ledger row. Owners can pause or delete everything one contributor added.

**User control.** Personal learning is on by default with an off switch. Users can delete memories ("forget that", the Undo on each "memory updated" notice, or delete all) and switch learning off. There is no page to browse or edit memories, by maintainer choice. The research recommended one, so this is a reconsideration point if users ask what the agent remembers. Project owners can delete project memory and pause a contributor's items. Deletion removes the item, its index entries, cached payloads and anything derived only from it.

**Defaults chosen in this record.** Lane B activates project-wide by default. Verification replays and the background reflection job are paid by the operator, outside user budgets and allowances, under a daily cap. The off switch stops new learning and signal sharing and hides existing personal items until it is turned back on. Deleting is what forget, Undo and delete all do. Active project memory takes precedence over a global lesson, and such a conflict counts as feedback against the global lesson. Lessons from a member who leaves stay with the project, still credited to them, and the owner may delete them. No modeling of user traits beyond stated or repeated preferences, and sensitive personal traits are never stored. Exporting project memory into the mod repository is off unless the owner turns it on.

**Staleness and conflict.** An item goes stale when the files, identifiers, game build, DLC set or tool versions it refers to change, and is re-verified on its next matching task. Newer statements supersede older ones without erasing history. Conflicts between members are never resolved automatically. Unused items become stale after 60 days and are archived 60 days later.

**Isolation.** Every memory and feedback row carries its account and project. PostgreSQL row-level security and a scoped data-access layer mean no query can run without a scope. A task never sees another user's personal memory or another project's memory.

**Build or reuse.** Build natively in Rust on PostgreSQL with full-text search first. Borrow designs, not code, from Hermes Agent (background review, do-not-capture list, write ledger, frozen snapshots, character caps), Letta (commit per reflection), mem0 (supersede and merge), Graphiti (validity time), Honcho (evidence for each conclusion) and Agent Beacon (review state machine). Research: [Hermes memory](https://github.com/NousResearch/hermes-agent/blob/f7fb481502bd3ef32be19e7034ba566801d7bf85/website/docs/user-guide/features/memory.md), [Hermes background review](https://github.com/NousResearch/hermes-agent/blob/f7fb481502bd3ef32be19e7034ba566801d7bf85/agent/background_review.py), [Letta reflection](https://github.com/letta-ai/letta-code/blob/75d7921f1666b92b4a82acca64e5ef09001c1eb3/src/agent/subagents/builtin/reflection-v2.md), [mem0 supersede](https://github.com/mem0ai/mem0/blob/2c81af3bbe27d9bccb09c772d583df9e9be72ee5/docs/platform/features/dream.mdx), [Graphiti invalidation](https://github.com/getzep/graphiti/blob/8ce6d633bdcd3d178b3a47bc25b105dce106a754/graphiti_core/utils/maintenance/edge_operations.py), [Honcho deletion](https://github.com/plastic-labs/honcho/blob/5bf3b3489db4295d249c0fbe11797fee82e108ba/docs/v3/documentation/features/advanced/deleting-data.mdx), [Beacon memory](https://github.com/Asymptote-Labs/agent-beacon/blob/473c18434d7336cccb34ef9ca3694339088bbbc8/docs/concepts/cross-harness-memory.mdx) and the [MINJA memory poisoning paper](https://arxiv.org/abs/2503.03704). None of the systems checked verifies that a lesson prevents its original failure before activation, which is the gap the verification gate closes.

**Supersedes.** The review-every-lesson rule in REQ-020 and SPEC-004.

### ADR-023: automatic engineering learning with tests as the gate

**Decision.** The factory's own development process improves itself automatically. At each stage handoff the agent runs the validation and lesson-capture workflows itself. A lesson that is backed by a passing regression test, and that changes no authority, access root, external data transfer, paid operation, approved product scope or game design canon, is promoted into guidance automatically and recorded in the knowledge changelog. Anything outside that bound still needs owner review. No agent may widen its own permissions through a guidance or skill edit.

**Effect on skills.** `validate-stage` and `capture-engineering-lessons` become callable by the agent. `start-implementation-stage` stays invocable only by the maintainer, because starting a stage is an authorization step. `audit-hoi4-integrations` stays maintainer-invoked.

### S03 inputs (maintainer answers, 2026-10-24)

| Topic | Decision |
|---|---|
| Free allowance | $1 of model usage per verified user per month, funded by the operator |
| Default model | Claude Haiku 5.5 (`claude-haiku-5-5`) when the user has not chosen one |
| Self-hosted endpoint profile | Verify connection, model listing and the outbound destination policy only. Do not run inference on a local model |
| OpenAI profile | Live inference unavailable until an OpenAI organization with API balance exists. The adapter is tested against recorded and refused responses |

### S02 handoff answers (maintainer, 2026-10-25)

| Topic | Decision |
|---|---|
| GitHub App email permission | The maintainer adds "Email addresses: read-only" to HOI4 Factory Dev |
| GitHub App installation scope | Narrowed to `hoops-mccann-dev/hoi4-factory-test-mod` only, by the maintainer |
| hoi4-agent-tools #42 | The agent may merge it once its checks pass |
| Old S01 probe App and repositories | To be deleted. The agent does not perform permanent deletions, so the maintainer deletes them |

### Development on Windows and macOS (maintainer, 2026-10-25)

| Topic | Decision |
|---|---|
| Development machines | Development continues on both the Windows 11 machine and a macOS (Apple Silicon) machine. Scripts, commands, guidance and the local `.env` must work unchanged on both |
| Game folder | `scripts/compose.sh` finds the Hearts of Iron IV folder in the machine's Steam libraries, so `.env` needs no machine-specific `HOI4_GAME_DIR` |

### S03 implementation defaults (implementing agent, 2026-10-25, open to revision)

These are not maintainer decisions. The maintainer authorized S03 to proceed with sensible defaults. They are listed in full in the [S03 scope](../../evidence/S03/scope.md), and the ones that most need confirmation are items 7 to 10 in [maintainer questions](../../evidence/maintainer-questions.md).

| Topic | Default used |
|---|---|
| Agent loop placement | A supervised worker process of the server binary, driven turn by turn by the host (S01 measurement) |
| Where agent writes go | Only into the task's own worktree on its owned branch, under the grant's paths, uncommitted until S04's review |
| Agent Tools packaging | Built from a pinned commit (`731e64f` in S03, `fbc5144` 4.6.1 since issue #4) inside the server image with its own Node 22, started per attempt over stdio. gVisor stays EXP-07 |
| Agent Tools exposure | A read-only profile of nine tools. Rewrite tools are withheld until S04 |
| Interrupted attempts after a restart | Reconciled and ended, never resumed automatically. A paused attempt survives a restart and resumes on request |
| User key encryption | The accounts crate's AES-256-GCM store with a master key file, bound to owner, key and provider |
| Task defaults | $0.20 budget, 20 model turns, `claude-haiku-5-5` on the allowance |

### S04 implementation defaults (implementing agent, 2026-11-08, open to revision)

These are not maintainer decisions. They follow the S04 authorization of 2026-11-08 and the goal prompt's rule to pick sensible technical defaults. The page designs are the maintainer's choice and are asked in [maintainer questions](../../evidence/maintainer-questions.md) items 14 and 15.

| Topic | Default used |
|---|---|
| Agent Tools in the image | The image installs the released tarball (4.11.0 at the start of S04) by its SHA-256, with dependencies from the tarball's own shrinkwrap, and keeps only the engine binary for its architecture after checking it against the bundle manifest. The server links `hoi4-engine` from the same commit as a Cargo git dependency |
| One operation vocabulary | People and the agent send the same focus operations (move, set cost, link, create). The host turns them into one `hoi4.focus_rewrite` request. `focus_rewrite` is in a host-only profile and is never offered to the model, which uses `focus_projection` and `focus_edit` instead |
| Editing sessions | A visual editing session is an ordinary edit task, so a person's gestures, the agent's edits, the commit and the restore share one worktree, one event stream and one proposal list. One lock per task serializes every focus operation |
| Hash guards | A rewrite runs only when every mod file the projection read still has its hash. Otherwise the answer is `stale_base` and nothing is written. The host also refuses a rewrite that wrote outside the tree's file |
| The tool's plan file | `hoi4.focus_rewrite` writes a `.focus-plan.json` beside the source. The host removes it when the rewrite created it, because the source file is the truth and the next inspect rebuilds the plan |
| Localisation of new focuses | Appended to `localisation/english/<tree>_l_english.yml`, created with a BOM when missing. A key that already exists is refused |
| Commit check | Every commit runs the linked engine against the project baseline at the worktree's HEAD, computed once per commit from the committed files. New findings at the error level block a commit that holds agent work. An `incomplete` verdict never counts as a pass and needs the person's explicit acceptance |
| Commit author | The person's display name and an address under `users.hoi4-factory.invalid`, so no personal email reaches a pushed repository |
| Restore | Undoes one factory commit path by path. A path someone changed since the commit is kept and reported |
| Self-hosted endpoints (issue #7) | An inference probe records the model and the observed capabilities. The key owner declares the context window with the probe, because a probe cannot observe it. The endpoint becomes the owner's profile `user:<key id>` |
| DeepSeek price | `deepseek-flash` at the peak rate, the safe upper bound |

### ADR-025: a separate UI design track chosen from live previews (2026-10-25)

**Decision.** The browser client built in S02 is functional and temporary. Its visual design is redone in a separate, interactive UI design track, run as its own session after S03 and before S04. For each page the agent builds three or four working variants and shows them side by side in a development-only "design lab" page of the running app, with realistic data. The maintainer picks one, or asks for changes, and the agent implements the choice before moving to the next page. The track starts with an overall visual direction and a shared component set, then goes page by page until the maintainer is satisfied.

**Effect on stages.** Stages keep building working screens for their features. S03 adds only minimal task and API key screens with the existing components. Screens added by S04 and later stages use the design system the track produces, and new or changed pages go through the same preview-and-pick loop. S08 still runs the usability pilot. The workflow is the `ui-design-iteration` skill, and the session goal is [GOAL-UI](../06-agent-handoffs/GOAL-UI.md).

**Start (maintainer, 2026-11-02).** The maintainer started the UI design track on 2026-11-02. It runs now, between S03 and S04, as its own interactive session that follows GOAL-UI and the `ui-design-iteration` skill. The maintainer chooses the overall direction and every page from live variants in the design lab, and the agent implements only what was chosen. Starting the track authorizes no stage. S04 stays unauthorized until the maintainer starts it.

**Track choices (maintainer, 2026-11-02).** Recorded as they were made in the design lab. The full record with the variants offered is [DESIGN-DECISIONS](../design/DESIGN-DECISIONS.md).

| Topic | Decision |
|---|---|
| Fonts | System font stacks only. No bundled font files |
| Page order | Sign-in and the other auth pages, project list, project page, Setup wizard, task list, task page, account |
| API additions | None. Designs use only the data the API returns today. A design that needs more data is changed instead |
| Direction | Workbench: a quiet, modern tool with sidebar navigation, neutral greys and one blue accent |
| Minimal screens | The interface stays minimal. The less detail on screen, the better |
| Image model first | Every visual starts as an image from the image model: page mockups, the icon set, the logo and the mascot. Code then matches the chosen image. The approved mockups are the target look for every page round |
| Icons | The generated icon set, sliced into masks that take the text color |
| Logo | A sawtooth factory roof in a rounded-square outline, with no fill, drawn in the theme's text color (near-black on light, near-white on dark). The favicon follows the browser theme the same way |
| Mascot | The brick factory character with a scarf and toolbelt. It guides people through the app in a tutorial phase, bouncing around and pointing at features. It is built from generated images, one per pose, moved with CSS. It appears only for tips, tutorials and when called up, never as page decoration |
| Page layouts | Sign-in uses the cinematic split panel. The project list is a minimal table. The project page shows the guided next step. Setup lists its steps in a column beside the current step. The task list is one table with the new task form in a side panel. The task page uses Activity, Attempts, Permission and Settings tabs. The account page stacks one card per topic. The overnight provisional picks were reviewed on 2026-11-06, and the maintainer switched Setup, the task list and the task page |

### ADR-026: a desktop companion app, synced with the web app (2026-10-25)

**Decision.** The web app stays the first priority and must support everything to the fullest and be very easy to use. Later, HOI4 Factory also ships a desktop app for macOS, Linux and Windows on the same server and account. A desktop app gives more local control: it can run locally installed tools such as HOI4 Live Tools and a locally installed Agent Tools MCP server, and use the user's own game. Project members on the web and on the desktop app work on the same projects, and their changes always sync, so it does not matter where a participant works.

**Effect on stages.** No stage builds the desktop app yet. Web features keep the server as the single source of truth: projects, tasks, receipts, grants and Git history all live there. A later desktop client then needs only a sync and local-tool layer, not a second authority. ADR-012 (hosted web first) stands. The desktop app does not bring back the superseded desktop-only plan of ADR-002. The planning issue is tracked on GitHub (see [the issue workflow](../07-developer-workflow/skill-workflows/track-issues/BODY.md)).

### ADR-027: usage priority and plan tiers (2026-10-25)

**Decision.** When agent work queues, new users get higher priority, so a first experience is fast. Once paid plans exist, users on higher plans get higher priority and more credits. Agent Tools run on the server and must be fully usable there, even if a server run is slower. Users may also connect a locally installed MCP server where that is possible, because it can be more reliable. Everything must work out of the box, without that.

**Effect on stages.** The S03 runner admits work through a plain concurrency limit, and a priority queue is planned with the credits backlog. Exposing the full Agent Tools surface (the rewrite tools behind S04's guards) belongs to S04. A local MCP connection depends on a local bridge or the desktop app (ADR-026). All three are tracked as GitHub issues.

### S03 handoff answers (maintainer, 2026-10-25)

| Question | Answer |
|---|---|
| 7. Where Agent Tools runs | On the server, as built. It must be fully usable there. Add an option to connect a locally installed MCP server where possible (ADR-027) |
| 8. Self-hosted endpoint check | Download the smallest local model and use it to test that a local model connects |
| 9. Interrupted attempts after a restart | Agreed: reconcile and end them, never resume automatically |
| 10. Agent edits uncommitted until S04 | Agreed |
| Issue tracking | Record issues that cannot be fixed in the current session as GitHub issues, so they can be picked up and fixed later with evidence. Fix everything else in the session. Workflow: the `track-issues` skill |

### ADR-024: the agent maintains its own guidance

**Decision.** CLAUDE.md is the canonical instruction file, and AGENTS.md is a byte-identical copy generated by `scripts/sync_skills.py`. The implementing agent edits CLAUDE.md and the skills itself whenever it learns something that would help future development, and creates new skills whenever a workflow repeats or a task type would benefit from a written procedure. No test gate or maintainer review is needed for these edits.

**Limit.** A guidance or skill edit must never widen authority, access roots, external data transfer, paid operations, approved product scope or game canon. Those still need a maintainer decision.

**Supersedes.** The regression-test gate of ADR-023 for guidance changes. Regression tests are still added where a lesson is testable. ADR-023's automatic validation and lesson capture at handoff stay.

## Effects on existing decisions

| ADR | Effect |
|---|---|
| ADR-001 | Kept. Desktop services adapted to server workspaces, launcher integration dropped |
| ADR-002 | Superseded by ADR-011 and ADR-012 |
| ADR-003 | Kept. The host is now the Rust server |
| ADR-004 | Kept in intent. PostgreSQL replaces SQLite for operational state |
| ADR-005, ADR-006, ADR-009, ADR-010 | Unchanged |
| ADR-007 | Kept for agents. Human collaborators are invited earlier, still under owned branches and reviewed integration |
| ADR-008 | Unchanged. Claude Code remains the development client |

## Requirement changes

Existing requirement IDs are kept. Wording changed for REQ-002, REQ-003, REQ-006, REQ-007, REQ-021, REQ-027, REQ-034, REQ-035, REQ-041 and REQ-044. Three requirements were added.

| ID | Requirement | Spec | First stage |
|---|---|---|---|
| REQ-046 | Accounts and tenant isolation. Public sign-up through GitHub or email, per-account and per-project isolation of workspaces, agent runs, secrets and budgets, project roles for invited collaborators, abuse and rate limits | SPEC-011 | S02 |
| REQ-047 | GitHub integration. Work with GitHub entirely inside the app, from repository connection, import and upload through issues, pull requests, reviews, comments, checks and merges, mirrored by verified webhooks, with every write separately authorized and reconciled (extended by ADR-018) | SPEC-005 | S02 |
| REQ-048 | Server game reference. A read-only full game copy, latest build with all DLC, used for validation and previews, never exported or baked into images, with the rights review completed before public exposure | SPEC-006 | S02 |

## Expansion research decisions (2026-10-31)

### ADR-028: outcomes of the expansion research consultation

**Status.** Maintainer decisions made in an interactive planning session on 2026-10-31. They set direction for the expansion plan in [the expansion research package](../08-expansion-research/README.md). The full question-by-question record is the [expansion decision record](../08-expansion-research/00-decision-record.md). No HOI4 Factory stage is authorized by this record. The maintainer approved the plan on 2026-10-31, which authorizes its first phase (D-13) and nothing beyond it.

| Topic | Decision | Effect on earlier decisions |
|---|---|---|
| Phase scope (D-13) | The first implementation covers research and workflow updates only: the Agentic HOI4 Modding Kit, hoi4-agent-tools, a new `hoi4-imagegen-mcp`, HOI4 Mod Setup touch points and Chaos Redux workflow files. HOI4 Factory features stay designs until their stage is authorized. Kit work happens directly in its checkout | None |
| Windows first (D-13a, 2026-11-01) | All current work, including every MCP server and tool, is built and finished on Windows. Development moves to the Mac only when everything is ready and the next HOI4 Factory stage is about to start. Until then macOS-only checks are recorded as checks for the move, not blockers. Evidence now cites game 1.19.4.1, and 1.19.3 evidence stays valid where the files it relies on did not change | CLAUDE.md's two-machine rule still applies to code: scripts and commands keep working on both machines |
| Issues in every repository (D-14, 2026-11-01) | Problems and open gaps are GitHub issues in the repository they belong to, each with evidence, an owner and a "Done when" check, closed only with proof. Plan documents link them | The `track-issues` skill files in every project repository, not only hoi4-factory |
| In-game testing route (D-15, 2026-11-01) | Real in-game testing runs through the HOI4 Live Tools MCP, or a human when Live Tools is not set up or the user is on the web version. hoi4-agent-tools gets no game-launch runner | Stage plans name the route wherever a game run is needed |
| In-app game preview (D-16, 2026-11-01) | Every visual editor from S04 shows a fast, faithful in-app preview of how the content looks in the game, built on the agent-tools renderers and far faster and more reliable than Hagane Works' preview. It complements in-game checks and never replaces them | Targets open until the hands-on Hagane Works review reports |
| Agents never start the game (D-17, 2026-11-01) | Agents never start Hearts of Iron IV on the maintainer's machines. In-game checks go to the Live Tools MCP or the maintainer, with an exact list of what to check | CLAUDE.md, Execution and safety |
| Routine steps without approval (D-18, 2026-11-01) | Merges after green required checks, stacked merges in order and the pushes that finish authorized work need no maintainer approval. Agents decide technical questions themselves and record them. Only true blockers wait: a sign-in or credential, money, access only the maintainer holds, the Mac and in-game checks | CLAUDE.md's upstream merge rule and push rule. Failing checks are never skipped, and the safety rules stay |
| One-night in-game window (D-19, 2026-11-01) | On the Windows PC on the night of 2026-11-01 to 2026-11-02, one runner session may start the game through HOI4 Live Tools, one instance at a time and no new launch after 09:00 local on 2026-11-02. It backs up and restores the user-folder files a launch rewrites and never touches saves or real mod source | A time-limited exception to D-17, named in CLAUDE.md. D-17 applies again afterwards |
| Image generation details (D4a, D-12b, W5-1, W5-2, 2026-11-01) | Vanilla art may always be sent to providers as style references. The ChatGPT-login route always uses `gpt-6-luna` at high reasoning effort and fails clearly instead of falling back. Only that outer model and effort are forced. The backend's image tool picks its own image model, quality and size, and every candidate records them (D-12c). Guaranteed quality needs the paid API. Login-route test generations have no fixed cap, and paid API routes still ask first. `hoi4-imagegen-mcp` has six family-bound generation tools, a catalogue and an audit, processing in Rust, a warning for existing cross-family reuse and an error for new reuse, and a six-platform v0.2.0 release | Amends D4 and refines D-12a. ADR-015's opt-in for reference images no longer applies to vanilla style references |
| Rust (D-07, C1) | New backend and tool code is Rust where practical. One shared Rust HOI4 engine (parser, symbol index, reference closure, lints, override audit, findings baseline, focus layout) lives in a Cargo workspace inside hoi4-agent-tools under Apache-2.0, and agent-tools routes move onto it behind the same names | SPEC-006 validator plan: CWTools MD Edition replaces the F# worker only if a bounded spike shows it improves the MCP (C2) |
| Hagane Works (D-05, A1) | The maintainer holds written permission from the Hagane Works author to use `hagane-works/hagane-studio` and `haganeworks/hoi4-modmaking-skills` in any way. Selected Hagane Studio modules are harvested, and the studio is archived once HOI4 Factory covers its users. On 2026-11-01 (A1-1) the harvest was narrowed to hard capabilities: HOI4 Factory builds its own interface through ADR-025's design track and reuses none of Hagane Studio's visual design. Only capabilities costly to rebuild are taken (span repair plans, per-edit finding changes, lints, the draw.io importer, the finding-code catalog, game discovery, safe install and log parsing), each adapted to our architecture. UI pieces our tools already cover, such as the event and decision preview cards, are dropped, and the xyflow focus-graph wiring is taken only if it saves real effort in S04. The hands-on review of v0.1.3 then set the final verdicts (A1-3): no preview, export or session code is ported, the preview gives ideas only, and the draw.io importer, game discovery, safe install and API patterns are taken with named fixes | ADR-010 written-permission trigger met for these two repositories |
| Autonomy (A2) | Fully autonomous, semi-autonomous and human-in-the-loop are presets of one per-project checkpoint policy. The existing visual, hybrid and autonomous modes become editing styles. An owner may set the merge checkpoint to auto as a standing rule, under branch protection and required checks | The backlog's first-slice exclusion of automatic pull request merging becomes a project option once the checkpoint policy exists |
| Parallel writers (A3) | After the S06 conflict and recovery tests | ADR-007 order unchanged |
| Agent knowledge (A4) | HOI4 Factory's agent loads the kit's text skills and lessons as versioned product knowledge, and a project's own instructions as labelled data | None |
| Notes (B1) | Obsidian-compatible Markdown notes in the project repository, a rebuildable database index, human-only `confirmed` status, never shipped in the mod | ADR-022 memory stays page-less. Notes are documents, not memory |
| Jobs (B2) | A deliberately simple board on the SPEC-003 task model, linked to GitHub issues where GitHub stays authoritative | ADR-018 unchanged |
| Drift Bot (B3) | Not built | None |
| Local companion (D-02, C4) | Optional Rust companion with pairing, game detection, mod folder sync with local edits as proposals, log upload on request and HOI4 Live Tools test cards | ADR-012 stands. The companion needs its own security review before it ships |
| Dependencies (C3) | Approved: `@xyflow/react`, `@dagrejs/dagre`, `image_dds`, optional CodeMirror 6 | None |
| Images (D-09, D-11, D-12, D3, D4) | `hoi4-imagegen-mcp` is a public MIT fork of `Connected-Mate/gptimage` rewritten in Rust, using documented provider APIs. On a local install the ChatGPT-login provider is a first-class route in the normal build and the default once the user has signed in once, with the risk shown at sign-in (D-12a, 2026-11-01). It is never in hosted builds, which use documented APIs only. The monthly allowance may be spent on images. Agents may call a ComfyUI endpoint the maintainer configured for any asset. Vanilla art may be sent as a style reference whenever it helps, with no per-project allowance (D4a, 2026-11-01, replacing the earlier per-project opt-in) | ADR-015 amended for opt-in reference images only, still behind the game-rights review |
| Two-way visual editing (FR-5, 2026-11-01) | The MCP's read and render tools double as a visual editor for people, who can view, drag, snap and rearrange elements such as focus nodes. Edits by people and agents go through the same operations and are saved to the native mod files, so an agent's edit appears in the editor immediately and a person's change is visible to the agent through inspect and read, letting it continue from the current state instead of overwriting it. Met by one operation layer with parity tests, with no new subsystem | Applies to the S04 focus editor and later editors. Builds on W3 and W7 |
| Decisive quality lead (Q-1, 2026-11-01) | HOI4 Factory and hoi4-agent-tools must be decisively ahead of comparable tools such as Hagane Studio and `cpntodd/HOI4-MCP`: faster, more accurate, more reliable and more deeply integrated with coding agents, so the lead is never in doubt. It is proven with measured head-to-head benchmarks on shared mod files and questions that run in CI, so no change quietly makes a tool worse. Anything harvested from Hagane must end up better than the original once integrated | Applies to A1 and A1-1, FR-5, P1 to P4, D-07 and W7 |
| Absolute Q-1 targets (Q-1a, 2026-11-01) | Q-1 uses absolute targets that prove a clear lead, not parity with rivals, as set in the MCP improvement plan | Replaces the comparator-relative planning defaults in the roadmap's Q-1 table |
| Stage plans (2026-11-01) | Every HOI4 Factory stage plan is updated now so the full path is planned: the shared Rust engine, the two-way visual editors, the Hagane harvest, the Q-1 benchmark gate, the agent-tools coverage gaps and coding-agent integration, each placed in the stage that uses it. This replaces the earlier rule that stage packets change only when a stage is authorized. It is planning only: no stage is authorized and nothing is built | Stage files S01 to S08, the roadmap, backlog, acceptance matrix and contracts. The validator's gate count rises from 47 to 59 |
| S04 authorized (2026-11-08) | The maintainer authorized S04, the focus vertical slice, on the Windows PC. It starts now under its goal prompt, and the entry items still open on 2026-11-08 finish during the stage: M-14 (in progress), the rest of M-8, the engine binary in the Factory image, the M-6 benchmark baselines and the scheduled nightly vanilla run. 3D unit production stays paused under 3D-11 and is outside S04. |
| S04 live model checks (2026-11-08) | S04's live model checks run on the maintainer's funded DeepSeek key through the OpenAI-compatible profile (D-21). Claude live checks are recorded as unavailable while the Anthropic API key has no balance, and the agent never fabricates their results. |
| MCP improvements (M-1 to M-15, 2026-11-01) | hoi4-agent-tools serves the pinned kit skills and approved rules at kit and mod level, groups recurring log errors, adds no redundant guards but keeps the drift guards, generates its tool docs, benchmarks on vanilla and pinned large mods with a nightly real-game run, moves to Rust in a set order ending with the TypeScript index retired, covers HOI4 modding area by area starting with every-language localisation, builds its lookup vocabulary from game localisation with an optional, measured local embedding layer kept only if it clearly wins on a blind test (within ADR-009's measured-gap rule, for agent-tools reference search only), ships writers with their editors, adds macOS CI, and moves the Chaos Redux tools to a private plugin. `cpntodd/HOI4-MCP` is not a base and is measured once in an isolated container | Refines D-07 (M-8) and Q-1 (M-7). Full record in the [expansion decision record](../08-expansion-research/00-decision-record.md) |

## Remaining open questions

| Question | Owner | Decision point |
|---|---|---|
| Hosting provider and production orchestrator | Maintainer | Before S08 deployment |
| gVisor containment evidence for agent tools | Security owner | EXP-07, before public launch |
| Game-rights review for a hosted service with free use and optional credits | Maintainer | Before public domain exposure |
| Credit pricing (the monthly allowance is set at $1) | Maintainer | When credits are scheduled |
| Privacy policy text and hosting jurisdiction | Maintainer | Before public launch |
