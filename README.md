# Turbo Sim 1.5.0

[**Download for TFM2 0.8.0 · Windows x64**](https://github.com/Bl0rryFac3/turbo_sim_tfm2/releases/download/v1.5.0/Turbo_Sim-1.5.0-TFM2-0.8.0-Windows-x64.zip) · [Release notes](RELEASE-1.5.0.md) · [English setup](mod/Turbo_Sim/INSTALL.txt) · [한국어 설치 안내](mod/Turbo_Sim/INSTALL-KO.txt)

Turbo Sim speeds up eligible calendar advances in Simple and reduces repeated unit lookups and math during matches at all three intensities. It works with the game's roster or a custom roster such as MLBB Heroes.

## New in 1.5.0

**Live + guide** shows the first item under *When You Proceed* at the start of an advance and checks it again when you return. For example, Home might show a 16:30 match before the advance and unread news afterward. The game still controls when you return.

On a fresh install, click **Display profile** once for Profile B, then **Calendar display** once for Live + guide. You can also press **F7**, then **F9** on the title screen.

- **Track a date.** Close the game and replace `home` in `mods/Turbo_Sim/target.txt` with a time such as `2026-02-06 16:30`. This applies to all careers using the guide. Restore `home` to clear the date.
- **Use Stop manually.** On the centered panel, the guide can turn amber when the day number, weekday and time qualify within the first seven calendar days. Verify the month and year on screen. The game can keep advancing after a click. The weekly strip checks the date only on return.
- **Read the result.** The summary shows whether control returned before, at or after the reminder once the game clock settles. The guide never starts an advance, answers prompts or stops the game automatically.
- **Try Adaptive + weekly.** Click Match wait or press **F10** to select it. This optional setting reduces screen refreshes when the weekly progress bar stalls under load. In [24 prototype runs](source/verification/weekly-pacing.md), it reduced software rendering work in 10 of 12 pairs. Only five advances finished faster. Regular Adaptive remains the Profile B default.
- **Fewer repeated checks.** Live checks the last unfinished fixture first and still verifies the final schedule before reporting how many matches finished.

| Title settings | Reminder during an advance |
| --- | --- |
| [![Profile B with Live + guide and Adaptive + weekly](docs/screenshots/v1.5.0/01-guide-settings.png)](docs/screenshots/v1.5.0/01-guide-settings.png) | [![A 16:30 reminder while the game shows 16:20, with Stop available](docs/screenshots/v1.5.0/02-date-reminder.png)](docs/screenshots/v1.5.0/02-date-reminder.png) |
| **Return summary** | **한국어 알림** |
| [![The game returned at 16:30 with 18 matches finished](docs/screenshots/v1.5.0/03-return-summary.png)](docs/screenshots/v1.5.0/03-return-summary.png) | [![목표 시각이 지나면 월을 확인하고 직접 멈추라는 알림이 표시됩니다](docs/screenshots/v1.5.0/04-korean-reminder.png)](docs/screenshots/v1.5.0/04-korean-reminder.png) |

**한국어** · 처음 설치한 경우 타이틀 화면에서 F7과 F9를 한 번씩 눌러 ‘실시간 + 안내’를 선택하세요. 알림이 표시되어도 자동으로 멈추지 않습니다. 게임에서 직접 멈추기를 눌러 주세요.

<details>
<summary>Earlier dashboard and replay examples from 1.3.0</summary>

Select an image to see it at full size. On a fresh install, click **Display profile** once on the title screen to try Profile B with Live and Adaptive.

| 1 · Clickable title controls | 2 · Live dashboard and Adaptive FPS |
| --- | --- |
| [![Turbo Sim title controls with Profile B, Smart Turbo, Live dashboard and Adaptive selected](docs/screenshots/v1.3.0/01-title-controls.png)](docs/screenshots/v1.3.0/01-title-controls.png) | [![The Live dashboard shows four matches pending, Adaptive at 5 FPS and 91 fast picks and bans](docs/screenshots/v1.3.0/02-live-dashboard.png)](docs/screenshots/v1.3.0/02-live-dashboard.png) |
| **3 · End-of-advance summary** | **4 · Keep game replays** |
| [![The summary at the bottom of the Coach screen shows 18 matches finished in 34.4 seconds](docs/screenshots/v1.3.0/03-advance-summary.png)](docs/screenshots/v1.3.0/03-advance-summary.png) | [![Keep game replays is active and the draft preference is saved for Fast mode](docs/screenshots/v1.3.0/04-keep-replays.png)](docs/screenshots/v1.3.0/04-keep-replays.png) |

The dashboard and summary show the same Coach advance. At 70% progress, four matches were still running. When the game returned control, the summary showed 18 completed matches across all teams.

[한국어 설정 화면](docs/screenshots/v1.3.0/05-korean-controls.png)

</details>

## Install or update

1. Close the game and back up your saves. Note your current mode. Move older Turbo Sim and Faster Days folders outside `mods`.
2. Extract the ZIP and copy the **Turbo_Sim** folder into the game's **mods** folder. The DLL should be at `mods/Turbo_Sim/Turbo_Sim.dll`.
3. Enable **Turbo Sim** in the Mods menu and restart.
4. Click the **Simple AI draft** row on the title screen or press **F8** before loading a career. Your choice persists across restarts. An upgrade starts with Faster Days if you use the new settings files.
5. Older saves may show a mod-version warning. Check the list of changes and load a copy first. Keep any other mods required by that save installed.

## Display profiles and title controls

Click any of the five rows in the title panel to cycle its setting. The key labels are optional shortcuts. Close Load, Options or Mods first. During a career or match, Turbo Sim ignores these keys and uses your saved choices.

Click **Display profile** once on a fresh install to try the dashboard and Adaptive together. Click it again to switch back. Your draft choice stays the same. The panel uses Korean when the game language is Korean and English otherwise.

| Key | Setting | Choices |
| --- | --- | --- |
| F6 | Simple replays | Fast (default) or Keep game replays. Restart to apply. |
| F7 | Display profile | A starts with the display and limit off. B starts with Live and Adaptive. |
| F8 | Simple AI draft | Faster Days, Smart Turbo, Full Turbo |
| F9 | Calendar display | Off, Timer, Live dashboard, Live + guide |
| F10 | Match wait | Default FPS, fixed 8 FPS, Adaptive, Adaptive + weekly |

F9 and F10 change the selected profile. Profile A uses `stats.txt` and `wait_fps.txt`, B uses `stats_b.txt` and `wait_fps_b.txt`. The files accept `off/on/live/guide` and `off/8/auto/weekly` respectively. Keep `profile.txt` at A or B. Restore individual files from the ZIP to reset them. Missing or malformed settings fall back to A, display off or default FPS. The three older draft, timer and refresh files remain compatible. Close the game before copying them over.

**Calendar time in the Live summary.** Press F7 on a fresh install to use profile B, or select Live with F9. When an advance ends, the five-second summary can show the in-game date and time alongside elapsed time. The date appears after two matching readings later than the starting clock. Missing, invalid, unchanged or backward readings leave the existing timing summary in place. The date describes the game clock at the end of the interval, including a manual Stop. It cannot predict or schedule a stop. There is no automatic advance, news handling or change to AI decisions.

**Matches finished** appears in the Live summary when two schedule readings agree on the fixtures. It counts scheduled matches that finished during the observed interval, across all teams. A series counts once, even if it took several sets. Practice and solo queue are excluded. The check covers the starting day and six more calendar days. A changed schedule, pending results from earlier fixtures, unavailable data, an over-budget scan or a longer interval hides the count. Timer and Off skip these reads.

**Live dashboard** measures elapsed panel time, time awaiting other matches, the portion under a refresh limit, and fast draft choices observed during the interval. FPS cap time measures how long the limiter was active. It cannot tell you how much time you saved. The game owns its progress bar. The pending count appears when readable. The last three completed or stopped live intervals are held in memory for the current session. No save data or remote service is used. The result stays visible for five seconds.

**Adaptive + weekly** adds one case to Adaptive. It watches the width of the weekly progress bar while it is partially filled. After 1.5 seconds without a change it starts checking load. Movement, missing readings, an empty or full bar or a sampling gap over 750 ms releases the limit. A stationary bar alone cannot tell us what the simulation is doing. “Bar pause” measures the time observed after the threshold. Choose regular Adaptive to keep the weekly strip uncapped.

**Adaptive** samples the game's CPU use and frame intervals during a centered match wait. It observes at least 800 ms before targeting 12 or 5 FPS under pressure. When the game uses at least 75% of the reported CPU capacity and two cores of CPU time for two consecutive samples, Adaptive targets 5 FPS. Already late frames receive no extra delay. Two low-load windows release a CPU-based cap. A separate slow-frame fallback periodically rechecks uncapped frames. Game CPU expresses process CPU time as the equivalent number of busy logical cores, including rendering. Missing CPU data or leaving the wait releases it immediately. Fixed 8 skips the load check. Neither option changes the normal weekly panel, global frame limit, simulation intensity or the AI strategy. Stop remains available. At 5 FPS the screen refreshes about every 200 ms. Visible response can take longer, and the game may still need to finish work. Choose Default FPS to prioritize smoothness.

## Choose how background teams draft in Simple

| Mode | What the AI does in eligible matches | turbo.txt |
| --- | --- | --- |
| Faster Days (default) | Uses the game's normal AI for every decision. | `off` |
| Smart Turbo | Uses normal AI for the opening and finish. In between, chooses at random from the game's legal pool. | `smart` |
| Full Turbo | Chooses at random from the game's legal pool throughout the draft. | `on` |

The title-screen control cycles from Faster Days to Smart Turbo to Full Turbo and back. To change modes outside the game, close it and run **Set Turbo.cmd** in the installed folder, or edit `turbo.txt`.

Smart Turbo uses random choices only while **both teams have one to three picks each**. In the five-player draft tested, this kept opening bans, each side's first pick and the final three selections under normal AI control. The exact sequence depends on draft format.

In Fast mode, all three choices include Faster Days. Your own team and fully simulated Reporter fixtures keep the game's ordinary drafts. The game supplies legal choices, including bans and Fearless exclusions. Random decisions can change the number of sets, match lengths, results and standings. Choose Faster Days to preserve normal AI decisions. No mode wins every timing comparison.

**Simple replay coverage.** Fast mode includes Faster Days in all F8 choices. A background match can have a score without a watchable replay. Click the top row of the title panel or press F6 once. Wait for the restart message, then restart the game to switch to Keep game replays. It skips the calendar and draft shortcuts, preserves the game's usual replay coverage and AI, and leaves calculation optimizations, timing and refresh controls available. F8 changes the preference saved for Fast mode. F6 applies to both profiles. Press F6 again before restarting to cancel the change.

When the game is closed, set `replays.txt` to `fast` or `keep`. A missing file preserves the older behavior. A malformed value uses Keep. Switching modes cannot restore omitted replays. To run the interval again, use an earlier save and expect possible changes to the results.

## Normal and Detailed

The game also labels Normal as Moderate. These intensities keep the normal AI drafts, simulation steps, and player stops. Changing the title-screen draft mode only affects Simple.

**Switching from Simple during a career?** Change intensity, save, restart the game and reload that save before advancing. Tests that switched after loading and advanced immediately still recorded some fast draft choices.

At every intensity Turbo Sim reads plain unit lists directly where safe, checks unit IDs using the game's index, and computes an exact integer square root. Filtered lists, replacement entries, and special units retain the game's handling. Timings depend on the number and length of matches. A faster individual operation does not imply a fixed calendar speedup.

## Large champion pools

The number of active champions is different from the number installed. With a large active pool, evaluating legal choices can take considerably longer. In Simple, try Smart Turbo or Full Turbo on a copy of a save. Compare the same calendar interval more than once. Some fixtures retain the normal AI even with Full Turbo.

The 1.2.1 optimizations reduce bookkeeping in Faster Days and shorten the exact integer square-root calculation at all intensities. It preserves the caller's floating-point state. It does not change worker counts, saved frame limits, AI scoring or the conditions for player input.

## Troubleshooting

- **Missing selector** — Check the install path, enable the mod, set `enabled.txt` to `on`, and restart. Close open title-screen dialogs. This build checks the game version and executable hash before applying any optimization.
- **Invalid draft setting** — The game uses Faster Days. Press F8 once on the title screen to restore the file, then select a mode. If saving fails, check folder permissions.
- **Disable everything** — Close the game and set `enabled.txt` to `off`, or move the mod folder out of `mods`. Restart. The disk executable stays unchanged. Turning off the mod leaves completed matches in your save.

## Testing and compatibility

This version targets **Teamfight Manager 2 0.8.0 for Windows x64**. Game tests used the Windows executable under Wine in single-player with MLBB Heroes. Hardware, active champions, career role, match schedules and draft outcomes all affect elapsed time. The timings do not predict native Windows performance. Multiplayer is unverified.

See the [1.5.0 test results](source/verification/in-game-1.5.0.md), [weekly pacing study](source/verification/weekly-pacing.md) and [calendar test procedure](source/verification/calendar.md). To run the standalone tests, use a Rust host compiler from the repository root.

```sh
rustc --edition=2021 --test source/verification/client_tests.rs -o turbo-client-tests
./turbo-client-tests
```

## Build and verify

Use the stable SDK shipped with the supported 0.8.0 game and a Windows x64 Rust toolchain. From PowerShell run `./Build-TurboSim.ps1 -GameDirectory "C:\path\to\Teamfight Manager 2"`. The script verifies the executable, copies the SDK when needed, then builds the DLL in `mod/Turbo_Sim`. The prebuilt ZIP needs no development tools.

To check a finished ZIP, use Python 3.11 or later on Linux with pefile, Unicorn and GNU binutils. Run the following from the repository root with your local file paths.

```sh
python3 source/verification/check_package.py /path/to/TeamfightManager2.exe /path/to/Turbo_Sim.zip
```

This checks package layout, version, default settings, the Windows x64 DLL, calendar routing, draft behavior and simulation routines. It leaves the game closed. Use separate save copies for in-game checks.
