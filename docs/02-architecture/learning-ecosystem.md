# Learning ecosystem: one system for personal and ecosystem learning

Written 20 December 2026 by the kit-knowledge lane for the maintainer's directive of the same day. The rules come from D-394, D-395, D-396, D-397 and D-403. This page maps each capability of the directive to what already provides it. It names the gap and the smallest connection that closes it, with an owner for each. Nothing here is a rebuild. One store per kind of knowledge stays one store, and the account only carries a copy of the personal store between devices.

## The stores that exist today

| Knowledge | Where it lives | Reaches other devices by | Loaded into a session by |
|---|---|---|---|
| Personal preferences and corrections of one user (`U-` items) | `~/.hoi4-agent/user.md` per machine, capped at 1,500 characters of active items, written by `.tools/learn/learn.py note --scope user` | nothing yet (the gap below) | `learn.py digest`, which prints only the active items, filtered by `--skill` |
| Decisions, mistakes and fixes of one mod (`P-` items) | `docs/mod/lessons.md` in the mod, capped at 2,500 characters | the mod's own Git remote, so every device that clones the mod has them | the same digest |
| Research results of one mod (`F-` items) | `docs/mod/findings.md` in the mod | the mod's Git remote | never at start, only through `learn.py findings <topic>` |
| Lessons for every modder (`K-` items) | `.hoi4-agent/learning/kit-candidates.md` in the mod | a drafted issue that the user files | not loaded |
| Tool faults | an issue in the tool's repository, filed by `.tools/report_fault.py` (on by default, D-395) | GitHub | not loaded |
| Anonymous usage records | the improvement store (D-397), through `.tools/usage.py` and Setup | the store | not loaded |
| Setup state of one project | the accounts server, `support_state` of a synced project, and the last bounded assistant page/step (contract: accounts contract 0.4.0) | the account | Setup on each device, and the bot with consent |

## Capability against what provides it

| Capability in the directive | Provided today by | Gap | Smallest connection | Owner |
|---|---|---|---|---|
| Agents learn a user's style, prompting patterns, decisions, mistakes and preferred solutions | `learn.py` routes each lesson to `user` (personal) or `project` (this mod). The template's section 9 says when to save one | none for learning on one machine | none | kit |
| Use it across sessions | the digest at session start | none | none | kit |
| Use it across projects | `user.md` sits in the home folder, so every mod on one machine reads it | none | none | kit |
| Use it across devices | project lessons ride the mod's Git remote. Personal items stay on the machine that wrote them | personal items do not travel | a **learning profile**: `learn.py export --scope user` writes the user store as JSON, and `learn.py import` merges such a file entry by entry. Setup stores it in the account's synced preferences under the key `learning_profile`, while "Sync my agent preferences" is on (on by default for a signed-in user, see answer 3). No second memory: the account holds a copy, and `user.md` stays the one store agents read | kit (format and merge), setup-3 (switch and sync), accounts-1 (key and limits) |
| Load only the relevant part, so context does not grow | the digest prints active items, filtered by skill, under hard caps. `curate` ages out unused items | none. An imported profile lands in `user.md` under the same cap, so the digest stays the same size | import refuses entries past the cap and reports them, never raising the cap | kit |
| Faulty capability reaches the right repository | `report_fault.py` maps the tool to its repository, finds a duplicate and files (D-394, D-395) | a filed issue had no machine-readable signature, and the weekly job listed only issues labelled `loop`, so the fixer never saw a user's report and the job would have opened a duplicate | `report_fault.py` ends each report that has an error code with `loop-signature: fault\|<tool>\|<code>`, the line the job already keys on. The job now also lists open issues with that line, and when the store's counts confirm the signature it adds `loop` to the user's issue instead of opening a new one. An unconfirmed report waits for the counts, so a public issue alone never starts the fixer | kit-knowledge (both, done) |
| Missing capability reaches the right repository | `usage.py record --missing-capability` with a generic note. Since 20 December (D-408) the weekly job groups each request by the tool it names and what it asks for, and files one issue labelled `enhancement` in that tool's repository with how many asked | the kit names no tool yet (`--wanted-in`), and a user cannot yet write a request in their own words | the kit's `usage.py` passes `enhancement_for`, and `report_fault.py` gets an enhancement mode built on `usage_record.enhancement_request`, which adds `loop-also-asked` to a duplicate. Exact changes in contract section 4a. A feature is scope, so the fixer never starts one, and it waits for the maintainer | kit-knowledge, setup-3 (outbox validator) |
| The maintenance workflow fixes, validates and ships | the fixer prompt (`improvement/fixer/PROMPT.md`) and the validation rule of the improvement contract | none beyond the adoption step above | none | improvement loop |
| Data-sharing and privacy controls | "Help improve these tools" per computer (usage records). The fault-report setting per project. "Let ChaosX Bot see my setup state" per account | the learning profile needs its own control | the "Sync my agent preferences" switch above. It is on by default for a signed-in user, disclosed in plain words, and lives on the account page and in Setup. The profile is readable and deletable there. It is never mixed with usage records, which have no account | setup-3, accounts-1 |
| The bot uses a linked, consenting user's context | `GET /support/discord/{id}` returns the setup state and synced preferences while sharing is on | the consent text does not name the profile | the bot's answer includes `learning_profile` under the one linking consent, and the consent text names it. The bot uses only the entries that fit the question and shows them only in a DM or an ephemeral reply | accounts-1, chaosx-link |
| The bot benefits from updated docs and resolved issues | the bot's own knowledge refresh | not mapped by this lane | the bot lane checks its refresh reads the kit's docs and closed `loop` issues | chaosx-link |
| The bot reports recurring community problems | the bot counts questions daily (D-397) and files faults | its filings use their own format | the bot writes the same `loop-signature:` line, so its filings join the same loop | chaosx-link |

## The learning profile format

```
{ "schema": "hoi4-learning-profile/1",
  "exported_at": "2026-12-20",
  "entries": [ { "id": "U-003", "text": "...", "kind": "lesson", "skill": "-",
                 "date": "2026-12-01", "last": "2026-12-18", "status": "active",
                 "superseded_by": "", "archived": "" } ] }
```

- It holds the user store only, never project lessons, findings, kit candidates or evidence lines. Evidence can quote a mod.
- Export runs the same privacy scan as `note` on every entry and leaves out an entry that fails.
- The file is at most 16 KiB. The accounts server limit is 64 KiB for all preferences together.
- Import matches an entry by its rule text (the same normalised text the duplicate check uses), then by id and date. A match takes the later `last` date and the stricter status (archived and superseded win over active). An unmatched entry is added under the next free id. An entry the cap cannot hold is reported and left out.
- Merging is per entry, so two devices that both learned something keep both.

## Answered by the maintainer's own words

The coordinator checked these three against his directive of 20 December and his decisions, so they did not go to him.

1. **May ChaosX Bot read a user's learning profile?** Yes, under the Discord linking consent and nothing wider. Source: his directive of 20 December says that with account linking and the user's permission the bot retrieves relevant preferences, project context, setup progress, previous problems and solutions. The one consent switch covers it, its text lists the profile, and the bot reads only the part that fits the question, never in a public channel.
2. **May lessons be filed upstream by the agent?** Yes for ecosystem lessons, as D-394 and D-395 decide for faults. A lesson that is a fault or a missing capability of a tool is filed as a signature with scrubbed evidence. A personal preference never leaves the user's own store and account. The code keeps the two apart: personal learning is `learn.py`'s user store, ecosystem learning is `report_fault.py` and the anonymous usage records.
3. **Is profile sync on by default?** On for a signed-in user, disclosed, with an off switch. Source: his directive says agents learn and retain a user's preferences and use them across future sessions, projects and devices, and his standing pattern for sharing settings is ticked by default with a plain disclosure (D-396). The disclosure says exactly what it is: the user's own data going to their own account, never to anyone else.
