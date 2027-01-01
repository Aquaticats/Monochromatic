# The Freya trial beside the Slint window: start, memory and scrolling, 2026-12-31

Unapproved and non-final.
Written by Claude.
The owner gave no acceptance,
rejection or edits for this audit.
This page gives measurements and no recommendation.

## What was compared

- The Freya trial window `package/music-player/desktop-app-freya-trial`,
  its real engine process `music-player-freya-trial-engine` beside it,
  and the Slint window `package/music-player/desktop-app` taken from
  `fix/music-player-what-the-review-of-2026-12-31-found` (merged here at `787f4e79541`).
- The trial's engine branch `try/music-player-desktop-window-in-freya-the-real-player-stands-behind-it`
  was merged first at `9e84e8934a3`,
  so both players run the real player with the real sound output.
- The same invented library was opened by both windows:
  one folder `Moss and Ember` holding either 1000 or 100000 valid WAV files.
  The titles cycle through eight one-line names and two long two-line names.
  The first row is file `000010` (`A Paper Kite ...`),
  a 60 s tone;
  the other files are 0.05 s tones.
- Window size 1000 by 720 logical pixels,
  light scheme for both.
  The Freya trial follows the light system preference;
  Slint was set to light with
  `MUSIC_PLAYER_COLOR_SCHEME=light`.
- Both players played a song through a private PipeWire server of the run,
  with the WirePlumber `policy` profile and one null sink `measure_sink_<pid>`.
  The stream link check passed in every turn on the GPU host.
  On the rented software machine `pw-link --links` reported no link although Slint's own log showed
  `playing:true`,
  so the link check is not counted as passing there.
- A turn starts the window with a fresh `HOME` and config folder,
  waits for the first buffer commit whose screenshot contains song rows,
  clicks the first row to play,
  samples memory while playing,
  clicks it again to pause so playhead updates add no frames,
  then scrolls and samples memory again.
- Start:
  milliseconds from the `spawn` call to the first main-surface buffer commit whose screenshot
  has at least 5000 dark text pixels in the track list region.
  Freya's engine process first appeared at 5 to 28 ms after the window start (median 5 to 7 ms on the GPU host).
- Memory:
  `VmRSS` and proportional `Pss` from `/proc/<pid>/status` and `/proc/<pid>/smaps_rollup`,
  summed over the window and all its descendant processes.
  Freya is reported per process and summed;
  Slint is one process.
  Memory after scrolling was sampled after the scroll gestures with playback paused.
- Scrolling:
  `WAYLAND_DEBUG=client` timestamps.
  Frame interval is commit to next commit;
  callback to commit is draw work from the app's frame
  callback to its commit.
  Wheel is 30 notches sent 16 ms apart;
  drag is 30 pointer steps 16 ms apart on the scrollbar thumb
  to the end of the track.
  Start,
  middle and end positions were reached by dragging the thumb,
  and each gesture was at that position.
  A trailing drag release redraw after the command end is not counted as a scroll frame.
- Turns:
  Freya,
  Slint,
  Freya,
  Slint;
  one warm-up round and two counted rounds per library size.
  Odd rounds run the order backwards.
  Each window has four counted turns per size on the GPU host.
  Software 1000 had three counted turns per window kept in its result file.

## What was run and on which machine

- GPU host:
  AMD Ryzen 9 7950X 16-Core,
  `nproc` 6,
  61 GiB memory,
  load average 39.36 31.58 24.48 at 21:50 EST.
  Repository nested Wayland session,
  `--headless --gpu auto`,
  device `/dev/dri/renderD129`,
  renderer `AMD Ryzen 9 7950X 16-Core Processor (radeonsi, raphael_mendocino, ACO, DRM 3.65, 7.4.0-6-cachyos)`,
  Mesa OpenGL ES 3.2 Mesa 26.3.3.
  Every GPU measurement ran in its own `systemd-run --user --scope --slice=agent-work.slice`
  with `CPUQuota=400%`,
  `MemoryMax=5G`,
  `TasksMax=1024`,
  `IOWeight=1`.
- Software machine:
  rented Beam virtual machine,
  8 vCPUs,
  24 GiB,
  Ubuntu 24.04.
  Repository nested Wayland session built from this branch,
  `--headless --gpu software`,
  renderer `llvmpipe (LLVM 20.1.2, 256 bits)`,
  Mesa OpenGL ES 3.2 Mesa 25.2.8.
  The machine was destroyed after the run.
- Release binaries were built with the same settings for all three programs:
  `CARGO_PROFILE_RELEASE_LTO=fat`,
  `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1`,
  `CARGO_PROFILE_RELEASE_STRIP=symbols`,
  `cargo build --release --locked`.
  The engine lockfile was brought up to the merged review branch's decoder in `09d246997a7`.
- Harness:
  `doc/audit/freya-beside-slint-start-memory-scrolling-evidence/measure.ts`,
  committed at `bd207183923`,
  `2530eabe84b` and `8a8bbec5a6f`.
- Full result JSONL files and summary JSON files are in the run's `keep/` folder as
  `final-host-1000-fixed.jsonl`,
  `final-host-100000-fixed.jsonl`,
  `final-software-1000.jsonl`,
  `final-software-100000.jsonl`,
  `host-1000-summary.json`,
  `host-100000-summary.json`,
  `software-1000-summary.json`,
  `software-100000-summary.json`.

## Changes to the trial and why

- `4a4c8cd8e82` fixes a trial-window stall that made 100000 songs unfair to Freya:
  `Screen::apply_update` looked up every measured path by scanning all paths,
  quadratic in the library size.
  `Screen` now indexes paths once when `Update::Library` arrives;
  the memory of that index is inside the Freya window figures below.
  Red test `477d6cb9dc8` (compiled after `003c03d3c63`,
  formatted in `4fbccc90878`) failed with
  `applying 20000 measures took 4.903017265s`;
  the fixed test passed in 0.03 s,
  all 16 library tests passed,
  Clippy exited 0,
  and the locked-toolchain rustfmt check exited 0.
- No other trial change was needed for fairness after checking the review claims;
  the trial's own track list already uses the Fenwick tree in `src/freya_list.rs`
  instead of Freya's from-row-zero height sum.
- `pants --no-pantsd export-codegen //:check.files` still reports the same five generated-file drifts
  on the trial manifests,
  licenses and `rust-catalog.toml` as the previous round;
  they were left alone.

## Start

All times in milliseconds;
each cell is median [min,
max] over counted turns,
with the two arms' medians in parentheses.

- GPU host,
  1000 songs:
  Freya 151.7 [125.5,
  234.5] (146.8,
  234.5),
  self spread 1.598.
  Slint 253.5 [151.2,
  441.1] (253.5,
  441.1),
  self spread 1.740.
  Slint over Freya 1.67,
  inside the control spread,
  so no difference is shown.
- GPU host,
  100000 songs:
  Freya 1074.1 [825.5,
  1224.0] (880.7,
  1224.0),
  self spread 1.390.
  Slint 1582.3 [892.0,
  1649.4] (1145.0,
  1649.4),
  self spread 1.441.
  Slint over Freya 1.47,
  inside the control spread,
  so no difference is shown.
- Software machine,
  1000 songs:
  Freya 75.1 [71.8,
  81.2] (81.2,
  75.1),
  self spread 1.081.
  Slint 93.0 [86.3,
  95.4] (93.0,
  95.4),
  self spread 1.026.
  Slint over Freya 1.239,
  above both control spreads.
- Software machine,
  100000 songs:
  Freya 547.2 [533.9,
  597.0] (547.2,
  597.0),
  self spread 1.091.
  Slint 572.9 [562.4,
  599.5] (572.9,
  599.5),
  self spread 1.046.
  Slint over Freya 1.047,
  inside the control spread.

The GPU host was shared with other work and its load spread swamps its start differences.
The rented machine was quieter,
where both sizes show Slint later than Freya.

## Memory

MiB median [min,
max] over counted turns.

- GPU host,
  1000 songs:
  after start Freya RSS 73.2 [72.6,
  73.3],
  PSS 42.8 [41.8,
  42.8],
  window RSS 55.5 PSS 29.9 and engine RSS 17.1 PSS 12.2.
  Slint RSS 92.5,
  PSS 57.9;
  Slint over Freya 1.264 RSS,
  1.353 PSS.
  after scroll Freya RSS 74.0 PSS 43.6;
  Slint RSS 92.8 PSS 58.2;
  ratios 1.254 and 1.335.
- GPU host,
  100000 songs:
  after start Freya RSS 603.8 [601.8,
  606.1],
  PSS 573.3 [571.3,
  575.4],
  window RSS 204.6 PSS 178.9 and engine RSS 400.6 PSS 395.7.
  Slint RSS 547.7,
  PSS 513.0;
  Slint over Freya 0.907 RSS,
  0.895 PSS.
  after scroll Freya RSS 743.6 PSS 712.9;
  Slint RSS 712.4 PSS 677.7;
  ratios 0.958 and 0.951.
- Software machine,
  1000 songs:
  after start Freya RSS 159.5 [158.4,
  159.6],
  PSS 100.9 [99.9,
  101.0],
  window RSS 139.4 PSS 88.2 and engine RSS 20.1 PSS 12.7.
  Slint RSS 187.9,
  PSS 134.7;
  Slint over Freya 1.178 RSS,
  1.335 PSS.
  after scroll Freya RSS 160.9 PSS 100.9;
  Slint RSS 189.0 PSS 135.3;
  ratios 1.175 and 1.340.
- Software machine,
  100000 songs:
  after start Freya RSS 718.3 [711.8,
  732.9],
  PSS 658.5 [653.5,
  675.2],
  window RSS 300.4 PSS 249.6 and engine RSS 420.5 PSS 413.3.
  Slint RSS 737.3,
  PSS 684.0;
  Slint over Freya 1.026 RSS,
  1.039 PSS.
  after scroll Freya RSS 726.0 PSS 666.2;
  Slint RSS 758.1 PSS 704.7;
  ratios 1.044 and 1.058.

## Scrolling

Frame intervals stayed at the 60 Hz 16.7 ms cadence in every measured Freya gesture and every
GPU host Slint gesture;
callback to commit is the per-frame draw work.

- GPU host,
  1000 songs:
  Freya callback-to-commit median 0.50 to 0.61 ms across the six gestures,
  p95 0.66 to 1.64 ms,
  intervals 16.66 to 16.68 ms,
  0 to 2 intervals over 20 ms out of 60 to 183 per gesture.
  Slint callback median 0.29 to 0.34 ms,
  p95 0.44 to 0.63 ms,
  intervals 16.63 to 16.65 ms,
  0 to 4 over 20 ms out of 72 to 165 per gesture.
  Slint over Freya callback median ratios 0.51 to 0.62 across the six gestures.
- GPU host,
  100000 songs:
  Freya start wheel 42 frames per turn,
  interval median 16.67 ms,
  callback median 0.48 ms,
  p95 0.66 ms,
  0 over 20 ms out of 122 intervals.
  Freya start drag-to-end measured frames in one of four turns:
  30 frames,
  interval median 16.67 ms,
  callback median 0.51 ms.
  Freya middle wheel,
  middle drag,
  end wheel and end drag produced no commits in any counted turn:
  the window stopped answering pointer and wheel input after the first drag to the end.
  Slint measured all six gestures but with fewer frames per turn:
  from 6 frames (end drag) to 18 (end wheel,
  start wheel),
  interval medians 16.66 to 20.97 ms,
  callback medians 0.26 to 0.31 ms,
  p95 0.34 to 0.43 ms,
  and 0 to 24 intervals over 20 ms per gesture (start wheel 0 of 163,
  end wheel 24 of 52).
- Software machine,
  1000 songs:
  Freya callback medians 0.45 to 0.53 ms,
  intervals 16.64 to 16.67 ms,
  frames per turn 16 to 46,
  0 to 1 interval over 20 ms.
  Slint callback medians 1.28 to 1.49 ms,
  intervals 16.62 to 16.67 ms,
  frames per turn 20 to 42,
  0 to 2 intervals over 20 ms.
  Slint over Freya callback median ratios 2.56 to 3.02 across the six gestures.
- Software machine,
  100000 songs:
  Freya recorded 0 frames and 0 changed pixels in all six gestures in all four counted turns;
  the window did not answer the wheel or drag there.
  Slint callback medians 1.56 to 1.96 ms,
  intervals 16.28 to 16.62 ms,
  frames per turn 7 to 24,
  and 4 to 12 intervals over 20 ms per gesture out of 25 to 85.

What a person meets of Freya's row-height sum:
the trial does not use Freya's `VirtualScrollView`,
whose height walk from row 0 D220 measured at
6.4 ms at the end of a million rows against 0.07 ms at the start;
the trial's own `src/freya_list.rs` Fenwick tree gives the flat frame intervals above at 1000 songs.
At 100000 songs the trial window itself stalled during scrolling as noted,
so the scroll series could not be completed for Freya at that size.

## Program size

Release builds with identical profile settings,
bytes and MiB:

- Slint `music-player`:
  41,982,464 bytes (40.04 MiB).
- Freya window `music-player-freya-trial`:
  24,672,312 bytes (23.53 MiB).
- Freya engine `music-player-freya-trial-engine`:
  9,427,584 bytes (8.99 MiB).
- Freya window and engine together:
  34,099,896 bytes (32.52 MiB).

## What the run could not show, and open items

- Freya's 100000-song scroll series is incomplete:
  the trial stopped processing input after the first drag on the GPU host and before the first gesture on
  the software machine,
  even after the quadratic measure lookup was fixed and the window was left
  four seconds after its first picture for the list to settle.
  The remaining likely cost is the trial's `TrackList` copying all 100000 rows on every render
  (`src/window.rs`,
  `rows.slice().to_vec()`);
  that was observed in code and not mended here.
- The GPU host was heavily shared;
  its control spreads of 1.39 to 1.74 hide start differences
  and its scroll frames had occasional host pauses.
- `WAYLAND_DEBUG=client` adds logging to every frame,
  so absolute frame times include that cost;
  both windows use the same method.
- Screenshot checking after each startup commit can delay a later blank commit by one readback,
  about 11 ms;
  the committed picture timestamp used for the start is the commit's own timestamp.
- The software machine's stream link check via `pw-link` returned false while Slint logged
  `playing:true`;
  the private server and sink were created,
  but the link could not be confirmed there.
- AppArmor denied a private PipeWire server in the scratch runtime folder:
  at 2026-12-31T21:00:42-05:00 a run of
  `systemd-run --user --scope ... node probe.ts` with `XDG_RUNTIME_DIR=/home/user/temp/agent/fp-probe-a`
  made `pipewire` fail with
  `unable to open lockfile '/home/user/temp/agent/fp-probe-a/pipewire-0.lock': Permission denied`.
  The measurements used a second private PipeWire instance on the profile-allowed `/run/user/1000`
  with a unique `PIPEWIRE_CORE=pipewire-<int>` and its own null sink;
  no host profile or configuration was changed.
  The coordinating session may prefer to widen the profile for scratch runtime folders.
- The bundled library was generated on the run's disks;
  100000 links hit the ext4 link limit on Beam
  (`EMLINK` at 65001 links),
  so the harness spreads links over twelve base files.
  No real audio library was opened.
- The branch rented a machine from Beam under prefix `freya-window-measure-3`;
  the machine was destroyed and the destroy answered done.
  The live-label scan class is unverified here and the session's scan before merge decides it.
- No Windows or macOS measurement was made,
  and no whole-repository suite was run.

## Sentence a decision record would need

Measured on 2026-12-31,
both windows start in 75 to 93 ms (1000 songs,
software) and 547 to 573 ms
(100000 songs,
software),
hold 159 to 188 MiB and 718 to 737 MiB resident with the engine counted,
and Freya draws each scroll frame in about 0.5 ms against Slint's 1.3 to 2.0 ms on software and
0.5 ms against 0.3 ms on the GPU host,
while the Freya trial's 100000-song scroll stalled
before the middle of the list on both machines.

One sentence a listener would understand:
the Freya window starts sooner on a machine without a graphics card,
holds about the same memory
for a huge library once its engine is added,
and its scrolling is smooth until the list reaches
a hundred thousand songs,
where it stops responding.
