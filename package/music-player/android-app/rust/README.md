# musicplayer-native

The native audio engine of the Android music player,
built as `libmusicplayer_native.so` and loaded by the Kotlin app with `System.loadLibrary("musicplayer_native")`.
The crate is private (`publish = false`) and standalone:
the empty `[workspace]` table in `Cargo.toml` keeps it its own workspace root,
because the Android package is a Gradle build that no parent cargo workspace owns.

## What it provides

- Decoding of FLAC,
  WAV,
  MP3,
  Vorbis,
  AAC and ALAC through `symphonia`,
  and Opus through `libopus` (`src/decode.rs`,
  `src/opus.rs`),
  from a path or an Android `content://` file descriptor.
  Gapless decoding is on,
  so the lead-in and padding an M4A file cuts are not played,
  and Opus songs apply their encoder pre-skip and packet start and end trims.
- The playback engine:
  a worker thread owns the decode source and feeds an AAudio realtime callback
  (`src/engine.rs`,
  `src/engine_worker.rs` and the `src/engine_worker_*.rs` files beside it),
  driven by the JNI entries in `src/engine_jni.rs`.
- The track fingerprint used as the analysis cache key (`src/fingerprint.rs`),
  computed by the shared `truepeak-core` crate so the desktop app and this crate agree on the value.
- The true-peak service and its cache:
  one opaque handle held by Kotlin (`src/service.rs`,
  `src/truepeak.rs`,
  `src/peak_cache.rs`),
  which drives the shared policy resolver of `truepeak-core` with the same provenance and bones inputs desktop reads;
  the entries Kotlin calls are in `src/service_jni.rs`.
  `build.rs` writes the decoder part of the cache identity from this crate's `Cargo.lock`
  through `truepeak-core`'s shared lock hash,
  so equal decoder versions give the same identity as desktop.
- The File details facts surface comes from the shared
  [`audio-file-facts`](../../../audio-file-facts/core-rust/README.md) crate through its `uniffi` feature.
  The crate reads one open descriptor,
  holds the facts while the dialog is open,
  and returns the finished D188 groups as UniFFI records to the generated Kotlin bindings,
  with no hand-written JNI bridge in this crate.
- The theme color roles come from the shared [`theme-roles`](../../theme-roles/README.md) crate
  through its `uniffi` feature,
  so Kotlin receives the derived roles and contrast check as generated records and functions.
- The folder rail's sections,
  accented-Latin folding and letter-follow rule come from the shared
  [`folder-rail`](../../folder-rail/README.md) crate through its `uniffi` feature,
  so Kotlin receives the rail cells with positions into its own folder list,
  the folding answer and the rail offset as generated records and functions.
- The license notice splitter comes from the shared
  [`license-notice-blocks`](../../license-notice-blocks/README.md) crate through its `uniffi` feature,
  so Kotlin receives the bounded notice blocks and the block line limit as generated records and functions.
- A decode-throughput benchmark exposed to Kotlin (`src/bench.rs`).
- The deck heading bridge in [`src/heading_jni.rs`](src/heading_jni.rs).
  It gives the [paired text library](../../paired-text/README.md) the glyph measurements from Compose.
  The call runs synchronously with no playback handle or retained Java references.
- The JNI glue (`src/lib.rs`,
  `src/jni_call.rs`):
  every `Java_dev_monochromatic_..._native...` function is a method of the Kotlin `NativeBridge` class,
  found by its mangled name.

The desktop app's library search and this crate both use the shared [`search-core`](../../search-core) crate.
This crate depends on its `uniffi` feature,
and `build.rs` generates the JNI scaffolding for its `SharedSearchIndex` surface,
for the `audio-file-facts` object and records,
for the `theme-roles`,
`folder-rail` and `license-notice-blocks` records and functions,
and the decoder-stack identity constant from `Cargo.lock`.

## Build

The crate cross-compiles for `arm64-v8a` (real devices) and `x86_64` (emulators) at API level 26 with `cargo-ndk`.
Run the tasks from `package/music-player/android-app`:

- `pants --no-pantsd export-codegen //package/music-player/android-app:build.native` writes the `.so` files into `app/src/main/jniLibs`.
- `pants --no-pantsd export-codegen //package/music-player/android-app:build` and `:build:release` rebuild it first.

Run `prepare:android` once on a new machine to provision the NDK that `build:native` derives `ANDROID_NDK_HOME` from.
`opus` bundles libopus and builds it from source with cmake.

## A lost output

A disconnected stream calls its data function no more.
Its error callback raises a flag,
and the worker closes the stream and opens another
(`src/engine_worker_lost_output.rs`).
The waits and the telling are shared with the desktop player
(`package/music-player/sound-output-recovery`).
The read end of the sample ring comes back to the worker when a stream closes
(`package/music-player/sound-output-recovery/src/lent_ring.rs`),
so the new stream goes on with the next sample and nothing is decoded again;
only what AAudio itself still buffered is lost.

An opened stream rests.
Opening it does not start it:
the worker starts it on Play,
pauses it with AAudio's `request_pause` when the player is paused
and stops it with `request_stop` at the end of a track
(`src/engine_worker.rs`,
`src/engine_worker_aaudio_output.rs`).
Pause keeps what AAudio buffered,
so Play goes on with the next sample without a lost or repeated one;
stop plays it out first,
so the end of a track is heard.
Starting,
pausing and stopping are asked for on the worker's thread,
never in the audio callback.
While resting,
the worker waits on its command channel with a one second timeout instead of taking a 5 ms timer turn,
while a command wakes it at once.

A track that plays stays silent for the settle time before the output is opened,
so the pause that follows pulled headphones arrives first.
The play wish is written only by the engine's caller,
so a later load,
seek or retry never overwrites a pause.
An output that would not open is tried again with growing waits while the track is to play,
and at once at play,
seek and load.
When it stays away the app is told,
pauses,
and keeps the track at its position.
The settle time and the waits are chosen values,
not measured ones.

### Steps for a phone

1.  Play a track over wired headphones,
    pull the plug.
    It pauses,
    and nothing comes from the loudspeaker,
    not even briefly.
    Press Play:
    it goes on from the same place through the loudspeaker.
2.  Do the same with Bluetooth headphones switched off.
3.  Play over the loudspeaker,
    then connect Bluetooth headphones,
    or plug headphones in.
    After about a second it goes on over the headphones at the same place,
    with the same volume.
4.  Pause,
    connect headphones,
    wait,
    press Play.
    Nothing sounds before Play,
    and Play starts at the paused place.
5.  During a call,
    tap another track,
    then end the call.
    Tap pause instead during the call:
    nothing starts when the call ends.
6.  In `logcat`,
    filter for `the output was disconnected` to see that the callback fired.

## Lint and test

- `pants --no-pantsd export-codegen //package/music-player/android-app:lint.clippy` runs Clippy over every Android-native target for both ABIs;
  `:format:clippy` applies its machine-applicable suggestions.
- `pants --no-pantsd export-codegen //package/music-player/android-app:test.heading` runs the Compose deck tests.
  Gradle builds a host library containing the heading bridge and JNI support outside the APK.
  Each Robolectric class loader opens a private copy.
  On Android the app loads the bridge from its existing native library.
- Its behavior is covered through this crate's Rust tests,
  the Kotlin host tests (`./gradlew :app:testDebugUnitTest`) and the instrumented tests (`:test:instrumented`).
  The shared logic it calls is tested in `package/music-player/truepeak-core`.

### The crate's own tests

They run on the host:
`pants --no-pantsd export-codegen //package/music-player/android-app:test.native`,
or `cargo nextest run --locked` in this folder.
No CI workflow runs them.

The engine runs on the host over a stand-in for the device's output:
`src/engine_worker_audio_output.rs` is the seam,
`src/engine_worker_test_output.rs` the stand-in.
The tests load WAV files through the real decoder and check what comes out:
the start of a track and its gain,
pause and resume,
a seek,
the end of a track and the change to the next,
and an output that does not open.

A module compiled for Android only takes its tests out of the host run without a word,
so `src/every_test_in_the_sources_runs_on_the_host_tests.rs` fails
for a test that is written in `src` and not run.
A test that cannot run on the host is named there with its reason.

### What only a device shows

- Opening,
  starting on Play and pausing the AAudio stream (`src/engine_worker_aaudio_output.rs`),
  what AAudio refuses,
  the time from Play to the first sample,
  that a resting stream leaves Android's audio-service wake lock unheld,
  and whether the callback keeps up without a dropout.
- That the system reports a disconnected stream,
  as when headphones are unplugged or Bluetooth headphones connect,
  through the error callback
  ([Android then asks the app to close the stream and open another](https://developer.android.com/ndk/guides/audio/aaudio/aaudio#disconnected-audio-stream)),
  and that the pause for pulled headphones arrives before the settle time is over.
  The steps are under "Steps for a phone".
- The output latency measurement (`src/output.rs`).
- Real JNI calls through a JVM (the host tests call the engine entries with an unused
  environment),
  and reading a `content://` descriptor.
- The decoders as built for Android.
