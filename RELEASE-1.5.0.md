# Turbo Sim 1.5.0 — Calendar Guide and Adaptive Weekly FPS

For **Teamfight Manager 2 0.8.0 · Windows x64**.

[**Download Turbo_Sim-1.5.0-TFM2-0.8.0-Windows-x64.zip**](https://github.com/Bl0rryFac3/turbo_sim_tfm2/releases/download/v1.5.0/Turbo_Sim-1.5.0-TFM2-0.8.0-Windows-x64.zip)

## What's new since 1.3.0

- **Live + guide** shows the first Home item before and after an advance. On a fresh install, press **F7** once for Profile B, then **F9** once for Live + guide. You can also click the rows on the title screen.
- **Date reminders** let you compare your target with the actual return time. Close the game and replace `home` in `mods/Turbo_Sim/target.txt` with a date such as `2026-02-06 16:30`. Restore `home` to clear it.
- **Adaptive + weekly** is an optional F10 setting that can reduce rendering work during weekly advances. Leave regular Adaptive selected if you prefer. In 12 paired prototype comparisons, rendering CPU use fell in 10 pairs and only five advances finished faster.
- **Live results** check the last unfinished match first and verify the final schedule before showing a count.

**Use the game's Stop button manually.** The reminder does not stop the calendar or answer prompts. On the centered panel, check the month and year when the reminder turns amber. The weekly strip compares your target on return. Time can continue to advance after you click Stop.

## Install or upgrade

1. Close the game, back up your saves and note your settings. Move old Turbo Sim or Faster Days folders out of `mods`.
2. Extract the Windows ZIP linked above. Copy the whole `Turbo_Sim` folder into `mods`, enable the mod and restart. GitHub's source archives require a build.
3. Check your replay and draft preferences before advancing. **Fast** can omit Simple replays. For normal coverage, select **Keep game replays** and restart first.

Smart and Full Turbo can change eligible background AI drafts in Simple. Normal and Detailed keep their usual AI decisions and match detail. The settings keys only work on the title screen.

**한국어** · 처음 설치한 경우 타이틀 화면에서 F7과 F9를 한 번씩 눌러 ‘실시간 + 안내’를 켜세요. 알림은 자동으로 진행을 멈추지 않습니다. 직접 멈추기 버튼을 눌러 주세요. [한국어 설치 안내](https://github.com/Bl0rryFac3/turbo_sim_tfm2/blob/v1.5.0/mod/Turbo_Sim/INSTALL-KO.txt)

[In-game screenshots](https://github.com/Bl0rryFac3/turbo_sim_tfm2/blob/v1.5.0/README.md#new-in-150) · [Test results](https://github.com/Bl0rryFac3/turbo_sim_tfm2/blob/v1.5.0/source/verification/in-game-1.5.0.md) · [Weekly pacing measurements](https://github.com/Bl0rryFac3/turbo_sim_tfm2/blob/v1.5.0/source/verification/weekly-pacing.md)

Single-player checks used the Windows executable under Wine with MLBB Heroes. They covered all four careers in Simple, Manager in Normal and GM in Detailed. Native Windows and multiplayer are unverified.

ZIP SHA-256 `554d2d03b7cd1d04bd406affd21c584782aed2daeb1ad8ebf143575203830044`
