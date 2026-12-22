---
name: validate-stage
description: "Use automatically before every stage handoff, before answering that any fix or feature is done (its definition of done), or on request, to review one HOI4 Factory stage against its acceptance rows, changed artifacts and actual evidence. Distinguish pass, fail, unavailable and not applicable. Do not claim game behavior from source checks or authorize the next stage."
---

# Validate one stage

## Trigger and inputs

Use this workflow for an explicitly requested review of one stage's completion. Inputs are the stage packet, scope record, acceptance rows, exact base/current revision, changed paths and collected evidence. Review may proceed without implementation authority, but it must not expand into a new feature or stage.

Read [shared rules](../../../AGENTS.md), [test strategy](../../../docs/05-verification/TEST-STRATEGY.md), [acceptance matrix](../../../docs/05-verification/REQUIREMENTS-ACCEPTANCE-MATRIX.md), [evidence contracts](../../../docs/02-architecture/contracts-and-interfaces.md), and [handoff template](../../../docs/06-agent-handoffs/STAGE-HANDOFF-TEMPLATE.md).

## Definition of done

Read this before you answer that any fix or feature is done, in any lane and any repository. A thing is done only when all five hold, each with its record:

1. The fix is at its root, in the shared tool or kit where the fault lives, not only in the mod or lane where it showed up (D-135).
2. Its caller is wired: the command, hook, skill or page that a user or agent runs reaches the fix.
3. A regression test fails without the fix and passes with it. A check against a norm (the base game, a reference) passes on that original first, or it tests our idea instead of the norm.
4. The repository's gate or CI check list passed on the final tree, read by its summary line as well as its exit code.
5. The knowledge row is updated: the findings or register line set to implemented (D-222), the kit's lesson or finding set to used, or an issue filed in the shared tool with the reason it waits (D-90).

Answer one question in the report: which public tool, skill or check got this? A lesson from one project reaches the others only that way. The coordinator samples one finished item per lane at each check-in (D-355). A missing item is named as not done, with the reason. The stage review below adds the acceptance rows and evidence of an authorized stage.

## Visual work

Images, 3D models, animations and interfaces are done only after someone has looked at them. Videos also follow the [video standard](../../../docs/07-developer-workflow/VIDEO-STANDARD.md).

1. Render every output at the size the player or viewer sees and in close-up. Compare it with the accepted references and with a shipped example of the same kind at the same size, and list every way it is worse. A renderer's limit counts as a fault: render truthfully or show a real capture.
2. Fix what you see, then give only the images and the quality bar to a fresh reviewer and ask for every defect. The agent that made a thing never grades it, and passed numeric checks are not a verdict.
3. A claim that visual work is ready carries its renders, old beside new. Whoever relays it opens them first. No known fault reaches the maintainer, with or without a caption that explains it (D-144).
4. When a result fails, list the alternatives before the next attempt, the features of the generator or tool itself first. After a second fix of the same kind, try the alternatives side by side on one subject with criteria written first, and let a fresh reviewer rank them (D-262).

## Procedure

1. Reconfirm the stage scope, selected release surface and actual acceptance criteria. Check that claimed dependency evidence belongs to the current input revision or a documented compatible baseline.
2. Inspect the diff and resulting artifacts. Map each relevant requirement to an output, registration or consumer where applicable, observed behavior and evidence. Counts, filenames or a generated success message alone are insufficient.
3. Distinguish static parsing, semantic validation, preview rendering, tool execution, game observation, user approval and licensing review. Record exactly which kind exists. Never translate one kind into another.
4. Run the required meaningful checks available in the environment. Include normal behavior, critical failures and recovery cases from the stage packet. A step reported as optional, skipped or not run is not a pass, and in CI a check that cannot run a required step exits non-zero. Record command, version, input snapshot, exit result, artifacts, coverage and limitations as C-05 evidence.
5. Check provenance, permissions and rollback. If a tool timed out after an effect may have occurred, inspect its receipt and reconcile before retry. Verify changed files preserve unrelated user edits and approved semantics.
6. For guidance/config changes, run the skill drift checker, real JSON/TOML parsing, relevant trigger fixtures and documented key checks. Clearly separate static fixture validation from an actual client/model trial.
7. Assign each acceptance row pass, fail, unavailable or not applicable with a reason and evidence reference. A required unavailable check prevents a full completion claim unless the stage explicitly permits a narrower result and the authorized owner accepts that scope.
8. Review whether further testing resolves a concrete remaining risk. Stop optional repetition when the required gate and material risks are adequately covered. Finish checks.json and the stage disposition.

## Outputs and evidence

Produce `evidence/SNN/checks.json` with stage ID, revision, per-check status, exact command, tool versions, evidence kind, artifact references and limitations. Update handoff.md with passed and unresolved criteria, the actual confidence boundary and a precise next action. Use hashes where input identity matters. Do not include secrets or hidden provider reasoning.

## Stop and error paths

If an acceptance criterion is ambiguous, report the ambiguity and the smallest decision needed. Do not silently weaken it. If the game, credentials or optional server is unavailable, perform useful source checks and label the unavailable layer. A successful preview is not in-game verification. A successful schema parse is not an installed-client load test.

If evidence is stale, corrupted or missing, mark the affected result unresolved and recreate only the needed check. Do not regenerate user assets just to produce a green report. Validation does not authorize publishing, merging or beginning the next stage.
