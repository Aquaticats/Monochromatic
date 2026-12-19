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
  `src/engine_worker.rs`,
  `src/output.rs`),
  driven by the JNI entries in `src/engine_jni.rs`.
- The track fingerprint used as the analysis cache key (`src/fingerprint.rs`),
  computed by the shared `truepeak-core` crate so the desktop app and this crate agree on the value.
- The true-peak service and its cache:
  one opaque handle held by Kotlin (`src/service.rs`,
  `src/truepeak.rs`,
  `src/peak_cache.rs`),
  which drives the shared policy resolver of `truepeak-core`;
  the entries Kotlin calls are in `src/service_jni.rs`.
- A decode-throughput benchmark exposed to Kotlin (`src/bench.rs`).
- The deck heading bridge in [`src/heading_jni.rs`](src/heading_jni.rs).
  It gives the [paired text library](../../paired-text/README.md) the glyph measurements from Compose.
  The call runs synchronously with no playback handle or retained Java references.
- The JNI glue (`src/lib.rs`,
  `src/jni_call.rs`):
  every `Java_dev_monochromatic_..._native...` function is a method of the Kotlin `NativeBridge` class,
  found by its mangled name.

## Build

The crate cross-compiles for `arm64-v8a` (real devices) and `x86_64` (emulators) at API level 26 with `cargo-ndk`.
Run the tasks from `package/music-player/android-app`:

- `pants --no-pantsd export-codegen //package/music-player/android-app:build.native` writes the `.so` files into `app/src/main/jniLibs`.
- `pants --no-pantsd export-codegen //package/music-player/android-app:build` and `:build:release` rebuild it first.

Run `prepare:android` once on a new machine to provision the NDK that `build:native` derives `ANDROID_NDK_HOME` from.
`opus` bundles libopus and builds it from source with cmake.

## Vendored `jni` 0.22.5

Unapproved and non-final:
this note records a workaround for a compiler regression,
and it stands open until a published `jni` release carries the fix.

`[patch.crates-io]` in `Cargo.toml` points crates.io `jni` 0.22.5 at `vendor/jni-0.22.5`,
which adds three explicit lifetime bounds so the crate compiles on `nightly-2026-12-18`
(`vendor/README.md` and `vendor/jni-0.22.5-lifetime-bounds.patch` hold the details and the reason).
Remove the patch and the folder once a newer `jni` release compiles without the bounds.
The compiler regression is recorded in
[`rust-nightly-2026-12-18-higher-ranked-lifetime-error.md`](../../../../doc/troubleshooting/rust-nightly-2026-12-18-higher-ranked-lifetime-error.md).

## Lint and test

- `pants --no-pantsd export-codegen //package/music-player/android-app:lint.clippy` runs Clippy over every Android-native target for both ABIs;
  `:format:clippy` applies its machine-applicable suggestions.
- `pants --no-pantsd export-codegen //package/music-player/android-app:test.heading` runs the Compose deck tests.
  Gradle builds a host library containing the heading bridge and JNI support outside the APK.
  Each Robolectric class loader opens a private copy.
  On Android the app loads the bridge from its existing native library.
- Its behavior is covered through the Kotlin side (`:test:unit`) and the instrumented tests (`:test:instrumented`).
  The decode loop's persistent I/O error exit and the worker's rejected-seek and failed-output state guards
  also have Rust unit tests beside their modules (`src/decode_tests.rs`,
  `src/engine_worker_tests.rs`).
  The shared logic it calls is tested in `package/music-player/truepeak-core`.
