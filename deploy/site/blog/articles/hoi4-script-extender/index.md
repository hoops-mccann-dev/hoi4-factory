---
title: "HOI4 Script Extender: battles your script can hear, ground your mod can burn"
short: "Script is told when a state changes hands and hears nothing about a single province. No script can burn the ground. A DLL beside hoi4.exe adds both and more for your mod."
date: 2026-12-26
updated: 2026-12-26
kind: article
topic: Script Extender
next: hoi4-live-tools
cover: cover.jpg
coverAlt: "A red glow over Brandenburg and a blue glow over Saxony on the game map"
---

Italy attacks into Tigray. Provinces change hands one by one, and your mod hears nothing about it. Script is told when a whole state changes hands, and a single province passes in silence. And if your story says the retreating army burned the fields, you can write that into an event text, but the map stays as green as before. No script can burn the ground.

::pair left="lazio-plain.webp" leftAlt="Central Italy on the game map, green hills around Ancona" leftLabel="The game's ground" right="lazio-ash-frost.webp" rightAlt="The same place covered in brown and black ash in the north and white frost in the south" rightLabel="With two flags" caption="Abruzzo burned, Lazio under frost. From a test run of version 0.1.0 before its release."

I wrote the HOI4 Script Extender for this kind of gap. It is one DLL beside `hoi4.exe`, under the MIT license, on [GitHub](https://github.com/hoopsmc/hoi4-script-extender). Your mod stays ordinary script. The extender adds names that this script understands: on_actions it fires, flags it watches and triggers it answers. Version 0.1.1 is an early release for Windows and exactly one game build.

## What a mod gets

These have been seen working in the game:

- A province changes hands: `hse_on_province_captured`
- A land battle starts, is won, is lost: `hse_on_battle_started`, `_won`, `_lost`
- A ship is sunk, a naval battle ends: `hse_on_ship_sunk`, `hse_on_naval_battle_won`
- A focus, decision or trade: `hse_on_focus_started`, `hse_on_decision_taken`, `hse_on_trade_made`
- The states a war goal names: `hse_read_war_goals`
- Ash, frost or darkness over a state: `hse_ground_burned`, `_frost`, `_dark`
- A red or blue glow around a state: `hse_ground_glow_red`, `_blue`
- Changes to a window without replacing its file: `hse/insertions/`

Closing or opening a state or a border and changing terrain, with flags such as `hse_closed`, is confirmed by the game's log.

::figure src="loop-closed.mp4" alt="Red states along the front in Ethiopia turn blue when the front closes" caption="Red states are fighting. Then the script closes the states along the front with hse_closed and paints them blue. From a test run of 0.1.0."

There is more that has only been tested without the game: a focus or technology finished, a building finished or destroyed, a locked game speed, a pause, your own text instead of the date, an order to retreat or win all battles, strength and organisation changes in battle, parachute targets, hidden messages, production lines down to zero factories, and an experimental way between two far provinces. The [ability list](https://github.com/hoopsmc/hoi4-script-extender/blob/main/docs/ABILITIES.md) marks each entry. Treat the untested group as untested.

Division events now cover deployment from training, scripted creation, combat losses, surrender, disbanding and scripted removal. Each event gives the owning country as ROOT. Transfers, ships, intelligence decoys and loading a save stay silent. Removing a template and all its units at once falls outside these events. They too have only been tested without the game.

::pair left="sicily-plain.webp" leftAlt="Sicily in its normal green colours" leftLabel="Before" right="sicily-dark.webp" rightAlt="Sicily covered in black" rightLabel="hse_ground_dark" caption="Darkness over Sicily. From a test run of 0.1.0."

::figure src="loop-london.mp4" alt="Darkness spreads from London to Wales on the game map" caption="Darkness starts in London and moves west, one state after the other, with hse_ground_dark. From a test run of 0.1.0."

## How it gets into the game

`winmm.dll` is a Windows library for multimedia, and the game asks for it at startup. Windows looks in the game's own folder first, so a file of that name beside `hoi4.exe` gets loaded. Mine hands every real multimedia call on to the system's `winmm.dll`, so sound and timers work as before.

The library acts only inside a program called `hoi4.exe`. It takes the SHA-256 of that file and compares it with the builds it knows. Today that is one: **1.20.3.0.bb4c (9926)**, the Steam open beta. If your game still shows 1.20.3.0.ffbb (02c5), use 0.1.0.

::drawing name="start" alt="Start of the game: the DLL checks the build, then the places in the code, then each module. A wrong build leaves the game untouched" caption="The right build and the wrong one. Every check comes before the change it protects."

For a known build the source holds a table of addresses. Each address in the game's code has a fingerprint of the 16 bytes that must stand there. If another program has already changed one of the core places, nothing is switched on. Each ability is a module with places of its own. It places all of its hooks or none, and when one fails, the log names it and the others work on. The game's files and your mod's files are never written to.

So after a game update the extender stays off. The game starts and runs as usual until there is a release for the new build.

## How a battle reaches your on_action

The hooks do very little. When the game adds a land battle to a province, the hook writes down the countries on both sides and the state. Script runs later, when the game has finished the hour.

::drawing name="battle" alt="From the game's new battle to your on_action: note it, wait for the hour to end, look the name up, build the scopes, run your block" caption="One battle, from the game's code to your script. Click through the steps."

ROOT is the country, FROM the first country of the other side and FROM.FROM the state. Every country of a side gets its own call. To tell the script which focus, technology or building it was, the extender fires a second on_action with the name at the end, such as `hse_on_technology_finished_radio`.

::figure src="loop-war.mp4" alt="States in Ethiopia glow red as battles start, and one turns to ash when its battle is won" caption="A demo mod on the battle on_actions: a state glows red when a battle starts in it and turns to ash when the battle is won. From a test run of 0.1.0."

## From a mod file to the log

The demo mod `hse_moments_demo` in the repository listens for battles and writes a line. A test run loaded it as Ethiopia and let Italy come. Here are a part of the mod and the lines the game wrote into `game.log`, with the timestamps cut off.

:::sides caption="Real script from demo-mod and real log lines from a test run of 0.1.0."
```hoi4 common/on_actions, demo mod
on_actions = {
  hse_on_battle_started = {
    effect = {
      log = "HSE moments: [ROOT.GetName]
        fights [FROM.GetName]
        in [FROM.FROM.GetName]"
    }
  }
}
```
```hoi4 game.log
HSE moments: Italy fights
  Ethiopia in Tigray
HSE moments: Ethiopia fights
  Italy in Tigray

...

HSE moments: Italy won
  against Ethiopia
HSE moments: Ethiopia lost
  against Italy
```
:::

The script in the mod has the `log` text on one line. I wrapped it here to fit, and the same for the answers. The last two lines come from the `_won` and `_lost` blocks of the same file.

## How a flag turns into ash

Ground colours start as a state flag, which the game saves like any other flag. After each hour the extender reads the flags of all states and works out a colour and a strength for every province in them.

The game already has a list like that: it draws the diagonal stripes on occupied land from one colour and one strength per province. The extender writes into this list right before the game paints it. It also adds a few lines to the ground shader while the game reads the shader file. Those lines see a strength in a reserved range and draw ground instead of stripes: ash with spots, snow that lets the land show through, or black with a slow mist. If the lines do not fit the shader, for example in a mod that rewrote it, you get the stripes.

::drawing name="ash" alt="A state flag is read each hour, becomes a colour and strength per province in the game's stripe list, and the shader draws ash" caption="value = 60 asks for 60 percent. Between 20 and 90, in steps of ten, you choose how strong the ground looks."

::figure src="ash-near.webp" alt="Close view of burned ground with brown and black patches meeting white frost" caption="The same ash and frost, closer. Rivers, cities and borders stay on top."

::figure src="loop-frost.mp4" alt="Frost comes down Italy from the Alps to the south" caption="Winter on a flag: hse_ground_frost, set on one state after the other, cleared again with clr_state_flag."

::figure src="loop-burned.mp4" alt="Burned ground spreads across Spain from the south" caption="Fire crosses Spain with hse_ground_burned. The ash follows hills, rivers and roads."

The glows go the same way. To get the picture below, copy `hse_present.txt` and `hse_feature_ground.txt` from `demo-mod/hse_world_demo/common/scripted_triggers/` into the same folder of your mod, put this into an event option and let one game hour pass.

```hoi4 From the README
if = {
  limit = { hse_feature_ground = yes }
  64 = {
    set_state_flag = hse_ground_glow_red
  }
  65 = {
    set_state_flag = hse_ground_glow_blue
  }
}
```

::pair left="berlin-plain.webp" leftAlt="Brandenburg and Saxony without any effect" leftLabel="New game" right="berlin-glow.webp" rightAlt="Brandenburg glows red and Saxony blue" rightLabel="Two flags" caption="Brandenburg red, Saxony blue, set by these two flags in a test run of 0.1.0. The glow pulses once in four seconds. `clr_state_flag` takes it away."

::figure src="loop-two.mp4" alt="A red glow around one city and a blue glow around another light up on the map" caption="The same two glows coming up in a game. From a test run of 0.1.0."

## How a mod asks whether it is there

A mod has to work for players without the extender. An unknown on_action is harmless, the game just never runs it. An unknown trigger is different, so your mod brings the trigger itself, as a tiny file in `common/scripted_triggers/` that says no.

```hoi4 hse_feature_battles.txt
hse_feature_battles = {
  hidden_trigger = { always = no }
}
```

When the game opens that file and the battles module is running, the extender hands the game a temporary copy that says yes. Your file on disk stays as it was. The answer is new at every start and never goes into a save. Ask for the feature you use, because `hse_present` stays yes even when one module is off. Use `else` for players who get no.

::figure src="glow-far.webp" alt="The red and blue glows seen from far above central Europe" caption="The same glows from high up. They stay readable among the country colours. From a test run of 0.1.0."

::figure src="loop-ultimatum.mp4" alt="Blue light on one bank of the Rhine and red light on the other" caption="A border before it breaks: the script sets glows on both sides of the Rhine before the ultimatum arrives."

## Two mods can change one window

If two mods want a new button in the same window, each ships its own copy of the `.gui` file, the game takes one of them and the other button is gone. With insertions a mod ships only its change, a text file in `hse/insertions/`.

::drawing name="windows" alt="Without the extender two mods replace one file and one change is lost. With insertions both changes end up in one window" caption="Without and with insertions."

```hoi4 Mod A, glow.txt
file interface/alerts.gui
of global_alerticon_window
of red_alert_glow
move 4 3
```

The extender collects these files from all active mods and applies them while the game reads the original. You name elements, so the change survives when another mod rearranges the window. When two mods move the same element or set the same property, the first one wins and the log names the piece that lost. `find` and `replace` work for other text files too.

## What it cannot do

> [!LIMIT]
> Windows x64 and the 1.20.3.0.bb4c (9926) open beta, nothing else. With 1.20.3.0.ffbb (02c5), use 0.1.0. Multiplayer: every player needs the same version of the extender and the same mods. This is new and not tested yet. In 0.1.1 the effects pause in shared games.

- A feature trigger can answer yes in a shared game while the hourly work behind it pauses.
- Script gets the state of a province, not the province's number.
- Battles and captures count only while time runs. A decision, the console or a peace conference that moves a province fires nothing.
- Ground colours are only looks. Terrain, supply and combat stay the same.
- Flags take effect after a game hour. Saves keep them, and effects already carried out stay when you remove the extender.
- Do not ship the mod as a ZIP. The triggers answer no and insertions do not load, but the on_actions still fire, so your fallback runs on top.
- Another tool that already uses `winmm.dll` in the game folder cannot share it.
- Closing a border is logged, but whether units route around it still needs a check in the game.

## Start

1. Close the game and back up your saves.
2. Tick **HOI4 Script Extender** in [HOI4 Agentic Setup](/blog/hoi4-agentic-setup), the desktop app on Windows. Or, from the [latest release](https://github.com/hoopsmc/hoi4-script-extender/releases/latest), run `HOI4-Script-Extender-Setup.exe`, or copy only `winmm.dll` from the ZIP next to `hoi4.exe`. The files are unsigned, checksums come with the release, updates are manual.
3. Start the game and open `hse.log` in the folder `hoi4-script-extender` under `%LOCALAPPDATA%`. It says **ON** with the game version or **OFF** with the reason.
4. To try it, copy a folder from `demo-mod/` and its `.mod` file into the `mod` folder under `Documents`, `Paradox Interactive`, `Hearts of Iron IV`, and enable it in your playset.

To remove it, take the part out in Setup under **Update and repair**, **Add or remove parts**, uninstall **HOI4 Script Extender** from Installed apps, or delete the DLL you copied, whichever way you installed it.

## Let an agent write the script

Everything a mod says to the extender is ordinary script, so a coding agent can write it. The [Agentic HOI4 Modding kit](/blog/agentic-hoi4-modding-kit) has a skill for the extender in its repository, newer than the package of 19 December. It tells the agent to decide with you whether the mod requires the extender, to write a fallback for every use and to say which abilities nobody has seen in a game yet.

[HOI4 Agent Tools](/blog/hoi4-agent-tools) 4.25.0 knows the `hse_` names. Its script check reports an unknown one with the nearest right name, a use without its stub trigger and a flag that changes the game without a fallback. Then load the mod, let an hour pass and read `hse.log`. [HOI4 Live Tools](/blog/hoi4-live-tools) lets the agent do that in the running game.
