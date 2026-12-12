# Turbo Sim

Turbo Sim speeds up calendar advances in Teamfight Manager 2. I made it because simming with a big champion roster was taking forever on my laptop.

Version **1.2.0** targets **Teamfight Manager 2 0.8.0 on Windows x64**.

## Install or update

1. Close the game. Move any older Turbo Sim or Faster Days folder out of `mods`.
2. Extract the ZIP and put the `Turbo_Sim` folder inside the game's `mods` folder.
3. Open the game, enable **Turbo Sim** in the Mods menu, and restart.

## Choose a draft setting

On the title screen, click **Turbo Sim** over the map or press **F8** to cycle through the settings. The selection applies when you load a career and is saved for next time. The default is **Faster Days**.

All three settings speed up eligible background matches in **Simple** simulation. They differ in how the AI drafts for those matches.

| Setting | Background AI decisions | `turbo.txt` |
| --- | --- | --- |
| Faster Days | The game makes every draft decision. | `off` |
| Smart Turbo | The game handles the opening. While both teams have one to three picks each, the game chooses randomly from the legal pool. Normal drafting resumes as soon as either side has four picks. | `smart` |
| Full Turbo | The game chooses randomly from the legal pool throughout eligible drafts. | `on` |

In the tested five-player draft, Smart Turbo kept the opening bans, each team's first pick and the final three selections under normal AI control. The exact sequence depends on the draft format.

Your team's matches and fully simulated Reporter fixtures keep normal AI drafts. The game's pick, ban and Fearless restrictions apply to the legal pool. Random decisions can change match lengths, results and standings. The fastest setting depends on your save.

You can also close the game and run **Set Turbo.cmd** inside the installed folder, or edit `turbo.txt` directly. Set `enabled.txt` to `off` before starting the game to disable the entire mod, including the title-screen control.

## Normal and Detailed

These modes keep their simulation detail and normal AI drafting. They benefit from the same two optimizations as Simple. The first reads units directly by position when the game can use a plain list. The second speeds up an integer square root used during matches, checking the result with integer arithmetic. Calendar times also depend on the number of matches and how long they last.
