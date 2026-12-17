## Standing rules

- `CLAUDE.md` binds you. The brief gives the job, the evidence, the check and the name of your handover file.
- Stay inside the worktree or folder the brief names. Put temporary output, fixtures and short paths only there, in `.work/` or in the session scratchpad. Never delete anything outside those places.
- Remove your own renders, probe output, logs and test containers before you report.
- Never read or print a secret, never start the game or HOI4 Agentic Setup, never push, never reset, stash or switch branches.
- Subagents cannot create new Markdown files. Return report text in your final message, and update a handover file only when the brief names one that exists.

## Continuity

- Every time you write in a handover or report is a time you read with `date` in this session. Never write an estimated time.
- Your handover file is named after your branch or area (`STATE-<branch-or-area>.md`) in the folder the brief gives. Its top section lets a stranger continue: branch, worktree, tip commit, what is committed and what is not, the exact next step and the evidence paths.
- Near the context limit, commit, update that section and stop.
