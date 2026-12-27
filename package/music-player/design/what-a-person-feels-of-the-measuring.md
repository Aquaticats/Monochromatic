# What a person still feels of the measuring

**Written by Claude**,
from the code and tests read on 2026-12-25
and a measurement on a rented machine the same day.
**Revised by Claude** on 2026-12-25:
the tapped song's estimate and measuring take the held bytes.
**Revised by Claude** on 2026-12-25T22:09:28+00:00:
item 3 now states the turns that keep one song's pieces together on the card,
and the Android native tests that hold it.
The owner has not reviewed this page and may overrule any point.

## What a person feels now

On the desktop,
the measurement found no felt cost of measuring beside the music:
no gap in the sound and no underrun on the machine's own disk,
the imitated hard disk,
the slow card or the distant share,
while 209,
142,
323 and 145 songs were measured in the same window;
a click on a song sounded within 64 ms while measuring on the three local storages,
on the fast disk some 20 ms later than without,
which nobody hears;
and the longest turn of the engine thread was not longer with measuring
except by 1.8 ms on the fast disk,
where both were under 7 ms.
The desktop's current-track worker at normal priority,
the third place in the earlier draft,
showed no felt cost and asks for no change.
On Android the visible measuring gives way to the music,
and the next song is read ahead into memory.
On a Pixel 6 the music had no underrun while 130 songs a minute were measured beside it;
the version before measured 128 beside music.
With the player in front and no music it measured 160 a minute,
where the version before measured 129.
A press on Next started the song from memory in six of six presses,
two of them right behind a repeat.
**Written by Claude**,
from trials with the owner's phone on 2026-12-25.

## The figures

Five turns each,
measuring and without measuring by turns on one machine.
The click times are given as their range;
the ratio is the median of the pair ratios with its range.

- Machine's own disk (fast,
  ext4):
  with measuring 54 to 64 ms (five clicks:
  54,
  56,
  59,
  60,
  64),
  without measuring 31 to 57 ms (31,
  35,
  41,
  57,
  and one click not detected, -1).
  The median ratio per pair is 1.53,
  spread 0.95 to 2.06
  over the four detected pairs.
  So a click is some 20 ms later while measuring,
  in three of four pairs.
- Imitated hard disk:
  with measuring 30 to 60 ms (30,
  36,
  36,
  39,
  60),
  without measuring 53 to 467 ms (53,
  64,
  70,
  71,
  467).
  Median ratio 0.56,
  spread 0.06 to 1.13.
  No difference seen:
  one 467 ms click sets the spread;
  a difference would have to exceed that 414 ms span to show.
- Imitated slow card:
  with measuring 32 to 56 ms (32,
  34,
  44,
  48,
  56),
  without measuring 79 to 103 ms (79,
  81,
  83,
  87,
  103).
  Median ratio 0.43,
  spread 0.39 to 0.64.
  The measuring arm was faster in every pair,
  the opposite of a slow-start cost;
  the order of arms or the cache may explain it,
  so it shows no cost.
- Imitated distant share (SMB):
  with measuring 645 to 1,107 ms (645,
  751,
  760,
  956,
  1,107),
  without measuring 943 to 1,147 ms (943,
  1,125,
  1,134,
  1,134,
  1,147).
  Median ratio 0.67,
  spread 0.56 to 1.17.
  No difference seen:
  the ranges overlap and the spread crosses 1.
  In the five measuring click arms the sweep log did not show a sweep started,
  so these clicks do not show measuring beside the music on the share;
  the share's own round trips dominate the times.

Underruns and gaps,
seven minutes of music on disk,
hard disk and card,
ten minutes on the share,
with measuring against without:

- The output counted zero underruns in both arms on every storage.
- The recording found no gap:
  every 10 ms block sounded,
  42,000 blocks on the three seven-minute runs and 60,000 on the ten-minute run.
- Songs measured in the same window:
  209 on the disk,
  142 on the hard disk,
  323 on the card,
  145 on the share.
  The without-measuring arm measured 0,
  0,
  0 and 10 songs;
  on the share ten songs were still measured in its without arm.
- No difference seen,
  and the smallest difference that would have shown
  is one underrun,
  or one silent 10 ms block.

The longest turn of the engine thread,
from the instrumented engine's
ten-second windows:

- Disk:
  6.9 ms with measuring against 5.1 ms without,
  ratio 1.35.
- Hard disk:
  16.8 ms against 26.0 ms,
  ratio 0.64.
- Card:
  4.4 ms against 48.3 ms,
  ratio 0.09.
- Distant share:
  718 ms against 1,086 ms,
  ratio 0.66.
- Turns at or over 20 ms:
  0 against 0,
  0 against 1,
  0 against 1,
  14 against 11.
- One pair per storage,
  so no spread;
  the share's own stall is the largest
  turn in both arms,
  not a measuring cost.

## How the figures were taken and what they do not show

- The machine was rented on Google Cloud:
  8 vCPUs,
  32 GiB,
  spot,
  running Ubuntu with the release desktop app and nested compositor built there.
- The sound went to a PipeWire null sink:
  a silent output device.
  What was recorded was that sink's monitor;
  no loudspeaker or room was heard.
- The three storages were imitated by `package/imitated-storage`:
  a hard disk model with seeks,
  a card model at 10 MB/s,
  an SMB share over a 90 ms loopback round trip.
  These are models,
  not the owner's drive,
  card or network.
- The engine's longest turn came from a counter compiled into the throwaway
  build only and logged every 10 s;
  it does not include macro work without
  a turn,
  and the turn counter counts a park as a turn.
- The arms are in turns on the same machine,
  five clicks each
  and one long pair for underruns and turns per storage.
- The share's measuring click arms had no sweep started in their logs,
  and its without arm measured ten songs while playing;
  those share gaps and turns are therefore not a clean measuring comparison.
- The disk's second without-measuring click was not detected (-1);
  the disk's ranges use the four detected clicks.
- Nothing here measured a phone,
  a real slow card,
  a real cloud folder,
  a spinning disk or a loud output.

## The ranked list now

1. **A gap in the music while an Android foreground service measures.**
   Mended on 2026-12-25:
   its threads run at a lower priority than the music (nice 9),
   and its reads take turns behind what is heard
   (`rust/src/measuring_reads_take_turns.rs`).
   On a Pixel 6 no underrun was counted.
2. **A slow start on Android when an unmeasured song is tapped.**
   The estimate now takes the bytes the engine holds or is reading:
   the engine lists its held playing and next files by device,
   inode,
   size and time
   (`read_ahead_held_file.rs`),
   and a second open of the same unchanged file reads those bytes
   for the probe inputs
   (`service_jni_support.rs::probe_inputs_from_fd`),
   and for the measuring openers
   (`decode.rs::open_borrowed_fd`,
   `open_borrowed_fd_for_measuring`).
   A file the engine does not hold,
   or one changed meanwhile,
   reads only the prefix its probe needs through its descriptor.
   The probe reads only what `probe_inputs_from_bytes` needs:
   at most ten bytes for an MP3 or an Opus file,
   the ten-byte ID3v2 header and four bytes after its tag and footer for an ID3-prefixed file,
   and four bytes `fLaC` for a FLAC's lossless provenance.
   FLAC bones need the whole stream's frame walk,
   so a FLAC still being read gives the lossless bucket without bones
   (10% coverage instead of the 7% bones dial),
   and that estimate may differ from the whole-file one;
   once the held FLAC is whole in memory its bones come from memory
   and the numbers match the whole file.
   The estimate never waits for the whole file.
   On the crate's imitated slow drive (3 ms a read),
   a tapped song without a level asked the drive for 2,000,088 bytes before and 1,000,044 after;
   the first sound took 56.656,
   7.536 and 7.522 ms before and 7.487,
   7.537 and 7.483 ms after,
   and the first estimate 53.445,
   74.027 and 74.739 ms before and 3.220,
   3.267 and 6.410 ms after,
   three runs each.
   No phone figures here.
3. **A measuring reader keeps its song's turn on a card that pays for every file change.**
   Android's charging job reads several files at once;
   an earlier imitated-card run took 2,323 ms with four readers against 1,100 ms with one.
   Now a reader keeps the drive while it keeps asking for the next piece of its song,
   and lets another reader go when it has not asked for a moment,
   when its song is whole in memory,
   or when it ends or fails
   (`measuring_reads_take_turns.rs::TakingTurns`).
   What is heard still goes before every measuring read and waits behind one piece at most.
   On the crate's imitated card model,
   eight songs of 32 pieces at 3 ms a piece and 6 ms a change of file,
   after three rounds in turns:
   four readers took 875.8 ms against 875.2 ms for one (median ratio 1.001),
   and before the change 2.279 s against 875.1 ms (median ratio 2.604),
   where the before arm is the same card with one turn per read.
   On the crate's fast drive that answers at once with an 8 ms decoder between pieces,
   after three rounds in turns:
   four readers took 520.0 ms against 516.8 ms before (median ratio 1.006),
   and one took 2,066.3 ms.
   On a fast drive with pieces back to back,
   file changes fell from 256 to 8 for the same eight songs.
   Music asked for in the middle waited behind at most one measuring read,
   and at most one measuring read ran while the playing song was read
   (`music_asked_for_in_the_middle_waits_behind_one_piece_at_most`).
   A hanging reader,
   one that ends early and one whose memory is full:
   each lets the others go on and keeps its song's pieces together.
   **Written by Claude**,
   from the crate's tests on a rented machine on 2026-12-25;
   no phone figures are given.
   The tests in that file are:
   `pieces_of_one_song_follow_each_other_with_four_readers`,
   `the_card_costs_no_more_with_four_readers_than_with_one_after`,
   `a_fast_drive_with_a_decoder_that_needs_time_keeps_four_readers_as_fast_as_before`,
   `music_asked_for_in_the_middle_waits_behind_one_piece_at_most`,
   `a_hanging_reader_keeps_nobody_from_reading`,
   `a_reader_that_ends_early_lets_the_others_go_on`
   and `a_reader_whose_memory_is_full_lets_the_others_go_on`
   in `package/music-player/android-app/rust/src/measuring_reads_keep_the_drive_tests.rs`.
4. **A warm phone on battery while the player is open.**
   From `THERMAL_STATUS_MODERATE` on the app measures with one thread (`PlayerInFront.kt`);
   on a Pixel 6 that was 34 to 71 songs a minute.
   The foreground service has no charging rule.
5. **A cloud library downloaded while the app runs.**
   D165 already accepted this download.
   A quit now raises one shared quit sign as soon as the quit is asked for
   (`desktop-app/src/engine_quit_from_any_thread.rs::EngineQuit::quit` calls
   `desktop-app/src/sweep_gate.rs::SweepGate::close`),
   and every new measuring read checks that sign before it starts:
   the next piece of a song (`desktop-app/src/measure/reading_turns.rs::Turn::wait_to_read`,
   `desktop-app/src/measure/paced_reads.rs::PacedFile::read`),
   the next song (`desktop-app/src/measure.rs::run_worker`,
   `desktop-app/src/measure/one_track.rs::measure_one`),
   the next folder of the walk (`desktop-app/src/folders_read_ahead.rs::Shared::is_over`,
   `desktop-app/src/folder_listing.rs::read_folder_listing_telling`),
   the next song read ahead (`desktop-app/src/read_ahead.rs::fresh`,
   `desktop-app/src/files_on_the_drive.rs::Counted`),
   and the header reads of the list (`desktop-app/src/duration_probe.rs::probe_audio_header`,
   through `desktop-app/src/files_on_the_drive.rs::refuse_while_the_drive_leaves`).
   A read already in the kernel cannot be called back;
   what was measured until then and the place stay as they were,
   and the quit keeps the waits it already had.
   Held by tests over the crate's own imitated drives:
   `measure/drive_in_memory_tests::a_quit_in_the_middle_of_a_long_song_starts_no_more_reads`,
   `folders_read_ahead_tests::a_quit_while_folders_are_walked_starts_no_next_folder`,
   `read_ahead_tests::a_quit_starts_no_next_song_read_ahead`,
   `measure_peek_tests::a_quit_starts_no_header_read_of_the_list`,
   `files_on_the_drive_tests::a_quit_refuses_every_open_file_read_and_folder_listing`,
   `controller_quit_tests::a_quit_keeps_the_levels_measured_until_then_and_the_place`,
   `engine_quit_tests::a_quit_on_a_drive_that_answers_ends_within_the_waits_it_had`
   and `engine_quit_tests::a_drive_that_hangs_in_one_read_ends_the_process_in_time`.
   This is **written by Claude**.

The desktop's current-track worker at normal priority is off this list:
the figures ask for no change.

## Who goes first

### On the processor

- Desktop's sweep coordinator and workers drop to the operating system's idle class
  (`desktop-app/src/measure/thread_idle_priority.rs::lower_current_thread_to_idle`,
  called in `measure.rs::run_sweep` and `run_worker`).
- Desktop's engine asks rtkit for nice -10
  (`desktop-app/src/thread_priority.rs::raise_current_thread_for_decode`),
  while `peak_swap.rs::spawn_current_track_measurement` runs at normal priority.
- Android's charging job uses one thread per processor while several may measure
  (nobody uses the phone or the player is alone in front) and one thread otherwise
  (`MeasuringSweepThreads.kt`,
  `PlayerInFront.kt::severalMayMeasure`,
  `BackgroundSweepRun.kt`;
  `ChargingSweepWorkersTest.kt` cases named by screen and front state),
  at nice 9 while several measure and `THREAD_PRIORITY_LOWEST` otherwise
  (`MeasuringSweepThreads.kt::takeMeasuringSeat`).
- Android's foreground service uses `max(2, availableProcessors / 2)` threads
  (`PeakMeasurer.kt::FOREGROUND_SWEEP_WORKERS`),
  at the same priorities through `takeMeasuringSeat`.
  [The decision page](../android-app/DECISION.peak-sweep-parallelism.md#what-the-jobs-do-now)
  has the measurements and source lines.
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
  and one measuring reader asks the drive at a time,
  keeping the drive while it asks for its song's pieces
  and letting another reader go after a moment without an ask,
  when its song is whole,
  or when it ends or fails
  (`measuring_reads_take_turns.rs::TakingTurns`).
  `measuring_reads_take_turns_tests.rs` holds the turns,
  with `a_song_waits_behind_one_measuring_read_at_most_with_one_reader_and_with_several`.
  `measuring_reads_keep_the_drive_tests.rs` holds the kept pieces.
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
  and a second open of the same unchanged file the engine holds takes its held bytes
  for the probe inputs,
  the content identity's head and tail,
  and both measuring openers
  (`read_ahead_held_file.rs`,
  `service_jni_support.rs::probe_inputs_from_fd`,
  `decode.rs::open_borrowed_fd`,
  `open_borrowed_fd_for_measuring`).
  A file the engine does not hold reads only its probe prefix
  (the whole file only when it is FLAC)
  and reads head and tail for content identity.
- Android's start gain runs on IO threads (`NormalizationGainResolver.kt::resolve`)
  while the engine reads the same file ahead,
  and its probe inputs find the engine's held bytes by the open file's identity;
  desktop's `decode.rs::open` joins a held file.

## What is missing on one app

- Desktop reads the next track ahead and leaves the playing track out of the sweep
  (`measure.rs::run_sweep`).
  Android reads the playing track and the next track ahead into memory
  (`NextTrackAhead.kt`,
  `RustEngine.kt::prepareNext`,
  `tryOpenNext`,
  `rust/src/read_ahead.rs`),
  while its sweep still plans the playing track too
  (`PreparedSweep.kt`,
  `PeakSweepService.kt`).
- Desktop's measuring reads wait behind what is heard
  (`what_is_heard_goes_first.rs::HeardFirst`,
  `measure/paced_reads.rs::PacedFile::read`).
  Android's foreground service and charging job now both take turns behind the playing song
  (`MeasuringSweepThreads.kt::takeMeasuringSeat`,
  `PeakMeasurer.kt::warmTrackBlocking`,
  `rust/src/measuring_reads_take_turns.rs`,
  `rust/src/read_ahead_source.rs::for_measuring`).
- Desktop asks several folders ahead (`folders_read_ahead.rs`);
  Android's walk asks four folders ahead (`SafTreeSource.kt::query`,
  `FolderWalkAhead.kt`,
  `FOLDER_ASKERS`) of a provider that is not the device's own storage,
  and one of that storage (`folderAskersOf`),
  where four gained nothing on a Pixel 6
  (9.0 s to 16.6 s in six walks,
  8.5 s to 10.8 s with one the day before).
  Four is fixed by measurement:
  on 400 folders at 30 ms over a provider serving many calls at once,
  four askers took 0.255 (0.249 to 0.256) of one asker's time,
  and on 10,000 flat folders at 1 ms 0.264 (0.263 to 0.267);
  four bounds the answered cursors held to four.
- Desktop has no battery rule and its current-track worker runs at normal priority
  (`measure.rs::run_sweep`,
  `peak_swap.rs::spawn_current_track_measurement`).
  Android's charging job requires charging (`PeakSweepScheduler.kt::enqueue`),
  the foreground service starts after a library load or rescan with no charging rule
  (`PlaybackService.kt` calls `PeakSweepService.startIfNeeded`),
  and its thermal status lowers measuring to one thread from `THERMAL_STATUS_MODERATE`
  (`PlayerInFront.kt::severalMayMeasure`).
- Desktop keeps a measured file open until its decode ends
  (`files_on_the_drive.rs::Counted`,
  `measure/one_track.rs::measure_one`).
  Android keeps a measured file in memory when it fits the room left beside the heard files,
  closing the drive file once it is whole
  (`rust/src/read_ahead_source.rs::for_measuring`,
  `rust/src/read_ahead_tests.rs::a_track_being_measured_is_closed_once_it_is_in_memory_whole`),
  and reads the file itself to the end when it does not fit.

**Written by Claude**,
from the source read on 2026-12-25.
