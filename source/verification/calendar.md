# Checking the calendar and draft controls

Use a working copy of each save. Keep backups outside the game directory. Record the executable version, mod version, enabled mods, installed champions, active champions, role, simulation intensity and calendar interval.

Run the standalone tests from the repository root with a host Rust compiler. These tests exercise the governor, profiles, clock, session history and language detection without loading the game or its SDK.

```sh
rustc --edition=2021 --test source/verification/client_tests.rs -o /tmp/turbo-calendar-tests
/tmp/turbo-calendar-tests
```

## Title screen

Test every row at its center, on its key badge and by its value. Each action should change only the file for that setting. Restore the value with the corresponding shortcut. Replay coverage is shared between profiles. In Keep, the draft row changes the stored preference for Fast. Check the inactive profile files after switching. Reopen the game for persistence. Confirm that a click in the header or in the gap between rows does nothing. No title-row click should carry across an open dialog or load.

1. Start with the packaged defaults. Expect Faster Days and a disabled timer. Click the Simple AI draft row for Smart Turbo. Press F9 and check that only the timer changes. Press F8 for Full Turbo.
2. Open Load, Mods and Options separately. No shortcut should change the settings in any of these dialogs.
3. Restart. Expect Full Turbo with timing enabled. Press F8 for Faster Days, then F9 twice to cycle through Live and back to Off. Check the English and Korean layouts.
4. With the game closed, try an invalid value in each settings file. Expect Faster Days, a draft setting warning and timing off. F8 should repair the draft setting. F9 should enable timing independently.
5. Try the external chooser with the game closed. Check each selection and cancel. The timer setting must stay unchanged.

## F6 replay coverage

1. With no modal open press F6. Repeat using the top row of the title panel. Two distinct taps in a single event batch should cancel. A simultaneous click and key press should count once. Confirm the file changes and the panel requests a restart. Press F6 again to undo. Confirm no change to the F8 setting, profile or timing files. Repeat with Load, Mods and Options open. The keyboard and mouse controls must be ignored in those dialogs.
2. Restart with Keep selected and Full saved. Advance a copy of the Simple Coach fixture through February 4 and 5. Compare the regional camera icons with the stock and Fast results. Open the camera, choose Watch, verify playback and check that the saved copy is unchanged. Count choices only in the current advance.
3. Restart in Fast mode. Confirm the saved F8 mode is used again. A previous score-only result will not acquire a playable replay after a settings change.

## Profiles and live display

1. On a fresh install, switch to B with F7. Check Live and Adaptive. Cycle F9 and F10 once. Return to A. Verify the contents of both sets of files and confirm F8 remains global across profiles. Restart and repeat with Korean selected.
2. While advancing, compare Waiting and Limited with the centered panel. The game supplies the progress bar and pending count. The weekly panel should report Default FPS unless F10 is set to Adaptive + weekly. In that mode verify the stationary partial bar, the load check, and immediate release on movement or disappearance. A new interval must clear previous counters. Compare completed intervals with the three-entry in-memory history.
3. Use the game's own Stop while waiting. Confirm the result expires, verify the saved date is earlier than the original target, and check that reloading works. Compare replays with the same file, ensuring its hash is unchanged.

## F10

1. Verify that a fresh install uses Default FPS. Enable 8 FPS, change the draft mode and switch the timer on and off. Confirm each setting survives a restart. Test F10 inside the Load, Mods and Options dialogs.
2. Repeat with invalid settings. Confirm that F10 recovers the refresh setting independently. Check both languages.
3. Compare identical saves with and without the limit, reversing test order. Measure CPU and elapsed time while waiting for other matches separately from the rest of each advance. Verify both the narrow weekly strip and the centered dialog. Test Stop while the wait is visible.
4. Check that timing can be off while the wait limit is on. Verify the saved game configuration is unchanged and replays progress.

## Calendar and replay

- Exercise both Proceed (weekly strip) and To Next Match Day (centered dialog). Each layout should show one timer.
- Start the external stopwatch when requesting the calendar advance, after clearing any news. Compare it with the optional timer, which starts when the progress panel appears. Stop the external clock when the panel disappears. The in-game result should disappear after five seconds. Check the Stop button and the next player decision.
- Compare versions using a fresh process and the exact same starting file within each case. Alternate order on repeats. Record the on-screen stop, then save and check its clock. Reload copies of the results and watch each relevant replay long enough to see the clock advance.
- In Simple, verify that normal, Smart and Full draft choices follow the guide. Check the protected matches independently. In Normal and Detailed, use Smart and Full deliberately and confirm that no random choices occur. Record the simulated work as well as wall time.
- For roster tests, compare the base roster and MLBB Heroes with the same active count first. Then raise the active count in each. Create separate careers when the game requires it. Keep the other settings matched. The game's background processing can start before the stopwatch, and the matches can differ even on the same save.
- For frame rate and memory checks, reuse a single recorded replay at the same playback speed and resolution. Compare the disabled mod, previous release and candidate. Keep results from gameplay separate from calendar progress frames. Record rendering backend, CPU count and frame limit.
