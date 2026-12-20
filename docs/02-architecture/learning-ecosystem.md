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
| Setup state of one project | the accounts server, `support_state` of a synced project (accounts contract 0.4.0) | the account | Setup on each device, and the bot with consent |

## Capability against what provides it

| Capability in the directive | Provided today by | Gap | Smallest connection | Owner |
|---|---|---|---|---|
| Agents learn a user's style, prompting patterns, decisions, mistakes and preferred solutions | `learn.py` routes each lesson to `user` (personal) or `project` (this mod). The template's section 9 says when to save one | none for learning on one machine | none | kit |
| Use it across sessions | the digest at session start | none | none | kit |
| Use it across projects | `user.md` sits in the home folder, so every mod on one machine reads it | none | none | kit |
| Use it across devices | project lessons ride the mod's Git remote. Personal items stay on the machine that wrote them | personal items do not travel | a **learning profile**: `learn.py export --scope user` writes the user store as JSON, and `learn.py import` merges such a file entry by entry. Setup stores it in the account's synced preferences under the key `learning_profile`, only while the user has turned on "Sync my agent preferences". No second memory: the account holds a copy, and `user.md` stays the one store agents read | kit (format and merge), setup-3 (switch and sync), accounts-1 (key and limits) |
| Load only the relevant part, so context does not grow | the digest prints active items, filtered by skill, under hard caps. `curate` ages out unused items | none. An imported profile lands in `user.md` under the same cap, so the digest stays the same size | import refuses entries past the cap and reports them, never raising the cap | kit |
| Faulty capability reaches the right repository | `report_fault.py` maps the tool to its repository, finds a duplicate and files (D-394, D-395) | a filed issue has no machine-readable signature, so the weekly job and the fixer cannot pick it up. The fixer reads only issues labelled `loop` | `report_fault.py` writes a `Signature: fault\|<tool>\|<code>` line, the same format the fixer reads. The weekly job, which files through the GitHub App, labels a new issue with that line `loop` and `loop-unverified`, so the fixer takes it after the job confirms it | kit (signature line), improvement-loop owner in hoi4-factory (labelling step) |
| Missing capability reaches the right repository | `usage.py record --missing-capability` with a generic note, grouped weekly into `loop-feature` issues | none | none. A feature is scope, so the fixer stops it for the maintainer | weekly job |
| The maintenance workflow fixes, validates and ships | the fixer prompt (`improvement/fixer/PROMPT.md`) and the validation rule of the improvement contract | none beyond the labelling step above | none | improvement loop |
| Data-sharing and privacy controls | "Help improve these tools" per computer (usage records). The fault-report setting per project. "Let ChaosX Bot see my setup state" per account | the learning profile needs its own control | the "Sync my agent preferences" switch above. It is off by default and lives on the account page and in Setup. The profile is readable and deletable there. It is never mixed with usage records, which have no account | setup-3, accounts-1 |
| The bot uses a linked, consenting user's context | `GET /support/discord/{id}` returns the setup state and synced preferences while sharing is on | the synced preferences would carry `learning_profile` to the bot without a decision | accounts-1 leaves `learning_profile` out of the bot's answer until the maintainer answers question 1 below | accounts-1 |
| The bot benefits from updated docs and resolved issues | the bot's own knowledge refresh | not mapped by this lane | the bot lane checks its refresh reads the kit's docs and closed `loop` issues | chaosx-link |
| The bot reports recurring community problems | the bot counts questions daily (D-397) and files faults | its filings use their own format | the bot writes the same `Signature:` line, so its filings join the same loop | chaosx-link |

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

## Questions only the maintainer can answer

His decisions were searched first: D-394 and D-395 cover fault issues, D-396 and D-397 cover anonymous usage data, and D-403 covers account sync of "preferences and other relevant data". None of them decides the three questions below.

1. **May ChaosX Bot read a user's learning profile?** It sends more of a user's data to the bot, beyond the setup state the consent switch names. Recommendation: no for now. The bot uses the setup state only, and the profile stays between the user's own devices.
2. **May the agent file kit lessons (`K-` items) as public issues by itself, as it does for faults?** Today the user files them. Filing by default would publish lesson text written from a user's work. Recommendation: no. Keep the user's yes for each one, and let the weekly job count them through the anonymous `missing_capability` path instead.
3. **Is "Sync my agent preferences" off or on by default?** D-403 syncs preferences, but this profile is written from a user's own corrections. Recommendation: off, offered once after sign-in with a one-line explanation.
