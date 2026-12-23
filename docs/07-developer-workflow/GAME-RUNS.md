# Game and window runs

Read this before you start Hearts of Iron IV, plan a check in the game, or open any window on the maintainer's machines. Live game testing uses HOI4 Live Tools in every project (D-290). The full record is the topic page [game launches](../decisions/topics/game-launches.md).

## Windows game

- It starts only after the maintainer says in chat that the PC is free, or after the Mac Live Tools coordinator relays his "PC is yours" (D-411, D-165, D-169). No other session's word counts. "PC is mine" from anyone stops the game.
- For the live stream (D-415), agents may start it to test a mod, take screenshots and collect industry graph data, after the same word that the PC is free (D-416). They play no campaign.
- There are no night runs, and nobody asks him about nights.
- One runner session starts it, one instance at a time, through HOI4 Live Tools and the launch checks of the machine's Live Tools setup. The coordinator names the runner. Without one, the first session that needs a check takes the role and logs it in `.work/overnight-summary.md`. Every other agent sends its checks to that runner.
- A launch takes `scripts/heavy-slot.sh take --exclusive` (see [heavy jobs](HEAVY-JOBS.md)).
- When the run ends, the game is closed and the files are restored.
- ZIN is loaded on Windows only for its Live Tools test (D-151).
- The HOI4 Performance Accelerator may be run for game tests (D-379).

## Isolated WSL Linux copy

- It may run at any time, one instance at a time under the shared WSL lock, with no console, save or memory edits.
- Left alone, the Linux game opens WSL's Steam client through `xdg-open steam://`. The owning project chooses whether a run uses that client, so read its launcher first. ZIN runs it in Offline Mode so its DLCs load (`tools/acceptance/zin-live.sh`). The 3D and Live Tools checks run without it, with a scratch HOME, a dummy `xdg-open` and the Steam variables unset (`.work/ingame-wsl/harness/live3d.sh`).
- Start the virtual display with `setsid Xvfb ...`. Without `setsid` it gets a SIGHUP when the `wsl.exe` shell exits and takes the game down with it.

## Mac

The game may start at any time, one instance at a time, by the session the Mac Live Tools coordinator names. It is closed first whenever something on the Mac needs the maintainer's own action (D-228).

ZIN may be tested on the Mac for the Live Tools trailer and appear in it (D-419).

## Every run

- Back up and restore the user-folder files a launch rewrites. Never touch saves or real mod source.
- On Windows and Linux a run is hands-off (D-385, with the stream exception of D-416 on Windows): the AI plays, and the agent observes, reads the finished campaign, opens only the windows right behind the menu and runs cheap console commands. Live play by an agent is for the Mac. Native Windows and Linux support of Live Tools is developed and proven only after a successful stream on the Mac.
- Never start the game only to check or capture a 3D model (D-384). Check it offline, and see it in the game when a run made for another purpose loads it.
- Read the CLAUDE.md or AGENTS.md of each mod before a run loads it. ZIN forbids launching or capturing the game with ZIN loaded.
- A check that no run covers goes to the maintainer, with the exact list of what to look at.

## Other windows on the Windows PC

- HOI4 Agentic Setup never starts there (D-220). That covers the app, its installer, `scripts/run_offline_acceptance.mjs`, the `offline_lifecycle` tests and every test that opens a window. Run them in a Linux container, in WSL under `setsid Xvfb` with a scratch HOME, or on the pull request's CI runners. Unit tests that open no window may run. When you cannot tell, the test does not run on Windows. A check that truly needs Windows is recorded as not run, with its steps.
- A program with a window started in WSL opens on his desktop through WSLg. Run it only on a virtual display (`setsid Xvfb :N`, `DISPLAY=:N`, `WAYLAND_DISPLAY` unset), one instance at a time inside a slot, and look at a screenshot of that display before the first real run.
- Real sign-in commands (`gemini`, `grok login --oauth`, `gh auth login`, any OAuth or device login) never run on his machines, WSL included. The link opens in his browser and completes on his open session. A sign-in probe runs only on a CI runner or in a container with no route to his browser (`BROWSER=false`, no `wslview`, no `xdg-open`), and reads the printed link without opening it.

## Game files for the WSL copy

The maintainer types `download_depot 394360 <depot>` in Steam's Console tab (394361 shared data, 394362 Windows, 394363 Linux, 394364 macOS). The Steam client ignores `steam://open/console`, so it is started with `steam.exe -console`, after `steam.exe -shutdown` if it runs. The files land in `steamapps\content\app_394360\depot_<id>`. Check each manifest against `https://api.steamcmd.net/v1/info/394360`.

SteamCMD cannot fetch HOI4 Workshop items anonymously. The maintainer subscribes, we copy and measure, and he unsubscribes.
