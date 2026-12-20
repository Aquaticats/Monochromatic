# Handover: shared Search on UniFFI's JNI backend

Open work on moving the music player's Search into `package/music-player/search-core`
and binding Android to it through UniFFI's JNI backend.
What set it going:
[owner answers of 2026-12-20](../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md),
which also numbers the plan's steps.

## Where things live

- The plan and its prototype:
   the bundle `shared-search-bundle.zip` in the owner's Downloads folder.
   Its `REPO_PLAN.md` is the order of work,
   `UNIFFI.md` holds the UniFFI findings,
   and `evidence/` holds the measurements and the prototype that steps 1 and 2 port from.
   None of it is in the repository yet.
- The design:
   `package/music-player/PROPOSAL.shared-core.md`,
   not yet revised for this plan.

## State (2026-12-20T10:01:26-05:00)

Nothing is merged yet.
Nine Pi runs are going,
each in its own worktree `.claude/worktrees/pi-<name>` and its own unit `pi-<name>`,
with its run folder in the runs folder `pi-runs` under the account's agent scratch folder.
When one ends,
the session reads its report,
checks its branch,
merges it into `main` and removes its worktree.

The first start of the first eight ended without a run at about 09:45 (-05:00):
their batch lists said `"cpu": 2`,
which the launcher reads as a quota of 2 percent of one processor,
and Pi could not answer inside the driver's start-up waits.
They were started again with `"cpu": 200` at 09:55 and each took its prompt,
so their run folders end in `-2`
(`-3` for the feruca vet,
whose second start was a probe under the same quota).
The ninth run mends the launcher so that such a quota is refused.

- `music-player-search-core-holds-the-desktops-search`
   (branch `feat/music-player-search-core-holds-the-desktops-search`):
   step 1,
   the move and the desktop's imports.
   Steps 2 and 4 start only after it has merged,
   because they share the crate,
   the catalog and tables `file-enforcer` generates.
- `music-player-android-app-kotlin-generator-crate-for-uniffis-jni-backend`
   (branch `feat/music-player-android-app-kotlin-generator-crate-for-uniffis-jni-backend`):
   step 3.
   Its report says what the catalog's trust policy made of the UniFFI crates.
   It adds a crate as step 1 does,
   so step 1 merges first and this branch takes `main` and regenerates what a tool writes.
- `uniffi-jni-backend-findings-of-the-shared-search-prototype-get-troubleshooting-records`
   (branch `docs/troubleshooting-uniffi-jni-backend-findings-of-the-shared-search-prototype`):
   one record per UniFFI finding.
   Its report says whether UniFFI offers any way to name the library loader.
- `music-player-shared-search-plan-and-prototype-results-enter-the-planning-records`
   (branch `docs/planning-music-player-shared-search-plan-and-prototype-results`):
   the plan and the prototype's results in `doc/planning/`.
- `vet-icu4x-collator-for-the-shared-search-tie-order`,
   `vet-feruca-for-the-shared-search-tie-order` and `vet-rust-icu-ucol-for-the-shared-search-tie-order`
   (branches `docs/audit-<name>`):
   one evidence file each in `doc/audit/` for the collator research the owner chose.
   Measuring the candidates that pass,
   and the vet report with its ranking,
   are rounds still to start.
- `triple-buckets-measured-on-the-real-music-library`
   (branch `docs/planning-triple-buckets-measured-on-the-real-music-library`):
   pairs against triples on the real library,
   for the owner's decision on Android's triple buckets.
   Before a note from the session reached it,
   this run printed the first line of the library's path list,
   so one track's path went to the writer pool's provider;
   the owner was told at 10:01 (-05:00).
- `pi-launcher-refuses-a-cpu-quota-a-start-cannot-finish-under`
   (branch `fix/pi-shared-subagent-driver-the-launcher-refuses-a-cpu-quota-a-start-cannot-finish-under`):
   the launcher refuses such a quota,
   a throttled start says it was throttled,
   and `doc/troubleshooting/pi-run-starts-that-ended-without-a-run.md` gets the eight starts.
   The session "CLI git rust implementation handover" agreed that this session makes the change.

## The peak-cache parts the owner added (2026-12-20)

The owner,
at about 09:51 (-05:00):
"Still missing from the cache plan:
page-at-a-time reads,
read-ahead while scrolling,
keystore notices,
Android's locks,
and resuming the saved track before the whole folder is walked.
Do them."
The message came with a review of `main` against the cache plan,
written by a session that built and ran neither app.
The plan is the bundle `cache-privacy-bundle (1).zip` in the owner's Downloads folder
(`DESIGN.md`,
`REPO_PLAN.md` and a reference crate);
none of it is in the repository's documents yet.

That review lists more that `main` lacks and the owner did not name:
holding the cache in memory at idle (`preload`),
trying a folder's locks as it is listed,
a new unit at a mount point,
the reference crate's tests,
overwriting the old `decisions.db` before deleting it,
and comments that still name `DecisionCache`.
They are not started.

Six runs for it were started at 10:03 (-05:00),
each from the bundle's `DESIGN.md` and `REPO_PLAN.md`:

- `music-player-desktop-app-true-peaks-for-the-screen-come-from-one-page-read`
   (branch `feat/music-player-desktop-app-true-peaks-for-the-screen-come-from-one-page-read`):
   page-at-a-time reads on the desktop.
   Read-ahead while scrolling starts after it has merged,
   because both change the cache service and `measure.rs`.
- `music-player-desktop-app-resumes-the-saved-track-before-the-folder-is-walked`
   (branch `feat/music-player-desktop-app-resumes-the-saved-track-before-the-folder-is-walked`):
   resume on the desktop where the keystore gives the secret.
   Resume from a folder's locks needs locks tried while the folder is listed.
   The owner chose to have that built once page reads have merged
   ([owner answers of 2026-12-20 on the cache][cache-answers]);
   its round is not started.
- `music-player-android-app-writes-and-tries-time-and-opus-locks`
   (branch `feat/music-player-android-app-writes-and-tries-time-and-opus-locks`):
   Android's locks.
   Page-at-a-time reads and read-ahead on Android start after it has merged.
- `music-player-truepeak-core-decides-which-keystore-notice-shows`
   (branch `feat/music-player-truepeak-core-decides-which-keystore-notice-shows`):
   which keystore notice shows and when,
   with no screen in it.
   Putting the notices on each app's screen follows,
   one round an app.
- `music-player-peak-cache-privacy-design-enters-the-planning-records`
   (branch `docs/planning-music-player-peak-cache-privacy-design`)
   and `music-player-peak-cache-repo-plan-and-what-main-lacks-enter-the-planning-records`
   (branch `docs/planning-music-player-peak-cache-repo-plan-and-what-main-lacks`):
   the design and the plan in `doc/planning/`,
   the second with where `main` stands for each item.

The step 1 run of the shared Search plan changes the same desktop crate,
so step 1 merges first and each desktop cache branch takes `main` after it.
No Android device was attached,
so what only a device shows stays owed for both plans.

Android's cache rounds edit `android-app/rust/src/lib.rs` and `android-app/rust/Cargo.toml`,
so step 4 of the shared Search plan takes `main` after them.

Not started,
and what each waits for:

- Listing `search-core` for releases and caches:
   step 1 merged.
- Step 2,
   with the path swap Android needs (`prepare_replacement` and `apply_replacement`):
   step 1 merged,
   and a design of the index's Android surface with no concurrency lock,
   which the owner sees before the step starts
   ([the answers' section "Concurrency locks"][shared-search-answers]).
   The outside prototype held the index behind a read-write lock and two mutexes.
- Step 4:
   steps 2 and 3 merged.
- Steps 5 and 6:
   step 4 merged.
- The revision of `package/music-player/PROPOSAL.shared-core.md`,
   the decision's entry in `doc/decision/music-player-android-port.md`
   and the cleanup of `doc/handover/music-player-android-port.md`:
   the planning records merged,
   so the proposal can cite them.

## What waits, and for what

- Step 5's fix for library loading waits for a Robolectric run of the unmodified generated Kotlin.
   Only a confirmed break leads to the fork fix,
   and before it a read of the loader template and the issues at `mozilla/uniffi-rs`:
   a hook that exists there makes the fork a plain `rev` pin.
- Step 7 waits for three things the owner decides:
   the collator research the owner chose,
   a measurement of triple buckets on the real library,
   and whether Android may match with Rust's Unicode tables.
- Step 8 waits for the Pixel 6:
   `adb devices` listed no device on 2026-12-20.

## What the plan leaves out

Found by reading the plan against the repository on 2026-12-20.

- A second shared crate is named wherever `truepeak-core` is:
   `desktop-app/BUILD` (container mounts and invalidation sources),
   the root `BUILD` (`workspace_sources_package_music-player_desktop-app`),
   `package/monorepo-task/core-exec/src/music-player-release-selection.ts`,
   `music-player-desktop-action-cache.ts` and `music-player-windows-tests-action-launch-prune.ts` beside it,
   and the cache pruning in `.github/workflows/music-player-release.yml`.
- `search_index_query.rs` carries a `dylint_lib` suppression,
   so `search-core` joins the `cargo-dylint` list in `file-enforcer.config.jsonc`.
- The new crates need what every package has:
   a `BUILD` like `truepeak-core`'s,
   a `README.md`,
   `LICENSES` and a `license` field.
   Checks run through Pants tasks and nextest,
   where the plan names raw `cargo` commands.
- The desktop's Pants test target is the check that `../search-core` is found:
   it builds in a container that mounts sibling crates,
   so a local `cargo test` proves nothing about that.
- The two `uniffi-bindgen-kotlin-jni` crates have one release each,
   published by token by the account that publishes `uniffi`.
   Whether the catalog's `no-downgrade` trust policy passes them is not known;
   the catalog sync at step 2 answers it,
   and a refusal needs the owner's `trustPolicyExclude` approval.
- The plan's handover change keeps a superseded entry in the handover.
   The decision goes into `doc/decision/music-player-android-port.md`,
   and `doc/handover/music-player-android-port.md` keeps only what holds.
- The proposal's revision cites the bundle for its evidence,
   so the results move into `doc/planning/` first.
   It also still names Turso,
   which `main` replaced with rusqlite on 2026-12-19,
   and it dates UniFFI 0.33.0 to 2026-11-20 where crates.io shows 2026-11-25.
- Each UniFFI bug or gap in `UNIFFI.md` gets its own file in `doc/troubleshooting/`.

[shared-search-answers]: ../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md
[cache-answers]: ../decision/owner-answers-of-2026-12-20-the-peak-caches-missing-parts.md
