# Turbo Sim 1.3.0

For Teamfight Manager 2 **0.8.0 on Windows x64**.

## What's new since 1.2.0

- Click any of the five rows on the title screen. The keyboard shortcuts work there too. During a career, the game keeps its normal function keys.
- Choose **Fast** for quicker Simple advances or **Keep game replays** for the game's usual replay coverage. Restart to apply a change. Keep uses the game's normal background AI and remembers your draft preference for the next Fast session.
- Switch between two display profiles. A starts with the dashboard and frame limit off. B starts with Live and Adaptive. Click **Display profile** once to try B.
- See elapsed time, match waits and accelerated draft choices in Live. At the end, the summary can also show the in-game clock and the number of scheduled matches that finished. Unconfirmed results stay hidden.
- Choose Default, fixed 8 FPS or Adaptive during the wait for other matches. Adaptive can lower refresh to 12 or 5 FPS to leave more CPU time for matches. The weekly calendar remains uncapped.
- Read the title controls and dashboard in English or Korean. Both setup guides are in the ZIP.

## Before upgrading

Back up your saves. With the game closed, move the previous Turbo Sim or Faster Days folder outside `mods`. Extract the new `Turbo_Sim` folder into `mods`, enable it in the game and restart. Use the Windows x64 ZIP with the DLL. GitHub's automatic source archives require a build.

A fresh install uses Fast replay coverage and Faster Days with normal AI picks. Some Simple matches can finish without a replay. Switch to Keep **before** advancing if you need normal coverage. A later change cannot recreate an omitted replay.

Smart and Full Turbo randomize legal picks and bans in eligible Simple AI drafts. This can change outcomes. Normal and Detailed preserve their own drafting and simulation detail. The dashboard reports when the game returns control. Use the game's own Stop button to interrupt an advance.

If you switch from Simple during a career, save and restart the game. Reload that save before advancing. The first advance after switching in a running game can still include Simple draft choices.

Tested in single-player on the Windows executable under Wine. Native Windows timing and multiplayer remain unverified.
