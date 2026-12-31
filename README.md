# Turbo Sim

**Teamfight Manager 2 v0.8.1 · Windows x64**

[Download Turbo Sim 1.7.0](https://github.com/Bl0rryFac3/turbo_sim_tfm2/releases/download/v1.7.0/Turbo_Sim-1.7.0.zip) · [Installation](mod/Turbo_Sim/INSTALL.txt) · [한국어 설치 안내](mod/Turbo_Sim/INSTALL-KO.txt)

Turbo Sim speeds up calendar advances in Simple mode. You can leave the draft to the AI, speed up background picks and bans, or just use the dashboard to see how much of an advance you spend waiting for matches.

Still playing **v0.8.0**? Use [Turbo Sim 1.6.0](https://github.com/Bl0rryFac3/turbo_sim_tfm2/releases/tag/v1.6.0).

## Install or update

1. Close the game and back up your saves. Move any previous Turbo Sim or Faster Days folder out of `mods`.
2. Extract **Turbo_Sim-1.7.0.zip**. Copy the **Turbo_Sim** folder into the game's **mods** folder. Check that you have `mods/Turbo_Sim/Turbo_Sim.dll`.
3. To keep your 1.6.0 preferences, copy the [settings files listed in the guide](mod/Turbo_Sim/INSTALL.txt) from your old folder. Keep the new DLL and manifest.
4. Enable **Turbo Sim** in **Mods** and restart the game. Try a copy of your save first.

**Use Watch or Highlights?** Choose **Keep replays** with **F6** and restart before advancing. A fresh install uses **Fast**, which can leave some AI matches without a replay.

## Choose a theme

Open **Settings → Appearance** at the bottom left of the title screen. Select a theme and a motion level, then choose **Apply**. **Cancel** brings back your previous settings.

On a fresh install, **press F7 once** on the title screen to see the live dashboard during an advance.

### Match Clock

The calendar turns into a small clock while the day advances.

![Match Clock dial and elapsed time during a weekly advance](docs/screenshots/v1.7.0/match.gif)

### Wingbeat

The stopwatch opens its wings and the hand starts moving. This is the default theme.

![Wingbeat stopwatch on the live dashboard](docs/screenshots/v1.7.0/wing.gif)

### Night Relay

The rabbit blinks and flicks its ears on the title screen. When you advance, it runs past the city lights.

![Night Relay rabbit running through the skyline](docs/screenshots/v1.7.0/night.gif)

**Full** animates the artwork and transitions. **Reduced** keeps the artwork still with brief fades. **Off** makes changes instant. The same choice applies to all themes. Your timer and simulation settings work the same way in each.

<details>
<summary>See the Appearance menu in game</summary>

![Choosing Full motion and Night Relay on the title screen](docs/screenshots/v1.7.0/appearance.png)

</details>

## Title screen controls

Click a setting or use its shortcut. These keys only control Turbo Sim on the title screen. The menu uses Korean when the game is set to Korean and English otherwise.

| Key | Setting | What it changes |
| --- | --- | --- |
| F6 | Replays | Fast or Keep replays. Restart to apply. |
| F7 | Display presets | Switch between two saved pairs of F9 and F10 settings. |
| F8 | AI draft | Faster Days, Smart Turbo or Full Turbo. |
| F9 | While simulating | Off, Timer, Live dashboard or Dashboard with reminders. |
| F10 | FPS while waiting | Game default, Fixed 8 FPS, Automatic or Auto for match and weekly waits. |

Preset 1 starts with the display off and the game's usual frame rate. Preset 2 starts with the live dashboard and Automatic. Changing F9 or F10 updates the selected preset.

## Replays and drafts

**Keep replays** leaves replay coverage and drafting to the game. F8 remembers your choice for the next time you use Fast. Switching to Keep cannot bring back an omitted replay.

**Fast** can skip saving a replay for an AI match in Simple, even in your region. This applies to all three draft modes. F8 controls how eligible background teams pick and ban.

- **Faster Days** keeps the usual AI for every pick and ban. This is the default.
- **Smart Turbo** makes random legal choices while both teams have one to three picks each. The AI handles the rest.
- **Full Turbo** makes random legal choices throughout the draft.

Bans and Fearless rules still apply. Random draft choices can change results and standings. Your team's matches in Manager, GM and Head Coach keep their usual drafts, as do fully simulated Reporter matches.

**Normal (Moderate) and Detailed** keep the game's simulation detail and draft AI. If you switch away from Simple during a career, save and restart before advancing to clear the previous draft setting.

## During an advance

**Elapsed** counts the time the calendar panel is open. **Match wait** shows how much of that time went to waiting for other matches. A short summary normally appears when you return. If the sidebar is full, look for the time in the header.

Turn on **Show last advance** to keep **Last sim time** on screen, even with the dashboard off. In Night Relay, open **Last advance** on the left. The next advance replaces the time. Leaving the career clears it.

![Last sim time in the header after an advance](docs/screenshots/v1.7.0/last-time.png)

### Calendar reminders

Choose **Dashboard with reminders** and start from Home with **When You Proceed** visible. Turbo Sim shows the first item and checks it again when you return to Home.

For a specific date, close the game and replace `home` in `mods/Turbo_Sim/target.txt` with an in-game date and time such as `2026-02-06 16:30`. This applies across careers. Restore `home` to clear it.

**Press Stop yourself.** On the centered calendar, the live alert covers the starting day and the next six days. Check the month and year when it turns amber. The weekly strip checks on return. Pending matches can carry you past the target.

### FPS while waiting

**Automatic** reduces rendering during busy match waits. **Auto for match and weekly waits** also checks CPU load when a partially filled weekly bar stalls for 1.5 seconds. **Fixed 8 FPS** applies to match waits only. If Stop feels slow, try **Game default**.

## Troubleshooting and removal

- **No banner?** Close any open title screen menus. Check the DLL path, set `enabled.txt` to `on` and restart. A different game build may need a mod update.
- **No dashboard?** Check F9 on the current preset. Changing the theme alone leaves the display setting unchanged.
- **Settings won't save?** Check that the game can write to the Turbo_Sim folder.
- **Still waiting on a match?** The schedule, champion pool, match lengths and your hardware all affect the wait.
- **Removing Turbo Sim?** Close the game, move the Turbo_Sim folder out of `mods` and restart. Completed matches keep their results.

The Windows build was tested in single-player under Wine. Native Windows display scaling and multiplayer are unverified.

Thanks to **ToMoyo** for suggesting the persistent last sim time and **Flover** for playtesting feedback.

[Build and verification instructions](docs/BUILD.md) · [Release notes](RELEASE-1.7.0.md)
