# What a person still feels of the measuring

**Written by Claude**,
from the code and tests read on 2026-12-25.
The owner has not reviewed this page and may overrule any point.
The figures follow in a later revision;
until then each felt place rests on the tests named here,
not on a measurement.

## What a person feels

What the owner asked for on 2026-12-23:
"Everything,
in the bg,
and 'on a phone it also slows down what you want to hear'
- not necessarily true if we are smart."
D173 adds:
  several threads may measure while the phone is in use by the player,
and music never lowers that number,
because what is heard is read and decoded first.
The places a person can still feel the measuring,
worst first:

1. **A gap in the music while an Android foreground service measures.**
   The service runs at default priority with half the cores
   and its reads take no turns behind playback.
   Smallest mend:
   have `foregroundSweepDispatcher` threads give way before a measuring read,
   as the charging job's threads already do with `letChargingReadsGiveWay`.
2. **A slow start on Android when an unmeasured song is tapped.**
   Its gain resolves on another thread while the engine reads the same file,
   and a folder-file estimate reads a FLAC whole again for probe inputs.
   Smallest mend:
   feed the probe inputs from the read-ahead bytes the decoder already has,
   as desktop's `truepeak.rs::inputs_from_held` does.
3. **A click that waits on desktop while the current-track worker measures.**
   That worker runs at normal priority.
   This place is a guess until measured.
   Smallest mend:
   lower its thread to idle priority after its first slice.
4. **A slower first measuring on a card that pays for every file change.**
   Android's charging job reads several files at once;
   on the imitated card four readers took 2,323 ms where one took 1,100 ms.
   Smallest mend:
   port `how_many_readers.rs::ReaderCount` to Android's sweeps,
   or keep one reader on removable storage.
5. **A warm phone on battery while the player is open.**
   The foreground service has no charging rule,
   and Android asks no thermal status.
   Smallest mend:
   cut the service to one thread above `THERMAL_STATUS_LIGHT`.
6. **A cloud library downloaded while the app runs.**
   D165 already accepted this download;
   a quit can still leave a process stuck in a kernel read of the cloud mount.
   Smallest mend:
   stop starting new measuring reads as soon as quit begins.

## Who goes first

### On the processor

- Desktop's sweep coordinator and workers drop to the operating system's idle class
  (`desktop-app/src/measure/thread_idle_priority.rs::lower_current_thread_to_idle`,
  called in `measure.rs::run_sweep` and `run_worker`).
- Desktop's engine asks rtkit for nice -10
  (`desktop-app/src/thread_priority.rs::raise_current_thread_for_decode`),
  while `peak_swap.rs::spawn_current_track_measurement` runs at normal priority.
- Android's charging job uses one thread per processor at `THREAD_PRIORITY_LOWEST`
  while nobody uses the phone or the player is alone in front,
  and one thread otherwise
  (`ChargingSweepThreads.kt`,
  `PlayerInFront.kt::severalMayMeasure`,
  `BackgroundSweepRun.kt`;
  `ChargingSweepWorkersTest.kt` cases named by screen and front state).
- Android's foreground service uses `max(2, availableProcessors / 2)` threads
  at `THREAD_PRIORITY_DEFAULT`
  (`PeakMeasurer.kt::FOREGROUND_SWEEP_WORKERS`).
- Both cache actors answer screen reads before writes and background fill
  (`peakcache_service/scheduling.rs::NextWork`,
  `service_run_next_work.rs::next_work`).

### On the drive

- Desktop has one sign,
  what is heard goes first
  (`what_is_heard_goes_first.rs::HeardFirst`),
  raised by opening,
  seeking and read-ahead
  (`controller_audio_source_installation.rs::load_current`,
  `controller_audio_playback.rs::seek`,
  `read_ahead.rs::raise_the_sign_of_what_is_heard`).
  Every measuring read waits on it and on its turn
  (`measure/paced_reads.rs::PacedFile::read`,
  `measure/reading_turns.rs::Turn::wait_to_read`),
  so music waits behind at most one small piece
  (`drive_in_memory_tests.rs::nothing_more_is_asked_for_while_something_is_to_be_heard_and_the_sweep_goes_on_after`).
- Desktop's folder walk asks several folders ahead,
  stops while the sign is raised,
  and asks more than two only while no song file is open
  (`folders_read_ahead.rs::may_ask`;
  `folders_read_ahead_tests.rs::a_trial_of_four_waits_while_a_song_file_is_open`).
- Android's charging job takes turns:
  no measuring read starts while the playing song is read,
  and one measuring read is out at a time
  (`measuring_reads_take_turns.rs::ReadingTurns::take`),
  held by `measuring_reads_take_turns_tests.rs`
  with `a_song_waits_behind_one_measuring_read_at_most_with_one_reader_and_with_several`.
  The foreground service's reads take no turns
  (`ChargingSweepThreads.kt::letChargingReadsGiveWay` names only `ChargingSweepThread`).

### Threads and read-ahead

- Desktop starts with one reader and doubles while the rate rises by a quarter
  of what the added readers would bring,
  up to one per logical core,
  dropping when the rate falls
  (`measure/how_many_readers.rs::ReaderCount`,
  held by `how_many_readers_tests.rs`).
  It spawns twice as many threads as workers,
  capped by track count (`measure.rs::run_sweep`).
  A reader silent for 10 s stops counting (`measure/reading_turns.rs::STALLED_AFTER`).
- Desktop reads the playing file in 128 KiB pieces into memory,
  closes it when whole,
  then fetches the next track
  (`read_ahead.rs::ReadAhead::play`,
  `keep_next`,
  `fetch_next`;
  `read_ahead_tests.rs::the_next_track_is_whole_before_it_is_asked_for_and_needs_no_drive_then`,
  `a_measurement_finds_the_held_bytes`).
- Android reads only the playing track ahead
  (`engine.rs::Engine::load`,
  `read_ahead.rs::hold`;
  `engine_tests.rs::a_track_in_memory_whole_needs_its_folder_no_more_and_plays_to_its_end`),
  and measured files take room from the same budget and close early
  (`read_ahead.rs::for_measuring`,
  `read_ahead_tests.rs::a_track_being_measured_is_closed_once_it_is_in_memory_whole`).
- Both read metadata two screens ahead and one behind
  (`peakcache_service/read_ahead.rs::plan_visible`,
  `service_actor_read_ahead_window.rs::read_ahead_ranges`).

### Battery, slow card, hard disk, cloud

- Desktop has no power-source check anywhere:
  it measures on battery as on mains while the app stays open.
- Android's charging job requires charging (`PeakSweepScheduler.kt::enqueue`),
  but the foreground service starts after a library load or rescan with no charging rule
  (`PlaybackService.kt` calls `PeakSweepService.startIfNeeded`),
  and no thermal status is asked.
- On a slow card Android closes a measured file once whole,
  so the card can leave;
  its foreground service reads still compete with playback.
  Desktop keeps a measuring file open until its decode ends
  (`files_on_the_drive.rs::Counted`).
- On a hard disk desktop's reader search settles at one,
  and the walk's trial of four waits while a song file is open
  (bench:
  110 to 113 ms longest song wait against 316 ms without).
- On a cloud folder D165 measures every file,
  and D158 bounds a quit,
  yet a thread in a kernel read of a cloud mount can outlive the window
  (earlier audit:
  20 s,
  105 s and 0.3 s on different cloud modes).

### What is read twice

- Desktop probes a header length when a row has none
  (`measure_peek.rs::finish_peek` calls `duration_probe.rs::probe_duration_secs`),
  then decodes the file for the sweep;
  the README records each uncached Ogg/Opus opened twice.
- Android folder-file measuring reads the file to decode,
  reads it whole again for FLAC probe inputs when estimating
  (`service_jni_support.rs::probe_inputs_from_fd`),
  and reads head and tail again for content identity
  (`service_jni_support.rs::content_id_from_fd`).
  `resolve_and_cache` reads head and tail and then decodes the whole file.
- Android's start gain runs on IO threads (`NormalizationGainResolver.kt::resolve`)
  while the engine reads the same file ahead,
  because Android does not share held bytes with measuring;
  desktop's `decode.rs::open` joins a held file.

## What is missing on one app

- Desktop has the next-track read ahead and skips the playing track in the sweep
  (`measure.rs::run_sweep`).
  Android has neither:
  its sweep plans the playing track too,
  and it reads only the playing track ahead.
- Android's foreground service reads do not wait behind the playing song.
- Desktop asks several folders ahead (`folders_read_ahead.rs`);
  Android's walk reads one folder at a time (`SafTreeSource.kt::query`).
- Desktop has no battery rule and its current-track worker runs at normal priority.
- Desktop closes a measured file after decode;
  Android reads it into memory first so a card can leave.

## What was measured

The figures follow in a later revision of this page:
click-to-first-sound with and without a level,
underruns over ten minutes,
and the longest engine-thread turn,
each in turns on the machine's own disk,
the imitated hard disk,
the slow card and the distant share.
