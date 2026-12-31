# The Android NDK is the highest one on GitHub's machines

The NDK is Google's kit for the native part of an Android app.
The music player is linked with it.

## The rule

- No file of this repository names an NDK version.
- Every job at GitHub,
  release builds included,
  uses the highest NDK its machine carries.
- Any other computer installs the highest one from GitHub's published list of what its newest Ubuntu machine carries.
  `//:prepare.android` and the daily update do this.
- Each of them prints the version it took.

## The owner's words, 2026-12-31

The question offered release 30,
release 29,
a finished version that is still downloaded,
or no change.

- "30,
  even if breaks stuff,
  notify responsive session."
- "I'm changing the policy to "highest ver found on gh""
- "No hard pinning."

## What led to it

- The lock named `29.0.13846066`,
  which Google lists as `r29-beta3`.
  The finished release 29 had been out since October 2025 and release 30 since September 2026.
  The number was only ever changed by hand,
  so nobody noticed that it was a test version.
- Each Android check job downloaded it,
  about 780 MB,
  although GitHub's machines carry NDKs of their own.
  Installing the Android tools took 20 to 35 seconds in each of 57 jobs on the afternoon of 2026-12-31.

## What it costs

- GitHub can move all builds to a new NDK without a commit here.
  A build that breaks that way shows it in the first check after GitHub's change.
- An old release cannot be rebuilt from the repository alone.
  Its library says which NDK made it:
  `llvm-readelf --notes libmusicplayer_native.so` shows the release and build number in `.note.android.ident`,
  also when the job's log is gone.
- The player compiles no C or C++,
  so only the NDK's linker and system libraries reach it.
  This was checked on 2026-12-31:
  no crate of the app for `aarch64-linux-android` uses `cc`.

## What release 30 made of the player

Run 53021638102 built both libraries from nothing with 30.0.16248370 on 2026-12-31.

- Every loaded segment of the `arm64-v8a` and the `x86_64` library is aligned to 16 KB (`0x4000`),
  the linker's default as before.
- The NDK supports Android from API 21 on.
  The app needs 26,
  so no phone is lost.

## How it works

`package/monorepo-task/core-exec/src/android-ndk-highest-on-github.ts` links the machine's NDK into the SDK that
`chromapm` installed,
so the app's build steps find exactly one there.
The names of the caches that hold the player's native part carry the version,
because a library linked with one NDK must not come back on a machine with another.
