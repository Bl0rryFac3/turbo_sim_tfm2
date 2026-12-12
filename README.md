# Turbo Sim

Turbo Sim speeds up calendar advances in Teamfight Manager 2. I made it because simming with a big champion roster was taking forever on my laptop.

In **Simple, Normal (Moderate), and Detailed**, Turbo Sim speeds up a common operation during matches. When the game needs a unit by its position in a list, it can now go straight to that unit. If the game needs to filter or replace units, it uses its usual lookup. Normal and Detailed keep their full simulation and standard AI drafts.

In **Simple**, Faster Days also speeds up eligible background matches and keeps normal AI drafts. The optional Full Turbo setting picks randomly from the champions the AI can legally pick. Pick, ban, and Fearless rules still apply. Matches involving your team and fully simulated Reporter fixtures keep normal AI drafts.

With Full Turbo, background AI drafts can be less strategic, so match results, standings, and match lengths can change. Faster Days can be quicker on some saves. In my 0.7.3 test with 275 champions, the same advance went from **6 minutes 20 seconds to 31.6 seconds**. Times vary by game version, save, and PC.

## Install

1. Close the game. If you have an older Turbo Sim or Faster Days install, move its folder out of `mods` first.
2. Extract the ZIP and put the `Turbo_Sim` folder inside the game's `mods` folder.
3. Open the game, enable **Turbo Sim** in the Mods menu, and restart. Choose **Simple** for Faster Days and optional Turbo drafting. The indexed lookup works at every intensity.

Turbo Sim **1.1.2** targets Teamfight Manager 2 **0.8.0 on Windows x64**.

## Turbo settings

The ZIP defaults to Faster Days with normal AI drafts. To try random legal picks for eligible background drafts, close the game, set `mods/Turbo_Sim/turbo.txt` to `on`, keep `enabled.txt` set to `on`, and restart.

On Windows you can also double-click **Set Turbo.cmd** inside the installed `Turbo_Sim` folder. It shows the current `turbo.txt` setting and lets you choose random legal picks or normal AI drafts for background matches. Restart the game to apply the change. Set `enabled.txt` to `off` to disable all Turbo Sim changes.
