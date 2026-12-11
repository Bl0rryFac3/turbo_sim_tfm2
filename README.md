# Turbo Sim

Turbo Sim speeds up calendar advances in Teamfight Manager 2. I made it because simming with a big champion roster was taking forever on my laptop.

Faster Days speeds up eligible background matches in Simple mode and keeps normal AI drafts. The optional Turbo setting picks randomly from the champions the AI can legally pick. Pick, ban, and Fearless rules still apply, and matches involving your team use normal drafts.

Reporter fixtures that use the full match simulation also keep normal AI drafts.

Background AI drafts can be less strategic, so match results and standings can change. In my 0.7.3 test with 275 champions, the same advance went from **6 minutes 20 seconds to 31.6 seconds**. Times vary by save and PC.

## Install

1. Close the game. If you have an older Turbo Sim or Faster Days install, move its folder out of `mods` first.
2. Extract the ZIP and put the `Turbo_Sim` folder inside the game's `mods` folder.
3. Open the game, enable **Turbo Sim** in the Mods menu, and restart. Set **Simulation Intensity** to **Simple**.

Turbo Sim **1.1.1** targets Teamfight Manager 2 **0.8.0 on Windows x64**.

## Turbo settings

The ZIP defaults to Faster Days with normal AI drafts. To try random legal picks for eligible background drafts, close the game, set `mods/Turbo_Sim/turbo.txt` to `on`, keep `enabled.txt` set to `on`, and restart.

On Windows you can also double-click **Set Turbo.cmd** inside the installed `Turbo_Sim` folder. It shows the current `turbo.txt` setting and lets you choose random legal picks or normal AI drafts for background matches. Restart the game to apply the change. The separate `enabled.txt` setting still controls faster Simple simulation.
