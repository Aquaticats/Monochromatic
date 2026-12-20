# Music player: one Rust core, generated platform apps

A proposal to collapse the desktop and Android music players onto a single shared Rust core,
then use that work to seed a published,
reusable Rust package that builds one UI codebase into both a Slint desktop app and a Jetpack Compose Android app.

## Status and audience

Proposal and design document,
dated 2026-06-21,
refined 2026-07-03 with the slopo drift measurements,
and revised 2026-12-20 for the binding choice and the first shared piece.
Only part is implemented:
`truepeak-core` exists,
and of [the shared Search plan][shared-search-plan] four steps are on `main`:
step 1,
the crate `package/music-player/search-core` that the desktop imports,
step 2,
that crate's UniFFI surface behind its `uniffi` feature,
step 3,
the Kotlin generator crate `package/music-player/android-app/uniffi-bindgen`,
and step 4,
the JNI scaffolding in `package/music-player/android-app/rust`.
No other step of that plan is.

The 2026-12-20 revision records the owner's decisions:
bind Kotlin to Rust with UniFFI's JNI backend (`uniffi-bindgen-kotlin-jni`),
not the JNA-based Kotlin backend,
and share Search first,
ahead of the staged plan.
The generated Kotlin is never rewritten.
If a Robolectric run confirms that the generated Kotlin's by-name library load breaks the tests,
the fix is one commit on the project's fork of `mozilla/uniffi-rs`
that adds a `uniffi.toml` setting naming the loader function,
also offered upstream,
with the catalog's UniFFI entries pinned by `git` and `rev` until a release has it
([owner answers, "How the generated Kotlin loads the native library"][owner-answers-loading],
[the library-loading record](../../doc/troubleshooting/uniffi-jni-generated-kotlin-loads-library-by-name-with-no-hook.md)).
No account holds a fork yet,
and which account does and the text of any pull request are open.
A throwaway prototype backs the revision
(the desktop Search index exported through the JNI backend,
measured against hand-written JNI on a million paths);
see [Prototype evidence](#prototype-evidence-2026-12-20) and [prototype results of 2026-12-20][prototype-results].

Written to be passed around inside and outside the team.
It assumes familiarity with Rust and mobile or desktop app structure,
but not with this repository.
Internal references use relative links so a reader with the repo checked out can follow them.

## The endgame (north star)

The ambition is larger than this one app.
The endgame is a published,
reusable Rust package
(working name "slint-or-jetpack") that **any Rust app can import to build one UI codebase into two native UIs**:
a Slint desktop app and an Android Jetpack Compose app.
You describe the UI and wire it to your Rust logic once;
the package's build step produces both the desktop Slint app and the Android Jetpack Compose app,
each idiomatic on its platform.

The music player is the first consumer and the proving ground,
not the published product.
Its two apps already share most of their behavior,
so refactoring it onto a shared core and then onto this UI layer is what designs the package's API,
surfaces the hard cases (a real audio engine,
real platform integration,
real persistence),
and shows whether "write the UI once in Rust,
get Slint
and Compose" holds up under a non-trivial app rather than a demo.

Two distinct things come out of this work:

- `music-player-core`:
   the music player's own shared domain logic (decode,
   normalization,
   queue,
  pagination,
   session,
   engine).
   An in-repo crate the app owns.
   **Not** the published artifact.

- "slint-or-jetpack":
   the general cross-platform UI package,
   factored out of what the two music-player adapters end up having in common.
   **This** is the artifact that graduates into a published,
   versioned package other Rust apps depend on.

This is the direction,
not a finished design.
The central technical bet,
that one UI description can render as idiomatic Slint on the desktop and idiomatic Jetpack Compose on Android,
is also the hardest part and the main open question.
The staged plan below deliberately builds the shared core
and thin per-platform adapters first,
so the UI package has a real app to be extracted from and proven against before anyone else depends on it.

## Why: the same player, built twice

Today `package/music-player` ships the same player implemented twice.

- `desktop-app/` is Rust plus Slint.
   Its `src/` holds the full domain in Rust:
   decode,
   opus,
  true-peak,
   fingerprint,
   queue,
   pagination,
   relpath,
   session,
   plus a PipeWire and cpal engine.

- `android-app/` is Kotlin plus Jetpack Compose over a Rust library reached through hand-written JNI.
   The Rust side re-implements decode,
   opus,
   true-peak,
   fingerprint,
   and the engine;
   the Kotlin side **separately** re-implements queue,
   pagination,
   relpath,
   session,
   shuffle,
   and normalization in `core/*.kt`.

The duplication is real and already drifting.
The two Rust `truepeak.rs` files differ by
+460/-251 lines (Android added a windowed scan for tracks over 90 seconds that desktop lacks),
`opus.rs` by +229/-133,
and `error.rs` by +219/-144.
The pure logic lives in two languages with no shared source of truth,
so a fix or a tweak has to be made,
reviewed,
and tested twice,
and the two copies quietly diverge between those moments.

The original Android port decision (`../../doc/decision/music-player-android-port.md`,
2026-06-12) already planned the fix:
ship the whole engine,
including queue,
pagination,
relpath,
and session,
as a library reached through UniFFI,
with Kotlin doing only Compose UI,
audio output,
and file access.
A later audit (`android-app/kotlin-rust-boundary.md`) reversed that and kept the pure logic in Kotlin for simplicity.
This proposal returns to the original direction and pushes past it.

## The drift is measured now

Since this proposal was first written,
the repository runs slopo,
an embedding-based duplicate-code detector configured in `../../slopo.conf.yaml`,
across the whole monorepo.
It groups near-identical code into clusters and reports this player's duplication on every run,
which turns the drift from a one-time observation into a standing,
measured signal.

The clusters for these two apps are kept visible on purpose.
Every other by-design near-duplicate in the repo is dismissed in `../../slopo.ignore.txt`,
but the music-player android and desktop pairs are deliberately left out of that list,
so they keep surfacing in the report.
A comment in that file records why and points back to this proposal:
do not dismiss them until the Android core is rewritten in Rust and the divergence is gone.
The detector keeps surfacing exactly the debt this proposal exists to remove.

The clusters measured on 2026-07-03 fall into the same two tracks the staged plan already separates.

- Same-language Rust,
   re-implemented between `android-app/rust/src` and `desktop-app/src`.
   This is the audio DSP core,
   the stage-2 scope:
   `decode`,
   `opus`,
   `error`,
   `truepeak`,
   the `engine` worker loop,
   and the peak-cache service (`android-app/rust/src/service.rs` against
  `desktop-app/src/peakcache_service.rs` and `desktop-app/src/peakcache_handle.rs`).
   A shared crate can absorb these directly,
   because both copies are already Rust.

- Cross-language,
   re-implemented between `android-app/app/src/main/kotlin/.../core` in Kotlin and `desktop-app/src` in Rust.
   This is the pure logic,
   the stage-3 and stage-4 scope:
   `Queue`,
   `Pagination`,
   `RelPath`,
   `AudioExtensions`,
   `Normalization`,
   and `PlayerController`,
   each paired with its `desktop-app/src` counterpart.
   `Normalization.kt` still duplicates gain logic that already lives in the `truepeak-core` crate,
   so even the one module where extraction has started has not retired its Kotlin copy.

A cross-language pair cannot be de-duplicated by extracting a shared function,
because the two copies are in different languages.
Its only real remediation is this proposal's rewrite,
not a shared helper,
which is why those clusters stay visible in the report rather than being dismissed as by-design.

## Target architecture

```text
package/music-player/
  core/                         shared library: all platform-agnostic logic, published over time
  search-core/                  shared Search index and matcher (first shared piece, proposed)
  truepeak-core/                shared true-peak meter and peak cache (exists today)
  desktop-app/                  thin adapter: Slint UI + PipeWire/cpal output + filesystem source
  android-app/
    rust/                       thin adapter: UniFFI JNI scaffolding + AAudio output, depends on the core
    app/                        thin adapter: Compose UI + MediaSession + SAF/MediaStore
```

The core may stay several crates rather than one.
UniFFI's JNI backend is built for that shape:
each crate exports its own interface,
and the one top-level crate that builds the Android library
(`android-app/rust`) depends on all of them and generates the JNI scaffolding for every one.

Within the music player,
the core holds the behavior.
Each app is a thin adapter that supplies a platform UI,
an audio output backend,
file access,
and platform integration,
and otherwise defers to the core.
These two adapters are also the raw material the "slint-or-jetpack" package is later factored out of.

What the core owns (existing or moved out of both apps):

- Audio:
   `decode` (the `Source` trait plus the symphonia and opus implementations and the shared `open_media_source` tail),
   `opus`,
   `truepeak`,
   `error`,
   `fingerprint`.
- Pure logic:
   `queue`,
   `pagination`,
   `page`,
   `relpath`,
   `displaypath`,
   `shuffle_mode`,
   `session` model,
   `normalization` gain formula,
   `audio_extensions` allowlist and predicate.
- Engine:
   the decode to ring-buffer to gain worker loop,
   the atomic control block,
   and the command channel,
   all behind an `Output` trait.
- Persistence:
   the encrypted peak cache in `truepeak-core`,
   designed in [peak cache privacy design][peak-cache-privacy-design],
   and the session record whose selected track is sealed under the cache's library secret,
   plus the snapshot type the UI reads.

What stays in each app (the thin adapter):

- Desktop:
   the Slint UI,
   the PipeWire and cpal output implementations,
   the KDE and taskbar integration,
   the filesystem watcher,
   the command-line entry,
   and platform thread scheduling.
- Android Rust:
   the UniFFI facade that replaces hand-written JNI,
   and the AAudio output.
- Android Kotlin:
   Compose UI,
   the `MediaSessionService`,
   permissions,
   the SAF persistable permission grant,
   the SAF and MediaStore enumeration that hands display strings and content URIs to the core,
   the WorkManager peak-sweep scheduler,
   and audio focus handling.

## Key decisions

- **Move the pure UI-driving logic into Rust.**
  Queue,
   pagination,
   relpath,
   session,
   shuffle,
   and normalization become Rust in the core;
   the Kotlin re-implementations are deleted.
   This is the single source of truth that ends the drift.

- **Bind Kotlin to Rust with UniFFI's JNI backend.**
  Generated,
   type-safe Kotlin bindings carry the structured snapshots (page lists,
   track lists,
   enums,
   session) across the boundary,
   replacing hand-written JNI marshaling.
   This was the original port plan and is the foundation of the generation endgame.
   The backend is `uniffi-bindgen-kotlin-jni`
  (UniFFI 0.33.0,
   tag committed 2026-11-25),
   which generates JNI on both sides,
   so there is no JNA:
   the GrapheneOS unknown that made the port choose raw JNI on 2026-06-12 does not arise
  ([the Android port decision][android-port-decision]).
   Its README calls the backend experimental.
   The owner's decision (2026-12-20) is to use it and fix any bug in a fork of UniFFI;
   no fork exists yet,
   and which account holds it and the text of any pull request are open.
   On the host JVM the prototype measured the UniFFI `List<String>` append at 1,086 ms
   against 972 ms through hand JNI for a million paths,
   and typed UniFFI records added 0.5 to 0.8 ms to a 500-row search
  (see [Prototype evidence](#prototype-evidence-2026-12-20)).

- **Unify the playback engine behind an `Output` trait.**
  The decode-to-output worker becomes shared;
   each platform implements only the output backend.

- **Share the encrypted peak cache in `truepeak-core`.**
  Both apps already use `truepeak_core::PrivacyCacheLibrary`,
   the encrypted segment store designed in [peak cache privacy design][peak-cache-privacy-design],
   which replaced the earlier Turso-backed plan;
   the session record keeps its plain fields and seals the selected track under the cache's library secret.

## Design seams

- **decode opener split.**
  `core::decode::open_media_source(Box<dyn MediaSource>, Hint)` is the shared tail (Android already factored this).
   Each app keeps a thin opener:
   desktop from a path,
  Android from a borrowed file descriptor opened off a `content://` URI.

- **Output trait.**
  `trait Output { fn reconfigure(&mut self, spec, playing) -> producer; fn set_playing(&mut self, playing); }`.
   Desktop's PipeWire and cpal output and Android's AAudio stream each implement it;
   the shared worker drives it.
   Today neither side abstracts output.

- **UniFFI across the crate boundary,
   confirmed by the 2026-12-20 prototype.**
  Each shared crate carries feature-gated UniFFI derives and exports
  (`#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]`,
   off for desktop,
   on for Android).
   The JNI backend does not use library mode:
   it parses the Rust sources of the top-level crate and its dependencies
  (`uniffi_parse_rs`),
   honoring the features Cargo enabled,
   and `android-app/rust`'s `build.rs` generates the JNI scaffolding for all of them.
   The prototype confirmed this with the Search crate:
   a feature-gated derive in the dependency and an exported object,
   with 98 moved desktop tests still passing in the new crate
  ([prototype results][prototype-results]).
   A feature turned off removes the export from both the scaffolding and the Kotlin.

- **Generated code in the repo's builds.**
  The scaffolding is `include!`d from `OUT_DIR` inside one module that holds only generated code,
   with the approved allow beside its reason
  ([owner answers, "The lint allow on the generated scaffolding"][owner-answers-lint],
   [the scaffolding record](../../doc/troubleshooting/uniffi-jni-scaffolding-unsafe-op-in-unsafe-fn-in-edition-2024.md)):
  `#[allow(unsafe_op_in_unsafe_fn, clippy::all, clippy::pedantic, clippy::restriction, clippy::nursery)]`.
   The generated code trips edition 2024's `unsafe_op_in_unsafe_fn` 37 times,
   and the repo runs clippy with `--deny warnings`.
   The Kotlin is generated by the in-repo binary `musicplayer-kotlin-bindgen`
  (`package/music-player/android-app/uniffi-bindgen`),
   which calls `uniffi_bindgen_kotlin_jni::main()`;
   step 3 of the shared Search plan is on `main`.
   It is generated from the same sources the library is built from,
   because UniFFI's checksum check is off for source-parsed bindings
  (upstream issue 2932,
   [the checksum record](../../doc/troubleshooting/uniffi-jni-source-parsed-bindings-check-no-api-checksums.md)),
   so a stale binding would not be caught at load.
   Release builds keep the generated classes from R8:
   the scaffolding calls Kotlin lift functions by class,
   name and descriptor,
   and a shrunk build without keep rules fails on the first call
  ([the R8 record](../../doc/troubleshooting/uniffi-jni-bindings-ship-no-r8-keep-rules.md)).
   Settings for minSdk 26:
   `java_8_compatible = true`
  (no `java.lang.ref.Cleaner`,
   no `reachabilityFence`,
   both newer than API 26).

- **The UniFFI fork.**
  No fork exists yet.
   The generated Kotlin is never rewritten.
   If a Robolectric run of the unmodified generated Kotlin confirms that its by-name library load breaks the tests,
   one commit on a fork of `mozilla/uniffi-rs` under the owner's account
   adds a `uniffi.toml` setting that names the loader function,
   also offered upstream,
   and the catalog's UniFFI entries move to `git` and `rev` pins until a release contains it
  ([owner answers, "How the generated Kotlin loads the native library"][owner-answers-loading]).
   Which GitHub account holds the fork and the text of any pull request are open.
   When a fork fix is needed,
   the repository's crates take UniFFI's direct dependencies
  (`uniffi`,
   `uniffi-bindgen-kotlin-jni`,
   `uniffi-bindgen-kotlin-jni-runtime`) from one catalog entry each,
   either the exact crates.io release (`=0.33.0`) or the fork as a `git` and `rev` pair.
   Cargo then takes UniFFI's internal crates from the same revision,
   so no `[patch]` table is needed;
   the prototype checked that with a pin to upstream `main`.
   The pins return to a crates.io release once one contains every fix the project uses.

- **The UI reads snapshots per action,
   not per frame.**
  The controller rebuilds an immutable UI snapshot only on a user action or an engine event,
   and Compose observes it.
   So the core returns one snapshot per action across the boundary,
   which is the bounded cost that makes moving the state into Rust sound rather than a per-frame tax.

## Constraints that must not break

These are correctness contracts,
not preferences.
Breaking one breaks both apps.

- **Fingerprint bit-parity.**
  Both apps call the one `track_fingerprint` function in `truepeak-core`
  (XXH3-64 from `twox-hash` with the default seed 0,
   over a domain tag,
   the length-prefixed path,
   the size,
   and the mtime nanoseconds),
   so identical inputs hash identically by construction.
  The known-answer tests in `truepeak-core/src/fingerprint_tests.rs` pin the digests to the
  xxHash reference C implementation,
   and `NativeBridgeTest` asserts the same constants through the Android JNI entry.
  No `-C target-feature` flag is involved.
  Any change to the tag,
   the seed,
   the layout,
   or the hash changes the shared fingerprint both apps compute.
  (Until 2026-10-14 this contract was `gxhash` major 3 plus an AES target feature in both `.cargo/config.toml` files;
   see `doc/decision/music-player-fingerprint-hash.md`.)

- **True-peak normalization:
   both apps are wrong today;
   replace them with one adaptive algorithm.**
  Neither implementation is correct.
   Desktop scans every track in full,
   wasteful for long content.
  Android samples a few windows and multiplies by a magic 1.26 factor,
   which over-attenuates in the common case and,
   when a window misses the loudest moment,
   under-attenuates into clipping.
   The shared core implements one correct algorithm with no safety-factor fudge.
   The cheap probe only ever classifies the track;
   it never sets the gain,
   so the applied gain is always either exact or absent,
   never an estimate:
    - Tracks shorter than 60 seconds:
       scan in full,
       compute the exact true peak,
       normalize from it.
    - Tracks 10 minutes or longer:
       do not normalize (gain correction of 0 dB,
       that is,
       play at the decoded level);
       full-scanning the longest content is not worth it.
    - Tracks from 60 seconds to under 10 minutes:
      probe four 15-second windows at the beginning plus one-third plus two-thirds plus the end.
      Use that probe only to decide hot or not hot.
      Convert each probed window's peak to dBTP.
      Then compute the classifier values:

      ```text
      spread_db = max_window_dbtp - min_window_dbtp
      headroom_db = 1 + min(3, 0.25 * spread_db)
      hot = max_window_dbtp >= -1 - headroom_db
      ```

  A safe classifier result means no normalization.
  The gain correction is 0 dB.
  A hot classifier result means scanning the remaining unsampled parts.
  Then compute the exact true peak over the whole track and normalize from that exact value.
  This is a behavior change.
  Very long tracks stop being normalized.
  Mid-length tracks are normalized only when the probe flags them.
  It is one agreed,
   correct algorithm rather than a choice between two flawed ones.
  The hot classifier is pinned by the full-library benchmark below.
  It is not a guessed safety factor.

  Benchmark evidence from 2026-06-21:
    - Measured against `~/Seafile/Plain/Music` with the desktop app's Catmull-Rom true-peak meter and decoder path.
    - 3954 audio-extension files found.
      3953 measured.
      One AAC-in-MP4 decode path failed with Symphonia's existing `aac too complex` error.
    - 3842 tracks fell in the 60-second to under-10-minute probe band.
      3652 of them truly exceeded the -1 dBTP ceiling.
    - The selected adaptive rule above produced zero false "not hot" results.
      It triggered full scans for 3752 probe-band tracks and skipped full scans for 90 probe-band tracks.
    - The best fixed margin rule with zero false skips was 4 dB.
      It full-scanned 3811 probe-band tracks.
      That is 59 more than the adaptive rule.
      Fixed margins of 3 dB and below missed at least one hot track.
    - Scanning every successfully decoded file in full would decode 879779 seconds of audio.
      The selected rule decodes 854070 seconds.
      It saves 25709 decoded-audio seconds.
      That is 2.9% while keeping exact gain whenever it applies gain.

- **The audio-extension allowlist is shared,
   the filesystem walk is not.**
  Share the extension set
  and the predicate;
   the desktop keeps its recursive filesystem expansion,
   and Android keeps its SAF and MediaStore enumeration,
   both filtering through the shared allowlist.

- **The SAF permission grant stays in Kotlin.**
  The chosen library root identity moves into the shared session,
   but the Android persistable-permission token management is a platform concern and stays in the adapter.

## Staged plan

Each stage ends with both apps building and their tests green,
committed before the next.

1.  Share Search first,
     on UniFFI's JNI backend
    (decided 2026-12-20).
     The order is [the shared Search plan][shared-search-plan].
     The desktop's Search index,
     matcher,
     ranking and their tests move into `search-core`;
     the desktop imports it,
     and Android drops its Kotlin index and matcher for the generated bindings.
     Threads stay in each app:
     the desktop keeps `search_service.rs` and its workers,
     Android keeps `SearchService.kt` and its worker and warm-up threads,
     and both call the shared index.
     How Android's threads share the index is open until the owner has seen a design without concurrency locks
    ([owner answers, "Concurrency locks"][owner-answers-locks]).
     This stage also stands up the binding machinery every later stage uses:
     the scaffolding in `android-app/rust`,
     the Kotlin codegen step in the Android build,
     the catalog entries,
     and the R8 keep rules.
     The 2026-12-20 prototype was the throwaway multi-crate spike this stage used to be;
     steps 1 and 3 of the shared Search plan,
     the `search-core` crate and the Kotlin generator crate,
     are already on `main`;
     no other step is.
     The 37 hand-written JNI exports of today's bridge stay until the stages that move their code.
2.  Migrate the audio DSP core (decode,
     opus,
     error,
     fingerprint),
     the proven duplication and lowest risk,
     and replace both true-peak implementations with the one adaptive algorithm above.
     Point both apps at the core,
     delete their copies,
     keep each app's thin opener.
3.  Migrate the pure logic (queue,
     pagination,
     page,
     relpath,
     displaypath,
     shuffle,
     session model,
    normalization,
     audio extensions).
     The desktop Rust is the canonical source;
     its tests come along.
4.  Export the pure logic through UniFFI
    (the codegen step exists since stage 1),
     and delete the Kotlin re-implementations;
     Compose consumes the generated bindings and the snapshot type.
     The hand-written JNI exports move to UniFFI as their code moves,
     and the `jni` crate leaves the Android library when the last one does.
5.  Unify the engine behind the `Output` trait;
     each app provides only its output backend.
     This is the largest reconciliation and may itself be split into sub-steps.
6.  Move the rest of persistence onto the shared encrypted peak cache in `truepeak-core`
    ([peak cache privacy design][peak-cache-privacy-design]),
     which replaced the earlier Turso plan;
     delete the per-app stores.
7.  Documentation,
     linting,
     and user-boundary verification on both platforms.

Beyond stage 7,
the framework endgame:
factor out what the desktop Slint adapter and the Android
Compose adapter have in common into the standalone "slint-or-jetpack" package,
prove its API against a second consumer,
and publish it.
The music player stays its first user.

## Verification

Verification must cross both build boundaries,
not just compile.

- Core:
   run the full test suite plus the Rust linter (line budget and required documentation) and clippy,
   all zero-error.
- Parity:
   a fingerprint test asserting equal inputs hash equally,
   and a synthetic-PCM true-peak test,
   both passing against the unified core;
   these guard the two parity contracts above.
- Desktop:
   build,
   then run on a real folder and confirm playback,
   transport,
   seek,
   volume,
   shuffle
  and repeat,
   pagination,
   and session restore at the user boundary.
- Android:
   cross-compile for device and emulator,
   assemble the app,
   confirm the generated Kotlin compiles,
   and run unit and on-device tests including real audio,
   background playback,
   and lockscreen controls.
   Host JVM tests load the host build of the native library
  (as the heading tests do today),
   so generated bindings are tested without a device.
   A release build runs on the device at least once per binding change,
   because only it applies the R8 keep rules.
- Persistence:
   confirm peak-cache records survive a hard process kill on both platforms and that a cache miss self-heals.

## Open questions and risks

Only real items belong here;
an empty list is a valid state.

- **Concurrency locks.**
  How Android's threads share the index is open until the owner has seen a design without concurrency locks,
   and step 2 waits for that design and the owner's word
  ([owner answers, "Concurrency locks"][owner-answers-locks]).
   The owner's instruction is "Use as few of them as possible,
   preferably none."
   The outside prototype's concurrency design is not adopted.

- **The order of tied Search results on Android.**
  Results that tie on everything else are ordered on Android by its ICU collator
  (`railCollator()` in `SearchIndexRank.kt`),
   and the desktop orders them by its own key:
   lowercased,
   accents dropped,
   then code point.
   The owner chose to research a shared collator first,
   and step 7 waits for that result and the owner's decision
  ([owner answers, "The order of tied Search results on Android"][owner-answers-ties]).
   Adopting the desktop's key on Android is not decided.

- **Android's triple buckets.**
  Android's index has triple buckets;
   the desktop's does not.
   The proposal is to drop them:
   on the prototype's synthetic library they cost 40% more append time and 24 MB at a million tracks,
   and sped up `kafe` by about 2.3 ms and `アアタ` by about 0.4 ms;
   the other queries of three or more characters stayed within noise.
   See [prototype results, Triple buckets][prototype-results-triples].
   This is not decided:
   a measurement on the owner's real library comes first
  ([owner answers, "What these answers leave open"][owner-answers-open]).

- **Rust's Unicode tables on Android.**
  Whether Android may match with Rust's Unicode tables instead of its ICU is open.
   If adopted,
   code points newer than one of the two tables can match differently
  ([owner answers, "What these answers leave open"][owner-answers-open]).

- **UniFFI multi-crate generation.**
  Resolved 2026-12-20 by the prototype:
   the JNI backend generates scaffolding for every UniFFI crate the top-level crate depends on,
   feature-gated derives included.

- **UniFFI's JNI backend is experimental.**
  Its README opens with "This is an experimental crate for generating JNI-based Kotlin bindings."
  ([the Android port decision][android-port-decision]).
   The prototype hit one bug
  (object methods taking `&[u8]` generate Kotlin that does not compile in 0.33.0;
   fixed on upstream `main` on 2026-12-17,
   unreleased) that Search does not need
  ([the `&[u8]` record](../../doc/troubleshooting/uniffi-jni-object-method-taking-byte-slice-generates-uncompilable-kotlin.md)).
   Numeric vectors cross as boxed Kotlin lists
  ([the numeric-vector record](../../doc/troubleshooting/uniffi-jni-numeric-vectors-cross-as-boxed-kotlin-lists.md)),
   and Search sends `List<String>`.
   Known open upstream issue 3116 breaks callbacks from Rust-owned threads on Android
  (`FindClass` there cannot see app classes);
   Search makes no such call,
   but the engine stages will if they push events from Rust threads
  ([the `FindClass` record](../../doc/troubleshooting/uniffi-jni-findclass-from-rust-thread-misses-android-app-classes.md)).
   Bugs are fixed in the owner's fork once one exists,
   and which account holds it and the text of any pull request are open.

- **The true-peak algorithm change.**
  Ratified by the benchmarked classifier above,
   but it still alters playback levels on both platforms and only modestly reduces decoded audio,
   because the local library is mostly already hot.
- **One UI description,
   two native UIs.**
  This is the "slint-or-jetpack" package's central bet and its hardest part.
   Slint and Jetpack Compose are different rendering models,
   so a shared UI description that produces idiomatic results on both is real research,
   and may land as a shared view-model plus per-platform view templates rather than full UI generation.
   The music-player refactor is scoped to reach a clean shared core and thin adapters first;
   extracting and publishing the UI package is the follow-on it is designed to enable.
- **Publishing.**
  Choosing a registry,
   an API stability policy,
   and a versioning cadence for the
  published UI package once a second Rust app depends on it alongside the music player.

## Prototype evidence (2026-12-20)

The measurements are recorded in [prototype results of 2026-12-20][prototype-results],
with raw output beside them.
A throwaway prototype outside the repository,
built against `main` at `ab3a93b3` with `nightly-2026-12-19`,
ran on a host JVM (OpenJDK 21.0.13.1) and no Android device.

- **Shape:**
   the desktop's Search files moved into a crate with their 98 tests passing,
   a UniFFI object exported through the generated bindings,
   and a hand-written JNI path through the same index for comparison.
   Answers matched row for row.
- **Append,
   one million synthetic paths in one call
  (the desktop scale tests' generator):**
   Rust alone 773 ms,
   UniFFI with `List<String>` 1,086 ms,
   hand JNI with a `CharArray` 972 ms.
   Byte-packed and zero-copy UniFFI variants were no faster end to end and were culled.
- **Search,
   500 rows:**
   most of it is ranking in Rust.
   Returning the rows alone cost 0.5 to 0.8 ms as typed UniFFI records,
   0.22 to 0.40 ms packed into one string and one array,
   and 0.16 to 0.31 ms through hand JNI.
- **Against today's Kotlin index on the same JVM:**
   appending took 844 ms,
   and Latin queries of two to eight characters took 10 to 17 ms where the shared index through UniFFI took 6 to 8 ms.
- **Memory,
   one million tracks:**
   the shared Rust index took 132.8 MB,
   with triple buckets 156.8 MB,
   and today's Kotlin index about 154.5 MB.
- **Release builds shrinking:**
   R8 could not be downloaded in the sandbox,
   so ProGuard 7.10.0 stood in for it;
   with no keep rules the first call failed with `UnsatisfiedLinkError`,
   with only native methods kept Rust panicked with
   `Class not found: dev/monochromatic/musicplayer/search/uniffi/UniffiKt`,
   and with the keep rules the run finished and answers matched hand JNI.
- **Not checked:**
   linking for Android and anything on a device or on ART:
   the NDK download was not reachable from the prototype's sandbox.
   The Rust code compiled for `aarch64-linux-android` and `x86_64-linux-android`.

## Supersedes

This proposal supersedes the earlier `android-app/kotlin-rust-boundary.md` recommendation,
which argued for keeping the pure logic re-implemented in Kotlin.
That document represented one team member's opinion,
favoring simplicity;
the team's direction is that maintainability beats simplicity.
See that file's superseded banner for the history.

[android-port-decision]: ../../doc/decision/music-player-android-port.md
[owner-answers-lint]: ../../doc/decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md#the-lint-allow-on-the-generated-scaffolding
[owner-answers-loading]: ../../doc/decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md#how-the-generated-kotlin-loads-the-native-library
[owner-answers-locks]: ../../doc/decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md#concurrency-locks
[owner-answers-open]: ../../doc/decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md#what-these-answers-leave-open
[owner-answers-ties]: ../../doc/decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md#the-order-of-tied-search-results-on-android
[peak-cache-privacy-design]: ../../doc/planning/music-player-peak-cache-privacy-design.md
[prototype-results]: ../../doc/planning/music-player-shared-search-on-uniffis-jni-backend/prototype-results-of-2026-12-20.md
[prototype-results-triples]: ../../doc/planning/music-player-shared-search-on-uniffis-jni-backend/prototype-results-of-2026-12-20.md#triple-buckets
[shared-search-plan]: ../../doc/planning/music-player-shared-search-on-uniffis-jni-backend.md
