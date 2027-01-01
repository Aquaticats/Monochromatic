# Which difference of the generated song list costs how much, 2026-12-31

Unapproved and non-final.
Written by Claude on 2026-12-31T17:56:00-05:00.
Decided by none:
this is an audit record and a proposal of rules for the generator.
Checked by Claude with the scratch APKs and emulator rounds below.
Reads the trial branch `try/music-player-generated-song-list-as-an-app`
at commit `a3b7cd2fc9c`
and builds on
[the earlier frame-work record][earlier-record].
No file of the trial branch or the player's shipping code was changed.

## The answer in plain words

The largest measured step is the number of rows the generated list builds.
With stable song keys as the starting point,
changing the built window from the 48 dp touch height to the row's own height
(building about 11 slots instead of 18 on the emulator screen)
lowered the generated list's main-thread processor time from
5.14 to 3.76 ms per frame (median of two dirty rounds)
and its main-thread p95 from 12.99 to 7.06 ms.
Removing the Kotlin box-layout solver was the next measured reduction,
from 4.02 to 3.35 ms of main-thread processor time per frame
and from 7.49 to 6.07 ms at p95.
Measuring each text once,
lighter row elements
and naming the generated code in the baseline profile
did not separate from the noise in these rounds.

The host was short of memory and its disk was almost always busy.
Every round recorded under the protocol carried growing `pgmajfault`
and the emulator unit had about 3.27 GB swapped out.
So the wall-clock numbers in this record are not clean round measurements;
they are recorded observations,
and only the direction of the window step
is supported by both the clock and the processor-time numbers.
The positive control did show that the measurement sees a known added cost:
one MB of SHA-256 work per frame on the handwritten list
raised its main-thread p95 from about 2.13 to 8.29 ms
and its main-thread processor time from 2.21 to 3.51 ms per frame.

## How the measurements were taken and what was thrown away

The emulator was a private reflink copy of the owned Pixel 9 Pro Fold AVD,
named `WhichDifference`,
started headful on the host GPU as its own systemd user unit,
with its own `HOME`,
adb server on port 5055,
and console ports 5682 and 5683.
`adb emu avd path` answered a path inside the run's scratch folder
before any other adb command.
The emulator was shut down with `sync`,
eight seconds,
`sync`,
`adb emu kill`
before every build that lasted more than a few minutes.
The last launch for the run hung with
`detected a hanging thread 'QEMU2 main loop'`;
its unit was stopped and no emulator of this run was left running.

For each arm the script launched the trial app,
selected the generated or handwritten list,
scrolled that list once without counting in the same app process,
then read the unit's `MemorySwapCurrent` and the unit cgroup's
`memory.stat` `pgmajfault`,
reset `gfxinfo`,
sent one swipe from y=1800 to y=500 over 150 ms,
waited,
and read `dumpsys gfxinfo <package> framestats`.
The main-thread work in `framestats` is
`SyncQueued` minus `AnimationStart`
and the render-thread work is
`SwapBuffers` minus `SyncStart`.
The machine-independent number is the main thread's processor time per frame,
from `/proc/<pid>/task/<tid>/stat` `utime` plus `stime`
divided by the frame count.
The generated and handwritten arms alternated their order by round.

A round in which `MemorySwapCurrent` or `pgmajfault` grew does not count.
All 16 rounds recorded in the final table
had growing `pgmajfault` in at least one arm,
so all of them are marked `round_clean=false` in
[the rounds evidence][rounds-evidence].
The kept [discard log][discard-evidence] has 37 records
from the earlier and final protocol attempts.
The unit showed about 3.27 GB of swapped memory during the runs
and the host disk was 90 to 98% busy.
A retry launch with `MemorySwapMax=0` failed before the unit was created,
and the restart without that property hung as described.
The numbers in the table are therefore recorded observations under that
host pressure;
an identical handwritten list itself drifted from a median of
3.71 ms of main-thread processor time per frame at the first step
to 2.21 ms at the fourth,
so a step difference smaller than that drift is not a finding.

## Steps recorded, most valuable step first

Each step was its own APK and kept the steps before it.
All values are medians of two recorded rounds,
all marked not clean for the reason above.
The before and after values are main-thread processor time per frame,
and the last values give the main-thread p95 by the clock.
The share divides the step's processor-time change
by the recorded total change from step 0 to step 5,
so the noisy shares sum to about one hundred percent
and a share above one hundred percent means the other steps went the
other way in these rounds.

- Step 0:
  taken away:
  stable keys only (baseline);
  main CPU ms/frame:
  5.14;
  main p95 ms:
  12.99.
- Step 1:
  taken away:
  window rows 18 to 11;
  main CPU ms/frame:
  5.14 to 3.76;
  share:
  120%;
  main p95 ms:
  12.99 to 7.06.
- Step 2:
  taken away:
  text layouts once;
  main CPU ms/frame:
  3.76 to 4.02;
  share:
  -23%;
  main p95 ms:
  7.06 to 7.49.
- Step 3:
  taken away:
  Kotlin solver removed;
  main CPU ms/frame:
  4.02 to 3.35;
  share:
  58%;
  main p95 ms:
  7.49 to 6.07.
- Step 4:
  taken away:
  row elements 12 to 5;
  main CPU ms/frame:
  3.35 to 3.40;
  share:
  -5%;
  main p95 ms:
  6.07 to 6.33.
- Step 5:
  taken away:
  generated code in profile;
  main CPU ms/frame:
  3.40 to 3.99;
  share:
  -51%;
  main p95 ms:
  6.33 to 7.76.

The full per-round rows,
ratios and controls are in
[the rounds evidence][rounds-evidence],
[the per-round ratios][ratio-evidence],
[the step table][step-evidence]
and [the controls][control-evidence].

## What each step changed in code

- Stable keys:
  the generated row repeater keeps each row by its song index
  rather than by its slot in the visible window,
  and binds the row to that song.
  This baseline is the fixed list described in the earlier record.
- Window by row height:
  the generated `built_count` divided the pane height by the 48 dp minimum
  height and added two slots.
  The variant divides by the two-line row height and adds one slot,
  which is the measured step with the largest reduction.
- Text once:
  the support text engine now lays a text out once for its style,
  content and assigned width,
  caches the result for the draw,
  and gets the title's preferred width and ellipsis width from that layout.
  A new row asks Compose for two layouts,
  one per text,
  instead of four.
  The measured delta did not separate from noise in these dirty rounds.
- No Kotlin solver:
  the window positions now come from the model's row tops
  and the row's title and supporting lines are placed directly,
  without the two `solve_box_layout` calls that previously made a result
  array and a cell list on every row-changing step.
- Lighter row:
  the generated row tree keeps the item background,
  one touch area,
  one content wrapper and the two texts,
  dropping the hidden focus-ring clip pair and the empty state-layer
  wrapper that made 12 or 13 elements.
  The reverse control below shows the size of that extra element work on
  the handwritten row.
- Baseline profile:
  `v4-aot.apk` appends wildcard rules for `screens.**`,
  `screens/support.**` and `trial/screensonce.**` to the app's
  `baseline-prof.txt` before building.
  The build succeeded,
  but the recorded rounds did not show an improvement.
  Whether the wildcard rules were mapped onto the R8 output was not checked
  inside the compiled profile,
  so this difference remains unmeasured.
- Positions and sizes as state:
  the earlier record already found this claim does not hold in the trial.
  The row reads its size in the layout modifier's measure block and its
  place in the placement block,
  so no change was made.
- List of its own instead of `LazyColumn`:
  no APK replaced the generated custom scroll list with a keyed
  `LazyColumn`.
  That difference remains open and is named as the next one to measure.

## Counts and allocations

The earlier record's Robolectric count for the stable-key generated list,
on a scratch copy of the same trial commit:
the generated stable-key list made 19 compositions,
11 measures,
29 placements,
4 text layouts,
2 solver calls,
4 solver list allocations
and 321,464 allocated bytes per row-changing step,
against 4 compositions,
5 measures,
6 placements,
2 text layouts,
0 solver calls
and 225,120 allocated bytes for the handwritten list.
Those counts are in
[the previous counts evidence][previous-counts].
This run reran a count probe for the window variant only,
with counters on its own definitions:
12 `Element` compositions,
11 layout measures,
51 placements,
4 text layouts,
2 solver calls,
4 solver list allocations
and a median of 592,256 allocated bytes per step
(one step moved two rows and is listed at 24,
22,
72,
8,
4,
8 and 724,560).
Those rows are in
[the window counts evidence][window-counts].
Its placements and allocations are not comparable with the earlier
record's wider counters.
The probe for the other variants produced no result file within its bound:
the test executor hung after writing the window variant's result,
and the run was stopped.
The source changes above state what each step changes in the count
(a window of about 11 rows rather than 18,
two text layouts per new row,
zero solver calls and five row elements),
but those are code facts,
not measured counts for the other variants.

## The controls

The planted controls were compiled into `v4-elements.apk`
and selected by an intent extra on the same APK.
The readings are medians and ranges of two recorded rounds,
again marked not clean by the memory protocol.

- Positive control:
  a known added cost on the handwritten list.
  With one MB of SHA-256 hashing per frame added to the handwritten list,
  its main-thread p95 was 8.29 ms (range 5.03 to 11.56)
  against 2.13 ms (range 1.92 to 2.34) with the flag off,
  and its main-thread processor time was 3.51 ms per frame
  (range 3.03 to 3.98) against 2.21 ms (range 2.00 to 2.42).
  The measurement therefore sees an added cost of this size;
  the planted cost was one MB of SHA-256,
  not a calibrated five ms.
- Reverse control:
  the most visible element cost put into the handwritten list.
  Wrapping every handwritten row in seven extra `Box` elements,
  about the number of generated elements removed in step 4,
  raised the handwritten main-thread p90 from 1.85 to 2.88 ms,
  its p95 from 2.13 to 3.27 ms
  and its processor time from 2.21 to 2.39 ms per frame.
  The direction matches the elements difference,
  though the wrappers measure their child seven times rather than hiding
  a clip,
  so the size is only a comparison.
- What the controls do not show:
  no clean wall-clock round was obtained,
  so the control deltas are recorded observations and not exact costs.

## Rules the generator has to follow, most valuable first

- WINDOWBYROWHEIGHT:
  size the built row window from measured or known row heights
  and a small lookahead,
  never from the 48 dp minimum touch height multiplied into the pane;
  this was the largest measured reduction.
- ROWBYKEY:
  give every row its identity from the model item,
  never from its slot in the visible window,
  and keep its composition and state with that item while it stays in view.
- DONOTSOLVEKOTLIN:
  lay rows out with Compose layout and a keyed lazy container instead of
  solving every row and the whole window in Kotlin;
  this was the next measured reduction and removes two list allocations
  per row-changing step.
- MEASUREONCE:
  measure each text once for its style,
  content and width,
  cache that layout for drawing and read preferred width,
  ellipsis width and height from it.
- KEEPPLACEMENTLIGHT:
  keep the per-row element tree small;
  the reverse control shows that seven hidden wrappers per handwritten row
  cost about one millisecond at p95.
- PLACEINPLACEMENT:
  read row positions and scroll offsets during placement,
  never during composition;
  the trial already does this and the generator must preserve it.
- PROFILEGENERATEDCODE:
  a release build must either have a baseline profile that names the
  generated screen code or arrange for the generated code to be compiled
  ahead of time;
  the current app profile names Compose and none of the generated rows,
  and this run's one attempt to add the wildcard rules did not show a
  measured gain because the rounds were dirty.
- USEKEYEDLAZYCONTAINER:
  replace the generated list of its own with a keyed `LazyColumn` that keeps
  a leaving row for reuse and prepares the next row between frames;
  this difference was not taken away in this run.

## What was checked and by whom

Decided:
none.
Written by Claude.
Checked by Claude on 2026-12-31:
the trial code read at `a3b7cd2fc9c`,
the earlier record read whole,
the scratch APKs built and installed,
the emulator verified as the run's private copy,
the framestats and processor-time rows saved in the evidence files,
and the unit stopped after its final launch hung.
Not checked:
a clean round under the memory protocol,
counts and allocations for the step APKs except the window variant,
the list-of-own replacement,
baseline-profile mapping inside the compiled APK,
the owner's phone,
and any change to the trial branch or shipping code.

[earlier-record]: music-player-generated-list-frame-work-2026-12-31.md
[rounds-evidence]: generated-list-differences-2026-12-31-evidence/rounds.csv
[ratio-evidence]: generated-list-differences-2026-12-31-evidence/ratios-per-round.csv
[step-evidence]: generated-list-differences-2026-12-31-evidence/steps.csv
[control-evidence]: generated-list-differences-2026-12-31-evidence/controls.csv
[discard-evidence]: generated-list-differences-2026-12-31-evidence/discarded-rounds.jsonl
[window-counts]: generated-list-differences-2026-12-31-evidence/counts-v1-window.csv
[previous-counts]: music-player-generated-list-frame-work-2026-12-31-evidence/counts-stable-row-keys.csv
