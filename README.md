# Turbo Sim

Turbo Sim speeds up calendar advances in Teamfight Manager 2. I made it because simming with a big champion roster was taking forever on my laptop.

It speeds up background matches between two AI teams in Simple mode. The AI picks randomly from the champions it can legally pick, which saves the time it normally spends figuring out the best pick. Pick, ban, and Fearless rules still apply, and matches involving your team use normal drafts.

Background AI drafts can be less strategic, so match results and standings can change. In my 0.7.3 test with 275 champions, the same advance went from **6 minutes 20 seconds to 31.6 seconds**. Times vary by save and PC.

## Download

| Teamfight Manager 2 | Turbo Sim |
| --- | --- |
| **0.8.0 on Windows x64** | [Download Turbo Sim 1.1.0](https://github.com/Bl0rryFac3/turbo_sim_tfm2/releases/download/v1.1.0/Turbo_Sim-1.1.0-TFM2-0.8.0-Windows-x64.zip) |
| 0.7.4 on Windows x64 | [Download Turbo Sim 1.0.1](https://github.com/Bl0rryFac3/turbo_sim_tfm2/releases/download/v1.0.1/turbo_sim_tfm2_v1.0.1.zip) |

Turbo Sim checks the game version and Windows executable at startup. The 0.8.0 port's source is available at [tag `v1.1.0`](https://github.com/Bl0rryFac3/turbo_sim_tfm2/tree/v1.1.0).

## Install

1. Close the game. If you have an older Turbo Sim or Faster Days install, move its folder out of `mods` first.
2. Extract the ZIP and put the `Turbo_Sim` folder inside the game's `mods` folder.
3. Open the game, enable **Turbo Sim** in the Mods menu, and restart. Set **Simulation Intensity** to **Simple**.

## Turbo settings

Turbo is on by default. To keep faster Simple simulation with normal AI drafts, close the game, set `mods/Turbo_Sim/turbo.txt` to `off`, keep `enabled.txt` set to `on`, and restart.

In Turbo Sim 1.1.0, double-click **Set Turbo.cmd** inside the installed `Turbo_Sim` folder to see the current setting and toggle Turbo. Restart the game to apply the change.
