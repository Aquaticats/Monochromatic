# What a frame of a fling costs in the generated and the handwritten song list, 2026-12-31

Unapproved and non-final.
Written by Claude on 2026-12-31T18:20:00-05:00.
Decided by none.
Checked by Claude with the emulator,
framestats,
thread CPU ticks and Perfetto traces below.
It reads the trial branch `try/music-player-generated-song-list-as-an-app`
at `a3b7cd2fc9c` through its two APKs
(`dev.monochromatic.musicplayer.screensonce` and
`dev.monochromatic.musicplayer.screensoncefixed`),
never merged.
No file of the player's own code was changed.

## The answer in plain numbers

Without waiting for the display,
one frame of the same fling costs
about 8.8 ms of main-thread processor time in the generated list
and about 2.8 ms in the handwritten list after an ordinary installation.
With the whole app compiled ahead of time the same figures are
6.7 ms and 1.2 ms.
So compiling removes about 2 ms from both lists and closes only
about 0.6 ms of the 6.4 ms gap between them (the rest is real work,
not interpretation).

The difference lies in these steps:

- composing in the animation callback,
  `Recomposer:animation` 3.8 ms against 1.0 ms,
  of which `Compose:recompose` 1.6 ms against 0.2 ms;
- drawing on the main thread,
  `Record View#draw()` 1.7 ms against 0.4 ms;
- the generated list's own unmarked text layout and box solver work,
  which sits inside the animation callback and shows in the CPU ticks
  and in the earlier Robolectric counts (72 text layouts against 2,
  see the record of 2026-12-31 on the same branch).

The written notes about "handwritten 16 to 17 ms" were misleading:
a frame of the handwritten list does about 2.7 ms of work and then
waits for the display refresh;
when the display back-pressure did not
bite in the kept rounds its measured frame total fell to about 3 ms.
The waiting shown in `DisplayWait` below is not list work.

## How to read the table

All figures are milliseconds per frame of the fling,
median over the
accepted measurements unless marked mean.
`Work to swap` is `Vsync` to `SwapBuffers`:
the active frame before the
GPU and display wait,
the sum of the rows `Input wait` to `Render draw`.
`GPU` is `SwapBuffers` to `GpuCompleted`,
the graphics card fence.
`Display wait` is `FrameCompleted` minus the later of `SwapBuffers` and
`GpuCompleted`;
it is time spent waiting for a buffer or the display,
not work.
`Total` is `IntendedVsync` to `FrameCompleted`;
`p50`,
`p90` and `p95`
describe its spread,
which is bimodal because some frames wait for a
refresh and some do not.
`CPU` is the app main thread's `utime` plus `stime` jump from
`/proc/<pid>/task/<pid>/stat`,
divided by the frames of that fling;
it excludes wall-clock waiting.
The trace rows are mean slice durations per frame from the Perfetto
trace of the same fling,
restricted to the frame window.

## Milliseconds per step and arm

- **Generated,
  ordinary installation** (3 accepted measurements):
  CPU 8.84;
  input wait 1.90,
  input 0.00,
  animation 4.81,
  traversal 0.05,
  main draw 1.32,
  render sync 0.04,
  render draw 0.56,
  work to swap 18.66 (mean 17.04),
  GPU 0.81 (mean 1.16),
  display wait 10.87 (mean 9.09),
  total p50 31.88 (p90 36.96,
  p95 37.85);
  trace mean per frame:
  `Recomposer:animation` 3.81,
  `Compose:recompose` 1.55,
  `AndroidOwner:measureAndLayout` 0.23,
  `AndroidOwner:draw` 1.43,
  `Record View#draw()` 1.71,
  `flush commands` 1.13;
  JIT compilations of app methods 143;
  GC marker slices present (about 44 ms summed,
  nested).
- **Generated with keys,
  ordinary installation** (3 accepted measurements):
  CPU 5.05;
  input wait 0.28,
  input 0.00,
  animation 1.50,
  traversal 0.05,
  main draw 1.28,
  render sync 0.04,
  render draw 0.62,
  work to swap 4.02 (mean 6.66),
  GPU 0.82 (mean 1.14),
  display wait 13.45 (mean 11.82),
  total p50 18.34 (p90 19.25,
  p95 23.39);
  trace mean per frame:
  `Recomposer:animation` 1.08,
  `Compose:recompose` 0.52,
  `AndroidOwner:measureAndLayout` 0.80,
  `AndroidOwner:draw` 1.12,
  `Record View#draw()` 1.97,
  `flush commands` 0.80;
  JIT 142;
  no GC slice in the fling window.
- **Handwritten,
  ordinary installation** (5 accepted measurements):
  CPU 2.77;
  input wait 0.27,
  input 0.00,
  animation 1.33,
  traversal 0.05,
  main draw 0.44,
  render sync 0.04,
  render draw 0.49,
  work to swap 2.74 (mean 2.90),
  GPU 0.60 (mean 0.83),
  display wait 0.03 (mean 0.04),
  total p50 3.71 (p90 5.70,
  p95 6.28);
  trace mean per frame:
  `Recomposer:animation` 1.03,
  `Compose:recompose` 0.21,
  `AndroidOwner:measureAndLayout` 0.97,
  `AndroidOwner:draw` 0.17,
  `Record View#draw()` 0.42,
  `flush commands` 0.42;
  JIT 59;
  no GC slice.
- **Generated,
  whole app compiled ahead of time** (3 accepted measurements):
  CPU 6.70;
  input wait 0.37,
  input 0.00,
  animation 4.67,
  traversal 0.06,
  main draw 1.08,
  render sync 0.04,
  render draw 0.69,
  work to swap 7.35 (mean 11.53),
  GPU 1.10 (mean 1.29),
  display wait 11.42 (mean 9.94),
  total p50 19.77 (p90 24.75,
  p95 37.81);
  trace mean per frame:
  `Recomposer:animation` 3.67,
  `Compose:recompose` 1.27,
  `AndroidOwner:measureAndLayout` 0.09,
  `AndroidOwner:draw` 1.06,
  `Record View#draw()` 1.20,
  `flush commands` 1.18;
  JIT 0;
  GC marker slices present (about 69 ms summed).
- **Generated with keys,
  whole app compiled ahead of time** (2 accepted measurements):
  CPU 3.08;
  input wait 2.55,
  input 0.00,
  animation 0.94,
  traversal 0.05,
  main draw 1.03,
  render sync 0.04,
  render draw 0.68,
  work to swap 12.49 (mean 13.81),
  GPU 1.23 (mean 1.52),
  display wait 6.63 (mean 6.33),
  total p50 20.47 (p90 23.73,
  p95 25.09);
  trace mean per frame:
  `Recomposer:animation` 0.76,
  `Compose:recompose` 0.31,
  `AndroidOwner:measureAndLayout` 0.45,
  `AndroidOwner:draw` 0.89,
  `Record View#draw()` 1.39,
  `flush commands` 1.49;
  JIT 0;
  no GC slice.
- **Handwritten,
  whole app compiled ahead of time** (5 accepted measurements):
  CPU 1.18;
  input wait 0.26,
  input 0.00,
  animation 0.39,
  traversal 0.04,
  main draw 0.18,
  render sync 0.04,
  render draw 0.47,
  work to swap 1.53 (mean 1.65),
  GPU 0.65 (mean 0.81),
  display wait 0.04 (mean 0.06),
  total p50 2.34 (p90 3.58,
  p95 4.08);
  trace mean per frame:
  `Recomposer:animation` 0.33,
  `Compose:recompose` 0.06,
  `AndroidOwner:measureAndLayout` 0.34,
  `AndroidOwner:draw` 0.07,
  `Record View#draw()` 0.17,
  `flush commands` 0.38;
  JIT 0;
  no GC slice.

The one sentence:
the gap is made of the animation callback's
composition and text layout,
the main-thread drawing of the generated
element tree,
and the list's own solver work,
not of the GPU,
the
display wait,
or interpretation alone.

## What was run

- The private Pixel 9 Pro Fold AVD copy under the run's scratch folder,
  headful on the host GPU as its own systemd user unit,
  with its own
  `HOME`,
  adb server and ports.
  `adb emu avd path` answered the run's own path before every adb
  command after a launch.
  The ordinary launch form crashed repeatedly after the first run with
  `detected a hanging thread` and `SIGSEGV` after `Vulkan emulation
  initialized`;
  the runs that produced the numbers used the same
  headful host-GPU form with `-feature -Vulkan` and a fresh crash
  database.
  This is a deviation from the launch form and is reported.
  The attached phone was not touched.
- Each APK was installed fresh,
  warmed once on both lists without
  counting,
  then measured by restarting the app,
  tapping the list chip,
  resetting `dumpsys gfxinfo`,
  sending the same swipe
  (1038,
  1800 to 1038,
  500 over 150 ms) and reading `framestats`.
  Arms were ordered forwards on odd rounds and reversed on even rounds.
- Memory:
  after an earlier session showed 3.7 GB of the emulator unit
  swapped out,
  the unit was relaunched with `MemorySwapMax=0`;
  `MemorySwapCurrent` stayed 0.
  `pgmajfault` of the unit grew during app
  startup and trace pulls in almost every whole pass (up to 162 faults
  in one fling window),
  so whole passes were discarded for that reason
  and the table uses only measurements whose own fling window had zero
  swap and zero page-fault growth.
  Four arm fling windows were thrown away for page-fault growth,
  and
  whole-pass page-fault growth discarded 7 of 9 passes in the kept
  session while the accepted flings within them had none.
  The counts are in `measure-v2.txt`.
- Perfetto traces were captured during the same flings with the
  `gfx`,
  `view`,
  `input`,
  `wm`,
  `am` and `dalvik` atrace categories
  for both packages.
  `art` was rejected by this image as an unknown
  category,
  so the JIT and GC markers come from `dalvik`.
- Baseline profile check:
  `baseline-prof.txt` on the trial branch has
  963 lines,
  560 of them `androidx/compose`,
  50 of them
  `dev/monochromatic/musicplayer`,
  and none in
  `dev/monochromatic/musicplayer/screens`,
  `trial/screens`,
  `SongList`
  or `TrackRow` (see `baseline-profile-check.txt`).
  The ordinary installation's dexopt state was `status=verify
  [reason=install]` throughout:
  this image did not compile the baseline
  profile at install,
  so the ordinary arm ran interpreted and JIT
  (143 JIT compilations in the generated fling,
  59 in the handwritten)
  rather than compiled through Compose as the brief's premise expected.
  `cmd package compile -m speed -f` changed the state to `status=speed
  [reason=cmdline]` and the JIT count fell to 0.

## The positive control that did not show

A scratch APK built from the same trial code with five milliseconds of
busy work planted in both lists' draw phase was installed and measured
beside the untouched APK (`planted-control.csv`).
The planted generated list did not measure 5 ms slower:
its main draw was 1.35 ms against 1.10 ms,
CPU 5.21 ms against 7.47 ms,
and its trace `Record View#draw()` mean was 2.08 ms against 1.59 ms.
Planted handwritten main draw was 0.49 ms against 0.42 ms and CPU
2.98 ms against 2.66 ms.
So the clock and CPU measurement did not demonstrate that it can see
a known added cost of this shape;
the planted loop was either folded
out by R8 or the modifier did not run,
and this run did not establish
which.
The wall figures therefore stand only as measurements of these
flings,
not as a demonstrated-sensitive instrument;
the trace sections
and the earlier Robolectric counts agree on where the difference is.

## What was checked and what is open

- Checked:
  both APKs and the planted APK opened and drove the fling on
  the emulator;
  `framestats`,
  main-thread CPU ticks and Perfetto trace
  sections agree on the direction and size of the gap;
  the baseline
  profile line counts and the dexopt states were read from the files
  and `dumpsys package`.
- Open:
  a sensitive positive control;
  the exact reason the planted
  5 ms did not appear;
  a `speed-profile` compile using the baseline
  profile (not run);
  the owner's phone;
  the trial branch itself was
  not changed.

Evidence:
[table-by-arm][table],
[per-measurement][per],
[summary-by-arm][summary],
[planted-control][planted],
[baseline-profile-check][baseline],
[measure-v2.txt][log].

[table]: music-player-what-a-frame-of-each-list-costs-2026-12-31-evidence/table-by-arm.csv
[per]: music-player-what-a-frame-of-each-list-costs-2026-12-31-evidence/per-measurement.csv
[summary]: music-player-what-a-frame-of-each-list-costs-2026-12-31-evidence/summary-by-arm.csv
[planted]: music-player-what-a-frame-of-each-list-costs-2026-12-31-evidence/planted-control.csv
[baseline]: music-player-what-a-frame-of-each-list-costs-2026-12-31-evidence/baseline-profile-check.txt
[log]: music-player-what-a-frame-of-each-list-costs-2026-12-31-evidence/measure-v2.txt
