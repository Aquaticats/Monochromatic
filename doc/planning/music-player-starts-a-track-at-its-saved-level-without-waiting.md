# The music player starts a track at its saved level without waiting

Status:
proposal,
not yet confirmed by the owner.
It covers problem 3 of the music player review of 2026-12-18
(`Music player review.html`,
rechecked on 2026-12-22):
"Android plays each track at full level until its gain arrives".

## What the owner decided on 2026-12-22

- On how long a start may wait for its saved gain:
  "The cache should be designed to coorperate with what we want to do -
  there should be essentially no situations where we click on a track but the peak cache haven't arrived.
  No delay,
  even if it's the edge case of the edge case."
- On a quiet track's first play,
  where the measurement says the level may rise:
  "Raise it at once".
- On which apps take their gains from memory:
  "Both apps".
- On holding the whole cache in memory:
  "that might have been an error."

An older decision stands:
on a cache miss the measured gain is applied mid-song when it lands
(`doc/handover/music-player-android-port.md:1133`).

## What happens today

Android:

- `RustEngine.load` sets the gain to 1.0 before the new file is open
  (`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/RustEngine.kt:805`).
  The audio callback reads that value at once,
  so the track still playing jumps to full level.
- The saved gain is looked up only after the native load,
  and is applied when the answer returns to the main thread.
- A track that cannot be looked up plays at 1.0 throughout (`RustEngine.kt:894`).
  A failed measurement already answers the ceiling gain,
  0.891 (-1 dB),
  in `package/music-player/android-app/rust/src/service_jni_support.rs`.

Desktop:

- `Controller::prepare_peak_for_path` asks the cache actor for the gain
  and waits for the reply with no time limit
  (`package/music-player/desktop-app/src/peakcache_handle.rs:158`).
- `Controller::lookup_visible_tracks` waits for the actor in the same way when the visible rows change
  (`package/music-player/desktop-app/src/controller_measures.rs:112`).
- The controller's thread also fills the audio ring,
  which holds one second of sound.
- An unmeasured track already starts at -1 dB.

How long the desktop waits get has not been measured.

## The rule

A start reads its gain from memory and never asks the cache.
When the gain is not there,
the track starts at -1 dB with no delay,
and the gain is applied once when it arrives.
No path plays a track at full level unless its measurement says so.

## Which gains are in memory

Only those of tracks that can be started next:

- the open page:
  the page read that fills the rows' true peaks already brings them,
  so nothing more is read.
  A page too wide for one read holds the screen,
  the read-ahead around it,
  and nothing else;
- the Search results on screen,
  looked up as one batch when the results or the scroll position change;
- the tracks before and after the one playing,
  and the first track of the folder being played;
- in shuffle,
  the next pick,
  drawn when the current track starts instead of when it ends.
  A change of mode,
  folder or library discards it and draws again;
- the saved track,
  looked up first when the cache unlocks at launch.

Entries leave when their page,
results or neighbours are no longer current.
The size follows what is open and not the library,
so there is no limit to set and no large-library case.

The entry keeps the decision's own gain.
It is not worked out again from the peak shown in the row,
because a sampled measurement's gain includes a safety margin.

## Why the whole cache is not held

`doc/planning/music-player-peak-cache-repo-plan.md` says to call `Cache::preload` at idle (line 588)
and to "Hold the whole cache in memory when it fits" (line 744).

- No owner quotation in `doc/planning/music-player-peak-cache-privacy-design.md` asks for it,
  and that design is marked unapproved.
  The nearest one is about memory in general:
  "If we have mem in the 1% of situations we encounter,
  use mem."
- That design's own record says why it once paid:
  a first screen cost up to 0.9 s on a hard drive.
  With page reads it costs about 17 ms.
- Neither app calls `preload`.
- Held in the actor,
  it would still leave a start waiting for the actor's reply.

On confirmation,
both plan lines and the design's matching text go,
with `preload` and its tests in `truepeak-core`.

## How a start works on Android

1.  `load` reads the entry for the track on the main thread,
    which owns the entries,
    so no lock is needed.
    It does not touch the gain of the track still playing.
2.  The descriptor opens as today.
    Just before the native load the entry is read once more,
    so a gain that arrived meanwhile is used.
3.  The starting gain travels with the load:
    `nativeEngineLoad`,
    `Engine::load` and `Command::Load` each take it.
    The worker stores it after it closes the old output and before it starts the new one.
4.  A gain that arrives later goes through the same command queue as the load.
    Written directly,
    as today,
    it could land before the worker handles the load,
    and the load's starting gain would then overwrite it.

## How a start works on desktop

1.  `prepare_peak_for_path` reads the entry on the controller's thread.
2.  A miss starts the measuring thread as today,
    and that thread asks the cache before it measures.
3.  Page lookups for visible rows answer by message,
    so the controller's thread does not wait for them either.

## Tracks that were never measured

Both apps already measure new files by themselves.
The next track moves to the front of that work when the current one starts.
It is work that would be done anyway,
only earlier.
While the owner has paused the analysis on Android,
nothing is moved forward.

## What can still start at -1 dB and change once

- A tap before the cache unlocks at launch.
- A tap on a file that has not been measured yet.
- A tap on a row whose page read has not returned.

None of them delays the start.

## What does not change

- The level still changes in one step when a late gain arrives.
  The ramp is problem 4.
- An unmeasured track that peaks over full scale still passes the ceiling until it is measured.
  A lower start is problem 5.
- No new dependency,
  and no release for this change alone.

## Checks

- Android worker:
  a load's starting gain is in force before the first new sample,
  the old track's gain is unchanged until then,
  and a later gain sent after the load wins.
- Android Kotlin:
  a known gain,
  an unknown gain,
  a gain that arrives while the file opens,
  a failed lookup,
  and a second tap while the first is still opening.
- Desktop:
  a start and a scroll both finish while the cache actor is held busy.
- Both queues:
  the shuffle pick drawn early is the one played,
  and it is drawn again after a change of mode,
  folder or library.
- Each guard is removed once to show that its test fails.
- On an emulator,
  and on the owner's phone when it is attached:
  the gain in force at each start,
  and the time from launch until the first page's gains are in memory,
  beside the time until its first row can be tapped.

## Records to correct with the change

- `doc/decision/music-player-android-port.md:210` says a first play is measured before it starts.
- The player's READMEs where they describe the start of a track.
- `doc/planning/music-player-peak-cache-repo-plan.md` and `doc/planning/music-player-peak-cache-privacy-design.md`,
  as the section on the whole cache says.
