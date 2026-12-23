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
and `build.rs` generates the JNI scaffolding for its `SharedSearchIndex` surface
and the decoder-stack identity constant from `Cargo.lock`.

## Build

The crate cross-compiles for `arm64-v8a` (real devices) and `x86_64` (emulators) at API level 26 with `cargo-ndk`.
Run the tasks from `package/music-player/android-app`:

- `pants --no-pantsd export-codegen //package/music-player/android-app:build.native` writes the `.so` files into `app/src/main/jniLibs`.
- `pants --no-pantsd export-codegen //package/music-player/android-app:build` and `:build:release` rebuild it first.

Run `prepare:android` once on a new machine to provision the NDK that `build:native` derives `ANDROID_NDK_HOME` from.
`opus` bundles libopus and builds it from source with cmake.

## Lint and test

- `pants --no-pantsd export-codegen //package/music-player/android-app:lint.clippy` runs Clippy over every Android-native target for both ABIs;
  `:format:clippy` applies its machine-applicable suggestions.
- `pants --no-pantsd export-codegen //package/music-player/android-app:test.heading` runs the Compose deck tests.
  Gradle builds a host library containing the heading bridge and JNI support outside the APK.
  Each Robolectric class loader opens a private copy.
  On Android the app loads the bridge from its existing native library.
- Its behavior is covered through this crate's Rust tests,
  the Kotlin host tests (`./gradlew :app:testDebugUnitTest`)
  and the instrumented tests (`:test:instrumented`).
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

- Opening and starting the AAudio stream (`src/engine_worker_aaudio_output.rs`),
  what AAudio refuses,
  and whether the callback keeps up without a dropout.
- What happens when the system disconnects the stream,
  as when headphones are unplugged.
  [Android then asks the app to close the stream and open another](https://developer.android.com/ndk/guides/audio/aaudio/aaudio#disconnected-audio-stream),
  and the engine registers no error callback to learn of it;
  a load or a seek opens a new stream.
- The output latency measurement (`src/output.rs`).
- The JNI entries (`src/engine_jni.rs`) and reading a `content://` descriptor.
- The decoders as built for Android.
