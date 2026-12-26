---
title: "HOI4 Agentic Setup: from an empty folder to a mod your agent can work on"
short: "How one app finds the game, writes the kit into your mod, registers the tools with your coding client, and takes it all back if something goes wrong."
date: 2026-12-26
updated: 2026-12-26
kind: article
topic: Agentic Setup
order: 8
next: agentic-hoi4-modding-kit
cover: cover.jpg
coverAlt: "HOI4 Agentic Setup showing Atlantis Rising is ready, with its checks passed"
---

You want to ask a coding agent for a focus tree. Before the first useful answer it needs a mod folder the launcher can see, instructions that name your mod and your game folder, the skills of the kit, an offline wiki, a tool server that reads HOI4 script, a second one if it should draw, and an entry for each of them in the file your AI client reads.

You can do that by hand. The kit's [manual setup](https://github.com/hoopsmc/Agentic-HOI4-Modding/blob/main/docs/manual-setup.md) lists six numbered steps for Claude Code, and then one more section for every other client. HOI4 Agentic Setup is the app that does those steps, shows you what it is about to write, and can undo, update and repair it later. It works for a new mod and for one you have been building for years.

::drawing name="byhand" alt="Six manual steps on the left, four steps in the app on the right" caption="The kit's manual setup for Claude Code beside the same job in the app. Approving the tool server in your client stays yours in both."

::figure src="install.mp4" alt="The web edition downloading the kit files with a progress counter" caption="Recorded in the web edition on 25 December 2026: the kit's files arrive and are checked one by one. Waits are shortened and the cursor is drawn in."

## What you choose

The app walks through your project, the components, optional workflows, Git and a review. A setup assistant, an AI that is separate from your coding client, can fill in the mod's ID, script prefix, tags and folders from a short description. The free one needs no account, and there is a local model if nothing should leave your computer. You can change every value.

::figure src="identity.webp" alt="The suggested project ID, prefix, tags and files for a mod called Atlantis Rising" caption="The example mod from the project's site. The assistant proposes, you confirm, and the list says which files will be created." size="text"

Then you tick your coding clients and the parts you want. The kit, HOI4 Agent Tools and hoi4-imagegen are the usual set. 3D models, Super Events, ComfyUI portraits, HOI4 Live Tools and the [HOI4 Script Extender](/blog/hoi4-script-extender) are optional, and the last two are experimental. The extender is for the desktop app on Windows and works only with the open beta 1.20.3.0.bb4c (9926). Setup puts version 0.1.1 as one file into your game folder and takes it out again. Back up your saves first, because what a mod changed in a save stays there.

::figure src="parts.mp4" alt="Ticking the Super Events workflow and adding Codex as a second client" caption="Web edition, same recording session: one more workflow, one more client. The 3D workflow is greyed out here because it needs the desktop app."

## How it finds the game and the mod

It finds the game through Steam. On Windows it reads the `SteamPath` registry value and also tries the two Program Files folders, then it parses `libraryfolders.vdf`, the list of every Steam library on the machine, and takes the first one that holds `steamapps/common/Hearts of Iron IV`. macOS and Linux have their own start folders, including the Flatpak Steam. The game folder and the Workshop folder end up in `CLAUDE.md` and `AGENTS.md`, so the agent can open vanilla files as precedent.

For the mod it looks in the launcher's `mod` folder. An existing mod is imported by folder. The app reads only the `.mod` files directly beside it, compares their `path=` line with the folder you picked, and shows the match before it scans.

::drawing name="find" alt="Steam libraries lead to the game folder, the launcher folder leads to the mod, both end in the instructions" caption="Both searches end in the instruction files the agent reads first."

The scan is ordinary deterministic Rust and writes nothing. It collects facts: descriptors, Git state, which agent files already exist, hashes. The assistant only sees excerpts you approve and has no write access. It can suggest a namespace, it cannot create one.

## It plans first and writes second

The kit is pinned to one exact commit. Setup downloads only your parts and checks every file's size and SHA-256 against the kit's manifest. After that you get the list of changes. On an import, your `descriptor.mod`, `thumbnail.png`, `README.md` and all mod content are kept as they are.

::drawing name="write" alt="Fetch, review, back up, stage, write, check, lock, with an undo path" caption="The order of a desktop install. Click through it."

Writing is done as a transaction, the way a database does it: either the whole set arrives or you can get back to where you were. A journal in the app's own data folder records each file operation. If the PC sleeps in the middle, reopening the folder offers to continue or to undo.

::figure src="recovery.webp" alt="The recovery screen after an interrupted installation" caption="From the app's user guide, taken in an earlier version: this run stopped before any project file was changed, so there is nothing to restore." size="text"

The file `install.lock.json` comes last. It names every file the app owns and the hash it had when it was written. Everything about updating later depends on those hashes.

## Where the pieces end up

Most of it lives in the mod folder. A generated `.gitignore` keeps the parts that can be fetched again, such as `.tools/`, `hoi4_wiki/` and the Codex copies, out of your commits. HOI4 Agent Tools is installed for your user account, outside the mod, and so are Git, Python and Node.js when one of them was missing.

::drawing name="places" alt="What goes into the mod folder and what goes elsewhere on the computer" caption="Desktop app. Keys never go into the mod folder, so you can share the folder."

Here is a real result. The web edition was asked to prepare a small mod for Claude Code and Codex with the Super Events workflow:

:::sides caption="Web edition, 25 December 2026. What was typed, and what the downloaded ZIP held. Counts move as the kit grows."
``` What was typed
Mod name:
Harbor Republic

What the mod is about:
A small harbor republic builds a
fleet, industry and alliances from
1936, with its own focus tree,
events and leaders.

Clients: Claude Code, Codex
Workflow: Super Events
```
``` What came back: 2,557 files
harbor_republic.mod
harbor_republic/
  descriptor.mod
  thumbnail.png
  CLAUDE.md, AGENTS.md
  .mcp.json
  .claude/     1,073 files
  .agents/     1,048 files
  .codex/         24 files
  hoi4_wiki/     200 files
  .tools/        176 files
  .hoi4-mod-setup/install.lock.json
  events/, gfx/, interface/,
  localisation/, common/
```
:::

The big numbers are the skills, which hold many reference files, and the second copy Codex reads from `.agents/skills/`.

## One tool, many client files

An MCP server is a program your AI client starts and calls tools on. Each client wants to hear about it in its own file and its own shape. The kit's manifest names a project file for twelve clients, and Setup writes into these four shapes:

- `mcpServers` in JSON: Claude Code (`.mcp.json`), Cursor, Qoder, Gemini CLI, Antigravity, Kiro, Qwen Code
- `servers` with `type: stdio`: GitHub Copilot in VS Code
- `mcp` with a command array: OpenCode, Kilo Code
- `[mcp_servers]` tables in TOML: Codex (`.codex/config.toml`), Grok Build

This is the Claude Code file from that Harbor Republic ZIP:

```json .mcp.json
{
  "mcpServers": {
    "hoi4_agent_tools": {
      "args": [],
      "command": "hoi4-agent-tools.cmd",
      "env": { "HOI4_AGENT_TOOLS_PROFILES": "all" },
      "type": "stdio"
    },
    "hoi4_imagegen": {
      "args": ["--project-root", "."],
      "command": "hoi4-imagegen-mcp",
      "cwd": "."
    }
  }
}
```

The web edition cannot install programs, so it writes the bare command and tells you how to get it. The desktop app downloads hoi4-imagegen into `.tools/image_generation/` and points the entry at that copy. If your file already lists other servers, they stay. Setup only touches its own entries.

::figure src="clients.webp" alt="The coding clients step with Claude Code and Codex ticked" caption="One main client, any number of others. Picture from the app's user guide, taken in an earlier version." size="text"

Cline, Devin Desktop, Augment and Continue keep MCP servers in their own settings, so you add the entry yourself. Aider has no MCP support and gets instructions only.

## Update and repair

Open the app again and choose your existing project. For every file it compares three things: the hash in the lock, the file on your disk, and the file in the new kit.

- **You did not touch it, the kit changed it:** replaced.
- **You edited it, the kit did not:** kept, without a question.
- **Both changed it:** you choose. Keep yours, use the new one, merge line by line, keep both or skip.
- **It is missing:** Repair puts it back.

::figure src="maintain.webp" alt="The update and repair screen with Update everything, Repair installation and Add or remove parts" caption="Desktop app, picture from an earlier version. Update moves to the newest kit, Repair stays on the installed commit."

For the recording below, three skill files (events, focus trees, localisation) were deleted from an installed mod before pressing Repair.

::figure src="repair.mp4" alt="Repair finds the three missing files and lists them as restored" caption="Web edition, 25 December 2026: 3 files restored, 1,446 left as they are, 0 conflicts. Waits are shortened."

Remove components works the same way in reverse. Unchanged setup files are deleted, edited ones are kept, and your mod content stays.

## What it cannot do

- It cannot sign you in to your coding client. Most clients need a paid plan or API credit with their vendor.
- The builds are not signed with a paid certificate, so Windows and macOS warn on the first start.
- Once an install has finished there is no Undo button. Commit your mod before you update. If it has no Git repository yet, Setup can create one.
- A game installed outside Steam's libraries is not found. The instructions then name the default Steam folder, and you correct the path yourself.
- On Intel Macs, HOI4 Agent Tools and the 3D workflow are not available. Linux has no HOI4 Live Tools.
- It prepares the agent. It does not make the mod, and it does not test whether your client behaves well.

> [!LIMIT]
> The web edition has no Git setup, no 3D workflow, no Live Tools, no Script Extender and no undo, because it only hands you a ZIP. Unpack it over a copy of your mod. It cannot look for your game either and writes the default Steam folder.

> [!NOTE]
> The desktop app's start button launches Claude Code, Codex or Gemini CLI so that the agent runs commands on your computer without asking each time. The review before the install says so. Switch it off under **Agent settings**, the gear beside the button, if you want to be asked, above all for a mod that holds anything you cannot lose.

## How to start

1. Have your coding client installed and signed in, for example Claude Code or Codex.
2. Download the app from the [latest release](https://github.com/hoopsmc/HOI4-Mod-Setup/releases/latest) (1.0.4 at the time of writing) for Windows, macOS or Linux. Or use the [web edition](https://hoi4factory.app/setup/).
3. Choose **Create new mod** or **Import existing mod** and follow the steps. Nothing is written before **Start installation**.
4. Choose **Open in** with your client's name, approve the project's tools, and ask: `Use hoi4_mod_index on this mod.`

If that returns an index of your mod, the chain works. The details are in the [docs](https://docs.hoi4factory.app/hoi4-agentic-setup/).

## What it hands over

What you have now is a mod folder whose instructions, skills and tool entries agree with each other. The part that teaches the agent how HOI4 modding works is the kit: [Agentic HOI4 Modding](/blog/agentic-hoi4-modding-kit).
