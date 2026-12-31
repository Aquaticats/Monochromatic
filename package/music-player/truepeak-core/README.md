# truepeak-core

Shared true-peak core for the desktop and Android music players.

The two flavors used to carry separate copies of true-peak measurement,
gain math,
and cache shape,
so a track normalized on one flavor was not guaranteed to be normalized under the same policy on the other.
This crate is the single owner of that behavior:
the meter,
the gain math,
the window-placement math,
and the versioned policy identity live here once,
so both apps can share one measured-and-normalized result.

Both apps depend on this crate by path with the `service` and `fingerprint` features
(`desktop-app/Cargo.toml`,
`android-app/rust/Cargo.toml`),
so it is live shared infrastructure:
its policy identity keys both apps' encrypted peak caches.
Current consumers:

- Desktop (`desktop-app`):
  migrated.
  Its true-peak meter,
  normalization gain,
  source contract,
  policy resolver
  (`resolve_decision_for` with the provenance and FLAC bones inputs of `probe_inputs_from_file`,
  and `resolve_full_scan` for warming),
  and encrypted peak cache
  (`PrivacyCacheLibrary`) come from here.
  It also calls `track_fingerprint` as an in-memory file-version token.
  It keeps its own decode-loop opener,
  which feeds decoded chunks into the shared meter,
  and its peak-cache service (`src/peakcache_service.rs`).
- Android (`android-app/rust`):
  migrated.
  Its `TruePeakMeter`,
  `true_peak_interleaved`,
  resolver (`resolve_decision` and `resolve_full_scan` under `default_policy`),
  encrypted peak cache,
  and the `track_fingerprint` helper behind `NativeBridge.nativeFingerprint` come from here.
  The duplicated copies are gone.

## Cache files in the music folder

`src/music_folder_library.rs` holds the shared logic for a library's cache kept beside its music:
opening one installation's own facts and listening-state files,
taking over another installation's changed facts file only,
applying folder looks and measured levels,
writing them in batches with a position note before and after each write,
taking a new writer number when an own file changed
(a file holding part of this copy's own append,
cut short by a kill,
is rewritten under the same number),
rewriting under the next number and deleting the older file only after read-back,
and keeping records on a failed write.
The measuring identity is made at build time from the sources in `src/measuring_code.rs` and each app's `Cargo.lock`;
`decoder_lock_hash` and `pcm_conversion` hold the shared decoder and PCM pieces.
It reaches the outside through two small traits:
`CacheFolder` lists names,
sizes and times,
opens a file for reading or appending,
creates a new file under a temporary name and renames it to an unused final name,
and deletes a file;
`AppFolder` keeps notes and the writer number in the app's own folder.
Desktop implements them on real paths in `desktop-app/src/music_folder_library_service.rs`,
and Android implements them from its folder grant and file descriptors.
This is **written by Claude**:
`CacheFolder::open_for_read` and `CacheFolder::open_for_append` hand back the one opened record-file handle,
the shared logic drops it at the end of that read or write and keeps none for the folder's life,
so one Android append of levels opens its file once and closes it once.
The record format reads and writes through `appended_records::RecordFile`,
which a real `std::fs::File` and the in-memory test folder both implement.
Facts writes while measuring wait at least `MIN_WAIT_BETWEEN_WRITES`,
half a minute,
between two writes;
the end of a measuring run,
a folder switch,
a quit and more than `WRITE_AFTER_WAITING_LEVELS` waiting levels write at once,
and the listening-state file always writes at once,
including when playback pauses or the app leaves the front.


The crate ships no classifier.
The decided policy is classifier-free:
no probe-feature or metadata rule routes the hard tracks,
so every long track takes the same probe under its provenance bucket.
Warming is each app's call of `resolve_full_scan` on idle time;
the crate holds no warming scheduler.

The integration work,
its staging,
and its history live in [the integration handover](../../../doc/handover/music-player-truepeak-core-integration.md)
and [the shared true-peak plan](../../../doc/planning/music-player-shared-truepeak-core.md).
The handover keeps its dated progress log,
so its early entries describe earlier stages.

## What it measures

True peak (also called inter-sample peak) is the highest level the analog waveform
reaches after a converter reconstructs it between the stored samples.
It can sit above the largest stored sample.
The meter works out three points between every two samples from the forty samples around them
([`meter_filter.rs`](src/meter_filter.rs) says how and why these numbers),
and tracks the largest magnitude of samples and points.
It is the same at every sample rate.
The same meter drives both full scans and window probes,
which is what makes their peaks comparable.

How exact it is,
measured on 2026-12-25:

- On every fifth song of a real library (884 songs),
  beside the true peak `ffmpeg`'s `ebur128` reports with one digit after the point:
  half of them differ by 0.03 dB or less,
  99 of 100 by 0.37 dB or less.
  The meter never read more than 0.1 dB lower,
  and at most 1.03 dB higher,
  which is the safe side.
  After turning down to `-1 dBTP` none of them goes over full level.
  The meter before this one,
  which drew a curve through four samples,
  read up to 3.83 dB too low,
  and 71 of these songs went over.
- On invented signals (tones,
  clipped tones,
  noise) beside a filter of 129 samples at 32 points:
  at most 0.23 dB off.
  [A test](src/meter_reference_tests.rs) keeps it there.

One minute of stereo at 44.1 kHz takes 0.02 s of one processor core on an x86_64 computer,
as long as the meter before,
and 0.05 s on a rented ARM machine,
1.26 times as long as the meter before.
How the loops are written decides that ([`meter_filter.rs`](src/meter_filter.rs) says why):
measure on both kinds of processors after changing them.
[A test](src/meter_filter_tests.rs) fails when it takes more than half the time of the plain way to write the filter.

The gain math turns a measured peak into one constant per-track gain that brings the
track down to a `-1 dBTP` ceiling and never amplifies,
so playback cannot overflow the converter.
A track whose level is not known starts at the `UNMEASURED_START_GAIN` constant,
`-3 dB`,
below that ceiling.

## Public surface

- `TruePeakMeter` and `true_peak_interleaved`:
   the streaming meter and a whole-buffer convenience for tests and synthetic on-device checks.
- `TruePeakSource` and `AudioSpec`:
   the decoded-audio contract the platform implements,
  seeking by frame for reproducible window placement.
- `TruePeakError`:
   the typed error the fallible source methods return.
- `normalization_gain`,
   `peak_dbtp`,
   `probe_estimated_peak`,
   `CEILING`:
   the gain and dB helpers.
- `LateGainChange`,
   `MAX_LEVEL_CHANGE_DB_PER_SECOND`,
   `UNMEASURED_START_GAIN`:
   the caller-owned state that moves a playing track's gain to a late measured gain by at most one decibel per second of played sound,
   sample frame by sample frame,
   with every channel of a frame sharing the gain,
   a new track starting at once instead of moving,
   and a separate output gain applied without the rate limit.
   It advances only by the frames it is given,
   uses one precomputed factor per target and sample rate with no allocation,
   lock or logging in the audio callback,
   and costs one multiplication per sample once settled.
   `rewind_frames` goes back along the change by a frame count for decoded audio a seek discards,
   also from a settled target,
   and never before the change's start or a new track's start.
   A zero,
   negative or non-finite starting gain falls back to `UNMEASURED_START_GAIN` and such a late target is ignored;
   a gain above one clamps to `1.0`;
   a zero sample rate applies the target at once;
   a zero channel count leaves the samples and level untouched;
   trailing samples shorter than one frame stay untouched.
- `window_frame_starts`,
   `WindowPlacement`:
   even window placement across a long track,
  from frame 0 to the final legal start
  (`total_frames - window_frames`);
  a single window sits at the final legal start so it covers the ending.
  The shipped resolver does not place windows this way (it measures tenth-second bins with the frontier zoom);
  `truepeak-core.bench` uses these helpers to replay window probes over its corpus.
- `resolve_decision`,
   `resolve_decision_for`,
   `resolve_for_playback`,
   `resolve_full_scan`,
   `Decision`:
   drive a `TruePeakSource` through the policy to a gain decision;
   `resolve_for_playback` is the one shared playback choice between a sequential full scan and the provenance-aware probe.
- `Policy`,
   `CacheIdentity`,
   `default_policy`:
   the shipped policy and the identity tuple
  that keys cache measurements.
- `probe_inputs_from_file`,
   `probe_inputs_from_stream`,
   `probe_inputs_from_read_at`:
   read the provenance and lossless bones inputs of a file.
   A file that is not FLAC is answered from a short prefix,
   its first 10 bytes or the 4 bytes behind an ID3 tag,
   so measuring a long file never reads it whole for its inputs;
   only a FLAC is read whole.
- `seek_to_the_place`:
   the two steps both apps take after a seek,
   so that sound starts at the place asked for:
   ask the reader for a place 80 ms early (further back when it lands after the place or refuses),
   and drop the decoded frames before the place.
   No reader is opened again for a retry or after its end,
   because the fork's Symphonia seeks back in Matroska files and again after the end of every container the player reads.
  It is a measuring source,
  because long tracks are probed by seeking.
- `decoder_lock_hash`,
   `pcm_conversion`
  (always available):
   the shared Cargo.lock decoder-package hash and the Opus pre-skip and packet-trim slice step both apps and their build scripts use.
- `PrivacyCacheLibrary`,
   `PrivacyCacheUnlocked`,
   `KeystoreAnswer`,
   `PrivacyCache`,
   `PrivacyCacheOpened`,
   `PrivacyCacheListed`,
   `PrivacyCacheTrack`,
   `PRIVACY_CACHE_DEFAULT_READ_SIZE`,
   `ContentFormat`,
   `ReadAt`,
   `FileReadAt`,
   `content_id`
  (behind the `service` feature):
   the encrypted peak cache,
  page and record operations,
  content IDs from small header and tail reads,
  the shared keystore answer,
  and `PrivacyCacheLibrary::set_cap(cap, transient)` to change the open library's cap and transient budget.
  `cache_budget` gives `automatic_cap` for this device,
  `chosen_cap` for a whole-MB choice from one MB upward (not limited to `CAP_MAX`;
   MB means 1 << 20 bytes),
  and `largest_chosen_cap`,
   the device's total memory or the fallback memory.
  The cache public modules (`cache_derive`,
  `cache_budget`,
  `cache_record`,
  `cache_content`,
  `cache_locks`,
  `cache_store`,
  `cache_flow`,
  `cache_library`,
  `cache_keystore_notices`,
  `cache_keystore_retry`,
  `gains_of_tracks_held_in_memory`) are also exported behind `service`.
- `GainsOfTracksHeldInMemory`,
   `GainsOfTracksReader`,
   `TrackGainKey`,
   `track_gain_key`,
   `TRACK_GAIN_KEY_DOMAIN_TAG`
  (behind the `service` feature):
   the in-memory table of measured track gains both apps read at a track start,
   its lock-free reader handle,
   and the eight-byte key derived from a track's path or address.
   One cache-actor writer publishes immutable snapshots of fixed-size sorted gain parts through `arc-swap`;
   any number of threads read without a lock or a message to the writer.
   The table holds only a key and a four-byte gain per track
  (four bits of the key say how the gain was measured and what the music folder said),
   puts the entries of tracks that can start next ahead of others when its share of the cache cap fills,
   writes one measurement by copying only the affected part and the part-pointer list,
   and writes a slice of measurements with `record_batch` by merging them into the sorted parts once and publishing one snapshot.
   `set_budget` changes the open table's byte budget:
   a lower budget evicts entries of tracks that cannot start next first in one snapshot,
   a higher one evicts nothing,
   and `entry_capacity` on the writer and on `GainsOfTracksReader` reports the capacity carried by the current snapshot.
   At the bound a non-startable batch stops adding when the table is full instead of churning other non-startable entries,
   while a startable key in a batch still replaces a non-startable entry.
- `KeystoreNoticeDecider`,
   `KeystoreNoticeEvent`,
   `KeystoreScreenRows`,
   `KeystoreNoticeDecision`,
   `KeystoreNotice`,
   `KEYSTORE_NOTICE_DELAY`
  (behind the `service` feature):
   the shared decision of which DESIGN 8a keystore notice shows,
  and whether the player may ask the system's unlock prompt once.
  The caller supplies elapsed time and the decision reads no clock inside it.
- `KeystoreRetry`,
   `KeystoreRetryStep`,
   `KeystoreRetryClock`,
   `KEYSTORE_RETRY_WINDOW`,
   `KEYSTORE_RETRY_SPACING`
  (behind the `service` feature):
   the shared quiet retry schedule both apps use after an unreachable keystore answer.
  It gives a five-second window with one second from one call's end to the next,
  takes the current time as an argument,
  and supplies a manual clock tests move instead of sleeping.
- `track_fingerprint`,
   `FINGERPRINT_DOMAIN_TAG`
  (behind the `fingerprint` feature):
   the shared `u64` helper both apps derive from a file's path,
  size,
  and modified-time.
  It is XXH3-64 (`twox-hash`,
  default seed 0) over a domain tag,
  the path length,
  the path,
  the size,
  and the mtime nanoseconds,
  so desktop and Android hash identical inputs identically by construction.
  Known answers from the xxHash reference C implementation pin it in `src/fingerprint_tests.rs`.
  The current encrypted peak cache does not use this value as a row key.
  Desktop keeps it as an in-memory file-version token and notice identifier,
  and Android exposes it through `NativeBridge.nativeFingerprint`.
  Decision:
  [`doc/decision/music-player-fingerprint-hash.md`](../../../doc/decision/music-player-fingerprint-hash.md).
- `facts_of_a_library`
  (behind the `service` feature):
   the in-memory facts of one music library and the records they say to write.
  It owns `LibraryFacts`,
  `Level`,
  `LaunchEntry`,
  `ObservedFile`,
  `FolderLook`,
  `LookReport`,
  `TakeOverReport`,
  `LibraryFacts::new`,
  `LibraryFacts::from_own_records`,
  `LibraryFacts::apply_own_record`,
  `LibraryFacts::launch_list`,
  `LibraryFacts::apply_look`,
  `LibraryFacts::take_over`,
  `LibraryFacts::record_measurement`,
  `LibraryFacts::rewrite_is_due`,
  and `LibraryFacts::records_to_write`.
- `appended_records`
  (behind the `service` feature):
   the versioned file of appended records both apps will use for track facts and listening state.
  It owns `TrackFact`,
  `ListeningState`,
  `Record`,
  `FileKind`,
  `ParsedFileName`,
  `ReadStats`,
  `ReadOutcome`,
  `read_records`,
  `append_records`,
  `write_new_file`,
  `rewrite_is_due`,
  `rewrite_is_due_for_counts`,
  `file_name`,
  `parse_file_name`,
  `FORMAT_VERSION`,
  `MAX_RECORD_PAYLOAD_BYTES`,
  and `MAX_FRAME_BYTES`.

## File of appended records

The module `src/appended_records.rs` and its submodules read and write one file of appended records
for two kinds of file,
facts about the tracks and the listening state,
through an already-open `File` alone.
Both apps use it through `MusicFolderLibrary`.

A file starts with the eight magic bytes `MONOAPND` and a little-endian `u32` format version,
currently `1`.
A newer version reads as `ReadOutcome::NewerVersion`,
not as an error of the file,
so the caller leaves that file alone.
Every record is the eight-byte mark `0xFFMONOARC`,
a little-endian `u32` encoded-payload length,
the escaped payload,
and a little-endian `u64` XXH3-64 checksum over the mark,
length,
and escaped payload.
The payload escapes `0xFF` as `0xFE 0x01` and `0xFE` as `0xFE 0x00`,
so no encoded payload contains the mark's first byte.
After a record that does not hold,
the reader resumes at the next mark whose record holds,
which preserves records before and after a damaged or cut-short write,
including records appended later.

The reader streams through a bounded sliding window and delivers records to a callback,
never holding the whole file in memory.
It scans bytes once,
rejects an absurd length before reading it,
and rejects a candidate whose payload contains a mark byte before hashing it,
so hostile files cost linear bytes read and hashed.
`MAX_RECORD_PAYLOAD_BYTES` is 128 KiB,
resting on the Windows maximum path of 32767 UTF-16 code units,
which is at most 98301 UTF-8 bytes,
plus the fixed fact fields and slack;
`MAX_FRAME_BYTES` is the greatest complete wire record including byte stuffing.

`TrackFact` stores the path below the library root as raw bytes,
the file size,
the time in nanoseconds,
the optional duration,
gain,
measured peak,
decision kind,
`CacheIdentity`,
and content ID,
and the optional day the file was first missed when gone.
`ListeningState` stores the path,
the position in seconds,
and the writing time in nanoseconds.
Both apps build the same `CacheIdentity` from the shared measuring-code hash and their own `Cargo.lock` decoder packages,
so each accepts the other's levels without a platform word.
On Linux the path is the exact `OsStr` bytes,
including names that are not valid UTF-8.
Android's Linux paths likewise carry arbitrary bytes,
which JNI callers should pass as byte arrays rather than a decoded Java string;
Windows paths are UTF-16,
so a Windows caller needs a lossless byte encoding such as WTF-8 for unpaired surrogates.

`append_records` writes at the file end through an open descriptor.
`write_new_file` truncates the new descriptor,
writes header and records,
calls `sync_all`,
and reads the whole file back through `read_records` before returning success,
so the caller deletes the older numbered file only after that success.
`write_new_file_unforced` does the same without `sync_all`;
it writes the listening state,
whose loss to a power cut costs one position that the app's own folder holds too.
`read_records` and both writers work through an unlinked descriptor.
`file_name` makes the exact lowercase names `facts-<16 hex>-<16 hex>` and `listening-<16 hex>-<16 hex>`;
`parse_file_name` accepts only that exact form,
ignoring sync conflict copies and temporary names.
`rewrite_is_due` and `rewrite_is_due_for_counts` report true only when more than half the records were replaced by later ones;
later facts replace earlier facts for the same path,
and only the last listening state survives.

Making,
renaming,
listing,
and deleting files stay in the apps.
Recognizing files,
merging other devices' facts,
and dropping gone files live in `facts_of_a_library`.

## Facts of one library

The module `src/facts_of_a_library.rs` and its submodules hold one library's facts
in memory and say which records to append or write anew.
It opens no file and no folder;
the app reads its own facts file,
its folder listing,
and another device's facts file,
and hands them to `LibraryFacts`.
Both apps use it through `MusicFolderLibrary`.

`LibraryFacts::new` takes the current build's `CacheIdentity` from the app's build-time identity,
then `apply_own_record` or `from_own_records` loads the device's own records in order.
A later record for the same path replaces an earlier one.
A level whose identity is not current is cleared while its length and content ID stay.
`launch_list` returns the live paths with their known length and level.

`apply_look` takes a `FolderLook` (the opened folder below the root,
the observed path,
size,
and time of each file,
and whether the walk ended without error) and the current day.
It classifies observed files as known,
new,
or changed,
returns the records to append,
marks a missing file inside the opened folder gone with that day after a complete look,
and drops it when a look on a later day still misses it.
An errored look marks nothing gone,
and records outside the opened folder are untouched.
Recognition uses path,
size,
and time,
which is compared as finely as the coarser of the two devices tells it
(Android's document providers cut a time to a millisecond,
a FAT drive or an archive to a second),
else a whole-second time modulo 15 minutes with the file's name through `cache_derive::stat_input`,
else size with the parent folder's and file's name through `cache_derive::name_input`.
Size and time alone never count;
two fitting candidates with different levels take none.

`take_over` reads another device's records in order and takes only levels,
lengths,
and content IDs for files present here that they recognize,
from the app's current build-time identity.
A whole measurement goes before an estimate and the device's own before another's of the same kind.
Taken facts become records of this device's own;
records fitting nothing here leave no trace,
and an unchanged library adds no record.

`record_measurement` stores a measured decision and returns its record when it changed.
`rewrite_is_due` follows the shared more-than-half rule over records read or added
and records replaced or dropped.
`records_to_write` gives one fact per live path,
omitting replaced records and dropped files.
Each recognition index and take-over map is built in one pass,
so a look or take-over at a million files scales with the library.

## Peak cache

The rule for this cache and its callers:
measure and cache on disk and cache in memory aggressively,
and only evict what doesn't fit.
The memory it may take is the cap in `src/cache_budget.rs`.

The encrypted peak cache is behind the `service` feature.
Its design is in [the peak-cache privacy design](../../../doc/planning/music-player-peak-cache-privacy-design.md),
and its current modules and consumers are recorded in
[the peak-cache repository plan](../../../doc/planning/music-player-peak-cache-repo-plan.md).
The selected additions of page-at-a-time reads,
read-ahead while scrolling,
keystore notices,
Android's locks,
and desktop resume before the whole folder walk are recorded in
[the owner answers of 2026-12-20](../../../doc/decision/owner-answers-of-2026-12-20-the-peak-caches-missing-parts.md).

`PrivacyCacheLibrary` opens a root holding at most two encrypted generations (`gen-<hex>`).
`PrivacyCacheLibrary::unlock` tries time locks,
the normalized `KeystoreAnswer`,
and Opus locks,
then returns `PrivacyCacheUnlocked` with the working `PrivacyCacheOpened`,
whether the previous generation is open,
and any secret to reseal.
`PrivacyCacheLibrary::unlock_after_listing` skips time locks after
`PrivacyCacheLibrary::try_folder_locks` has tried each completed folder during listing.
Desktop restore uses that folder-lock path and the sealed session helpers to open the saved track before the folder walk
finishes,
and Android registers views and tries time and Opus locks.

Each generation keeps its segment stores under `ids/`,
`measure/<identity>/`,
and `locks/`,
plus the `units`,
`check`,
`chain`,
and `salt` files
(`src/cache_store.rs`,
`src/cache_flow.rs`,
`src/cache_locks.rs`,
`src/cache_record.rs`,
`src/cache_content.rs`,
`src/cache_budget.rs`,
`src/cache_derive.rs`).
A `PrivacyCacheListed` entry carries folder components in memory only,
plus file name,
size,
mtime,
and optional btime.
`content_id` derives a 128-bit content ID from small FLAC or Ogg Opus header and tail reads,
with a raw fallback.
`PrivacyCache` stores size+time,
size+name,
and content+identity records.

Both apps read pages through `PrivacyCacheLibrary::clusters`,
`prefetch_page`,
`lookup_with_fit`,
and `lookup_page`.
`set_read_size` caps one prefetch read and starts at `PRIVACY_CACHE_DEFAULT_READ_SIZE` (512 KiB).
`set_cap(cap, transient)` changes an open library's cap and transient budget at once,
re-splits each retained generation with the existing generation shares,
reworks the budget movement preload made between the stores,
evicts oldest-used chunks on a lower cap,
keeps them on a higher cap,
and saves unsaved records that exceed their new share.
`prefetch_page` and `lookup_with_fit` report whether a page fits one read,
which supports page-at-a-time reads and read-ahead while scrolling.
`relock` updates time and Opus locks for a unit after lookups,
building the Opus locks from content IDs the caller already knows.
It takes the whole unit:
locks written from a part of a folder stop opening it.

Each unit keeps one folder under `locks/`.
A unit is named by its smallest size-and-time record,
so one changed file can rename it.
`relock` then recognizes the unit by a sample of its files' lengths and times in the sealed `units` table,
and rewrites the folder it already has,
through `Store::replace_all`,
so a kill or a power loss leaves its old or its new locks.
Then the table is written,
and after that every folder no entry of it names is removed,
so also the unit's folders under earlier names and one a stopped run left.
A table that cannot be read or written removes nothing.
A table in another form,
or torn by a power loss,
counts as empty:
the folders it named go,
and another unit's locks are missing until that unit is opened again,
which matters only if the keystore cannot open the cache in that time.
Nothing is forced to the disk,
since locks are made again from the secret.
The table also keeps a digest of the unit's lengths and times,
so a change is renewed even when no row is marked fresh,
then by new locks for the root folder alone.

A unit is not recognized once about a third of its files changed length or time between two renewals
(`src/cache_flow/unit_folders.rs`):
its old entry and folder then stay.
Two units of which one holds more than half of the other's files share one folder.

Opening an Opus lock ranks each folder's Opus files by size alone,
reads a lock's `K + EXTRA` candidate files,
and checks only that lock index before moving on,
for at most `OPUS_TRY_LOCKS` lock indices per folder,
so a fallback that gives up reads at most `OPUS_TRY_LOCKS * (K + EXTRA)` candidate files per folder.
`seal_session_selected`,
`open_session_selected`,
and `opaque_ref` derive sealed session or plain-state references under the working secret.

## Table of gains in memory

The in-memory table is `GainsOfTracksHeldInMemory` in `src/gains_of_tracks_held_in_memory.rs`,
behind `service`.
The cache actor is its only writer;
it publishes a new snapshot through `arc-swap` on every measurement,
replacement,
removal,
and clear.
Each snapshot holds fixed-size sorted parts of twelve-byte entries (an eight-byte key and a four-byte `f32` gain),
and a write copies only the part it touches plus the part-pointer list,
not the whole table.
Four bits of the key hold what else is known of the track:
the rank of the gain's decision kind and what the music folder said
(`src/gains_of_tracks_held_in_memory/ranked.rs`).
Nothing is kept beside the table per track,
so it all leaves with the entry
and a level that comes back for an evicted track is taken,
also one the music folder gave,
which then returns only when an app gives it again.
Only a folder level that differs from the held gain is kept apart,
in room the entries leave free.
A clear keeps the music folder's levels.
`record_batch` takes many `(key, gain)` pairs in input order,
keeps the last gain of a repeated key,
merges their insertions,
replacements,
and removals into the sorted parts once,
and publishes one snapshot for the whole batch.
At the bound a non-startable batch stops adding when the table is full instead of evicting other non-startable entries,
while a startable key in a batch still replaces a non-startable entry.
A release-build fill of one million keys hashed from distinct track paths in slices of 1024 keys took 1245 ms on 2026-12-22
(`gains_of_tracks_held_in_memory::tests::measure_filling_a_million_keys_in_slices_of_1024`,
run with `cargo nextest run --release --all-features --run-ignored only`).
`GainsOfTracksReader` handles read a gain on any thread without a lock or a message to the actor,
returning the gain or not known;
not known is the absence of a key,
never a sentinel gain.
The key comes from `track_gain_key` over the track's path or address with a domain tag.

`cache_budget::split` gives the table one eighth of the cache cap as its `gain_table` share,
counted inside the existing cap beside the chunk caches,
locks,
sort floor,
and unsaved buffers.
At the maximum cap that share holds a million tracks at the reserved 13 bytes per track,
rounded up from the measured 12.081 bytes per track of a built 4,500-track table.
The writer marks the keys of tracks that can start next (the saved track,
the folder being played,
the open page,
visible search results) with `set_startable_keys`;
at the entry bound entries of tracks outside that set leave first.

## Policy identity

A cached decision is reusable only when the full identity matches:
`policy_id` (the constants,
gain math,
and cache interpretation),
`meter_id` (the meter behavior,
including the chunk-seam and end-of-track rules),
`decoder_stack_id` (the build-time hash of the app's decoder packages in `Cargo.lock`),
and `schema_version` (the record layout).
`meter_id` is the build-time hash of the canonicalized production files in `src/measuring_code.rs`
(the meter,
probe,
selection,
resolver,
gain math,
policy constants,
bones,
the steps after a seek,
shared PCM conversion),
and the production Rust files in [audio-decode](../../audio-decode/core-rust/README.md),
with comments and blank lines ignored and tests excluded,
so a changed code line changes the identity and a changed comment does not.
`decoder_stack_id` is computed by each app's `build.rs` through `decoder_lock_hash::decoder_stack_id_from_lock`,
which hashes the Symphonia family,
`monochromatic-audio-decode` and `oxideav-opus` package versions,
source lines (including git revisions),
and checksums and ignores unrelated crates,
so both apps derive the same decoder part from equal decoder versions,
and every cached level is measured anew when either decoder changes (D196).
Both apps also call the shared `pcm_conversion` step and `resolve_for_playback`,
so their decoder-to-meter path and measurement choice stay identical and hashed.
Desktop's optional FFmpeg HE-AAC fallback runs only where the native decoder returns Unsupported,
a case Android has no level for,
so it cannot make one track's level differ between the apps;
its runtime executable version is not a build input.
The `policy_id` is derived from the policy parameters,
so changing a constant cannot silently reuse a stale cache measurement.
Measurements are stored under `measure/<identity>/`,
and opening a generation deletes every other identity directory,
so old levels are never read after an upgrade and no downgrade cache is kept.
The shipped `schema_version` is 2,
a value set when the retired fingerprint cache switched from gxhash to XXH3-64.

`default_policy` holds the shipped policy (`src/policy.rs`;
each constant below is named there).
A track at or below `SHORT_SCAN_MAX_SECS` (90 s),
or of unknown length,
is scanned in full for an exact peak.
A longer track is probed by the frontier zoom (`src/probe.rs`,
driven by `resolve_decision_for` in `src/resolve.rs`) over bins of `PROBE_WINDOW_SECS` (0.1 s):
an even pass over `PASS1_COVERAGE_FRACTION` (a tenth) of the bins
(`BONES_EVEN_COVERAGE_FRACTION`,
0.05,
when bones seeds are present),
then a climb that repeatedly measures the bins beside the loudest one heard so far
until the bucket's coverage is spent.
Which bins to measure is decided in one place,
`select_probe_bins` in `src/probe_selection.rs`:
the production probe answers it with a decoded window,
and `truepeak-core.bench` replays the same selection over its precomputed bin peaks,
so corpus evidence and playback measure the same bins.
Each bin has its own meter,
so a seek seam cannot fabricate a spike.
For a lossless FLAC file,
bones seeds (`BONES_TOP_SLOTS`,
40 hot slots read from the frame sizes without decoding) start the climb on the loud passages.
The loudest sampled bin is then inflated by the margin of the track's provenance bucket.

The bucket table sets the share of bins the probe may measure (`coverage_fraction`)
and the margin in dB (`probe_margin_db`):

- `LOSSLESS_PROBE`:
  lossless without bones,
  0.10 coverage,
  0.45 dB.
- `LOSSLESS_BONES_PROBE`:
  lossless with bones seeds,
  0.07 coverage,
  0.45 dB.
- `STORE_PROBE`:
  store-tagged lossy,
  0.32 coverage,
  0.30 dB.
- `YOUTUBE_PROBE`:
  YouTube-tagged lossy,
  0.14 coverage,
  0.50 dB.
- `BARE_PROBE`:
  untagged lossy,
  0.34 coverage,
  0.50 dB.

The gain error bounds are `CEILING_DBTP` (-1 dBTP),
`MAX_TOO_LOUD_DB` (+0.5 dB) and `MAX_TOO_QUIET_DB` (-2 dB).
The margins trade worst-case too-quiet against the count of cold-start tracks the realtime clamp catches;
see the plan's fine-bin findings.
Changing any constant re-keys the cache automatically.

The Stage-two policy,
a proportional probe (a fifth of each longer track in short evenly placed windows) with a fixed 0.8 dB margin,
is retired.
Its figures live on only as the `LEGACY_*` constants of `truepeak-core.bench/src/main.rs`,
which keep the bench's `--proportional` ledger reproducible.

## Versioning

The crate is unpublished (`publish = false` in `Cargo.toml`,
absent from crates.io).
Both apps and the bench depend on it by path with an exact version.
While the crate stays below 1.0,
a change that alters the public surface or the cache schema bumps the minor version,
and the four `Cargo.lock` files (this crate,
`truepeak-core.bench`,
`desktop-app` and `android-app/rust`) are regenerated with cargo in the same commit.
The apps' own versions (the release tag) are independent of this one.

## Tasks

The committed [`BUILD`](BUILD) file defines this package's tasks.
Run one with `pants --no-pantsd export-codegen //package/music-player/truepeak-core:<task>`.
