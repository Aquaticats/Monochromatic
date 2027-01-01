# Music player desktop: the sound on a thread of its own

Status:
unapproved and non-final.
Written by a Pi run on 2026-12-23T23:21:56-05:00,
on branch `docs/music-player-desktop-the-sound-on-a-thread-of-its-own`.
It answers the request to design the desktop player's sound path on a thread of its own.
No product code was written,
and no part of this design was built or measured.
Evidence in this document is marked in one of three ways:
Read names a checked source file and line,
Measured names a recorded run and where its numbers came from,
and Concluded names this document's judgement rather than a fact from code or measurement.

## What is true today

Read (`package/music-player/desktop-app/src/engine.rs:1025-1381`):
one engine worker thread runs `engine::run`.
That loop drains every queued `Command` through `Controller::handle_command`
(`engine.rs:1176-1202`,
`controller/command_dispatch.rs:46-361`),
then polls restore and music-folder events,
polls measurements,
pumps one decoded block into the ring through `Controller::pump_audio`
(`engine.rs:1315-1345`),
ticks the audible clock and track boundary through `Controller::tick_playback`,
reports output underruns once a second,
and parks when no work ran (`engine.rs:1374-1378`).
The same thread therefore both answers the window and feeds the speakers.

Read (`package/music-player/desktop-app/src/controller.rs:235-250` and `:274-530`):
`Controller` owns all mutable playback state:
`output`,
`source`,
`producer`,
`spec`,
`playing`,
`volume`,
`gain_change`,
`clock`,
`staged`,
`pending`,
`pending_pos`,
and its library and queue state.
Read (`controller_audio_playback.rs:489-737`):
`pump_audio` decodes a chunk,
applies `LateGainChange` and the user volume,
clamps samples,
pushes into the ring buffer
and keeps an unpushed remainder in `pending`.
Read (`controller_audio_source_installation.rs:465-519`):
`configure_output` sizes the ring at `spec.rate` frames,
one second at the track's native rate.

Read (`package/music-player/desktop-app/src/controller.rs:1001-1051` and `output_pipewire.rs:1163-1176`):
play and pause flip an atomic flag the output callback reads immediately.
Read (`controller_audio_playback.rs:202-475`):
a seek reopens the audible decoder when a next track is staged,
seeks it,
rewinds the gain by unheard frames,
rebuilds the output stream to flush the old sound,
clears `pending`,
restarts the clock,
and emits the target position.
Read (`controller_audio_track_end.rs:290-349` and `:369-398`):
a same-format next track is opened early,
made the decoder's source after the current one reaches its end,
and announced only when the output consumes the boundary frame.
Read (`controller_audio_track_end.rs:259-272`,
`:555-567`,
`:610-639`):
a different-format next track waits for the ring to play out
and for an output fill-floor hold,
then the controller loads it.
Read (`playback_clock.rs:1-20`):
the audible clock is pure arithmetic over frames pushed,
frames still queued in the ring,
the base frame,
and a boundary frame.

Measured (`~/temp/agent/music-player-desktop-no-turn-of-the-controller-grows-with-the-library-scratch/keep/report.md`,
harness `controller_turn_scale_tests.rs::measure_the_turns_of_a_tree`,
removed on 2026-12-31;
the promise is guarded by the counted test
`controller_turn_scale_tests::no_turn_of_the_controller_walks_more_in_a_larger_library`):
after the shorter-turn work,
the longest controller turns at one million files were a rescan at 230 ms,
replacing the list at 1,043 ms,
and closing at 517 ms.
At one hundred thousand files they were 59 ms,
48 ms and 104 ms.
Before that work the same turns reached 2,778 ms,
4,289 ms and 1,004 ms.
Spreads were large:
the one-million rescan runs were 397,
344 and 230 ms,
and the replacing runs were 1,256,
411 and 1,043 ms.
The report found no track walked in a turn after the work,
against up to 500,007 tracks walked in one turn before it.

Measured (`doc/planning/music-player-starts-a-track-at-its-saved-level-without-waiting.md:308-336`):
on a release build in a headless compositor,
recorded from a private PipeWire null sink,
a click to the first sample took 18 to 27 ms in the median.
Measured tracks started at their own level,
and an unmeasured track started at 0.89125
and moved at about one decibel per second from 1.3 to 1.6 seconds after the click.

Read (`package/music-player/desktop-app/README.md:2164-2171`):
the desktop player learns that it has no sound output when it starts,
and does not yet notice an output lost or returned while it runs.
Read (`package/music-player/android-app/rust/src/engine_worker_lost_output.rs:78-280`
and `package/music-player/android-app/README.md:1316-1322`):
Android already notices a lost output,
waits a settle time,
retries with growing waits,
and reports the loss as a system notification when nobody caused it,
or in the app when a play,
seek or load was asked for.
Read (`package/music-player/design/decisions.md` at commit `6b9fb1a187e^`,
D148 and D150):
a lost output nobody asked for is a non-persistent system notification,
a play,
seek or load that finds none is answered in the app,
and the no-sound line stays under the title without moving anything.
Read (`package/music-player/android-app/rust/src/engine_worker_ring_handover.rs:1-128`):
Android lends the ring read end to an output
and gets it back when the output closes,
so a reopened output continues with the next sample.

Concluded:
the controller's worst measured turn at one million files already reaches one second,
the same size as the ring buffer,
and nothing in the loop bounds a turn to one ring.
A future library,
cache or drive call can hold the controller indefinitely.
Moving decode work elsewhere does not remove that coupling
unless the sound side owns its own clock,
gain,
next track and commands.

## What moves and what stays

### The new sound thread owns

The new thread is called the sound thread.
It owns the output,
the decoder,
the ring producer,
the clock,
the gain and the next track.
It performs no folder listing,
library lookup,
cache wait,
restore wait or queue mutation.

Read (`package/music-player/desktop-app/src/controller.rs`):
these fields move out of `Controller` and become sound-thread state:

- `output`,
  `Option<Output>`,
  at `controller.rs:274`.
  It is `!Send` in both backends and already lives on the thread that uses it.
- `source`,
  `Option<Box<dyn Source>>`,
  at `controller.rs:327`.
  The live decoder is owned by the sound thread after a preparation worker opens it.
- `producer`,
  `Option<HeapProd<f32>>`,
  at `controller.rs:339`.
  The ring write end belongs to the sound thread.
- `spec`,
  `Option<AudioSpec>`,
  at `controller.rs:350`.
  The active format belongs to the sound thread;
  the controller keeps only a reported copy for the seek bar and queue display.
- `playing`,
  `bool`,
  at `controller.rs:361`.
  The sound side is authoritative;
  the controller keeps a desired value and mirrors reported changes.
- applied `volume`,
  `f32`,
  at `controller.rs:375`.
  The sound thread holds the value used on decoded chunks;
  the controller keeps the desired setting for the session and the slider.
- `gain_change`,
  `LateGainChange`,
  at `controller.rs:382`.
  The sound thread owns the movement state and applies it to samples.
- `clock`,
  `PlaybackClock`,
  at `controller.rs:469`.
  The sound thread owns the audible position,
  boundary and drain arithmetic.
- `staged`,
  `Option<StagedTrack>`,
  at `controller.rs:484`.
  The sound thread owns the staged decoder and its gain state;
  the controller owns only which track is next in the queue and a prepared descriptor.
- `pending`,
  `Vec<f32>`,
  and `pending_pos`,
  `usize`,
  at `controller.rs:519-530`.
  The decode carry-over stays beside the producer that takes it.

Read (`package/music-player/desktop-app/src/controller_audio_playback.rs`,
`controller_audio_track_end.rs`,
`controller_audio_source_installation.rs`
and `playback_clock.rs`):
these functions move with those fields:

- `pump_audio` (`controller_audio_playback.rs:489-737`).
- `seek`'s decoder,
  gain-rewind,
  ring-flush and clock parts
  (`controller_audio_playback.rs:202-475`).
- `emit_now_playing`'s duration and position announcement becomes a sound report,
  with window text left to the controller.
- `report_audio_meters` (`controller_audio_playback.rs:752-781`).
  Its `MeterReporter` moves beside the output it reads.
- `ring_queued_frames` (`controller_audio_track_end.rs:123-133`),
  `pending_unpushed_frames` (`:151-158`),
  `unheard_frames_for_current_track` (`:175-177`),
  `staged_unheard_frames` (`:193-197`),
  `audible_secs` (`:213-219`),
  and `record_pushed` (`:231-241`).
- `begin_track_end` (`:259-272`),
  `stage_next_track` (`:290-349`),
  `cross_track_boundary` (`:369-398`),
  `install_audible_after_staging` (`:424-471`),
  `find_the_audible_tracks_gain_again` (`:491-520`),
  `audible_spec` (`:534-539`),
  `drain_hold` (`:555-567`),
  `idle_park_timeout` (`:583-591`),
  and `tick_playback` (`:610-639`).
- `configure_output`'s stream build and ring allocation
  (`controller_audio_source_installation.rs:465-519`).
- `install_source` and `install_source_silently`'s state installation
  (`controller_audio_source_installation.rs:536-668`),
  including clearing `staged` and `pending`,
  setting `spec`,
  restarting the clock
  and applying the starting gain at once.
- `PlaybackClock` (`playback_clock.rs:57-537`) moves without changing its arithmetic.
- `LateGainChange` (`truepeak-core/src/late_gain_change.rs:198-417`) remains a shared crate type,
  with the sound thread owning its instance.

Concluded:
after the move the sound thread owns one decoder,
one producer,
one clock,
one gain movement state and at most one prepared next track.
The controller owns the queue,
source root,
watch,
restore,
music folder,
measurement cache
and all window text.

### A preparation worker beside the sound thread

Read (`controller_audio_source_installation.rs:102-110`
and `decode_heard.rs:35-49`):
opening a decoder over a held file waits for the file to open
and for the pieces probing needs.
Read (`decode_seek.rs:204-235`):
format seeking reads through the held file and can wait for missing pieces.
Read (`controller_audio_track_end.rs:304-311`):
opening the next track early historically waited on the controller thread too.
Read (`read_ahead_fill.rs:132-210`):
the drive read itself runs outside the held-file lock,
while readers can wait for a piece.

Concluded:
opening,
probing and seeking a track move to a preparation worker owned by the sound side.
The worker receives a path,
a held-file handle,
a starting frame
and a generation number.
It returns a ready decoder through a lock-free slot.
The sound thread never waits for that result:
a newer skip,
seek or load increments the generation,
and a result whose generation is stale is dropped.
The sound thread installs a decoder only after it is ready and positioned.

### The controller keeps

Read (`controller.rs:252-603`):
the controller keeps the UI callback,
`queue`,
`source_root`,
`watcher`,
all restore and music-folder fields,
`read_ahead`,
`heard_until_sound`,
`loaded_file`,
`reported_unplayable`,
`refresh`,
sealed-selection and listening-state fields,
and the cache handles and generations:
`peaks` (`controller.rs:453`),
`pending_peak` (`:409`),
`previous_peaks` (`:412`),
`peak_generation` (`:397`),
visible lookup fields (`:420-439`),
sweeps and analysis generation (`:486-492`).
It keeps desired `playing` and desired `volume` for UI and session,
and a reported `no_sound_output` status (`controller.rs:364`).

Read (`controller.rs:757-877`):
`prepare_peak_for_path` reads the saved gain from memory,
sets the fallback ceiling on a miss,
and starts measuring.
Its table lookup,
generation and measurement start stay with the controller.
The starting gain is carried to the sound thread in the load or prepared-next command.
Read (`controller.rs:845-877`,
`:889-989`):
`apply_peak_result` and `poll_pending_peak` stay with the controller;
a matching result becomes a `GainArrived` command to the sound thread,
and a stale generation is dropped before it is sent.
Read (`controller_flow.rs:60-137`,
`controller.rs:1115-1148`):
play,
select,
next,
previous and scope-end logic stay with the queue,
but they choose the target and send a sound command instead of opening a decoder or loading it synchronously.
Read (`controller_audio_source_installation.rs:309-449`):
the retry loop that skips unreadable files becomes a controller reaction to a sound `TrackOpenFailed` report:
advance the queue,
remember the failure,
and prepare or skip the next candidate.
Read (`engine_quit.rs:131-187`):
session saving and the window-facing quit stages stay with the controller,
using a continuous atomic snapshot from the sound side for position and state.

### The command and report boundary

Concluded:
the controller sends sound commands and receives sound reports.
The window's existing `Command` and `Update` types remain the window boundary.

Commands sent to the sound side:

- `Play` and `Pause`.
  These write one shared play atomic that the sound loop and the output callback read.
  Several arriving together leave the last value.
  Pause stops the callback taking ring samples immediately and keeps the ring for resume.
- `Seek { track_id, secs, generation }`.
  The target is the audible track,
  not a staged next one.
  The preparation worker reopens and positions it.
  When that result is ready,
  the sound thread checks that the track and generation still match,
  rewinds the gain by the unheard ring and pending frames,
  flushes the output ring,
  restarts the clock at the exact frame the decoder landed on,
  and installs the decoder.
  A failed or stale seek changes nothing.
  Several seeks leave only the newest generation alive;
  older preparation results are dropped.
- `Skip { track, play, generation }`.
  `track` carries an id,
  path,
  held-file handle,
  starting gain,
  optional starting frame
  and play intent.
  It cancels older seeks and skips by incrementing the generation.
  The old sound continues while the target is prepared,
  then the new decoder replaces it and the output stream is rebuilt.
  A skip never waits for an older open,
  seek,
  drive read or preparation result.
  Several skips leave only the newest target alive.
- `Volume { value }`.
  The shared volume cell takes the latest value.
  Samples already in the ring keep their level;
  the next decoded chunk uses the new volume.
  Several values leave only the last one.
- `GainArrived { track_id, gain }`.
  The sound thread applies it to the current or staged track only when the id matches.
  If no frame of that track has been processed,
  the gain starts at once;
  otherwise `LateGainChange` moves to it at no more than one decibel per second.
  Several arrivals keep the newest target for that id;
  a stale id is ignored.
- `NextTrackPrepared { after_track_id, track }`.
  The controller chooses the natural next track and sends its descriptor and starting gain.
  The sound thread prepares it off the ring.
  A same-format next decoder is staged behind the current track in the same ring.
  A different-format one waits beside the current track.
  A newer preparation replaces an older one;
  one tagged with a track that is no longer current is dropped.
- `Quit`.
  The play atomic already silences the callback when the controller sets it.
  `Quit` tells the sound thread to stop pumping,
  report its final snapshot,
  drop the output and end.
  Later commands are ignored.

Reports sent back to the controller:

- `TrackStarted { track_id, spec }` for a fresh stream
  and `BecameAudible { track_id, spec }` when a prepared next track crosses its boundary.
  The controller announces now playing and moves the queue only here.
- `Position { track_id, secs }`,
  at the existing one-tenth-second audible interval
  (`playback_clock.rs:42`).
- `TrackEnded { track_id }` when no prepared next follows and the ring has played out.
  The controller advances or stops at scope end and prepares another next.
- `TrackOpenFailed { track_id, path, reason }`
  and `SeekFailed { track_id, reason }`.
- `OutputLost { reason }`,
  `OutputOpened { spec }`
  and a waiting notice when retries continue.
- `Stopped { track_id, position, playing, volume }` at quit.
  Position and playing are also updated in a lock-free snapshot cell for session saving.

Concluded:
when several commands arrive at once,
atomics keep the last play,
pause,
volume and quit intent;
generation numbers keep only the latest skip,
seek and prepared next;
reports carry the id they belong to.
The sound thread drains its inbox before every decoded chunk and before every push,
so a skip takes the next safe point
and does not wait for an older track's preparation or seek.

## What a click costs from press to sound

Read (`engine.rs:564-590`,
`:993-1007`):
the window sends a `Command` through the engine's channel,
then unparks the engine thread.

Read (`engine.rs:1166-1223`):
the engine drains all queued commands in order before pumping audio.
Read (`controller/command_dispatch.rs:105-236`):
play,
pause,
select,
next and seek run synchronously inside that drain,
including open,
seek,
stream rebuild and start.
Read (`controller_audio_source_installation.rs:102-110`,
`:381-393`,
`:568-668`):
a load opens the held decoder on the engine thread,
reads its fingerprint,
looks up the gain,
rebuilds the output stream and its ring,
stores the decoder and clock,
and only then returns to the loop.
Read (`engine.rs:1333-1345`):
the engine pumps the first block after the whole command drain,
then ticks playback,
and only then returns to park.
Read (`output_pipewire.rs:1274` onward):
the output callback pulls samples from the ring.

Measured (`doc/planning/music-player-starts-a-track-at-its-saved-level-without-waiting.md:308-336`):
that path cost 18 to 27 ms in the median from click to first sample on the recorded desktop run.

Concluded:
today's click waits for every older command already in the engine drain,
then for the target file's open and probing,
then for the stream rebuild and ring allocation,
then for the engine loop to pump its first block.
A controller turn of one second therefore delays a click by that turn
and can empty the ring before the click is handled.

In the design,
the steps become:

1. The window sends the same command and wakes the controller.
2. The controller changes its queue or desired state
   and writes the play atomic or sends a skip,
   seek or volume command.
   It does not open,
   probe,
   seek or rebuild a stream.
3. The sound thread reads the command.
   Resume or pause of an already loaded track needs only the play atomic
   and the output callback's next pull.
   A skip or seek starts a preparation request,
   and old audio continues until a positioned decoder is ready.
4. The preparation worker opens,
   probes or seeks on its own thread.
5. On a ready result,
   the sound thread rebuilds the stream,
   installs the decoder at its starting gain,
   pushes the first block
   and lets the output callback take it.

Concluded:
the sound thread adds one nonblocking hop from controller to sound,
and a skip or new load adds a preparation handoff.
The output callback path and gain start are unchanged.
For an already loaded track,
the engine's pump,
clock and stream work leave the click path.
No measurement of this new path exists yet.
The measurement that would answer it is named in "What could not be found out".

## Locks, channels and ten seconds without the controller

Read (`package/music-player/desktop-app/src/output_pipewire.rs:837-887`,
`:1140-1218`
and `output_cpal.rs:395-760`):
the output already uses a single-producer,
single-consumer ring of samples
and atomics for play and drain.
Read (`audio_meter.rs:42-96`):
the output meter is atomics read by the reporting thread.
Read (`output_pipewire.rs:889-900`):
PipeWire stream rebuild takes the loop lock while replacing stream objects;
the callback does not take that lock.
Read (`android-app/rust/src/engine_worker_ring_handover.rs:35-127`):
a ring read end can live in a small locked home that is touched only when a stream opens or closes,
never by the realtime callback.

Concluded:
the sound thread and the realtime callback share only the lock-free sample ring
and atomic play,
drain and meter cells.
The sound thread uses nonblocking pushes;
a full ring leaves a carry-over chunk in `pending` instead of waiting.
The controller to sound commands use lock-free cells and a bounded ring:
play,
pause,
volume and quit are atomic cells;
skip,
seek,
next and gain commands have one producer and one consumer
and are taken with a nonblocking pop.
A full command ring never blocks the sound thread;
the controller coalesces a same-kind command it cannot place yet.
Preparation results arrive through another lock-free handoff with a generation check.
Sound reports use a bounded ring from the sound thread to the controller,
and only the sound thread writes into it.
Replaceable `Position` reports are coalesced in an atomic cell;
a non-replaceable report waits in the sound thread's own short list if the ring is full.
The controller therefore never holds a lock the sound thread takes.

The one shared lock still reachable from decoding is the held file's piece state
(`truepeak-core/src/read_ahead.rs:314-393`,
`read_ahead_state.rs:379-420`).
Read (`read_ahead_fill.rs:132-210`):
the reading thread performs the drive read outside that lock,
and only inserts a finished piece under it.
Read (`controller_audio_playback.rs:606-617` and `decode_heard.rs:71-73`):
decoding is asked only when the next piece is already ready.
Concluded:
that lock covers the smallest unit,
an in-memory piece copy,
and its holder never waits for a drive or for controller work;
it is documented beside the field as the unavoidable exception under rule NLK.
If the lock-wait measurement named later shows a sound stall,
the next cut moves decoding to a worker and hands only ready PCM blocks across.

The output's loop lock is taken only by the sound thread when it builds or drops a stream,
and by the backend's own loop thread;
the controller never takes it.
For a reopened output,
the ring read end returns through the Android-style handover home,
whose lock is taken only on the sound thread at stream open and close,
never in the callback.
The window's existing command channel stays a controller boundary;
the sound thread never touches it.

Concluded:
if the controller is stuck for ten seconds,
the sound thread keeps its current track playing and keeps filling from its decoder.
A prepared next track was already given to the sound thread with its own decoder and starting gain,
so it follows at the boundary,
same format in the same ring
or different format after the tail plays out.
When that prepared next track ends,
the sound thread reports `TrackEnded` and waits for another prepared next or command.
Play,
pause,
volume and gain arrivals already delivered before the stall continue to apply.
A new window command still waits for the controller to return,
because the controller owns the queue and the window protocol.

## Alternatives compared

### A sound thread of its own

This is the design above.

Pros:
the sound path owns decoder,
ring,
clock,
gain and prepared next;
controller turns cannot make the current or prepared next sound stop;
skip and seek can run preparation without waiting for the controller;
the boundary is a candidate package for Android as well.

Cons:
it adds a thread,
a preparation worker,
a command and report protocol,
moves an `!Send` output to the new owner,
splits queue state from audible state,
needs report reconciliation and new tests,
and adds lost-output backend work that desktop does not have today.

### A longer buffer

Only the ring capacity changes.

Pros:
no new thread or ownership split;
it absorbs controller turns shorter than the added time;
pause stays immediate because the callback reads the play atomic and stops draining;
seek still rebuilds the ring as today,
so its landing is unchanged except that more decoded audio is discarded and memory use rises;
constructor and memory arithmetic stay simple.

Cons:
it does not make sound independent;
a turn longer than the larger buffer still gaps and stops the prepared next track;
samples already in the ring keep their decoded gain,
so a level target that arrives late is heard later by the added buffer duration;
it increases memory at rate times channels times four bytes per sample and increases pre-seek waste;
it does not help a skip or seek wait on the controller.

### A thread only for topping up

The controller keeps queue,
open,
seek,
output rebuild,
clock,
gain and next-track decisions,
and a small thread only decodes and pushes into the ring.

Pros:
smaller than the full split;
current-track decode and clamp leave controller turns;
the ring can stay full while the controller is busy,
so a stalled controller may not gap before the current track ends.

Cons:
gain changes,
seek flushes,
boundary marks and clock updates need shared state between the topping thread and the controller,
which reintroduces locks or races;
a controller-held open,
seek or output rebuild still delays a click;
the sound thread cannot prepare or cross an unprepared track end by itself;
the split must either move gain,
clock and next track anyway
or leave them inconsistently owned.

### The present state with shorter turns

Keep the one engine thread and keep shortening its individual turns.

Pros:
no new concurrency or protocol;
the measured long turns are already far smaller than before;
every test and rig stays valid.

Cons:
the worst observed turn at one million files is still comparable to the whole ring;
a slow drive,
cache,
restore or future feature can make a turn unbounded;
every new library feature must preserve a property the sound path does not isolate;
click handling still shares one drain with all older commands.

### Ranking

Concluded:
A > B > C > D.

A beats B because A also moves the clock,
gain,
boundary and commands
and gives the sound thread the prepared next track,
while B leaves those shared or with the controller,
so a long turn still breaks the boundary and a skip still waits behind controller work.

B beats C because B removes the fixed time ceiling and removes decode from controller turns,
while C only buys the chosen buffer duration and delays late gain by that same duration,
though B costs shared state or a larger move and C costs only a size constant.

C beats D because C absorbs turns up to its size without changing ownership,
while D only makes today's measured turns smaller and leaves any longer drive or future turn unbounded;
C's price is memory,
pre-seek waste and delayed level changes.

## Whether the sound engine could be a package of its own

Read (`package/music-player/design/decisions.md` at commit `6b9fb1a187e`,
D154):
parts that can stand on their own become packages of their own,
new parts at once and tangled parts as work touches them,
with the plan in `doc/planning/music-player-parts-that-can-stand-on-their-own.md`.
Read that plan at commit `6b9fb1a187e`
and `package/music-player/truepeak-core/src/late_gain_change.rs:198`:
`LateGainChange` already lives in the shared `truepeak-core` crate.
Read (`doc/planning/music-player-parts-that-can-stand-on-their-own.md:511-596`):
the read-ahead module is proposed as `package/file-read-ahead/core-rust`,
crate `monochromatic-file-read-ahead`,
because it knows nothing of the player.
That package now exists and the desktop and Android players depend on it.

Corrected by Claude on 2026-12-25T18:18:58-05:00,
after reading the code on main at commit `a5bae4be043`:
the sound thread and the preparation worker described above were not built.
The desktop player still runs one engine worker through `engine::run`
(`package/music-player/desktop-app/src/engine.rs`),
and `Controller` still owns the sound state in one struct
(`package/music-player/desktop-app/src/controller.rs:240`):
`output` (`:264`),
`source` (`:360`),
`producer` (`:372`),
`spec` (`:383`),
`playing` (`:394`),
`gain_change` (`:404`),
`clock` (`:491`),
`staged` (`:506`),
`pending` (`:541`) and `pending_pos` (`:552`).
`pump_audio` and `seek` are still methods on `Controller`
(`controller_audio_playback.rs:463` and `:203`),
as are the track-end,
boundary and drain methods
(`controller_audio_track_end.rs:286`,
`:317`,
`:401`,
`:456`,
`:642`),
the stream build (`controller_lost_output.rs:157`) and the reopened-output state machine
(`controller_lost_output.rs:80`,
`controller_lost_output_attempt.rs:71`).
No waiting-free command and report cells exist yet;
the window's `Command` and `Update` channel still drives the controller.

What did land since the section was written:
`package/music-player/sound-output-recovery` holds `Recovery`,
`RingHome` and `LentRing`,
and `OutputWatch` for a pulled-out output;
desktop has lost-output recovery in `controller_lost_output.rs`,
`controller_lost_output_attempt.rs` and `sound_output.rs`;
the desktop's output trait `SoundOutput`
(`package/music-player/desktop-app/src/sound_output.rs`) still names the desktop's `PlayerError`,
`output::Output`,
`MeterSnapshot` and the shared `RingHome`.
PipeWire,
ALSA and cpal stay in desktop behind that trait
(`output_pipewire.rs`,
`output_linux.rs`,
`output_cpal.rs`).

Concluded:
yes,
the sound engine can be a package of its own under D154,
but only piece by piece as the cuts below land.
The proposed home is `package/sound-engine/core-rust`,
crate and library name `monochromatic-sound-engine`,
following the plan's top-level category and singular naming.
Its inputs are a source or decoder trait,
prepared-track descriptors,
an output trait that lends the ring read end when a stream opens and returns it when it closes,
and `truepeak-core` for late gain.
It owns the sound loop,
waiting-free command and report cells,
ring producer,
clock,
gain movement,
gapless boundary and output reopen state.
It would not contain the window's `Command` and `Update`,
the queue,
peak cache measurement,
folder code or desktop notifications.
The PipeWire and cpal outputs can stay in desktop-app behind the output trait at first,
or move behind platform features later.

The first piece is in `package/sound-engine/core-rust`:
`audio_meter.rs` and its tests moved unchanged from desktop
(`package/music-player/desktop-app/src/audio_meter.rs`),
and desktop imports its four names from `monochromatic_sound_engine`.
The second piece moved too:
`process_sample` and `frames_to_secs` left desktop `playback.rs`
for the crate's `playback_math.rs`,
and `playback_clock.rs` with its tests moved as it was
after the `frames_to_secs` import changed to the crate.
Desktop `playback.rs` still holds the folder walk and extension filter
(`is_audio_file`,
`expand_paths`,
`collect_dir_files`,
`file_name_of`).
The output module is in the crate too:
`Flow`,
`SoundOutput`,
`OpenSoundOutput`
and `OutputError` live in `output.rs`,
and desktop deleted `sound_output.rs`.
`engine_sound_output.rs` implements the crate's trait for the real `Output`,
converts its `PlayerError` into `OutputError`,
and keeps the thread priority and the test opener.
Still needing a cut:
`read_ahead.rs` names the desktop's sweep gate,
drive count,
heard-first sign,
session and memory limit;
and `engine_sound_output.rs` still names the desktop's real `Output`,
thread priority and error.
Those cuts are for later;
until they land,
Android keeps its own engine.

### The keeper of a lost output

Written by Claude for round 3.
Before round 3 the keeper in `package/music-player/desktop-app/src/controller_lost_output.rs`
and its attempt in `controller_lost_output_attempt.rs` needed this from the player.
All of it was on the engine thread except the attempt thread below.

Needs:
- the open output:
  `is_lost` (`controller_lost_output.rs:264`),
  `take_pulled_out` (`:275`),
  `flow` (`:235`,
  `:304`),
  `open` (`:171`),
  `set_playing` and `set_draining` (`:360`,
  `:361`),
  closing it (`:195`),
  all through `Controller::output` (`controller.rs:266`);
- the loaded format and the ring's write end:
  `spec` (`controller.rs:385`) and `producer` (`controller.rs:374`)
  through `new_ring` (`controller_lost_output.rs:141` to `:154`),
  plus `unheard_frames_for_current_track` (`controller_audio_track_end.rs:202`)
  and `gain_change.rewind_frames` (`controller_lost_output.rs:133`) when a track was loaded before the first output;
- whether the player is playing (`controller.rs:396`):
  pausing on a pulled plug (`:278` to `:280`),
  the waiting-stream check (`:235`),
  the refusal wait choice (`:376` to `:379`) and the telling (`:318` to `:326`);
- whether the clock is draining (`:361`) when an opened output is adopted;
- `no_sound_output` (`controller.rs:399`) and `report_no_sound_output` (`controller_flow.rs:284`).

Tells:
- `Update::AudioOutputLost` (`controller_lost_output.rs:211`,
  `:225`);
- `Update::AudioOutputBack` (`:312`);
- `Update::PlayUnheard` (`:324`) or `Update::AudioUnavailable { reason }` through `report_no_sound_output` (`:326`,
  `:385`);
- `set_playing(false)` with its `Playing` update when the plug was pulled (`:280`);
- drops the ring producer when no opener is known (`:192`).

The opening attempt is the other thread:
`attempt_on_a_thread` (`controller_lost_output_attempt.rs:71`) takes `OpenSoundOutput`,
`Thread` to unpark,
the held output and `Ring` (`:26`),
and sends `Answer` (`:53`) over `mpsc`;
`tend_sound_output` polls it on the engine thread (`controller_lost_output.rs:285`).

Smallest interface:
`OutputKeeper` in the crate owns the output,
opener and worker thread,
ring (`RingHome`,
rate,
channels),
`Recovery`,
attempt receiver,
`cause` and `starting`;
it also owns `Ring` and `attempt_on_a_thread`.
`output()` serves the other controller reads;
`is_opening`,
`forget_ring`,
`has_ring`,
`replace_ring`,
`start_finding`,
`has_output_or_opener`,
`open_on_current_ring`,
`ask_for_sound_output`
and `tend_output(now, playing, draining, paused_output)` return plain values or `Vec<OutputNotice>`:
`PauseForPulledOut`,
`Lost`,
`Back`,
`Told { asked, reason }`
and `RingProducerGone`.
The player maps those to its `Update`s,
`set_playing(false)`,
`report_no_sound_output` and dropping the producer.
No trait one type implements and no event bus:
the only cross-thread words stay inside the keeper
(`mpsc::Receiver<Answer>` and the opener's `unpark`).
`PausedOutput::KeepTrying` is the desktop rule;
`PausedOutput::TryOnce` is Android's `refusals() == 0` rule
(`engine_worker_lost_output.rs:177` to `:181`),
so the retry policy fits both.

Moved in round 3:
`OutputKeeper`,
`PausedOutput` and `OutputNotice` are in the crate's `output_keeper.rs`,
`output_notice.rs` and `output_attempt.rs`;
`Ring`,
`attempt_on_a_thread`,
`same_ring` and the retry and telling logic moved with them.
What stayed in desktop is the player's part:
`new_ring` still builds the ring producer (`HeapRb` write end) and stores the ring's home in the keeper,
because the producer is `Controller` state for point 4;
`spec`,
`gain_change.rewind_frames` and `unheard_frames_for_current_track` stay around `new_ring`;
`playing`,
`clock.is_draining()`,
`no_sound_output` and the `Update` messages stay in `Controller`,
which maps each returned notice to its report or `set_playing(false)`.
`controller_lost_output.rs` is now this thin controller-side mapping;
`controller_lost_output_attempt.rs` was deleted.
The desktop lost-output tests all need the real `Controller`,
the fixture track and the window updates,
so they stayed in `controller_lost_output_tests.rs` unchanged apart from reading `keeper.output()`;
the crate's own `output_keeper_tests.rs` tests the keeper's notices and the two paused retry rules.

Android,
read and not changed:
- Fits piece by piece:
  `Recovery` and the causes are already `state.recovery` (`engine_worker.rs:645`)
  and `attempt`'s refusal logic (`engine_worker_lost_output.rs:217` to `:253`);
  the ring home and `Ring` match `state.ring_home` (`engine_worker.rs:640`,
  set at `engine_worker_new_ring.rs:176`),
  with the producer outside as here;
  `ask_for_output` and `tend_output` map to `ask_for_sound_output` and `tend_output` with `PausedOutput::TryOnce`;
  notices map to `Control` cells (`output_refused`,
  `output_failures`,
  `output_failure_asked`,
  `engine_control.rs:324` to `:329`);
  `note_lost` (`engine_worker_lost_output.rs:122`) maps to the output's `is_lost`.
- Stands against:
  Android's output stream is the generic `O::Stream` behind `AudioOutput`
  (`engine_worker_aaudio_output.rs:122`,
  `engine_worker.rs:576`),
  not `Box<dyn SoundOutput>` from `OpenSoundOutput`;
  its attempt opens synchronously on the worker thread (`engine_worker_lost_output.rs:217`),
  with no `Thread` wake and no helper thread;
  and its `new_ring` closes the stream itself (`engine_worker_new_ring.rs:125`),
  while desktop keeps the producer outside and closes in the keeper.
  Those wait for an AAudio `SoundOutput` adapter and the thread decision;
  the retry and notice halves fit now.

Android could use the package later,
but not unchanged.
Read (`package/music-player/android-app/rust/src/engine.rs`,
`engine_control.rs:106`,
`engine_worker.rs:531`,
`:725`,
`:1240`,
`:1274`,
`engine_worker_new_ring.rs:111`,
`engine_worker_lost_output.rs:122`,
`:159`,
`engine_worker_late_gain.rs:465`
and `engine_worker_aaudio_output.rs:122`):
Android already has a worker owning a decoder and ring,
an AAudio output on that worker,
ring lending through `sound_output_recovery`,
a lost-output retry policy,
and atomic gain cells in its shared `Control` block.
Concluded:
the package would replace Android's worker state machine and clock/gain/boundary code through an AAudio output adapter,
while Android keeps its content-uri decoder source,
notification wording and permission flow.
Its current callback-side gain atomics would need to map onto the package's gain target
or be kept in the adapter;
that adaptation is a separate piece with host tests and a device run.
Until that piece exists,
and until the clock,
gain boundary and reopen state move into the crate,
Android keeps its own engine.

### The ring's producer

Written by Claude for round 4.
Before round 4 the parts that write samples into the ring lived in `Controller`
(`package/music-player/desktop-app/src/controller.rs`,
`controller_audio_playback.rs`,
`controller_audio_track_end.rs`,
`controller_audio_source_installation.rs`,
`controller_lost_output.rs`,
`controller_flow.rs`,
`controller_playing_flag.rs`).
All of them ran on the engine thread.

Needs (what the part takes from the player,
each with its line):
- the format of the loaded track:
  `install_source_silently` (`controller_audio_source_installation.rs:506`),
  `stage_next_track` (`controller_audio_track_end.rs:367`) and `new_ring` (`controller_lost_output.rs:72` to `:80`,
  called from `configure_output` at `:85` to `:94` and `find_sound_output` at `:59` to `:64`);
- the play or pause choice:
  `set_playing` (`controller_playing_flag.rs:63`),
  the direct resets in `controller_music_folder_install.rs:164`,
  `:183`,
  `:232`,
  `controller_restore.rs:326`,
  `controller_restore_cached.rs:143`,
  `controller_restore_finish.rs:453`,
  `controller_install_a_kept_open_list.rs:100`;
- the decoded chunk and the player's gate before it:
  `pump_audio` checks play (`controller_audio_playback.rs:479`),
  the folder walk gate,
  the drain (`:490`),
  and the decoder's readiness (`:600` to `:625`),
  then decodes at `:627`;
- the starting and measured gains:
  `prepare_peak_for_path` (`controller.rs:829` and `:849`),
  `apply_peak_result` (`controller.rs:914`),
  and the re-lookup in `find_the_audible_tracks_gain_again`
  (`controller_audio_track_end.rs:537` to `:538`);
- the staged next song's ticket,
  format and the audible track's saved level:
  `stage_next_track` (`controller_audio_track_end.rs:364` to `:378`);
- the discards:
  a seek clearing the carryover (`controller_audio_playback.rs:434` to `:435`),
  a load clearing staging and carryover (`controller_audio_source_installation.rs:460`,
  `:523` to `:524`),
  unloading (`controller_flow.rs:181` to `:188`),
  and the keeper's `RingProducerGone` (`controller_lost_output.rs:147`).

Tells (what the part gives back,
plain values on the same thread,
each with its line):
- the ring read end's home from `new_ring`,
  for `keeper.replace_ring` (`controller_lost_output.rs:79` to `:80`);
- pushed sample count and whether the ring is full,
  for `record_pushed` (`controller_audio_playback.rs:560`,
  `:706`) and clearing `heard_until_sound` (`:546`,
  `:712`);
- queued frames and waiting frames,
  for the clock,
  the audible position and the seek rewind
  (`controller_audio_track_end.rs:150`,
  `:178`,
  `:202`,
  `:240`);
- the loaded format,
  the audible format,
  whether a song is staged,
  and the staged record at the boundary or the seek return
  (`controller_audio_track_end.rs:319`,
  `:322`,
  `:402`,
  `:566`,
  `controller_audio_playback.rs:230`,
  `:294`,
  `controller_drive_leaving.rs:251`,
  `:255`);
- the running and target gains,
  for the table comparison (`controller_audio_track_end.rs:537`) and tests;
- whether the player is playing,
  for the keeper calls and the drain tick (`controller_lost_output.rs:93`,
  `:103`,
  `:118`,
  `controller_audio_track_end.rs:664`).

Smallest interface:
`RingProducer` in the crate owns the ring's write end,
the format (`AudioSpec`),
the carryover (`pending`,
`pending_pos`),
the play gate,
the staged next song as an opaque `u64` ticket,
and the `LateGainChange` of `truepeak-core`.
`AudioSpec` moved too:
desktop `decode.rs` now re-exports `truepeak_core::AudioSpec` through the crate's `audio_spec.rs`,
so player and crate share one format type;
no file,
list or song is named by it.
Methods,
all on the same thread:
`new`,
`is_playing` and `set_playing`,
`spec` and `set_spec` and `clear_track`,
`new_ring` taking a capacity in samples and returning `RingHome`,
`set_producer` and `drop_producer` and `has_producer`,
`queued_frames`,
`pending_unpushed_frames`,
`unheard_frames`,
`record_pushed`,
`has_pending`,
`push_pending` returning `RingPush { pushed_samples, ring_is_full }`,
`level_chunk` applying the running level and clamp to a chunk,
`push_chunk` writing a chunk as it is and returning `RingPush { pushed_samples, ring_is_full }`,
`start_track`,
`set_measured_gain`,
`set_target`,
`process`,
`current_gain` and `target_gain`,
`rewind_frames`,
`clone_gain_change`,
`stage_next` and `has_staged`,
`audible_spec`,
`take_staged_crossing` returning `AudibleNext { song, spec }`,
`return_to_previous`.
No trait one type implements and no event system:
the player decodes from its own `Source`,
levels the chunk with `level_chunk`,
hands it to `push_chunk`,
and records the pushed frames in its own `PlaybackClock`.

Moved in round 4:
the ring's write end,
the format,
the carryover,
the play gate,
the staged next song and the late gain state are in the crate's `ring_producer.rs`;
the plain records are in `ring_producer_records.rs`;
the gain and clamp of a desktop chunk (`level_chunk`),
the carryover push and the staged return moved with them;
`AudioSpec` is in the crate's `audio_spec.rs` and desktop `decode.rs` re-exports it.
What stayed in desktop is the player's part:
the decoder (`source`),
the clock and its boundary,
the queue and the paths,
the staged song's path (`staged_path`),
the peak measurements and their generations,
the output keeper and its notices,
and `Update` messages.
`pump_audio` decodes and asks the part to write;
`begin_track_end`,
`stage_next_track`,
`cross_track_boundary`,
`install_audible_after_staging`,
`seek` and `tick_playback` keep their orchestration and call the part.
The desktop lost-output and gain tests that only needed the crate's own state moved to the crate's tests where they fit without a player.

Android,
moved in round 5 **Written by Claude** at 2026-12-25T23:17:31-05:00
(`package/music-player/android-app/rust/src/engine_worker*.rs`):
- Shared now:
  `WorkerState` holds `producer: RingProducer` in place of `prod`,
  `pending` and `pending_pos` (`engine_worker_state.rs`);
  `pump` uses `has_pending`,
  `push_pending` and `push_chunk` (`engine_worker.rs`);
  `handle_seek` clears the carryover with `clear_pending`,
  a load's `close_old_output` forgets it with `clear_track`,
  and a failed output start drops the write end with `drop_producer`;
  `new_ring` calls `RingProducer::new_ring` with Android's capacity
  and stores the returned `RingHome` (`engine_worker_new_ring.rs`).
- The interface changed for both players:
  `new_ring` takes a capacity in samples from its caller:
  desktop passes one second of the format (`controller_lost_output.rs`),
  Android passes one second with its own `8192` sample floor;
  `push_chunk` writes a chunk as it is without a level or clamp,
  and desktop calls `level_chunk` first (`controller_audio_playback.rs`).
- Stayed Android's:
  the late gain in the audio callback's `CallbackGain` and the shared atoms in `Control`,
  so the worker sends raw chunks and what is heard changes in the callback;
  `new_ring` closing the stream and counting callback asks for the lost output;
  the `pump` bool remains `pushed_samples > 0` from one or both pushes;
  and no song is staged there,
  so `stage_next` and its ticket remain unused until the clock and boundary move over.
- Android's five changed worker files shrank by 282 lines (90 added,
  372 removed),
  its tests included;
  the audio callback file was not touched.

## Pieces in order

Each piece is meant to be small enough for a single session of under an hour.
Checks name the suite or test that shows the piece done.
Existing tests named were read in the test files listed.

1. Add the controller-stall guard and baseline measurement.
   Extend the real-controller rig in `controller_position_tests.rs`
   with a gate that holds the controller loop while a track and a prepared next track play,
   and record output samples for a fixed window.
   Check:
   the guard fails on today's code by showing a gap before the prepared next track finishes;
   the existing rig tests still pass.
   Existing coverage:
   `controller_position_tests.rs` rig
   and `controller_answer_cost_tests.rs` cache-hold pattern.

2. Extract decoder,
   ring and clock state into a sound module.
   Move `source`,
   `producer`,
   `spec`,
   `pending`,
   `pending_pos`,
   `clock`
   and the pump,
   seek clock/ring,
   pushed-frame and tick functions into a `sound` module inside desktop-app,
   still called synchronously from the controller thread.
   Check:
   desktop tests pass with no behavior change.
   Existing coverage:
   `controller_position_tests.rs`
   (`guard_a_full_ring_moves_no_position_before_the_output_takes_a_sample`,
   `guard_position_follows_the_frames_the_output_consumed`,
   `guard_the_saved_position_is_the_audible_one`,
   `seek_resets_the_position_to_the_target_and_counts_from_there`),
   `playback_clock_tests.rs`,
   `decode_seek_tests.rs`,
   `audio_meter_tests.rs`.

3. Extract gain movement and staged-next state into the sound module.
   Move `gain_change`,
   `staged`,
   `playing` application,
   the gain part of `prepare_peak_for_path` and `apply_peak_result`,
   and the staging,
   boundary,
   drain and gain-rewind functions.
   Pass the starting gain and next descriptor in through calls;
   leave table lookup,
   cache generation and measurement in the controller.
   Check:
   desktop tests pass,
   especially gain and boundary tests.
   Existing coverage:
   `controller_gain_tests.rs`
   (`a_measured_track_starts_at_its_gain_with_no_later_change`,
   `an_unmeasured_track_starts_at_the_ceiling_and_moves_by_at_most_one_db_per_second`,
   `a_skip_in_the_middle_of_a_movement_starts_at_the_next_tracks_own_gain`,
   `a_staged_next_track_keeps_its_gain_when_the_previous_tracks_measurement_arrives`,
   `a_seek_during_a_late_level_change_rewinds_by_the_unheard_ring_and_pending_frames`),
   and `controller_position_tests.rs`
   (`guard_a_same_format_next_track_follows_in_the_same_ring_and_is_announced_when_audible`,
   `guard_a_different_format_next_track_waits_for_the_tail_and_no_sample_is_lost`,
   `a_user_skip_while_the_next_track_is_staged_drops_the_staging`).

4. Add the preparation worker for opens and seeks.
   Give the sound module a nonblocking request for opening,
   probing or seeking a decoder with a generation number and a ready-result slot.
   Move `open_heard`,
   track-open probing and the waiting part of seek onto that worker;
   keep failed seeks leaving state unchanged.
   Check:
   new preparation tests show stale results dropped and a blocked open does not block the module's tick or pump;
   desktop tests pass.
   Existing coverage:
   `decode_seek_tests.rs`
   (`a_seek_starts_at_the_place_asked_for`,
   `a_seek_near_the_sound_heard_last_starts_at_the_place`,
   `a_seek_does_not_hand_out_sound_of_another_place`),
   `controller_gain_tests.rs`
   (`a_failed_seek_leaves_the_playing_level_ring_and_pending_unchanged`),
   `controller_flow_tests.rs`
   (`next_skips_a_file_that_cannot_be_opened_reports_it_and_keeps_playing`,
   `the_natural_end_of_a_track_skips_a_file_that_cannot_be_opened`).

5. Add the ring-home handover and loss signal to desktop outputs.
   Split opening a stream around an existing ring read end from rebuilding a ring,
   and expose a loss flag and notice from PipeWire and cpal outputs.
   No user-visible behavior changes yet.
   Check:
   new unit tests move a ring read end across a close and reopen without losing queued samples;
   existing output tests pass.
   Existing coverage:
   `output_pipewire_tests.rs`
   (`a_callback_never_grows_its_scratch`,
   `a_larger_later_quantum_is_bounded_by_the_preallocated_scratch`,
   `a_small_request_still_gets_the_fill_floor_when_the_buffer_has_room`),
   `output_linux_tests.rs`,
   and Android's `engine_worker_ring_handover.rs` as read precedent.

6. Start the sound thread with play,
   pause,
   volume and position.
   Spawn the sound thread owning the sound module and the output.
   Add the shared control cells and bounded lock-free command and report rings.
   The controller forwards play,
   pause and volume and consumes position and started reports
   for a single loaded track.
   Check:
   the single-track part of the stall guard shows sound continuing while the controller is held;
   existing play,
   pause and position tests pass.
   Existing coverage:
   `controller_flow_tests.rs`
   (`toggle_pauses_a_playing_track_and_resumes_it_without_reloading`,
   `selecting_a_row_loads_it_paused_and_stops_the_playing_track`,
   `play_with_nothing_selected_starts_the_first_track`),
   `controller_position_tests.rs`
   (`guard_a_full_ring_moves_no_position_before_the_output_takes_a_sample`,
   `guard_position_follows_the_frames_the_output_consumed`),
   `engine_tests.rs`
   (`watcher_drives_rescan_update_through_engine`).

7. Send skip and seek across the sound thread.
   Replace synchronous open and seek calls in the controller with the new commands
   and generation checks.
   Preparation results cross the sound-side handoff;
   skip and seek no longer run in the controller's command drain.
   Check:
   skipped and sought tracks land at their target,
   and a skip issued while an older open or seek is held completes without that result;
   desktop tests pass.
   Existing coverage:
   `controller_position_tests.rs`
   (`seek_resets_the_position_to_the_target_and_counts_from_there`,
   `seeking_during_the_drain_cancels_the_handoff`,
   `seeking_while_the_next_track_is_staged_seeks_the_audible_track`,
   `a_user_skip_while_the_next_track_is_staged_drops_the_staging`,
   `a_queue_change_while_staged_reloads_instead_of_announcing_the_stale_track`),
   `controller_flow_tests.rs`
   (`selecting_a_row_that_cannot_be_opened_keeps_that_row_selected_and_paused`,
   `selecting_an_unreadable_row_stops_the_playing_track_and_drops_its_decoder`,
   `a_restore_that_skips_an_unreadable_file_leaves_the_next_song_at_the_start`).

8. Move next-track preparation and boundary ownership to the sound thread.
   The controller sends `NextTrackPrepared` after a load or boundary report.
   The sound thread stages same-format next tracks,
   holds different-format ones for drain,
   starts the prepared next after its hold,
   and reports starting,
   becoming audible and ending.
   The controller updates the queue only from those reports.
   Check:
   the stall guard now shows the prepared next track play to its end while the controller stays held;
   desktop tests pass.
   Existing coverage:
   `controller_position_tests.rs`
   (`guard_a_same_format_next_track_follows_in_the_same_ring_and_is_announced_when_audible`,
   `guard_a_different_format_next_track_waits_for_the_tail_and_no_sample_is_lost`,
   `a_paused_player_does_not_start_the_next_format_until_play_resumes`,
   `guard_removing_the_playing_track_clears_the_clock_and_a_late_tick_stays_at_zero`),
   `controller_flow_tests.rs`
   (`in_order_stops_at_the_end_of_the_folder_and_play_starts_the_folder_again`,
   `in_order_keeps_going_inside_the_folder`,
   `a_manual_next_at_the_end_still_wraps_and_keeps_playing`,
   `repeat_never_stops_at_the_end`,
   `the_natural_end_of_a_track_skips_a_file_that_cannot_be_opened`).

9. Send gain arrivals to the sound thread.
   Keep the table lookup,
   measurement workers and generation check in the controller;
   send only matching measured gains as `GainArrived`.
   The sound thread checks the track id and applies the gain at once before sound
   or by one decibel per second during sound.
   Check:
   gain tests pass across the thread boundary,
   and a gain arriving during a held controller turn still cannot bypass the rate limit.
   Existing coverage:
   `controller_gain_tests.rs`
   (`a_start_returns_while_the_cache_actor_is_held_busy`,
   `a_gain_that_arrives_before_any_sound_is_the_starting_level`,
   `a_seek_during_a_late_level_change_rewinds_by_the_unheard_ring_and_pending_frames`,
   `a_seek_during_a_staged_late_level_change_rewinds_only_the_old_tracks_unheard_frames`,
   `a_table_hit_publishes_the_cached_peak_by_message_without_waiting`),
   `controller_answer_cost_tests.rs`
   (`a_level_that_just_came_is_known_while_the_cache_thread_is_held`).

10. Reopen a lost output and report it.
    On the sound thread,
    notice the output loss,
    close and reopen around the returned ring read end,
    retry with waits when opening fails,
    and keep position,
    gain and clock going across the reopen.
    Report loss and return so the controller shows the no-sound line
    and chooses in-app or system message per D148 and D150.
    Check:
    new desktop tests record a lost and returned output continuing from the next sample,
    and the existing no-sound flow passes;
    Android's lost-output tests are the behavior comparison.
    Existing coverage:
    `controller_flow_tests.rs`
    (`play_without_a_sound_output_is_answered_each_time_it_starts`),
    `output_pipewire_tests.rs`,
    `output_linux_tests.rs`,
    and `package/music-player/android-app/rust/src/engine_worker_lost_output_tests.rs` as read precedent.

11. Move quit and session snapshots to the sound side.
    Write playing,
    position and current track into a lock-free snapshot cell as they change;
    have `Quit` stop pumping and drop output on the sound thread.
    The controller saves the session from the snapshot and keeps the existing bounded quit stages.
    Check:
    quit tests pass,
    including a quit while the sound thread is busy in a stream rebuild,
    and the saved position is the audible one.
    Existing coverage:
    `engine_quit_tests.rs`
    (`an_engine_held_by_a_drive_does_not_hold_the_quit_and_the_place_is_saved`,
    `a_process_that_does_not_finish_closing_is_ended`,
    `a_place_with_no_folder_leaves_the_saved_folder_and_position`),
    `controller_position_tests.rs`
    (`the_shutdown_snapshot_keeps_the_ui_fields_of_the_stored_session`,
    `the_shutdown_snapshot_reads_the_stored_session_of_the_config_home`).

12. Remove the old sound paths and finish the guards.
    Delete the controller's direct decoder,
    ring and output calls and update the desktop README:
    remove the statement that a lost output is not noticed,
    and describe the sound thread and its live next track.
    Run the whole desktop suite and `monochromatic-lint`.
    Check:
    the stall guard is committed,
    then shown to fail with its guard removed and pass with it restored (rule GFP);
    no sound field remains in `Controller`;
    full desktop tests and lint pass.
    Existing coverage:
    the full `//package/music-player/desktop-app:test` suite
    and all tests named in the pieces above.

13. Extract the sound engine package.
    Move the isolated sound module and its clock,
    commands,
    ring home and gain boundary into `package/sound-engine/core-rust` as `monochromatic-sound-engine`,
    leaving desktop output backends behind the output trait.
    Check:
    the new package's tests and the desktop test suite pass;
    the desktop crate compiles the same behavior through the path dependency.
    Existing coverage:
    all desktop test files named in the pieces,
    plus the new package's tests.
    Android is not switched in this piece.

Android adoption is later work,
not part of the desktop pieces:
one piece maps AAudio and its notification wording onto the package's output and report traits,
and a second switches the Android worker over and checks the Android host and build tasks
(`//package/music-player/android-app:test.native`,
`:build.native`,
and its Gradle unit tests) before a device run.

## What could not be found out, and the measurements that would answer it

- How long the new click path takes from press to first sample.
  No new thread or handoff exists yet.
  The measurement is the same recorded-output rig as
  `doc/planning/music-player-starts-a-track-at-its-saved-level-without-waiting.md:308-336`,
  comparing before and after on the same machine and sink,
  including an already loaded track,
  a prepared next skip and a fresh skip.
- Whether a controller turn longer than the ring really causes an audible gap today across a prepared next track,
  and how long the gap is.
  The prior report measured turn lengths but did not record sound during a held turn.
  The guard and recorded-output measurement in piece 1 answer it.
- How long PipeWire and cpal stream rebuild takes,
  and whether it can hold the sound thread long enough to delay a skip.
  No measurement was found.
  The measurement is a timed rebuild loop on each backend
  and a skip command sent during a rebuild,
  reporting the longest rebuild and the skip-to-first-sample time.
- How the desktop backends report a lost output on Linux,
  macOS and Windows,
  and how quickly a reopened stream returns.
  Desktop has no loss handling yet.
  Read-only behavior was found in Android only.
  The measurement is a real device or composed backend disconnect and reconnect on each target OS,
  timing loss notice,
  reopen,
  first sample and whether the ring tail survived;
  where a device is unavailable,
  the backend's own error callback behavior must be read first.
- Whether the read-ahead piece lock can ever delay the sound thread measurably.
  Its critical section was read as a memory copy only,
  but no lock wait was measured.
  The measurement is an instrumented held-file lock on the sound thread during a measuring sweep
  and during a slow drive read,
  reporting the longest wait;
  a stall beyond one block points to moving decoding off the sound thread.
- Whether one prepared next track is enough while the controller is stalled.
  The design prepares one because that is what today's staging holds.
  The measurement or decision needed is how long the controller can actually stall under a slow drive or huge library,
  and how much memory and preparation time a second prepared next track would cost.
- Whether Android's current callback-side gain and pause cells can map cleanly onto the package
  without adding a lock or a copy.
  Its worker state and atomic cells were read,
  but no prototype was built.
  The answer is a host-test prototype with the package behind an AAudio adapter,
  then the device timing run for lost output and late gain.
