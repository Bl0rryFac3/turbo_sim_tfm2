# Turbo Sim 1.6.0

[**Download for Teamfight Manager 2 0.8.0 · Windows x64**](https://github.com/Bl0rryFac3/turbo_sim_tfm2/releases/download/v1.6.0/Turbo_Sim-1.6.0-TFM2-0.8.0-Windows-x64.zip) · [한국어 설치 안내](mod/Turbo_Sim/INSTALL-KO.txt)

Turbo Sim helps you get through the calendar faster in Simple mode. The live dashboard shows how much of each advance you spend waiting for other matches.

Version 1.6.0 adds three themes and an option to keep the timer visible after an advance. It also reduces the work involved in checking draft lineups, scoring picks, looking up unit status and finding nearby units.

## Install or update

1. Close the game and back up your saves. Move older Turbo Sim and Faster Days folders out of `mods`.
2. Extract the ZIP. Copy **Turbo_Sim** into the game's **mods** folder. Check for `mods/Turbo_Sim/Turbo_Sim.dll`.
3. Updating from 1.5.0? [Copy your settings](mod/Turbo_Sim/INSTALL.txt) before launching, or start fresh with **Fast (fewer replays)** and **Faster Days**.
4. Enable Turbo Sim in **Mods** and restart the game. Check your replay setting before loading a career. Try a copy of your save first.

## Title screen settings

Click **Settings** in the bottom left, then **Appearance**. Choose **Match Clock**, **Wingbeat** (default) or **Night Relay** and click **Apply**. Switching themes keeps your other settings.

![Match Clock with Turbo Sim settings open on the title screen](docs/screenshots/v1.6.0/match-clock.png)

*Match Clock on the title screen.*

Click a setting or use its shortcut. These keys control Turbo Sim only on the title screen.

| Key | Setting | What it changes |
| --- | --- | --- |
| F6 | Replays | Replay coverage in Simple. Restart to apply. |
| F7 | Display presets | Switch between two saved combinations of F9 and F10. |
| F8 | AI draft | How background teams pick and ban in Simple. |
| F9 | While simulating | Off, Timer, Live dashboard or Dashboard with reminders. |
| F10 | FPS while waiting | How often the screen refreshes during a wait. |

## Replays and drafts

If you use **Watch** or **Highlights**, choose **Keep replays** and restart. The game handles replays and AI drafts as usual. F8 saves your preference for the next time you use Fast.

With **Fast**, some AI matches in Simple can have a score without a replay, even in your region. You can't recover an omitted replay by changing settings. This applies to all three draft modes.

- **Faster Days** leaves every pick and ban to the usual AI.
- **Smart Turbo** chooses at random from legal options while both teams have one to three picks each. The AI handles the rest.
- **Full Turbo** makes random legal choices throughout eligible drafts.

Bans and Fearless rules still apply. Random choices can change results and standings. Your own matches in Manager, GM and Head Coach careers keep their usual drafts, as do fully simulated Reporter matches.

**Normal (Moderate) and Detailed** keep the game's AI and simulation detail. The calculation improvements work at all three intensities, including with Keep replays. If you switch away from Simple during a career, save and restart before advancing so the old draft setting doesn't carry over.

## During an advance

On a fresh install, press **F7** once for **Live dashboard** with **Automatic** FPS. Press it again to go back to **Off** and **Game default**. F9 and F10 update just the selected preset.

![Wingbeat showing elapsed time and match wait below the calendar](docs/screenshots/v1.6.0/wingbeat.png)

*Wingbeat shows the timer and match wait below the progress bar.*

**Elapsed** measures how long the calendar panel has been open. **Match wait** counts time spent waiting for other matches to finish. The summary stays for five seconds after the panel closes.

**Automatic** lowers FPS during busy match waits. **Auto for match and weekly waits** also checks the load when the weekly progress bar stalls for 1.5 seconds. Choose **Game default** if Stop feels slow to respond, or **Fixed 8 FPS** for a steady cap during match waits.

### Keep the last sim time on screen

Turn on **Show last advance** in Settings. In Night Relay, select **Last advance** on the left and choose **On**. It works even with F9 set to Off.

![Night Relay showing the last sim time in the Reporter sidebar](docs/screenshots/v1.6.0/night-relay.png)

*Night Relay keeps the last time below Records in the Reporter sidebar.*

Look for **Last sim time** in the sidebar or header. The next advance replaces it. If you press Stop, the timer includes the wait until the panel closes. Leaving the career clears the time.

### Calendar reminders

Choose **Dashboard with reminders** and start from Home with **When You Proceed** visible. Turbo Sim shows the first item and checks again if you return to Home.

To track a date across careers, close the game and replace `home` in `mods/Turbo_Sim/target.txt` with a time such as `2026-02-06 16:30`. Restore `home` to clear it.

The live reminder covers the starting day and the next six days. If it turns amber, check the month and year and **press Stop yourself**. The calendar can keep moving while the game finishes pending work. On the weekly display, the date check happens when you return.

## Troubleshooting

- **Missing settings banner?** Close Load, Mods or Options. Check the DLL path, set `enabled.txt` to `on` and restart. A game update may require a new version of the mod.
- **Settings won't save?** Check that the game can write to the Turbo_Sim folder.
- **Long waits in Reporter?** The game may have several full matches to finish. The schedule, active champion pool and match lengths all affect the wait.

Turbo Sim uses Korean when the game is set to Korean and English otherwise.

The Windows build was tested in single-player under Wine. Native Windows display scaling and multiplayer are unverified.

[Build and verification instructions](docs/BUILD.md)
