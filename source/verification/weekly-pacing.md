# Weekly pacing study for Turbo Sim 1.5.0

Prototype tests for TFM2 0.8.0 on Windows x64 under Wine and software rendering. Recorded 13 December 2026. See [the 24 runs](weekly-pacing.csv).

## Recommendation

Leave the standard profiles unchanged. Choose **Adaptive + weekly** only to try reducing the work of drawing a stationary progress panel. Leave regular Adaptive on for Manager with 123 active champions. Both weekly trials for that save took longer. These runs do not establish a general speedup.

## Matched runs

Rows are means of two independent launches per arm. Within each pair, MLBB Heroes, active pool, intensity, save bytes, game version, hardware, Fast replays, normal AI decisions and Live were held constant. The order was reversed for the second pair. These are **prototype** comparisons of the 1.3.0 release against the weekly pacing and pending-fixture experiment, before weekly pacing received its own setting. The packaged builds were checked separately. Each measurement spans one requested advance, excluding load and save time, with screen sampling around every 350 ms. Time can vary with the match workload. Results from different rosters are separate saves and do not measure a champion-count penalty.

| Career | Intensity | Active | Standard seconds | Weekly seconds | Standard rendering cores | Weekly rendering cores |
|---|---|---:|---:|---:|---:|---:|
| GM | Simple | 25 | 27.95 | 27.98 | 1.256 | 1.032 |
| GM | Simple | 123 | 61.58 | 55.37 | 0.848 | 0.687 |
| Manager | Simple | 25 | 7.85 | 8.03 | 1.491 | 1.534 |
| Manager | Simple | 123 | 55.78 | 58.63 | 0.953 | 0.889 |
| GM | Detailed | 25 | 45.53 | 39.57 | 0.840 | 0.760 |
| Manager | Normal | 25 | 26.07 | 22.09 | 0.995 | 0.678 |

- The process CPU time of the software rendering threads was summed over complete sampling windows and divided by their elapsed time. Rendering used fewer equivalent logical cores in 10 of 12 pairs. The median paired difference was −13.1%. A hardware GPU can behave differently.
- Elapsed time fell in 5 of 12 pairs. The median paired change was +1.0%, with individual changes from −53% to +49%. Total process CPU seconds changed by a median +1.5%. Peak resident memory changed by a median −0.2%. The slower Manager trial and the wide Normal spread are reasons to retain the opt-in setting.
- Each launch began at 09:00 on February 4. Both GM saves returned at 23:50 that day. Manager returned at 16:30 that day for 25 active champions or February 5 at 17:30 for 123. All 24 final saves passed decompression and integrity checks and matched the on-screen clock. These checks cannot establish identical detailed match outcomes.

## What changed

The weekly strip has no match-wait signal. With explicit opt-in only, the client observes a partly filled bar holding the same width for 1.5 seconds. The load governor still has to qualify the interval before limiting refresh. Movement, invalid dimensions, missing readings, completion and sample gaps over 750 ms release pacing. Already late frames incur no extra delay. The fixed and standard Adaptive settings retain their previous scope.

The summary checks its last unresolved fixture first, rechecks other candidates and then validates the ending schedule. A 24-fixture unit test blocked on the final fixture for 12 polls goes from 288 reads to 35. This reduction applies only to readiness checks. No scores, game decisions or team state are cached.

Previous draft profiling found just four repeated job identifiers among 4,215 ordinary decisions even with incomplete keys. No safe reuse of decisions was established. No change was made to scheduling, draft choices, simulation intensity or the game's worker pool.

Game SHA-256 7aa5b1308f7527b7de09196ef351a5552546084d93130f5af46eb0f6f779c794

Baseline DLL SHA-256 88c0618e687987d73b3f1d656037ba3b03fdb722da51494d147e2a3bdd85d1ea

Experimental DLL SHA-256 1a0523e6670a1ac91ac9c2a9b0e134220806207d80f9cab0c80c312a09046919
