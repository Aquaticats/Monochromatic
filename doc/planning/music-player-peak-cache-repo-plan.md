# Peak cache repository plan for the music player

Status:
unapproved and non-final.
Written by the Pi writer round on `docs/planning-music-player-peak-cache-repo-plan-and-what-main-lacks` on 2026-12-20.
A later documentation update by Pi on 2026-12-20 added the current state on `main` from source reading only,
and marked the original item-by-item assessment as the historical baseline.
Checked against the code by a script that prints every cited path and line,
by the repository linter,
and by a render check.
The owner declares completion.
Open steps:
the owner's review of this plan,
the owner checks named under [Pixel 6 cache checks](#pixel-6-cache-checks),
and the [privacy design](music-player-peak-cache-privacy-design.md),
which another round added.

This plan puts the peak cache's privacy design into the music player.
It keeps the section numbers of the plan agreed on 18 December 2026 at commit `c3b61fee`,
and writes paths relative to the repository root instead of `package/music-player/`.
The reference crate used by the prototype is a port source,
not code to vendor as it is:
it has none of this repository's comment conventions,
and it keeps platform pieces (listing,
keystore,
file reads) outside itself.
Each item in sections 1 to 7 recorded where `main` stood in the baseline assessment of 2026-12-20:
built with the file that holds it,
or not built.
That item-by-item assessment is historical;
the section `Current state on main` records the current state.

## Current state on `main` (checked 2026-12-20)

Checked against `main` at commit `c0748b0ef3e` (2026-12-20T19:27:17-05:00) by reading repository sources only.
This documentation round ran neither app and no device.
The five parts the owner selected,
and the folder locks while listed that the owner chose to build once page reads merged,
are wired on `main`,
except that resuming the saved track before the whole library is built remains desktop-only.
The items the owner did not select stay outside this work,
as the [owner answers](../decision/owner-answers-of-2026-12-20-the-peak-caches-missing-parts.md) record.

- **Page-at-a-time reads,
  desktop and Android.**
  Core page functions live in `package/music-player/truepeak-core/src/cache_flow/lookup.rs`
  (`Cache::clusters`,
  `Cache::prefetch_page`,
  `Cache::lookup_with_fit`) and `package/music-player/truepeak-core/src/cache_library/lookup.rs`
  (`Library::clusters`,
  `Library::prefetch_page`,
  `Library::lookup_with_fit`,
  `Library::lookup_page`),
  with `DEFAULT_READ_SIZE` in `package/music-player/truepeak-core/src/cache_flow.rs` applied by `Library::open` in
  `package/music-player/truepeak-core/src/cache_library.rs`.
  Desktop builds page listings with `PageListingChunk` and `page_listing_chunks_for_folder` in
  `package/music-player/desktop-app/src/peakcache_pages.rs`,
  collects them from `BatchListener::on_folder_complete` in `package/music-player/desktop-app/src/scan_stream.rs`
  through `ScanBatchAnnouncer::on_folder_complete` in `package/music-player/desktop-app/src/controller_audio.rs`,
  stores them in `PageCatalog::add_chunks` in `package/music-player/desktop-app/src/peakcache_service/page_catalog.rs`,
  and looks up pages in `ActorState::add_page_listing`,
  `ensure_page_clusters` and `lookup_page` in `package/music-player/desktop-app/src/peakcache_service/actor_pages.rs`,
  reaching `CacheHandle::lookup_page_with_fit` in `package/music-player/desktop-app/src/peakcache_handle.rs`.
  The window sends `Command::SetVisibleTracks` from `wire_track_viewport` in
  `package/music-player/desktop-app/src/ui_wire.rs`,
  driven by `TrackListPane`'s `viewport-changed` callback in `package/music-player/desktop-app/ui/tracks.slint`,
  to `Controller::lookup_visible_tracks` in `package/music-player/desktop-app/src/controller_measures.rs`;
  the sweep peeks pages through `report_peeked_pages` in `package/music-player/desktop-app/src/measure/page_peek.rs`,
  called from `run_sweep` in `package/music-player/desktop-app/src/measure.rs`.
  Android looks a page up in `ActorState::get_page_reply` in
  `package/music-player/android-app/rust/src/service_actor_pages.rs`,
  reads it through `Read::GetPage` in `package/music-player/android-app/rust/src/service.rs`
  and the `nativePeekPeaks` JNI entry in `package/music-player/android-app/rust/src/service_page_jni.rs`,
  and on the Kotlin side sends one page from `TrackMeasures.readMeasures` and `TrackMeasures.peekPage` in
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackMeasures.kt`,
  with `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PeakSweep.kt`
  calling `readPagePeaks` for page sweeps and
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerHost.kt` passing the
  visible window to `readMeasures`.
  See [section 2](#2-desktop-app) and [section 3](#3-android-app).
- **Read-ahead while scrolling,
  desktop and Android.**
  Desktop plans read-ahead in `ReadAheadState::plan_visible` in
  `package/music-player/desktop-app/src/peakcache_service/read_ahead.rs`,
  invoked by `ActorState::lookup_page` when the request is a screen lookup,
  and runs one step at actor idle time through `ActorState::run_read_ahead_step` and `NextWork::ReadAhead` in
  `package/music-player/desktop-app/src/peakcache_service/run.rs`;
  the plan is two screens ahead in the scroll direction and one screen behind,
  and a newer screen window clears or replaces pending work.
  Android does the same in `ActorState::get_page_reply`,
  `queue_read_ahead`,
  `schedule_read_ahead`,
  `run_read_ahead_step` and `read_ahead_ranges` in `package/music-player/android-app/rust/src/service_actor_pages.rs`,
  `package/music-player/android-app/rust/src/service_actor_read_ahead.rs` and
  `package/music-player/android-app/rust/src/service_actor_read_ahead_window.rs`;
  `TrackMeasures.readAheadPeaks` reaches it through `nativePeekPeaksAhead`,
  and `pageScrollPasses` in
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/PageScrollReads.kt`
  reads the screen first and cancels or replaces a read-ahead on a newer window.
  See [section 2](#2-desktop-app) and [section 3](#3-android-app).
- **Keystore notices,
  desktop and Android.**
  Both apps feed the shared `KeystoreNoticeDecider` in
  `package/music-player/truepeak-core/src/cache_keystore_notices.rs` and the shared quiet retry schedule in
  `package/music-player/truepeak-core/src/cache_keystore_retry.rs`;
  `Answer` and `KeystoreNoticeEvent` are the shared inputs.
  Desktop wires the decider in `package/music-player/desktop-app/src/keystore_notices.rs`
  (`AppKeystoreNotices` in `package/music-player/desktop-app/src/keystore_notices_model.rs`),
  receives actor facts through `KeystoreNoticeSink` in `package/music-player/desktop-app/src/peakcache_events.rs` and
  `package/music-player/desktop-app/src/peakcache_service/keystore_events.rs`,
  shows the notices in `package/music-player/desktop-app/src/ui_overlays.rs` and
  `package/music-player/desktop-app/src/ui_settings_commit_and_projection.rs`,
  and starts the system prompt on a worker in `package/music-player/desktop-app/src/keystore_notices.rs::start_prompt`;
  the actor's quiet first ask,
  retry and reseal live in `package/music-player/desktop-app/src/peakcache_service/actor_keystore_ask.rs` and
  `package/music-player/desktop-app/src/peakcache_service/actor_keystore_retry.rs`.
  Android feeds the same decider through `NativeBridge`'s `nativeKeystoreNoticeCreate`,
  `nativeKeystoreNoticeObserve`,
  `nativeKeystoreNoticeDecide` and `nativeKeystoreNoticeDelayMs` in
  `package/music-player/android-app/rust/src/keystore_notice_decider_jni.rs`,
  driven by `KeystoreNotices` and `NativeKeystoreNoticeDecider` in
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/`;
  the player notices and Settings line render from `KeystoreNotices.decision`
  (`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/KeystoreNoticePresentation.kt`,
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FeedbackOverlay.kt`,
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt`),
  and the Rust actor retries an unreachable answer from a worker in
  `package/music-player/android-app/rust/src/service_actor_keystore.rs` and
  `package/music-player/android-app/rust/src/service_keystore.rs`.
  See [section 2](#2-desktop-app) and [section 3](#3-android-app).
- **Android's locks.**
  Android registers each unit view through `TruePeakGain.registerViews` and
  `NativeBridge.nativeRegisterView` in `package/music-player/android-app/rust/src/service_view_jni.rs`,
  tries time and Opus locks in `ActorState::register_view`,
  `try_locks_only` and `ensure_unlocked` in `package/music-player/android-app/rust/src/service_actor_views.rs`,
  reads Opus content IDs through descriptors in
  `package/music-player/android-app/rust/src/service_views.rs::read_opus_content` and `PeakCacheFileOpener`,
  and writes fresh locks after lookups through `TruePeakGain.viewLookupsDone` and
  `NativeBridge.nativeFinishViewLookups` to `ActorState::finish_view` and `Library::relock`;
  `package/music-player/android-app/rust/src/service_locks_tests.rs` covers time and Opus lock recovery on the host.
  See [section 3](#3-android-app).
- **Resuming the saved track before the whole folder walk.**
  Desktop is built:
  `Command::Restore` in
  `package/music-player/desktop-app/src/controller/command_dispatch.rs` calls `Controller::start_restore` in
  `package/music-player/desktop-app/src/controller_restore.rs`,
  which starts `spawn_restore_walk` and the concurrent keystore and lock path `spawn_keystore_open` in
  `package/music-player/desktop-app/src/restore_walk.rs`;
  `package/music-player/desktop-app/src/restore_page_plan.rs::plan_page` lists the selected page first,
  `Controller::apply_restore_secret` and `load_restored_early` open the saved track paused at its position,
  and `on_restore_page` puts its page into the final queue order while the rest walks.
  Android launch still waits for the scan:
  `PlaybackService.ensureLibraryLoaded` in
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlaybackService.kt`
  still scans the whole library before `PlayerController.finishBuilt` or `finishLoad`,
  and `PlayerController.restoreSelectedTrack` in
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerController.kt`
  still takes the built library;
  the existing `SavedSessionResume` path answers a media Play request and is not a launch restore before the scan.
  See [section 2](#2-desktop-app) and [section 3](#3-android-app).
- **Folder locks while listed,
  desktop.**
  Built after page reads merged:
  `package/music-player/desktop-app/src/scan_stream.rs::scan_streaming` reports each finished folder subtree through
  `BatchListener::on_folder_subtree_complete`,
  collected by `ScanBatchAnnouncer::on_folder_subtree_complete` in
  `package/music-player/desktop-app/src/controller_audio.rs` and sent by
  `CacheHandle::try_folder_locks` in `package/music-player/desktop-app/src/peakcache_handle.rs` to
  `ActorState::try_folder_locks` in `package/music-player/desktop-app/src/peakcache_service/actor_listing.rs`;
  that calls `Library::try_folder_locks` in `package/music-player/truepeak-core/src/cache_library.rs`
  and `Cache::try_folder_locks` in `package/music-player/truepeak-core/src/cache_flow/unlock_steps.rs`,
  skipping pass-through folders through `cache_flow::pass_through_folder` in
  `package/music-player/truepeak-core/src/cache_flow/units.rs`.
  The restore walk reports each folder post-order through
  `package/music-player/desktop-app/src/restore_folder_walk.rs::report_folder_subtree`,
  and a lock answer wakes `spawn_keystore_open`'s lock waiter in
  `package/music-player/desktop-app/src/restore_walk.rs` and resumes the saved track.
  See [section 2](#2-desktop-app).
## Pixel 6 cache checks

### Android 17 arm64 on 2026-12-20T20:22:33-05:00

Codex exercised the minified [shared Search build](music-player-shared-search-on-uniffis-jni-backend.md#8-verify-on-the-device)
in an isolated app on the phone.
The app logged native cache creation and a sweep starting for 4,561 library tracks.
A separate Android instrumentation package called the installed release's `NativeBridge` methods.
The tests created their own directories in the test app's private cache,
using generated audio and metadata.
They did not depend on the sweep finishing or on the owner's cache.
They used the result layout in `android-app/rust/src/service_page_jni.rs`,
with a peak and kind per row and a trailing page-fit flag.

- Start with an empty store,
  register a view and check that the cold page has no peaks.
  Use `nativeWarmTrack` on generated WAV samples,
  finish the view,
  flush and release the service.
  Reopen it before checking page replies.
  For 20 rows the page returned all 20 exact peaks at once.
  Asking for read-ahead then returned just the whole-page flag.
  The initial test incorrectly expected a full-length empty array.
  The flag-only response agrees with `service_actor_read_ahead.rs::empty_page_reply`.
- With 12,000 entries the on-device store still returned the whole page.
  Row count alone cannot establish whether it took the wide branch.
  The host test in `service_page_tests.rs` constructs its closed store in one save.
  The phone test wrote through the running service.
  It did not measure the resulting segment layout or why the same count differed.
- With 24,000 entries the service reported a partial page.
  For a 10-row screen starting at zero-based row 10,
  `nativePeekPeaks` returned only rows 10 to 19.
  `nativePeekPeaksAhead` returned exactly rows 0 to 9 and 20 to 39.
  The test checked every populated slot and exact-peak flag.
  The next screens returned rows 30 to 39 and then 20 to 29.
  Requesting the whole page explicitly returned 24,000 exact peaks.
- After closing and reopening with no keystore answer,
  the unchanged WAV listings recovered all 20 and all 24,000 peaks.
  A separate test warmed 10 distinct generated Opus tones.
  After a flush and close it changed every timestamp by 60 seconds and supplied no keystore answer.
  The new service recovered the sealed synthetic selection and all 10 exact peaks.
- The native notice decider received simulated events for an unavailable store,
  a lost key,
  a missing last track,
  a user selection and measuring again.
  The settings and last-track flags appeared and cleared as expected.
  The measuring flag stayed off just before the reported 2,000 ms delay,
  appeared at the delay and cleared once the rows were measured.

The phone test checked the answers through JNI,
including the read-ahead window.
It did not count physical reads,
measure cancellation under a fast swipe,
induce real keystore failure or verify notice layout on the phone.
The owner's visual check of the wide-page and notice behavior is still open.
The test apps and their data were removed.

## Historical baseline: assessment of 2026-12-20 before the selected work landed

The sections `Owner additions of 2026-12-20`,
`1. truepeak-core: the cache itself` through `7. Order of work`,
and `Historical baseline: what main still lacked (review of 2026-12-20)` record the plan's
baseline assessment of `main` at commit `7681bc4b403` (2026-12-20T10:21:23-05:00),
before the five selected parts and the folder-lock listing landed.
Its statements describe that baseline,
not `main` now;
see the section `Current state on main`.

## Owner additions of 2026-12-20

On 2026-12-20 the owner decided that five parts are built now,
in the owner's words in the [shared Search handover](../handover/music-player-shared-search-on-uniffis-jni-backend.md):

> "Still missing from the cache plan:
> page-at-a-time reads,
> read-ahead while scrolling,
> keystore notices,
> Android's locks,
> and resuming the saved track before the whole folder is walked.
> Do them."

These five parts are:
page-at-a-time reads,
read-ahead while scrolling,
keystore notices,
Android's locks,
and resuming the saved track before the whole folder is walked.
At the baseline the plan recorded:
"The core page lookup is built (section 1),
but none of the five parts is wired into the apps on `main`;
sections 2 and 3 record each item."
That statement describes the baseline before the selected work landed,
not `main` now.

A later owner answer recorded in
[the owner answers of 2026-12-20](../decision/owner-answers-of-2026-12-20-the-peak-caches-missing-parts.md)
chose "Build it once page reads merge (Recommended)" for trying a folder's locks while it is listed.
At the baseline that part joined after page reads merge;
the section `Current state on main` records that it has since landed on desktop.
The other items the review of `main` named stayed open at the baseline,
and this plan decides nothing about them:
holding the cache in memory at idle (`preload`),
a new unit at a mount point inside the opened folder,
the reference crate's tests,
overwriting the old `decisions.db` before deleting it,
and comments and docs that still name `DecisionCache`.
The historical section `What main still lacked (review of 2026-12-20)` records what the code showed for each then.

## Owner rule of 2026-12-22: cache aggressively

> "We're supposed to measure and cache on disk and cache in memory aggressively and only evict what doesn't fit."

This settles the open item about holding the cache in memory at idle (`preload`):
both apps call it,
and a cache larger than its share of memory is held as far as it fits instead of not at all.
The work is in [how a track starts at its saved level](music-player-starts-a-track-at-its-saved-level-without-waiting.md).

## 1. `truepeak-core`: the cache itself

Replace the Turso-backed `DecisionCache` (`package/music-player/truepeak-core/src/cache.rs`) with the design's store.
Suggested modules,
one per reference file:
`derive`,
`record`,
`content`,
`store`,
`locks`,
`budget`,
`flow`,
`library`.
On `main` the store is built in `package/music-player/truepeak-core/src/`:
`cache_derive.rs`,
`cache_record.rs`,
`cache_content.rs`,
`cache_store.rs`,
`cache_locks.rs`,
`cache_budget.rs`,
`cache_flow.rs` and `cache_library.rs`.
The old `cache.rs` is gone.
Record versions are `u16` rather than the design's one byte
(`package/music-player/truepeak-core/src/cache_record.rs:6`),
and kind 3 marks a forgotten measurement (`package/music-player/truepeak-core/src/cache_record.rs:89`).

### Opening and unlocking the cache

- Today:
  `DecisionCache::open(path)`.
- After:
  `Library::open(root, identity, cap, transient)`,
  then `unlock(view, answer, opus_content)` with the keystore's `Answer` (DESIGN 8a);
  `Unlocked::reseal` says when to seal the secret again.
- Today:
  `Library` passes `lookup`,
  `resolve`,
  `put_measurement`,
  `save` and `relock` to the generation that takes writes (a plain `Cache` is one generation).

On `main` this is built in `package/music-player/truepeak-core/src/cache_library.rs`,
`package/music-player/truepeak-core/src/cache_library/unlock.rs`,
and `package/music-player/truepeak-core/src/cache_library/lookup.rs`.
`Library::open` is at `package/music-player/truepeak-core/src/cache_library.rs:115`,
`Library::unlock` at `package/music-player/truepeak-core/src/cache_library/unlock.rs:44`,
and `Unlocked` holds `opened`,
`previous_open` and `reseal`.

### Looking up measurements

- Today:
  `get(fingerprint, identity)`.
- After:
  `clusters(page)` once per page,
  then `lookup(view, clusters)` for a screen,
  a page or a whole view;
  `resolve(view, clusters, i, content)` after a copy check.

On `main` the core page functions are built in `package/music-player/truepeak-core/src/cache_flow/lookup.rs`
and `package/music-player/truepeak-core/src/cache_flow/records.rs`.
Neither app calls them for a page:
the desktop passes one path at a time to `lookup_page`
(`package/music-player/desktop-app/src/peakcache_service/actor.rs:183`)
or a whole list (`package/music-player/desktop-app/src/peakcache_service/actor.rs:222`),
and Android passes one item (`package/music-player/android-app/rust/src/service_actor.rs:177`).

### Writing and saving measurements

- Today:
  `put` / `put_batch`.
- After:
  `put_measurement(view, clusters, i, content, value, version)` (the file is needed:
  its size and time record carries the measurement),
  then `save()` on the save schedule (DESIGN 6).

On `main` `put_measurement` and `save` are built in `package/music-player/truepeak-core/src/cache_flow/records.rs`.
The desktop actor saves about 2 seconds after the last change
(`package/music-player/desktop-app/src/peakcache_service.rs:43`),
and at most 10 seconds after the first unsaved one (`package/music-player/desktop-app/src/peakcache_service.rs:45`).
Android does the same (`package/music-player/android-app/rust/src/service_actor.rs:35` and
`package/music-player/android-app/rust/src/service_actor.rs:37`).
The desktop actor also flushes when the unsaved threshold is reached
(`package/music-player/desktop-app/src/peakcache_service/actor_writes.rs:123`)
and on shutdown (`package/music-player/desktop-app/src/peakcache_service/run.rs:118`).
Saving when a page changes is not built:
the desktop flush calls are the threshold,
save tick,
test barrier and stop only.

### Exact fingerprints

- Today:
  `exact_fingerprints(identity)`.
- After:
  the `measured` field of `lookup`'s results (kind 2 is exact).

On `main` `Track.measured` is built in `package/music-player/truepeak-core/src/cache_flow.rs`.
The apps treat a decision as exact when its kind is not `ProbeEstimate`,
for example at `package/music-player/desktop-app/src/peakcache_service/actor.rs:226`.
The desktop still snapshots the whole list at once through `known_paths`
(`package/music-player/desktop-app/src/measure.rs:322`).

### Removing a measurement

- Today:
  `remove(fingerprint, identity)`.
- After:
  a newer version of the measurement record whose kind means forgotten;
  only Android's `nativeInvalidateTrack` reaches it,
  and no Kotlin code calls that today,
  so dropping it is also fine.

On `main` `forget_measurement` is built in `package/music-player/truepeak-core/src/cache_flow/records.rs`,
with kind 3 in `package/music-player/truepeak-core/src/cache_record.rs:89`.
Android's JNI entry is built at `package/music-player/android-app/rust/src/peak_cache.rs:133`,
and its Kotlin declaration is at
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/NativeBridge.kt:357`;
main Kotlin code has no call to it.

### Write batch limit

- Today:
  `WRITE_BATCH_LIMIT = 256`.
- After:
  not needed (it bounded Turso's lock-hold time).

On `main` it is gone;
the store writes immutable segments in `package/music-player/truepeak-core/src/cache_store.rs`.

### Track fingerprints as cache keys

- Today:
  `track_fingerprint(path, size, mtime)` (`fingerprint.rs`).
- After:
  not a cache key any more;
  see section 4 for its other callers.

On `main` the persistent cache uses sizes,
times,
names and content IDs instead.
The desktop `peakcache::fingerprint` stays as an in-memory reload and sweep token only
(`package/music-player/desktop-app/src/peakcache.rs`).
Android still computes `TrackFingerprint.of` through `nativeFingerprint`
(`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackFingerprint.kt:373`),
but `RustEngine` uses it as an in-memory metadata-map token
(`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/RustEngine.kt:399`),
not as the persistent cache key.

### Decision kinds, identity and tests

- Decision kinds keep their codes:
  ShortFullScan 0,
  ProbeEstimate 1,
  FullScanExact 2;
  an exact measurement replacing an estimate is written as the next record version.
  Built in `package/music-player/truepeak-core/src/cache_record.rs:83` for code 0,
  `package/music-player/truepeak-core/src/cache_record.rs:85` for code 1,
  `package/music-player/truepeak-core/src/cache_record.rs:87` for code 2,
  and `package/music-player/truepeak-core/src/cache_record.rs:89` for forgotten,
  and the next version is computed in `package/music-player/truepeak-core/src/cache_flow/records.rs`.
- `CacheIdentity` and `SCHEMA_VERSION` stay as they are;
  they feed the measure input and the identity folder.
  Built in `package/music-player/truepeak-core/src/policy.rs` (`SCHEMA_VERSION` at
  `package/music-player/truepeak-core/src/policy.rs:79`).
- Port the reference tests with the code;
  `reference/vectors.txt` lets a port check its derivations byte for byte (`tests/vectors.rs`).
  Not built:
  `package/music-player/truepeak-core/src/cache_privacy_tests.rs:368` to
  `package/music-player/truepeak-core/src/cache_privacy_tests.rs:810` holds the cache tests that exist,
  `package/music-player/truepeak-core/src/cache_keystore_notices_tests.rs:64` to
  `package/music-player/truepeak-core/src/cache_keystore_notices_tests.rs:495` holds the notice tests,
  and `package/music-player/truepeak-core` has no `tests/` folder or vectors test.

### Dependencies (`truepeak-core/Cargo.toml`, `rust-catalog.toml`)

- Feature `service`:
  drop `dep:turso` and `dep:branches` (the `branches-0-4` pin exists only for `turso_core`);
  keep `dep:tokio`,
  which the desktop and Android services use.
  Built for the drop:
  `package/music-player/truepeak-core/Cargo.toml:52` lists `aes-gcm`,
  `getrandom`,
  `sha2`,
  `sysinfo` and `twox-hash`,
  with no `turso`,
  `branches` or `tokio`.
  Main also dropped `tokio`,
  so the keep instruction no longer matches the code;
  the desktop and Android actors use `std::thread`.
- Add to the catalog and the crate:
  `aes-gcm` (the lockfiles already hold 0.10.3 through `turso_core`;
  0.11.1 is current and changes the `aead` API slightly;
  the reference uses 0.10.3),
  `sha2`,
  `getrandom`,
  `sysinfo` (all three already in the catalog;
  `sysinfo` only for total RAM,
  its `system` feature).
  `twox-hash` is already a dependency.
  Built:
  `rust-catalog.toml:44`,
  `rust-catalog.toml:67`,
  `rust-catalog.toml:125` and `rust-catalog.toml:131` hold those crates,
  and `package/music-player/truepeak-core/Cargo.toml:52` enables them.
  `aes-gcm` is at `>=0.11.1` (`rust-catalog.toml:44`),
  not the reference's 0.10.3.
- `desktop-app/src/licenses_tests.rs` lists `turso_core`;
  drop it from that list.
  Built:
  `package/music-player/desktop-app/src/licenses_tests.rs:47` lists `aes-gcm` and no `turso_core`.
- `desktop-app/src/measure_tests.rs` (`remove_cache_and_sidecars`) removes `.db` and `.db-wal` files;
  it becomes a folder removal.
  Not fully built:
  `package/music-player/desktop-app/src/measure_tests.rs:90` now also calls `remove_dir_all`,
  but still removes the `.db-wal` and `.db-shm` files and keeps its Turso-named test at
  `package/music-player/desktop-app/src/measure_tests.rs:99`.
- `monochromatic-fs-id` is not needed:
  the per-disk verdict it served is gone (DESIGN 9a).
  Built:
  neither the desktop crate nor `truepeak-core` depends on it,
  and the unit key in `package/music-player/truepeak-core/src/cache_flow/units.rs` uses folder content and depth only.

## 2. desktop-app

- `peakcache.rs`:
  `fingerprint(path)` and the `decisions.db` path go.
  The cache root becomes a folder (for example `peak-cache/`) in the same app data directory.
  Built for the cache root:
  `package/music-player/desktop-app/src/peakcache.rs` holds `config_dir/peak-cache` and no `decisions.db` path except
  cleanup.
  `fingerprint(path)` remains as the in-memory reload and sweep token,
  marked not a persistent cache key.
- Listing for the cache:
  `scan_stream.rs` walks with `file_type()` only today.
  The cache needs size,
  mtime and btime per file:
  take them from `DirEntry::metadata()`;
  on Unix,
  a change of `MetadataExt::dev()` during the walk starts a new unit (a mount point inside the opened folder).
  Not built:
  `package/music-player/desktop-app/src/scan_stream.rs` still calls `read_dir` and `file_type()` only
  (`package/music-player/desktop-app/src/scan_stream.rs:217`,
  `package/music-player/desktop-app/src/scan_stream.rs:227`).
  `listed_from_path` reads metadata per lookup and write,
  not during listing,
  and reads no device number (`package/music-player/desktop-app/src/peakcache.rs:67`).
- `peakcache_service.rs`:
  the actor's `Read::Get`,
  `Read::Known` and `Write::Put` become the open of DESIGN section 3:
  `try_folder_locks` as `scan_stream.rs` finishes each folder (skipping folders that only hold one subfolder),
  the keystore and Opus locks only if none opened,
  then the page's true peaks,
  resolve after copy checks,
  put measurements,
  save,
  relock after a view (`relock(view, fresh, contents)`:
  the unit is named by its content,
  DESIGN 9).
  Partly built:
  the actor exists in `package/music-player/desktop-app/src/peakcache_service.rs`,
  its reads and writes in `package/music-player/desktop-app/src/peakcache_service/actor.rs` and
  `package/music-player/desktop-app/src/peakcache_service/actor_writes.rs`,
  and the core tries folder locks,
  keystore then Opus locks in `package/music-player/truepeak-core/src/cache_flow/unlock_steps.rs`.
  The desktop hands the whole scanned list to that unlock
  (`package/music-player/desktop-app/src/peakcache_service/actor.rs:118`),
  calls `resolve` and `put_measurement` per batch
  (`package/music-player/desktop-app/src/peakcache_service/actor_writes.rs:78` and
  `package/music-player/desktop-app/src/peakcache_service/actor_writes.rs:109`),
  and calls `relock` only after the whole sweep (`package/music-player/desktop-app/src/measure.rs:399`).
  Locks during listing,
  page true peaks and relock after a view are not built.
- Saves:
  the actor saves by itself about 2 seconds after the last change and at most 10 seconds after the first unsaved one,
  when unsaved records reach their share of the cap,
  when the page changes and when the app exits;
  `save()` merges in the same call when a tier fills (DESIGN 6).
  The old 15-minute timer goes.
  Built for the 2-second schedule (`package/music-player/desktop-app/src/peakcache_service.rs:43`),
  the 10-second maximum (`package/music-player/desktop-app/src/peakcache_service.rs:45`),
  the cap share (`package/music-player/desktop-app/src/peakcache_service/actor_writes.rs:117`)
  and exit (`package/music-player/desktop-app/src/peakcache_service/run.rs:118`).
  A save when the page changes is not built,
  and no 15-minute timer remains.
- Filling the page:
  `set_read_size(512 KiB)` once (`package/music-player/truepeak-core/src/cache_flow.rs:110`).
  The pages are `pagination.rs`'s (a top-level folder's subtree in walk order;
  root loose files by letter).
  Compute a page's `clusters` from its listing as its folders complete (a folder is complete once its own files are
  listed,
  before its subfolders),
  then look up the screen's rows:
  the page's records come in with that one read,
  so the rest of the page and scrolling within it read nothing.
  The desktop pane shares its scroll position and built row count (`TrackLayout.scroll-y`,
  `built-rows` and `row-at` in `ui/tracks.slint`,
  answered by `ui_lists/track_layout.rs`):
  on a page too wide for one read,
  look up the rows on screen first,
  then two screens ahead in the scroll direction and one behind,
  then the rest at idle.
  Call `Cache::preload` at idle after the first screen;
  when it fits,
  every later lookup is free.
  Built only in the core:
  `Library::open` sets the 512 KiB read size (`package/music-player/truepeak-core/src/cache_library.rs:148`),
  `pagination.rs` exists in `package/music-player/desktop-app/src/pagination.rs`,
  and the window publishes `row-at`,
  `scroll-y` and `built-rows` at `package/music-player/desktop-app/ui/tracks.slint:36`,
  `package/music-player/desktop-app/ui/tracks.slint:43` and `package/music-player/desktop-app/ui/tracks.slint:45`.
  The cache does not use them:
  desktop lookups still pass one path (`package/music-player/desktop-app/src/peakcache_service/actor.rs:183`) or the
  whole list
  (`package/music-player/desktop-app/src/peakcache_service/actor.rs:222`),
  and no app code calls `preload` (defined at `package/music-player/truepeak-core/src/cache_library/lookup.rs:30`).
- `measure.rs`:
  today every folder load peeks the whole queue in load order,
  128 tracks at a time (`report_peeked_measures`),
  and the sweep takes `known_fingerprints()`,
  a snapshot of every measured fingerprint:
  that snapshot is a whole-cache read on every folder open,
  which this design removes.
  The peek becomes the page-first order;
  the sweep's `already_exact` asks the cache per page (one read a page,
  free once the cache is held in memory).
  Not built:
  `package/music-player/desktop-app/src/measure.rs` still peeks the whole queue in chunks
  (`package/music-player/desktop-app/src/measure.rs:420`)
  and takes the whole-list `known_paths` snapshot (`package/music-player/desktop-app/src/measure.rs:322`).
- `peakcache_handle.rs`:
  `get(fingerprint)` and `known_fingerprints()` become per-view calls.
  Not built:
  `package/music-player/desktop-app/src/peakcache_handle.rs` still has `get_path`,
  `upsert_path` and whole-list `known_paths`.
- `peak_swap.rs` and the staging in `controller_audio_track_end.rs`:
  unchanged in shape;
  each asks for one track's measurement (the playing one,
  then the staged one).
  Built:
  `package/music-player/desktop-app/src/peak_swap.rs` asks for one track at
  `package/music-player/desktop-app/src/peak_swap.rs:416` and stores one at
  `package/music-player/desktop-app/src/peak_swap.rs:601`.
- `engine.rs`:
  one worker thread still owns the cache.
  Code shows otherwise:
  the engine keeps one worker thread (`package/music-player/desktop-app/src/engine.rs:844`),
  but the cache library is owned by the desktop cache actor thread
  (`package/music-player/desktop-app/src/peakcache_service.rs:282`),
  and the engine holds only a `CacheHandle` of channel senders.
- Keystore (new module):
  Windows DPAPI through `windows` (`CryptProtectData`,
  current user,
  `CRYPTPROTECT_UI_FORBIDDEN`);
  Linux Secret Service through `zbus` (`SearchItems`,
  then `GetSecrets` on unlocked items;
  `Unlock` only in DESIGN 8a's step 3),
  under `dbus_step_bound.rs`'s bound;
  macOS Keychain needs a crate the catalog doesn't have yet (`objc2-security` sits beside the catalog's `objc2`).
  It maps every outcome to `library::Answer` (DESIGN 8a's table),
  asks at launch on a worker thread,
  and never blocks the UI.
  Built:
  `package/music-player/desktop-app/src/peakcache_keystore.rs` and its `linux_secret_service.rs`,
  `macos_keychain.rs` and `windows_dpapi.rs` adapters map the outcomes,
  and the quiet call runs on the cache actor thread
  (`package/music-player/desktop-app/src/peakcache_service/actor.rs:115`).
  It runs at the first lookup or write,
  not at process launch.
- Notices:
  the four in DESIGN 8a,
  with their delays;
  the settings line goes in the settings pane.
  Partly built:
  the shared decision of which notice shows and the ask-once rule are in
  `package/music-player/truepeak-core/src/cache_keystore_notices.rs`
  (`KeystoreNotice` at `package/music-player/truepeak-core/src/cache_keystore_notices.rs:78`,
  `KeystoreNoticeDecider` at `package/music-player/truepeak-core/src/cache_keystore_notices.rs:269`).
  No screen notice or settings line exists:
  `package/music-player/desktop-app/src/ui_notices.rs` holds only the removed-file and no-audio-output messages,
  and the actor only logs the unlock outcome at `package/music-player/desktop-app/src/peakcache_service/actor.rs:131`.
- Restore (`controller/command_dispatch.rs`,
  `Command::Restore`):
  today it calls `scan_root_into_queue` (the whole walk) and then looks up the saved path.
  Make it start listing the opened folder (its path stays plain) while asking the keystore;
  once either gives the secret,
  open the sealed part,
  load the selected track at its position first (paused,
  as today),
  look up its gain,
  then walk its page first and the rest of the root after (DESIGN 3b).
  The queue keeps walk order (`walk_order.rs` places the page's tracks).
  Not built:
  `Command::Restore` still walks the whole folder at
  `package/music-player/desktop-app/src/controller/command_dispatch.rs:383`,
  then unlocks from that whole list at `package/music-player/desktop-app/src/controller/command_dispatch.rs:405`,
  and only then opens the selected sealed path at
  `package/music-player/desktop-app/src/controller/command_dispatch.rs:406`.
  The sealed selected path itself is built (section 4).

## 3. android-app

- `rust/src/peak_cache.rs` and `rust/src/service.rs`:
  JNI calls keyed by `fingerprint` (from `TrackFingerprint.kt`,
  built from the URI) become per-view calls that pass,
  per track,
  size,
  DATE_MODIFIED,
  file name,
  parent folder name and the volume (the unit).
  Copy checks read through a file descriptor (`ParcelFileDescriptor`),
  as `RustEngine.kt` already opens tracks for decoding.
  Partly built:
  the JNI entries take folder,
  name,
  size and `mtime_ns` instead of a fingerprint
  (`package/music-player/android-app/rust/src/service_jni.rs:298`,
  `package/music-player/android-app/rust/src/peak_cache.rs:109`),
  and copy checks read through the descriptor in `package/music-player/android-app/rust/src/service_jni_support.rs:160`.
  Calls stay one track at a time (`package/music-player/android-app/rust/src/service.rs:48`,
  `package/music-player/android-app/rust/src/service_actor.rs:177`),
  the listing carries folder,
  name,
  size and mtime (`package/music-player/android-app/rust/src/service_jni_support.rs:64` through
  `package/music-player/android-app/rust/src/service_jni_support.rs:68`),
  with no volume or unit,
  and the parent folder is read from the URI's last path segment,
  not `RELATIVE_PATH` or `DATA`
  (`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackFingerprint.kt:276`).
- `rust/src/fingerprint.rs` and `TrackFingerprint.kt`:
  no longer cache keys.
  Built for persistence:
  the encrypted cache keys on size,
  time,
  name and content ID.
  Both files remain,
  and `TrackFingerprint.of` still calls `nativeFingerprint`
  (`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackFingerprint.kt:373`)
  for the in-memory metadata map in `RustEngine`
  (`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/RustEngine.kt:399`).
- MediaStore gives whole-second times and SAF millisecond ones,
  and neither gives btime.
  Pass them as they come:
  the two views find each other's records by size and names (DESIGN 9c).
  The parent folder name comes from `RELATIVE_PATH` (API 29+) or the legacy `DATA` path,
  and from the tree on the SAF side.
  Not built:
  `TrackFingerprint.metaOf` takes the folder from the URI path segment
  (`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackFingerprint.kt:276`)
  and passes no btime,
  and the native listing sets `btime_ns: None` (`package/music-player/android-app/rust/src/service_jni_support.rs:68`).
- Pages first,
  the same as the desktop:
  `Pagination.kt` pages the media library over its relative paths (the same rules as `pagination.rs`),
  so the service computes each page's clusters from the cursor's rows and looks up the screen's rows;
  `TrackListPane.kt` reports its first visible row (`reportFirstVisibleTrack`) for pages too wide for one read.
  A media library with no single common top folder puts most of itself on one page,
  which reads the folders on screen (DESIGN 3a).
  Hold the whole cache in memory when it fits.
  The cache lives in `filesDir` (the phone's own storage),
  never on the SD card.
  Not built for page reads:
  `Pagination.kt` exists at
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/Pagination.kt`,
  and `reportFirstVisibleTrack` exists at
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FirstVisibleTrack.kt:48`,
  but `TrackMeasures.readMeasures` reads the whole list track by track
  (`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackMeasures.kt:150`),
  and no app code calls `preload`.
  The cache folder is `filesDir/peak-cache`
  (`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TruePeakGain.kt:41`).
- Keystore:
  an AES key in `AndroidKeyStore` (no user authentication,
  so nothing to show) wraps the library secret;
  the wrapped blob lives in app files;
  Kotlin unwraps and hands it to Rust as an `Answer`:
  a missing key or a blob that won't unwrap is Lost,
  a `KeyStoreException` is Unreachable (DESIGN 8a).
  Built:
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PeakCacheKeystore.kt` wraps and
  unwraps the secret under `filesDir/peak-cache/secret.sealed`,
  and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TruePeakGain.kt` passes the
  answer to the native service.
  The shared notice decision is not called here,
  and Android shows no keystore notice.
  Android also writes no time or Opus locks:
  `package/music-player/android-app/rust/src/service_actor.rs:46` returns no Opus content,
  and `package/music-player/android-app/rust/src/service.rs:105` has no relock mutation.
- Backups:
  today `allowBackup` is true with no rules,
  so Auto Backup and transfers copy `filesDir`.
  Add `dataExtractionRules` (and `fullBackupContent` for versions before 12) that leave `secret.sealed` out:
  off this phone it can never open.
  The rest of the cache may stay (DESIGN 8a).
  Built:
  `package/music-player/android-app/app/src/main/AndroidManifest.xml:24` keeps `allowBackup` true,
  and `package/music-player/android-app/app/src/main/AndroidManifest.xml:25` and
  `package/music-player/android-app/app/src/main/AndroidManifest.xml:26` point at both rule files,
  and `package/music-player/android-app/app/src/main/res/xml/data_extraction_rules.xml:5`,
  `package/music-player/android-app/app/src/main/res/xml/data_extraction_rules.xml:15` and
  `package/music-player/android-app/app/src/main/res/xml/backup_rules.xml:4` leave `peak-cache/secret.sealed` out.
- Restore:
  start the media library query or the folder walk (the opened folder stays plain) while unwrapping the secret;
  once either gives it,
  open the selected track's URI from the sealed part (`ParcelFileDescriptor`),
  seek to the position,
  then build the library (DESIGN 3b).
  Not built:
  `PlaybackService` streams the whole library before `controller.finishBuilt` or `controller.finishLoad`
  (`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlaybackService.kt:936`),
  and `PlayerController.restoreSelectedTrack` takes the already-built library
  (`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerController.kt:807`).
  The sealed selected URI itself is built (section 4).
- `PeakSweepService.kt` line 171 holds the whole library in one map (`library.associateBy`).
  That is the next memory limit after the cache at very large libraries.
  It is outside this design;
  fix it separately or leave it,
  as you prefer.
  Still present at
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PeakSweepService.kt:171`.

## 4. Outside the cache, inside "at rest"

The owner's definition:
"The entire computer is turned off and someone takes the disk and decrypts it."
At rest is in scope,
so these files count too.
They name tracks today,
so the disk would list music even after the cache is fixed.

### Desktop session selected track

- File:
  `package/music-player/desktop-app/src/session_record.rs` (`Session.selected`).
- What it keeps:
  the selected track's full path.
- Change:
  the session's sealed part:
  its path inside the opened folder (DESIGN 3b).
- On `main`:
  built.
  `selected_sealed` is defined at `package/music-player/desktop-app/src/session_record.rs:61`,
  saving seals the relative path in `package/music-player/desktop-app/src/controller_audio.rs:256`,
  and restore opens it in `package/music-player/desktop-app/src/controller/command_dispatch.rs:406`.

### Desktop unplayable notice entries

- File:
  `package/music-player/desktop-app/src/unplayable_notification_logic.rs` (`entry_id`),
  saved by `unplayable_notification_history.rs`.
- What it keeps:
  `track_fingerprint(path, 0, 0)`:
  an unkeyed hash of the path,
  so anyone can test a guessed path.
- Change:
  the same opaque ref.
- On `main`:
  built with a keystore-keyed hash,
  not the cache's `opaque_ref`.
  `entry_id` hashes the path with the OS-keystore secret
  (`package/music-player/desktop-app/src/unplayable_notification_logic.rs:87` and
  `package/music-player/desktop-app/src/unplayable_notification_logic.rs:88`),
  and `package/music-player/desktop-app/src/unplayable_notification_history.rs` removes the legacy unkeyed file.
  `CacheHandle::opaque_ref` exists but is marked `#[allow(dead_code)]` at
  `package/music-player/desktop-app/src/peakcache_handle.rs:157`.

### Android session selected track

- File:
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SessionStore.kt` (`KEY_SELECTED`,
  `KEY_SELECTED_DISPLAY`).
- What it keeps:
  the selected track's URI and its display name.
- Change:
  the session's sealed part (DESIGN 3b).
- On `main`:
  built.
  `KEY_SELECTED_SEALED` is at
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SessionStore.kt:104`,
  loading tries it first
  (`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SessionStore.kt:237`),
  and saving removes the plaintext keys and seals the pair
  (`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SessionStore.kt:273` and
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SessionStore.kt:279`).

### Android sweep ledger

- File:
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SweepLedger.kt`.
- What it keeps:
  FNV-1a hashes of track URIs (unkeyed).
- Change:
  key them with the library secret,
  or answer the question from the store.
- On `main`:
  built by sealing the whole ledger under the library secret.
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PeakSweepService.kt:334` opens it
  and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PeakSweepService.kt:346` seals
  it.

### Android duration file

- File:
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackMeasures.kt`
  (`MEASURE_DURATION_FILE_NAME`).
- What it keeps:
  durations keyed by `TrackFingerprint` (unkeyed hashes of the URI).
- Change:
  the cache's measurement records already carry the duration;
  drop the file.
- On `main`:
  built for the read and write path.
  `readMeasures` reads duration from MediaStore or the metadata retriever
  (`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackMeasures.kt:171`)
  and writes no TSV
  (`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackMeasures.kt:153`),
  and the native open deletes legacy duration files (`package/music-player/android-app/rust/src/service_run.rs:139` and
  `package/music-player/android-app/rust/src/service_run.rs:147`).
  Old unused duration helpers and `core/MeasureDurationStore.kt` remain in the tree.

### Opened folder paths

- File:
  `package/music-player/desktop-app/src/session_record.rs` (`Session.source_root`),
  `LibraryRoot.kt` (`KEY_TREE_URI`).
- What it keeps:
  the opened folder.
- Change:
  stays plain,
  as today.
  The owner:
  "No,
  top level folder isn't secret",
  so launch reopens it with or without a keystore,
  and its locks give the secret when the keystore can't (DESIGN 3b,
  8a).
- On `main`:
  built as settled.
  Desktop stores `source_root` plain at `package/music-player/desktop-app/src/session_record.rs:53`,
  and Android stores `KEY_TREE_URI` at
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/LibraryRoot.kt:177`.

### Other player files

Nothing else the player writes holds a folder or file name:
the desktop app persists only the session file and the unplayable-notice history (both named in this section),
and the Android app only the preferences and files listed in this section.
On `main`,
the desktop session and notice files and the Android preferences,
`peak-cache/`,
sweep ledger and legacy setup are the files found.

## 5. Moving off `decisions.db`

The old database maps path-based fingerprints to decisions,
unencrypted,
so it should go.
Two ways:

1.  Migrate,
    then delete (recommended):
    keep Turso for one release behind a migration-only feature.
    During the first sweep of each view,
    look up each file's old fingerprint in `decisions.db`;
    on a hit,
    read its content ID (1-2 small reads) and write the decision as a measurement record.
    Delete `decisions.db` and its `-wal` once every unit has been swept,
    then drop Turso in the next release.
    Saves re-measuring the whole library (about 2 hours for the owner's 77 GB at 10 MB/s).
2.  Delete and re-measure:
    simpler,
    and Turso goes at once.

On `main`,
the code took the second way,
delete and re-measure:
the desktop comment names the owner's "delete and re-measure" cutover choice
(`package/music-player/desktop-app/src/peakcache.rs:166`),
and the desktop deletes `decisions.db` and its sidecars at startup
(`package/music-player/desktop-app/src/peakcache.rs:179`).
Android does the same at startup (`package/music-player/android-app/rust/src/service_run.rs:133`,
`package/music-player/android-app/rust/src/service_run.rs:147` and
`package/music-player/android-app/rust/src/service_run.rs:161`).
The migrate-then-delete path is not built.

Either way,
deleting doesn't erase the old blocks on SSDs or copy-on-write filesystems such as ZFS,
and snapshots and backups keep the file (DESIGN 1a).
Overwrite it before deleting where that helps,
and say it in the release notes.
On `main` no overwrite step exists;
`remove_file` deletes the file directly.

## 6. To decide with the owner

- Migration way (section 5).
  `main` took the second way,
  delete and re-measure,
  as section 5 records from the code.

Settled:
the opened folder's path stays plain (section 4),
and the selected track's path inside it is sealed.
On `main` both are built for desktop and Android,
as section 4 records.

At the baseline the items listed under `Owner additions of 2026-12-20` as open stayed open here;
this plan made no decision about them.

## 7. Order of work

1.  `truepeak-core` modules and their tests,
    vectors passing.
    Modules are built in `package/music-player/truepeak-core/src/`;
    the full test port and the vectors test are not built.
2.  Desktop:
    listing fields,
    service and handle,
    keystore,
    saves,
    relock;
    then the session and notice files.
    Built:
    keystore adapters,
    the basic save timer,
    the session sealing,
    the keyed unplayable-notice history and the shared keystore-notice decision.
    Not built or only partly built:
    listing fields,
    page lookups,
    per-folder lock timing,
    relock after a view,
    page-change saves and the desktop screens for the keystore notices.
3.  Android:
    JNI shape,
    Keystore wrapping,
    MediaStore fields;
    then `SessionStore` and `SweepLedger`.
    Built:
    Keystore wrapping,
    `SessionStore` sealing and `SweepLedger` sealing.
    Partly built:
    the JNI metadata shape and descriptor copy checks.
    Not built:
    MediaStore folder and volume fields,
    page reads and resume before the whole library is built.
4.  Migration (section 5),
    then dependency cleanup.
    Built:
    delete-and-re-measure,
    the catalog dependency additions and the removal of Turso and `monochromatic-fs-id`.
    Left over:
    stale `DecisionCache` comments and docs,
    the Turso-named cleanup test in `measure_tests.rs`,
    and the old `rusqlite` comments.

## Historical baseline: what `main` still lacked (review of 2026-12-20)

A session that built and ran neither app wrote the review of `main` on 2026-12-20.
Each claim is checked against the code of `main`.

### Pages first

Claim:
both apps look tracks up one at a time or as one whole list;
nothing reads a page for the screen,
reads ahead as you scroll,
or holds the cache in memory at idle (`preload` is never called).

The code shows this.
The desktop `get_path` passes a one-item list to `lookup_page`
(`package/music-player/desktop-app/src/peakcache_service/actor.rs:183`)
and `known_paths` passes the whole list (`package/music-player/desktop-app/src/peakcache_service/actor.rs:222`).
Desktop `measure.rs` peeks the whole queue in chunks (`package/music-player/desktop-app/src/measure.rs:420`).
Android reads one item per lookup (`package/music-player/android-app/rust/src/service_actor.rs:177`)
and measures a whole list track by track
(`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackMeasures.kt:150`).
`preload` is defined at `package/music-player/truepeak-core/src/cache_library/lookup.rs:30` and
`package/music-player/truepeak-core/src/cache_flow/lookup.rs:212`,
and neither app calls it;
the desktop request enum has no preload or page request
(`package/music-player/desktop-app/src/peakcache_service.rs:48`),
and the Android one has none either (`package/music-player/android-app/rust/src/service.rs:48`).
The scroll data exists at `package/music-player/desktop-app/ui/tracks.slint:36` and
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FirstVisibleTrack.kt:48`,
but no cache call uses it.

### Locks while listing

Claim:
the desktop tries the locks on its first lookup,
after the whole folder is walked,
not folder by folder as each is listed.

The code shows this.
The owner chose to build the folder-by-folder lock timing once page reads merge,
as [the owner answers of 2026-12-20](../decision/owner-answers-of-2026-12-20-the-peak-caches-missing-parts.md) record.
The walk reads directories and calls `file_type()` only,
with no metadata or lock call (`package/music-player/desktop-app/src/scan_stream.rs:217` and
`package/music-player/desktop-app/src/scan_stream.rs:227`).
`Command::Restore` runs the whole scan (`package/music-player/desktop-app/src/controller/command_dispatch.rs:383`)
before its first cache call (`package/music-player/desktop-app/src/controller/command_dispatch.rs:405`),
and the sweep calls `known_paths` on the whole queue (`package/music-player/desktop-app/src/measure.rs:322`).
The actor hands that whole list to `lib.unlock` (`package/music-player/desktop-app/src/peakcache_service/actor.rs:118`),
and the core then loops over the folder groups of the view
(`package/music-player/truepeak-core/src/cache_flow/unlock_steps.rs:82`).

### Resume

Claim:
the desktop still walks the whole opened folder before it opens the saved track.

The code shows this.
`Command::Restore` calls `scan_root_into_queue` at
`package/music-player/desktop-app/src/controller/command_dispatch.rs:383`,
and opens the selected sealed path only after that at
`package/music-player/desktop-app/src/controller/command_dispatch.rs:406`.
`scan_root_into_queue` calls `scan_streaming` for the whole walk
(`package/music-player/desktop-app/src/controller_audio_source_installation.rs:242`)
and sets the queue only afterwards (`package/music-player/desktop-app/src/controller_audio_source_installation.rs:250`).

### Keystore notices

Claim:
neither app tells you when the keystore is locked or lost and rows wait;
the four outcomes are mapped,
but nothing shows them.

The code shows this for both app screens.
The four outcomes are the `Answer` enum at `package/music-player/truepeak-core/src/cache_library.rs:46`.
The shared decision of which notice shows is built in
`package/music-player/truepeak-core/src/cache_keystore_notices.rs`
(`KeystoreNotice` at `package/music-player/truepeak-core/src/cache_keystore_notices.rs:78`,
`KeystoreNoticeDecider` at `package/music-player/truepeak-core/src/cache_keystore_notices.rs:269`),
and neither app calls it or shows a notice yet.
The desktop Linux adapter returns the outcomes at
`package/music-player/desktop-app/src/peakcache_keystore/linux_secret_service.rs:97` and
`package/music-player/desktop-app/src/peakcache_keystore/linux_secret_service.rs:99`,
and its actor only logs the unlock at `package/music-player/desktop-app/src/peakcache_service/actor.rs:131`.
Desktop notices hold only the removed-file and no-audio messages
(`package/music-player/desktop-app/src/ui_notices.rs:30`,
and `package/music-player/desktop-app/src/ui_notices.rs:47`).
Android maps its outcomes into a native kind and secret
(`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TruePeakGain.kt:45`)
and the actor only logs the unlock (`package/music-player/android-app/rust/src/service_actor.rs:110`);
no UI shows a keystore notice.

### Android locks

Claim:
Android writes no time or Opus locks,
so only its keystore opens the store there.

The code shows this.
Android's `no_opus_content` returns `None` (`package/music-player/android-app/rust/src/service_actor.rs:46`),
and its unlock passes that resolver with the keystore answer
(`package/music-player/android-app/rust/src/service_actor.rs:104`).
Its only cache mutations are `Write` and `Forget` (`package/music-player/android-app/rust/src/service.rs:105`),
so no relock request exists and no time or Opus lock is written.

### Disks

Claim:
the desktop doesn't start a new unit at a mount point inside the opened folder.

The code shows this.
The walk uses `file_type()` only (`package/music-player/desktop-app/src/scan_stream.rs:227`).
`listed_from_path` reads metadata per file but takes only size,
time and birth time,
and builds the folder from one path component (`package/music-player/desktop-app/src/peakcache.rs:74`).
No code reads a device number to split a unit;
the unit key in `package/music-player/truepeak-core/src/cache_flow/units.rs:44` uses only the first folder's smallest
stat ID and its depth.

### Tests

Claim:
`truepeak-core` has 8 cache tests where the reference crate had 38,
and the byte-for-byte vectors test isn't among them.

The code shows otherwise.
`package/music-player/truepeak-core/src/cache_privacy_tests.rs:368` to
`package/music-player/truepeak-core/src/cache_privacy_tests.rs:810` holds 13 cache tests,
and `package/music-player/truepeak-core/src/cache_keystore_notices_tests.rs:64` to
`package/music-player/truepeak-core/src/cache_keystore_notices_tests.rs:495` holds 12 notice tests.
No vectors test exists in `package/music-player/truepeak-core`.
The count of 38 for the reference crate does not match the reference crate:
a search of its test files finds 33 `#[test]` declarations.

### Old files

Claim:
`decisions.db` is deleted without being overwritten first.

The code shows this.
The desktop cleanup calls `remove_file` on `decisions.db` and its sidecars directly
(`package/music-player/desktop-app/src/peakcache.rs:179`),
and Android does the same (`package/music-player/android-app/rust/src/service_run.rs:147`).
No overwrite step exists.

### Comments

Claim:
a few comments and docs still name `DecisionCache`,
such as `NativeBridge.kt`,
both apps' `Cargo.toml` and `truepeak-core`'s README.

The code shows this.
`DecisionCache` appears at
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/NativeBridge.kt:179`,
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/NativeBridge.kt:308`,
`package/music-player/desktop-app/Cargo.toml:122`,
`package/music-player/android-app/rust/Cargo.toml:58`,
`package/music-player/truepeak-core/README.md:32`,
and `package/music-player/truepeak-core/README.md:102`.
`decisions.db` also remains in `NativeBridge.kt` at
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/NativeBridge.kt:182`.
