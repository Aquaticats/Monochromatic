# Decision: parallelize the peak sweep behind an auto-started foreground service

Records why the Android peak sweep moves from one low-priority background thread to a
parallel decode pool inside an auto-started foreground service,
and the on-device benchmark
that set the worker count and thread priority.
The question was "the sweep never finishes on a Pixel 6 while the desktop finishes the same library in three minutes;
do we need Turso,
non-blocking,
and multi-core like the desktop got?
" Answer:
only multi-core,
the cache and async are already fine,
and the real fix is parallel decode plus escaping WorkManager's windowing.
Written so a future session does not re-run the ninety-minute benchmark.

## Decision

- Decode the sweep with a parallel pool of `max(2, availableParallelism / 2)` workers
  (four on a Pixel 6:
   the two big plus two mid performance cores) at `Process.THREAD_PRIORITY_DEFAULT` for the initial full index.
- Run that initial index as a foreground service that auto-starts when the app is opened and a backlog exists,
   not the periodic charging-gated `WorkManager` job.
   The owner accepted the foreground-service notification for now and plans a better launch UX later.
- Keep a low-priority background `WorkManager` job for incremental upkeep of newly added tracks,
  where a trickle of files does not need speed and should yield to playback.
- Do not adopt Turso and do not move the cache to Room.
   The cache was never the bottleneck.

Update of 2026-10-13 (the decision above stands;
only the trigger and the upkeep split changed):
no activity or application class starts the foreground service.
`PlaybackService.analyzeNewTracks` calls `PeakSweepService.startIfNeeded` after the first library load,
after a picked-folder load and after every live-update rescan (D113),
and the service starts only when the library is readable and the ledger (`sweep-ledger.bin`,
`core/SweepLedger.kt`) holds new,
changed or retryable tracks.
"When the app is opened" therefore means "when `PlaybackService` has loaded or rescanned the library",
and the foreground service also analyzes files added later;
the low-priority `WorkManager` job that `PeakSweepScheduler.enqueue` queues stays as the charging-plus-idle path.

## Context

The sweep measures each track's true peak once and memoizes it
(`PeakSweepWorker.kt`,
`PeakMeasurer.kt`,
`PeakCacheStore.kt`;
since 2026-07-01 the cache lives in `rust/src/peak_cache.rs`,
commit 94b28840a6).
The per-track true-peak calculation is already native Rust
(`rust/src/truepeak.rs` via `NativeBridge.nativeResolveGain` and `nativeWarmTrack`;
originally `NativeBridge.nativeMeasureTruePeak`);
what is in Kotlin is the sweep orchestration,
so "the calc should have been Rust" does not describe the slow part.

Three independent things made the Pixel 6 sweep never land,
none of them the cache:

- One slow core.
   `PeakMeasurer.kt:140` runs every decode on a single
  `Executors.newSingleThreadExecutor` at `THREAD_PRIORITY_LOWEST` (`:183`),
   and the background cpuset pins nice-19 work to the little cluster,
   so it used one of the four slowest cores.
- WorkManager windowing.
   The sweep is a periodic,
   `setRequiresCharging(true)` job
  (`PeakSweepScheduler.kt`) capped near ten minutes per run with a fifteen-minute minimum
  period (`PeakSweepWorker.kt`),
   so a multi-thousand-track first pass is sliced across many
  short plugged-in windows and depends on Android firing them.
- Library size.
   The production enumeration returns about 3959 tracks on the owner's device.

What was ruled out by inspection,
before benchmarking:

- The warm-restart skip is deterministic,
   so it is not a re-measure-forever bug.
   The fingerprint was `gxhash64(uri + size + mtime, seed = 0)` (`rust/src/fingerprint.rs:81`;
  since 2026-10-14 it is the shared XXH3-64 `track_fingerprint`,
  see `doc/decision/music-player-fingerprint-hash.md`),
   and
  for MediaStore URIs the mtime query asks for the DocumentsContract `COLUMN_LAST_MODIFIED`
  column that MediaStore lacks,
   so it falls back to a stable `UNKNOWN_MODIFIED_MS = 0L`
  (`TrackFingerprint.kt:185`,
   `:439`).
   Same inputs every run,
   same key,
   real cache hit.
- The cache is tiny.
   Fully populated it is roughly 120 KB of JSON,
   so the rewrite-the-whole-file every sixteen measurements is negligible at this scale.
- It is already non-blocking (Kotlin coroutines,
   `Dispatchers.IO`,
   `WorkManager`);
   there is no async runtime to add.

## The benchmark (and why the first one was wrong)

A first benchmark decoded forty tracks per variant and reported about 135 tracks/min for the default-priority configs.
That was a cold burst:
a real phone heats up and the governor throttles the big cores within a minute,
so a twenty-second sample overstates sustained throughput.
The corrected benchmark runs each variant for a full fifteen minutes against the
real library (the production `LibrarySource.load` order,
decode bypassing the cache so every variant actually decodes),
and reports tracks completed per minute so the throttle curve is visible.
It samples `cpu0/cpu4/cpu6` `scaling_cur_freq` every two minutes as the corroborating
throttle signal because the thermal zones were not readable from the shell.

Device:
Pixel 6 (Tensor gs101),
eight cores,
four little at 1.80 GHz (cpu0 to cpu3),
two mid at 2.25 GHz (cpu4 to cpu5),
two big at 2.80 GHz (cpu6 to cpu7).

## Measured results

Sustained fifteen-minute throughput against 3959 real tracks,
with extrapolated full-library time:

-   `default` priority,
     4 workers:
     130.9 tracks/min,
     full library about 30 min.
-   `default` priority,
     6 workers:
     128.8 tracks/min,
     about 31 min.
-   `default` priority,
     8 workers:
     128.1 tracks/min,
     about 31 min.
-   `lowest` priority,
     8 workers:
     96.7 tracks/min,
     about 41 min.
-   `lowest` priority,
     4 workers:
     55.5 tracks/min,
     about 71 min.

The cold thirty-second burst was 238 tracks/min,
so sustained throughput is roughly a 45 percent drop from cold;
the per-minute curves dip at minute two then hold flat for the rest of the run,
and the cpu6 frequency oscillates between 2802 MHz and roughly 1100 to 1700 MHz under load
(the governor cycling),
confirming throttling that stabilizes rather than collapses.

Two findings set the config:

- Thread priority is the dominant lever,
   not worker count.
   Every `default` config lands near 130 tracks/min;
   the best `lowest` config is 97.
   Letting the scheduler use the big cores is worth about 1.35x over the best low-priority config.
- Worker count saturates at four.
   `default` 4,
   6,
   and 8 are within two percent (four marginally best),
   because the Pixel 6 has exactly four performance cores and the work is throttle-bound,
  so extra threads add heat and UI contention for nothing.
   More threads only help at `lowest`
  priority (55 to 97 from four to eight) because that path is stuck on the four little cores.

Single-threaded was deliberately not run (it is the never-finishes case).
Derived from `lowest` 4 workers,
one little core is about 14 tracks/min,
so today's single nice-19 thread is roughly `3959 / 14`,
about 4.7 hours of pure decode before any windowing,
which is why it never lands.
The chosen config does the same library in about 30 min of continuous compute.

## Why a foreground service, not just a parallel WorkManager job

The benchmark measured sustained decode under thermal load with the device awake.
It did not model Android's job suppression:
the ten-minute WorkManager cap,
the fifteen-minute period,
the charging gate,
or Doze.
Those are what chop a thirty-minute job into rare windows today.
Parallelism alone would already turn "never" into "a few charging sessions" because each window
becomes about eight times more productive,
but an auto-started foreground service escapes the
windowing entirely and finishes the first index in one continuous session.
The owner accepted the notification cost.
Incremental upkeep stays a low-priority background job because a few new
tracks do not need the big cores and should yield to playback.

## When to revisit

- A device with many more than four performance cores,
   or a much larger library,
   would justify re-running the variant matrix;
   the saturation point is hardware-specific.
- If the cache ever grows large enough that the full-file JSON rewrite shows up in a profile,
  the Android-correct fix is Room or `SQLiteDatabase` (native,
   JVM-side,
   incremental upserts,
  zero binary growth),
   not Turso.
   Turso would drag `turso_core` (about 6.7 MiB) into the `.so` to solve a non-problem.

## How this was measured (reproducible)

A throwaway instrumented benchmark (`PeakSweepBenchmark.benchmarkRealLibrary`) ran in a forked worktree,
not committed to main.
It loads `LibrarySource.load`,
decodes the library in order
with a fixed thread pool whose worker count and `Process` priority come from instrumentation args,
for a `durationSec` budget,
and logs a `RESULT` line under the `PeakBench` tag with the per-minute series.
Drive it with `am instrument` against the installed debug app and its test APK,
granting `READ_MEDIA_AUDIO`,
looping the variants with cooldowns and a `scaling_cur_freq` sampler.
Keep the device awake with `settings put global stay_on_while_plugged_in 15` so a ninety-minute matrix is not interrupted,
and [write the earlier value back afterwards](../../../doc/troubleshooting/android-svc-power-stayon-false-turns-off-the-phones-own-stay-awake-setting.md).

## The charging job measures with several threads (2026-12-25)

**Written by Claude**,
from the project's decision D173 (`../design/decisions.md`):
several threads measure "even when music is playing.",
except while another app is visible,
since the exemption is "when our app is in the foreground" "...and is the only app visible.".
The text before this section stands as it was written;
where it says the low-priority job is for a few new files,
this section replaces it.
The owner has not reviewed this section.

### Why

Android lets a `dataSync` foreground service of an app targeting API 35 or newer
[run for 6 hours in 24](https://developer.android.com/develop/background-work/services/fgs/timeout#timeout-behavior)
(Android 15 and newer;
the count starts again when the person brings the app to the front).
The project supports about a million songs,
so the charging job has to carry a real share,
and with one thread it measured about 14 a minute.

### What the jobs do now

- One thread for every core (`availableProcessors`),
  all at nice 9 (`SEVERAL_MEASURE_PRIORITY`),
  while nobody uses the phone,
  with or without music.
- The same while the player is in front and the only app visible.
- One thread at Android's thermal status `THERMAL_STATUS_MODERATE` or above,
  and one thread otherwise.
- The visible service (`PeakSweepService`) asks the same function for its worker count and measures with
  `max(2, cores / 2)` threads under the same rules.
- The count is asked again before each song,
  and a thread that sits out asks every two seconds,
  so it changes during a run.
  A song that is being measured is finished first.

"Nobody uses the phone" is what Android tells an app without a permission:
the device is not interactive (`PowerManager.isInteractive`),
or the lock screen is up (`KeyguardManager.isKeyguardLocked`).
An unlocked phone left lit counts as used.

"The only app visible" is the player's screen resumed,
topmost (Android 10 and newer),
not in multi-window mode (split screen and windows of their own),
with one display listed.
A second display gives one thread,
because the player cannot see what it shows.
**Android does not tell an app that another app's small video window lies over it**,
so the job then measures with several.
The notification shade and a voice assistant's sheet over the player are not told apart either.

The thermal status comes from `PowerManager.getCurrentThermalStatus`,
which Android 10 and newer answer without a permission;
Android before 10 reports no thermal status and heat never lowers the count there.
The status is asked with the other questions (`severalMayMeasure` in `PlayerInFront.kt`),
so it also changes the count during a run.

### What is heard goes first

The native library orders both jobs' measuring reads (`rust/src/measuring_reads_take_turns.rs`):
no measuring read starts while the playing song is read,
and only one measuring read is out at a time.
A playing song's read therefore waits behind one measuring read at most,
as with one thread.
The tests count this on an imitated drive that serves one read after another,
also with a second song starting while the first is held,
and show that without the turns the song waits behind the readers.
It does not order the provider's other calls (opening a file,
asking its size),
which several threads now make side by side.

Both jobs' threads ask for their turns
(`letMeasuringReadsGiveWay` in `MeasuringSweepThreads.kt`),
so the visible service's reads wait behind the playing song and one another as the charging job's do.

### The threads' priority

One maker (`measuringSweepDispatcher` in `MeasuringSweepThreads.kt`) makes every measuring thread of either job.
What decides the number of threads decides their priority too,
asked in the same place before each song:
`severalMayMeasure` (`PlayerInFront.kt`) sets a `MeasuringSweepThread`'s priority from its own answer whenever it is
asked,
and both jobs ask it at the seat before each song and again on the thread that measures
(`warmTrackBlocking` in `PeakMeasurer.kt` and `MusicFolderMeasuring.measure`):

- Several threads may measure (`severalMayMeasure`):
  nice 9,
  one step above `Process.THREAD_PRIORITY_BACKGROUND`
  (10),
  named `SEVERAL_MEASURE_PRIORITY`.
  It yields to what draws (`THREAD_PRIORITY_DEFAULT`, 0) and to what plays by its weight,
  and it is not put among the background threads.
- One thread measures (another app is in use,
  or the phone is hot):
  `Process.THREAD_PRIORITY_LOWEST` (nice 19).

Nice 9 itself was not measured on the phone yet;
the session that started this work measures it on the owner's Pixel 6.

The phone's figures behind the rule (measured on the owner's Pixel 6,
fifteen minutes each,
in "Measured results"):

- `THREAD_PRIORITY_DEFAULT`,
  4 threads:
  130.9 songs a minute.
- `THREAD_PRIORITY_LOWEST`,
  4 threads:
  55.5 songs a minute.
- `THREAD_PRIORITY_LOWEST`,
  8 threads:
  96.7 songs a minute.

Thread priority is the dominant lever there:
nice-19 threads were kept on the four small cores,
so a visible sweep at the lowest priority took 71 minutes for a library that took 30 at default priority.
The earlier sentence that the lowest priority runs at full speed when nothing else wants the processor is wrong
for that phone and is withdrawn.

### Where the background group begins in Android's source

Android 8.0 to 12 put a thread into the background scheduling policy at `pri >= ANDROID_PRIORITY_BACKGROUND`,
which is 10 (`android.os.Process.THREAD_PRIORITY_BACKGROUND`,
10,
beside `THREAD_PRIORITY_DEFAULT` 0 and
`THREAD_PRIORITY_LOWEST` 19,
[`Process.java` lines 346 to 371](https://android.googlesource.com/platform/frameworks/base/+/refs/tags/android-12.0.0_r1/core/java/android/os/Process.java#346)):

- [Android 8.0.0 r1 `libutils/Threads.cpp` lines 304 to 307](https://android.googlesource.com/platform/system/core/+/refs/tags/android-8.0.0_r1/libutils/Threads.cpp#304):
  `if (pri >= ANDROID_PRIORITY_BACKGROUND)` calls `set_sched_policy(tid, SP_BACKGROUND)`;
  the `else if (getpriority(PRIO_PROCESS, tid) >= ANDROID_PRIORITY_BACKGROUND)` branch calls
  `set_sched_policy(tid, SP_FOREGROUND)`,
  so a thread going back up from 10 or above is taken out of the
  background policy again.
  `libutils/Threads.cpp` lines 81 to 86 do the same for a newly created thread.
- [Android 10.0.0 r1 `libutils/Threads.cpp` lines 299 to 308](https://android.googlesource.com/platform/system/core/+/refs/tags/android-10.0.0_r1/libutils/Threads.cpp#299):
  the same test and both branches;
  [`core/jni/android_util_Process.cpp` lines 506 to 524](https://android.googlesource.com/platform/frameworks/base/+/refs/tags/android-10.0.0_r1/core/jni/android_util_Process.cpp#506)
  hands `Process.setThreadPriority` to it.
- [Android 12.0.0 r1 `libutils/Threads.cpp` lines 305 to 321](https://android.googlesource.com/platform/system/core/+/refs/tags/android-12.0.0_r1/libutils/Threads.cpp#305):
  `pri >= ANDROID_PRIORITY_BACKGROUND` sets the task profile `SCHED_SP_BACKGROUND`,
  and `curr_pri >= ANDROID_PRIORITY_BACKGROUND` sets the process's foreground policy profile again;
  [`task_profiles.json` lines 596 to 598 and 620 to 622](https://android.googlesource.com/platform/system/core/+/refs/tags/android-12.0.0_r1/libprocessgroup/profiles/task_profiles.json#596)
  gives `SCHED_SP_BACKGROUND` the `HighEnergySaving` profile (which joins the `cpu` cgroup `background`,
  lines 57 to
  66) and `CPUSET_SP_BACKGROUND` the `ProcessCapacityLow` profile,
  which joins the `background` cpuset (lines 307 to 318 of that file).
  Going back up is therefore a call out of that profile.
- [Android 14.0.0 r1 `libutils/Threads.cpp` lines 299 to 315](https://android.googlesource.com/platform/system/core/+/refs/tags/android-14.0.0_r1/libutils/Threads.cpp#299),
  [Android 16.0.0 r1 lines 313 to 322](https://android.googlesource.com/platform/system/core/+/refs/tags/android-16.0.0_r1/libutils/Threads.cpp#313)
  and
  [main lines 313 to 322](https://android.googlesource.com/platform/system/core/+/refs/heads/main/libutils/Threads.cpp#313):
  `androidSetThreadPriority` only calls `setpriority(PRIO_PROCESS, tid, pri)`;
  it no longer switches policy or cpuset,
  so a thread keeps the group it had and 10 is no longer a border
  in that call.
  Android 16's `android_util_Process.cpp` lines 565 to 583 only checks the guarded-thread rule
  and calls it.

10 is the border where the source has one (Android 8 to 12),
and 9 sits one step above it;
that is the constant `SEVERAL_MEASURE_PRIORITY = 9`.

### The service and the job

They take one turn (`SweepTurn.kt`),
so they never measure side by side and never write the ledger over each other.
A job that finds the service measuring does nothing that time.
A service that starts while the job measures waits for the songs in hand,
and the job takes no further one.
A sweep the person paused keeps the turn,
so the job measures nothing while it stays paused.

### Storage that is slower with several readers

Both jobs read with a fixed number of threads and do not deal with this;
the measurements below were taken before the visible service took the same turns as the job.
On imitated storage (eight files of 32 pieces,
3 ms a piece):

- a drive that serves one read after another and pays 6 ms to change files:
  one reader 1100 ms,
  four readers 2323 ms;
- the same drive without the 6 ms:
  1051 ms and 784 ms;
- a provider that serves reads side by side:
  782 ms and 195 ms.

These are one run of a model,
not of a card or a cloud provider.
The turns keep one read out at a time,
but the pieces come from several files,
so on a drive that pays to change files it pays as the four readers do,
and on a provider that serves side by side it gains nothing.
Proposed and not built:
the desktop player's count of readers that follows the rate
(`../desktop-app/src/measure/how_many_readers.rs`),
for both the job and the service.

### Heat and memory

Both jobs ask Android's thermal status and let one thread measure at `THERMAL_STATUS_MODERATE` or above.
In the benchmark in this page the rate held flat after its second minute while the processor throttled itself,
so that count is a choice to spare the phone heat,
not a claim that several threads had stopped helping on their own.
Each decoder's memory is native,
outside the Java heap;
the read-ahead of measured files stays within the share of the memory limit for track levels that it had.
Several decoders at once on the largest files were not measured.

### The playing song

The visible sweep does not leave the playing song out,
nor measure it from the bytes in memory as the desktop player does
(`../desktop-app/src/truepeak.rs` joins the read-ahead's held file by path).
When the playing song's exact level is not yet cached,
the sweep opens its own descriptor and reads the whole file again to measure it,
beside the engine's read-ahead that holds the same file whole in memory (`rust/src/engine.rs`).
That is the file read twice while it plays.
Neither change is small on Android:
leaving the song out needs the service to learn which track plays,
which no process-wide holder gives it today,
and would leave that song's exact level unmeasured until it stops;
measuring from the held bytes needs the engine's held file reachable from the measuring call,
which today receives only a fresh descriptor.

### What it brings

Worked out from the rates in this page,
not measured:
the job before 14 songs a minute,
after 96.7 (eight threads at the lowest priority),
the service 130.9.
Assumed:
the phone charges 8 hours a night unused,
and the periodic job measures at most 10 of every 15 minutes of it.

With charging alone,
nights until all is measured,
before and after:

- 4,000 songs:
  less than one night either way (about 290 and 41 minutes of the job's work).
- 100,000 songs:
  22 and 3.2.
- A million songs:
  223 and 32.

With the service measuring 1 hour a day besides,
days:

- 100,000 songs:
  8.1 and 2.6.
- A million songs:
  81 and 26.

With the service using all its 6 hours a day besides:

- 100,000 songs:
  1.9 and 1.3.
- A million songs:
  19 and 13.

The benchmark ran with the device awake.
How fast the job is with the screen off or locked,
where Android may hold background threads tighter,
only a phone can show.
