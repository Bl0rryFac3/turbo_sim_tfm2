# Turbo Sim 1.3.0 in-game checks

## What the runs establish

The game reached the same scheduled stop in all four configurations within each of the 24 comparisons. Each final save passed a compressed data integrity check. Its clock matched the on-screen clock. This checks the stop and save structure. Draft outcomes can differ.

All 16 Smart and Full sessions that loaded Simple recorded accelerated draft choices. None of the 32 Smart and Full sessions that loaded Normal or Detailed logged them. The counter is sampled during a session. It can include work performed before the advance starts. Some Simple fixtures retain ordinary AI drafts.

An additional test changed intensity after loading Simple. The 16 Smart and Full sessions with 25 active champions still recorded fast choices. Those sessions are excluded below. Save the new intensity, restart and reload before advancing.

## Elapsed seconds

Each cell is one run, with 0.1-second display precision. Treat these as a compatibility check. Work can begin during loading and results vary. In Normal and Detailed the three enabled settings share the same draft behavior. Their timing differences do not establish an advantage for one F8 setting.

| Intensity | Active | Career | Stop | Disabled | Faster Days | Smart | Full |
|---|---:|---|---|---:|---:|---:|---:|
| Simple | 25 | Manager | 02-04 16:30 | 15.3 | 10.9 | 9.5 | 9.2 |
| Simple | 25 | GM | 02-04 23:50 | 47.9 | 26.8 | 34.6 | 21.9 |
| Simple | 25 | Coach | 02-06 16:30 | 58.9 | 26.1 | 35.0 | 26.7 |
| Simple | 25 | Reporter | 02-04 23:50 | 43.2 | 25.1 | 26.2 | 30.9 |
| Simple | 123 | Manager | 02-05 17:30 | 115.3 | 63.0 | 42.1 | 23.4 |
| Simple | 123 | GM | 02-04 23:50 | 74.9 | 79.3 | 54.8 | 56.1 |
| Simple | 123 | Coach | 02-06 16:30 | 87.3 | 65.1 | 44.6 | 38.1 |
| Simple | 123 | Reporter | 02-04 23:50 | 44.0 | 63.2 | 43.1 | 51.8 |
| Normal | 25 | Manager | 02-04 16:30 | 22.4 | 26.1 | 17.6 | 24.2 |
| Normal | 25 | GM | 02-04 23:50 | 73.8 | 41.4 | 49.1 | 55.1 |
| Normal | 25 | Coach | 02-06 16:30 | 140.5 | 120.4 | 136.8 | 117.0 |
| Normal | 25 | Reporter | 02-04 23:50 | 35.1 | 28.6 | 40.0 | 35.2 |
| Normal | 123 | Manager | 02-05 17:30 | 161.6 | 155.0 | 143.8 | 149.2 |
| Normal | 123 | GM | 02-04 23:50 | 88.3 | 65.8 | 57.0 | 56.8 |
| Normal | 123 | Coach | 02-06 16:30 | 228.6 | 171.4 | 186.0 | 183.8 |
| Normal | 123 | Reporter | 02-04 23:50 | 86.6 | 50.5 | 56.5 | 59.2 |
| Detailed | 25 | Manager | 02-04 16:30 | 31.7 | 33.1 | 30.8 | 29.9 |
| Detailed | 25 | GM | 02-04 23:50 | 52.2 | 54.0 | 48.7 | 38.2 |
| Detailed | 25 | Coach | 02-06 16:30 | 151.3 | 129.2 | 137.3 | 135.8 |
| Detailed | 25 | Reporter | 02-04 23:50 | 33.1 | 34.6 | 36.9 | 30.4 |
| Detailed | 123 | Manager | 02-05 17:30 | 167.2 | 172.5 | 152.9 | 159.9 |
| Detailed | 123 | GM | 02-04 23:50 | 84.0 | 101.5 | 116.9 | 66.5 |
| Detailed | 123 | Coach | 02-06 16:30 | 276.3 | 179.7 | 172.6 | 177.7 |
| Detailed | 123 | Reporter | 02-04 23:50 | 64.1 | 52.8 | 57.1 | 66.7 |

## Method

- Windows x64 Teamfight Manager 2 0.8.0 under Wine, software rendering, single player. MLBB Heroes stayed loaded. The game was restarted for each cell. Each row reused one starting save with matching file hashes. The two roster sizes use separate careers, sometimes with different schedules.
- All intervals started February 4, 2026 at 09:00. Stops use month-day and the in-game clock. Timing starts at the advance action and ends when progress disappears, sampled about every 350 ms. Startup and saving are excluded. Manager and GM use the weekly view. Coach and Reporter use the centered progress view. Normal is shown as Moderate in the English options.
- Disabled uses enabled.txt set to off. Enabled runs use Fast replay coverage and Profile B with Live and Adaptive. Only the draft selection changes within the three enabled runs. A fresh install defaults to Profile A. Settings, chooser and DLL were identical across tested packages. Documentation and displayed metadata were updated for distribution.
- Title controls passed 46 English and 42 Korean state checks. The earlier clickable build used the same DLL for in-career shortcut checks. The Simple Coach Fast calendar lacked replay buttons for the sampled fixtures. Keep game replays returned to the replay picker after a full match. A stock Coach replay and saved Normal, Detailed and Reporter fixtures also played. The checked saves retained their hashes.
- Native Windows and multiplayer remain unverified. The historical Faster Days build and its original careers were unavailable for a matched comparison.

## Build verification

- Game SHA-256 `7aa5b1308f7527b7de09196ef351a5552546084d93130f5af46eb0f6f779c794`
- DLL SHA-256 `88c0618e687987d73b3f1d656037ba3b03fdb722da51494d147e2a3bdd85d1ea`
- Installable ZIP SHA-256 `3371d622bf7226dd7b9bb7d41527b107cc8e739ca20d97be0d8c4252f0afa0fb`
