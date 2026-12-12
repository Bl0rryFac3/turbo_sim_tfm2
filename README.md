# Turbo Sim 1.2.0

For **Teamfight Manager 2 0.8.0 · Windows x64**. Turbo Sim speeds up eligible calendar advances in Simple and reduces repeated unit lookups and math during matches at all three intensities. It works with the game's roster or a custom roster such as MLBB Heroes.

[English setup](mod/Turbo_Sim/INSTALL.txt) · [한국어 설치 안내](mod/Turbo_Sim/INSTALL-KO.txt)

## Install or update

1. Close the game and back up your saves. Note your current mode. Move older Turbo Sim and Faster Days folders outside `mods`.
2. Extract the ZIP and copy the **Turbo_Sim** folder into the game's **mods** folder. The DLL should be at `mods/Turbo_Sim/Turbo_Sim.dll`.
3. Enable **Turbo Sim** in the Mods menu and restart.
4. Click the **Turbo Sim** panel on the title screen or press **F8** before loading a career. Your choice persists across restarts. An upgrade starts with Faster Days if you use the new settings files.
5. Older saves may show a mod-version warning. Check the list of changes and load a copy first. Keep any other mods required by that save installed.

## Choose how background teams draft in Simple

| Mode | What the AI does in eligible matches | turbo.txt |
| --- | --- | --- |
| Faster Days (default) | Uses the game's normal AI for every decision. | `off` |
| Smart Turbo | Uses normal AI for the opening and finish. In between, chooses at random from the game's legal pool. | `smart` |
| Full Turbo | Chooses at random from the game's legal pool throughout the draft. | `on` |

The title-screen control cycles from Faster Days to Smart Turbo to Full Turbo and back. To change modes outside the game, close it and run **Set Turbo.cmd** in the installed folder, or edit `turbo.txt`.

Smart Turbo uses random choices only while **both teams have one to three picks each**. In the five-player draft tested, this kept opening bans, each side's first pick and the final three selections under normal AI control. The exact sequence depends on draft format.

All three modes include Faster Days. Your own team and fully simulated Reporter fixtures keep the game's ordinary drafts. The game supplies legal choices, including bans and Fearless exclusions. Random decisions can change the number of sets, match lengths, results and standings. Choose Faster Days to preserve normal AI decisions. No mode wins every timing comparison.

## Normal and Detailed

The game also labels Normal as Moderate. These intensities keep the normal AI drafts, simulation steps, and player stops. Changing the title-screen draft mode only affects Simple.

At every intensity Turbo Sim reads plain unit lists directly where safe, checks unit IDs using the game's index, and computes an exact integer square root. Filtered lists, replacement entries, and special units retain the game's handling. Timings depend on the number and length of matches. A faster individual operation does not imply a fixed calendar speedup.

## Troubleshooting

- **Missing selector** — Check the install path, enable the mod, set `enabled.txt` to `on`, and restart. Close open title-screen dialogs. This build checks the game version and executable hash before applying any optimization.
- **Invalid draft setting** — The game uses Faster Days. Press F8 once on the title screen to restore the file, then select a mode. If saving fails, check folder permissions.
- **Disable everything** — Close the game and set `enabled.txt` to `off`, or move the mod folder out of `mods`. Restart. The disk executable stays unchanged. Turning off the mod leaves completed matches in your save.

## Build and verify

Use the stable SDK shipped with the supported 0.8.0 game and a Windows x64 Rust toolchain. From PowerShell run `./Build-TurboSim.ps1 -GameDirectory "C:\path\to\Teamfight Manager 2"`. The script verifies the executable, copies the SDK when needed, then builds the DLL in `mod/Turbo_Sim`. The prebuilt ZIP needs no development tools.

To check a finished ZIP, use Python 3.11 or later on Linux with pefile, Unicorn and GNU binutils. Run the following from the repository root with your local file paths.

```sh
python3 source/verification/check_package.py /path/to/TeamfightManager2.exe /path/to/Turbo_Sim.zip
```

This checks package layout, version, default settings, the Windows x64 DLL, calendar routing, draft behavior and simulation routines. It leaves the game closed. Use separate save copies for in-game checks.
