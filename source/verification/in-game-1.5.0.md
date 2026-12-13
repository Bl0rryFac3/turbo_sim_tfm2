# Turbo Sim 1.5.0 in-game checks

The release ZIP uses the exact DLL, settings and chooser from the in-game tests. Only the description in the manifest and the two installation guide headers changed for publication. The 50 tests and package checks passed again for the release.

Single-player Teamfight Manager 2 0.8.0 for Windows x64 under Wine with software rendering, 13 December 2026. MLBB Heroes loaded. A fresh game process opened a disposable copy of each save. Native Windows and multiplayer were outside this pass.

- 50 standalone tests passed. The package matched the source tree and passed Windows DLL and supported-game checks, including branch, draft, unit lookup and square root verification.
- 50 English and 50 Korean title setting checks passed. These included clicks, keyboard controls, profile switching, ignored inputs in dialogs and repeated F9 changes. Weekly pacing persisted across restart.
- All four careers in Simple plus one Normal and one Detailed fixture were checked. The game clock displayed on return agreed with the decompressed save. Integrity checks passed. Results may differ between runs even with the same setup.
- Each calendar check below used Profile B with Adaptive + weekly. All started at 09:00 on February 4, 2026. English game options call Normal “Moderate”. Wall time is a single measurement from the advance action until the progress screen disappears, excluding game startup and saving. These rows are compatibility checks. A positive log entry confirms draft activity, and its value is cumulative since server start.

| Career | Pool | Intensity | F8 | Replay | Guide | Returned | Seconds | Fast choices logged |
|---|---:|---|---|---|---|---|---:|---|
| Manager | 25 | Simple | Days | Fast | home | 02-04 16:30 | 8.31 | No |
| Coach | 25 | Simple | Full | Fast | 2026-02-06 16:30 | 02-06 16:30 | 28.11 | Yes |
| Reporter | 25 | Simple | Smart | Fast | home | 02-04 23:50 | 30.13 | Yes |
| GM | 123 | Simple | Smart | Fast | home | 02-04 23:50 | 64.19 | Yes |
| Coach | 25 | Simple | Full | Keep | home | 02-06 16:30 | 51.41 | No |
| Manager | 25 | Normal | Full | Fast | 2026-02-04 17:00 | 02-04 16:30 | 21.21 | No |
| GM | 25 | Detailed | Days | Fast | 2026-02-04 20:00 | 02-04 23:50 | 28.9 | No |
| Coach | 25 | Simple | Smart | Fast | home | 02-06 16:30 | 32.53 | Yes |

With Keep game replays selected, a newly saved Simple Coach replay advanced from 2 to 7 seconds during the playback sample. The save hash was unchanged. Only part of the match was played.

## Manual guide

Live + guide reads the first Home entry at opening and waits for two agreeing entries and a stable ending clock on return. It does not identify the reason the game stopped, choose a team for a spectator or treat a scheduled match as a promised stop.

The 0.8.0 SDK returns a localization key for the centered month label. The guide can prompt the player to check the month when the day number, weekday and time qualify during the seven-day window. Only the settled post-advance clock can classify the full date. The weekly layout defers date comparison until return.

- KO Coach manual Stop with reminder 2026-02-04 09:10 returned at 2026-02-04 17:00:00. The panel read 16:10 immediately before clicking Stop.
- EN Coach manual Stop with reminder 2026-02-06 16:30 returned at 2026-02-04 17:50:00. The panel read 16:50 immediately before clicking Stop.

Management tick callbacks in the stable SDK have no cancellation return, and the available management events do not establish a reliable pre-decision stop. No automatic advance, simulated clicks, event creation, news acknowledgement or transfer replies are part of the DLL. Exact date, research, recovery, response deadlines, tournament and season stops remain unsupported. Manual Stop may finish later than the visible click time.

See [the separate pacing study](weekly-pacing.md) for the matched comparisons.

- DLL SHA-256 `821337a8a55afafba1ec5cb72aa911304f48cff8ff28599e3195ae151807eb39`
- ZIP SHA-256 `554d2d03b7cd1d04bd406affd21c584782aed2daeb1ad8ebf143575203830044`
