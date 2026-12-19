# Setup decisions

HOI4 Mod Setup: its builds, install steps and image step. New decisions for this project are added under Decisions. Older entries live in the history records linked from each row.

## In force

| ID | Since | In short | Full entry |
|---|---|---|---|
| R-2 | 2026-11-06 | Setup builds are not paid-signed. A short screenshot guide shows the Windows Run anyway and macOS Open anyway steps, linked from the README and download page. | [expansion record](../08-expansion-research/00-decision-record.md) |
| W5-3 | 2026-11-02 | Setup offers only hoi4-imagegen for images, defaulting to the ChatGPT login. A generic OpenAI-compatible backend covers other services. Projects on an unsupported service keep working. None, I make art myself stays. | [expansion record](../08-expansion-research/00-decision-record.md) |
| W5-7 | 2026-11-05 | In Setup the image step is one checkbox. Ticking it installs hoi4-imagegen and its MCP entry, and the browser sign-in then opens by itself. | [expansion record](../08-expansion-research/00-decision-record.md) |
| W5-2 (Setup part) | 2026-11-01 | Old gptimage paths are removed from Setup once hoi4-imagegen replaces them. | [expansion record](../08-expansion-research/00-decision-record.md) |
| P4 (see factory) | 2026-10-31 | Setup shares the import preservation report with Factory. See factory. | [expansion record](../08-expansion-research/00-decision-record.md) |
| D-23, D-18 (see operations) | 2026-11-06 | Setup pull requests merge once required checks are green, without asking. See operations. | [expansion record](../08-expansion-research/00-decision-record.md) |
| D-36 | 2026-11-08 | Until about 2026-11-22 tools for other modders come first. A modder installs through Setup and has a working agent with every tool within minutes, proven by fresh-install tests on Windows and Linux. | [operations](operations.md#decisions) |
| D-40 | 2026-11-08 | Feature releases at most about weekly, fixes any time. A promotion first releases the latest version and cleans the public text. | [operations](operations.md#decisions) |
| D-43 | 2026-11-08 | The next promotion is the whole modder workflow: Setup, the kit and every tool it installs. | [operations](operations.md#decisions) |
| D-73 | 2026-11-15 | The Setup session tags and publishes 0.9.5 by itself once the kit pin is in and the fresh-install test passes on Windows and Linux. Kit #127 merges after that. | [below](#d-73) |
| D-97 | 2026-11-21 | Setup's audit check may pass only advisories on a short reviewed list in its repository, as Agent Tools does (D-80). The list starts with the dev-only picomatch advisory that has no fix. | [below](#d-97) |
| D-180 | 2026-11-28 | HOI4 Mod Setup 1.0.0 is released only after an end-to-end test of every feature and every step in the app, with nothing broken. | [below](#d-180) |
| D-284 | 2026-12-06 | Setup's component list carries no "Not recommended" label. A component that is not preselected is simply left unticked. | [below](#d-284) |
| D-321 | 2026-12-10 | The installer app is called HOI4 Agentic Setup, replacing D-227. Only user-facing text changed, and the repository, release file names and ids keep `HOI4-Mod-Setup`. | [below](#d-321) |
| D-338 | 2026-12-10 | HOI4 Agentic Setup 1.0.0 is released only when the tools it installs have a clean release of their own. hoi4-imagegen 1.0.0 comes first and Setup 1.0.0 pins it. HOI4 Agent Tools on the Rust server is required as well, with no exception (D-341). | [operations](operations.md#d-338) |
| D-398 | 2026-12-19 | Setup 1.0.0 is released only as a polished, professional application: icons and branding, a professional home screen with a tutorial video section, consistent design on every screen, clear states, and a completion screen with the community links. A follow-up release after the tutorial adds the video and his findings. | [below](#d-398) |

## Decisions

New entries go here in full, oldest first.

| ID | Date | Question | Decision |
|---|---|---|---|
| <a id="d-73"></a>D-73 | 2026-11-15 | Who tags and publishes Setup 0.9.5? | The Setup session, without asking the maintainer again, once the kit has pinned the week's tool releases and the fresh-install test passes on Windows and on Linux. Kit pull request 127 merges after 0.9.5 is published. Maintainer decision |
| <a id="d-97"></a>D-97 | 2026-11-21 | Setup pull request 204 fails on the picomatch advisory GHSA-fc5q-39xc-vjpf, which has no fixed version. Does Setup wait for upstream? | No. Setup gets the same reviewed exception list as Agent Tools under D-80. Each entry names the advisory, the package, the reason and a review date, and stops counting once a fixed version is published. The audit of what users install stays strict with no exceptions. The list starts with this one advisory, which is reached only through development tools. Maintainer decision |
| <a id="d-180"></a>D-180 | 2026-11-28 | What must happen before HOI4 Mod Setup 1.0.0? | A full end-to-end test of the real app: every feature and every step a user can take, each option and its combinations that matter (new mod and adopting an existing one, each client, each component, Git modes, images, 3D, Live Tools, review, install, Recovery and Undo, updates and uninstall), on Windows and Linux, and on macOS through the maintainer. Each step is checked by its result, not only that it ran, and every fault found is fixed and retested before 1.0.0. Nothing is skipped to make the release. Maintainer decision |
| <a id="d-284"></a>D-284 | 2026-12-06 | Every capture of the component list in HOI4 Mod Setup shows the row of the 3D models workflow as "Not recommended", while the 3D trailer tells people to pick that row. Should the row read differently? | Yes. The "Not recommended" labels are too direct and are not needed, so Setup removes that wording from its component list. A component that is not preselected stays unticked and carries no warning label. This is about the component list in Setup. What the 3D documentation says of the cost of the Tripo API route (D-193) is unchanged. The trailer shows the real window and nothing drawn, and takes a new capture once the label is gone. |
| <a id="d-321"></a>D-321 | 2026-12-10 | The app was renamed in the 1.0 work, but no decision entry held the new name. What is the app called? | The installer app is called HOI4 Agentic Setup. This replaces [D-227](operations.md#d-227), which kept the name HOI4 Mod Setup. Only user-facing text changed. The repository, the release file names and the ids keep `HOI4-Mod-Setup`. The rename shipped on 7 December and Setup 1.0.0 carries the new name. This entry was recorded on 10 December to close a gap, because no decision entry held it. Maintainer decision. |
| <a id="d-398"></a>D-398 | 2026-12-19 | What must HOI4 Agentic Setup be before it is called 1.0.0? | A complete, professional product, because the version number has to reflect real maturity and release readiness. The whole application is polished: proper icons, branding and a professional home screen. Layout, spacing, typography, colours and navigation are consistent. Installation, configuration, progress and error states are clear. A completion screen shows the Discord server, the YouTube channel, Ko-fi and the other relevant links. The home screen has a dedicated tutorial video section, with a suitable placeholder until the tutorial is published. Agents review and improve every screen by visual inspection and fix obvious inconsistencies without the maintainer pointing them out, and nothing looks experimental, unfinished or improvised. 1.0.0 is a polished, reliable and publicly presentable application that can be promoted with confidence. The maintainer will find further improvements while he films the Zero-to-Hero tutorial: those are fixed, the published tutorial video is added to the home screen, and a new release is tagged afterwards. This quality bar comes before the release hour of D-389 for Setup. Maintainer decision of 19 December. |

## Replaced or expired

| ID | Status | By or until |
|---|---|---|
| D-28 (Setup parts) | Expired | Deadline 2026-11-07 passed |
| D-27 (Setup release pause) | Expired | Night of 2026-11-06 to 2026-11-07 |
