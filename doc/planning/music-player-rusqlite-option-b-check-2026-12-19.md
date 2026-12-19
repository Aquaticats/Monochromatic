# Option B check: replacing `turso` with `rusqlite` in `music-player`

Checked on `2026-12-19T00:36:00-05:00` at repository revision `296df2ad711fbd0b2340ec27b8271b2a68fc12e7`.
This report collects evidence to decide whether to consolidate `rust-catalog.toml` onto `rusqlite`
by migrating `package/music-player/truepeak-core` (and its desktop and Android consumers) off `turso`.
No production code or dependency files were modified.

## Context

`rust-catalog.toml` currently holds two SQLite-implementing crates:

- `turso = ">=0.8.4"` (line 140),
  used only by `package/music-player/truepeak-core/Cargo.toml`
  behind its optional `service` feature (plus the `[catalogs.branches-0-4]` workaround at lines 160 to 164).
- `rusqlite = ">=0.44.0"` (line 111),
  used only by `package/browser-selector/desktop-app/Cargo.toml`
  against system `libsqlite3` in read-only mode to query Firefox Selectable Profiles.

`rust-catalog.toml` stores versions only;
each crate picks its own Cargo features.
Under Option B,
`browser-selector` stays on system `libsqlite3`
while `truepeak-core` selects `rusqlite = { workspace = true, features = ["bundled"], optional = true }`.
Both resolve to the same `rusqlite` `0.44.0` and `libsqlite3-sys` `0.41.0`.

## Database format compatibility

Tested with a throwaway Rust crate in `${HOME}/temp/agent/option-b-rusqlite-vs-turso-2026-12-19/compat-bench`
depending on both `turso = "=0.8.4"` (`default-features = false`,
`branches = "^0.4.3"` with `std`) and `rusqlite = "=0.44.0"` (`bundled`),
using the exact six SQL statements from `package/music-player/truepeak-core/src/cache.rs`
(`CREATE TABLE IF NOT EXISTS decisions`,
`SELECT_DECISION`,
`UPSERT_DECISION`,
`DELETE_DECISION`,
`SELECT_EXACT`,
and `DELETE_STALE`) on 500 synthetic rows with bit-exact `f64::to_bits()` comparisons:

- `turso` to `rusqlite` (read-only,
  while `turso` connection is still open with live WAL):
  `PRAGMA integrity_check` returned `ok`,
  all 500 rows matched bit-for-bit,
  `exact_count=333`,
  and `.db-wal` and `.db-shm` sidecars existed.
- `turso` to `rusqlite` (read-only,
  after `turso` closed):
  `ok`,
  all 500 rows matched bit-for-bit,
  `exact_count=333`.
- `turso` to `rusqlite` (read-write):
  `ok`,
  `SELECT_DECISION` returned `kind=2`,
  `DELETE_DECISION` deleted 1 row.
- `turso` to `rusqlite` (read-write) back to `turso` (read-only):
  returned 499 rows (expected 499) and `exact=332`.
- `rusqlite` (`DELETE` journal mode) to `turso` (read-only):
  all 500 rows matched bit-for-bit,
  `exact=333`,
  header bytes stayed `[1, 1]` before and after open.
- `rusqlite` (`WAL` journal mode,
  live connection) to `turso` (read-only):
  all 500 rows matched bit-for-bit,
  `exact=333`.
- Header bytes written by `turso`:
  `read_ver=2`,
  `write_ver=2`,
  `text_enc=1` (UTF-8),
  `schema_fmt=4`,
  `page_size=4096` (standard SQLite 3 WAL header).
- Existing `music-player` sidecar cleanup matches:
  `rusqlite` in WAL mode uses the same `.db-wal` and `.db-shm` filenames checked by
  `package/music-player/desktop-app/src/measure_tests.rs`.

## Cold-write performance

Measured 10,000 rows inserted in batches of 256 per transaction on this Linux host
across 3 interleaved rounds in release mode:

- First pass (`turso` unprepared vs `rusqlite` prepared,
  both modes):
  - `turso-batch-full`:
    min `324.0 ms`,
    median `367.3 ms`,
    max `465.1 ms`.
  - `turso-batch-normal`:
    min `224.5 ms`,
    median `237.2 ms`,
    max `297.8 ms`.
  - `rusqlite-wal-batch-full`:
    min `52.6 ms`,
    median `74.0 ms`,
    max `79.5 ms`.
  - `rusqlite-wal-batch-normal`:
    min `30.0 ms`,
    median `33.6 ms`,
    max `35.5 ms`.
- Apples-to-apples pass (`PRAGMA synchronous = NORMAL`,
  matching prepared and unprepared arms):
  - `turso-unprep-batch-normal`:
    min `208.6 ms`,
    median `225.6 ms`,
    max `227.4 ms`.
  - `turso-prep-batch-normal`:
    min `49.6 ms`,
    median `53.7 ms`,
    max `84.1 ms`.
  - `rusqlite-unprep-wal-batch-normal`:
    min `79.7 ms`,
    median `79.8 ms`,
    max `98.9 ms` (`2.8x` faster).
  - `rusqlite-prep-wal-batch-normal`:
    min `29.6 ms`,
    median `30.5 ms`,
    max `31.8 ms` (`1.8x` faster).

## Cross-platform build checks (`rusqlite` `0.44.0`, `bundled`)

Tested with a minimal library crate (`cdylib` and `rlib`) running a WAL round-trip test with `ON CONFLICT DO UPDATE`:

- **macOS arm64 (`m1`,
  macOS 27.2.1,
  `/Volumes/MacData`):**
  cold release `cargo test` passed in `20.63 s` on SQLite `3.55.0`.
  `sqlite_source_id()` returned the static string
  `2026-12-07 14:18:39 c63252be05c68d554991a6c822b67595ea358916c16f2c27d1c611000e56a985`,
  matching the literal in `libsqlite3-sys-0.41.0/sqlite3/sqlite3.c:472`.
  The temporary directory on `m1` was deleted afterward.
- **Android (`arm64-v8a` and `x86_64`,
  `cargo-ndk` + NDK r30 `30.0.16248370`,
  `nightly-2026-12-18`):**
  both ABIs cross-compiled cleanly in release mode:
  `aarch64-linux-android` in `27.85 s` (`467 KiB` unstripped `.so`)
  and `x86_64-linux-android` in `20.90 s` (`437 KiB` unstripped `.so`).
  `libsqlite3-sys-0.41.0/build.rs:313-316` explicitly handles Android (`SQLITE_TEMP_STORE=3`).
  A standalone `x86_64-linux-android` binary (`25.72 s` build,
  `2.5 MiB` unstripped) also ran on a private headful `Pixel_9_Pro_Fold` emulator copy (Android `17`,
  `x86_64`,
  `16384`-byte page size,
  `sdk_gphone16k_x86_64`,
  using `/home/user/Android/Sdk/platform-tools/adb` with `ADB_VENDOR_KEYS`):
  `ANDROID_RUNTIME_OK sqlite=3.55.0 mode=wal rows=10000 exact=6667 wal=true shm=true integrity=ok elapsed_ms=11.8`,
  with the static `SQLITE_SOURCE_ID` and downgrade guard passing.
- **Windows (`x86_64-pc-windows-gnu`,
  ephemeral `mvm --backend libvirt` Windows Server 2025 VM):**
  built natively with `nightly-2026-12-18-x86_64-pc-windows-gnu` and WinLibs GCC `16.2.0` UCRT
  in `1m 09s` cold (zero `windres` needed) and ran the same 10,000-row WAL + downgrade-guard +
  read-only integrity test:
  `WINDOWS_GNU_OK sqlite=3.55.0 mode=wal rows=10000 exact=6667 wal=true shm=true integrity=ok elapsed_ms=9.6`,
  matching the static `SQLITE_SOURCE_ID`.
  The VM (`option-b-win`) was destroyed immediately after.
- **Alpine `musl` (`alpine:3.25.1` digest from `Containerfile.alpine`,
  Rust `1.100.1-r0`):**
  `cargo test --release` compiled and passed `in_memory_round_trip` (took `1m 21s` while contending
  on a shared bind-mounted target lock with a host build).
  Bundled SQLite adds no runtime `sqlite-libs` requirement to the Alpine `runtime` stage.
- **Linux `x86_64` `glibc`:**
  compiled and ran in `compat-bench` (both compatibility and benchmark passes).

## Dependency graph and build-artifact size

Measured from the repository lockfiles (reachable crate names from each package root):

- `package/music-player/truepeak-core/Cargo.lock` (`249` total):
  dropping `turso` and `branches` removes `211` crate names (`213` if `tokio` is also dropped).
- `package/music-player/desktop-app/Cargo.lock` (`715` total):
  dropping `turso` and `branches` removes `79` crate names (`tokio` remains reachable transitively).
- `package/music-player/android-app/rust/Cargo.lock` (`302` total):
  dropping `turso` and `branches` removes `146` crate names (`148` if `tokio` is also dropped).

Measured release build artifact sizes (`.rlib`,
`.a`,
and `.so` from `cargo build --release --message-format=json` on `compat-bench`):

- `turso*` total:
  `258.00 MiB`.
  Because `turso_sdk_kit` and `turso_sync_sdk_kit` both declare `crate-type = ["lib", "cdylib", "staticlib"]`,
  they emit `99.56 MiB` (`2.12 + 20.99 + 76.45 MiB`) and `114.31 MiB` (`5.08 + 24.09 + 85.14 MiB`) respectively,
  plus `turso_core` at `32.49 MiB`,
  `turso_macros` at `4.21 MiB`,
  `turso_sync_engine` at `2.75 MiB`,
  `turso_sdk_kit_macros` at `2.66 MiB`,
  `turso_parser` at `1.78 MiB`,
  `turso` at `0.18 MiB`,
  and `turso_ext` at `0.07 MiB`.
- `rusqlite` + `libsqlite3-sys` total:
  `3.82 MiB` (`67.5x` smaller than `turso*`).
- `tokio*` total:
  `3.96 MiB`.

## Licenses, reproducibility, and workarounds removed

- `cargo-about 0.9.3` ran against the minimal `rusqlite` (`bundled`) crate using a copy of
  `package/music-player/android-app/rust/about.toml` with the `cfg_block.clarify` section removed:
  exited `0` with `--fail`,
  reporting 9 runtime crates (`bitflags`,
  `fallible-iterator`,
  `fallible-streaming-iterator`,
  `foldhash`,
  `hashbrown`,
  `hashlink`,
  `libsqlite3-sys`,
  `rusqlite`,
  and `smallvec`),
  all `MIT` or `Zlib`,
  and zero clarify blocks.
  Note that the bundled `sqlite3.c` amalgamation itself is public domain (stated in its file header);
  the license notice text should document that if desired alongside `libsqlite3-sys` (`MIT`).
- **Workarounds and references that go away under Option B:**
  - `[catalogs.branches-0-4]` in `rust-catalog.toml` (lines 160 to 164).
  - `cfg_block.clarify` in both `package/music-player/desktop-app/about.toml`
    and `package/music-player/android-app/rust/about.toml`.
  - The `/usr/local/bin/windres` symlink in `package/music-player/desktop-app/Containerfile.windows-gnu`
    (lines 42 to 45,
    documented for `turso_sdk_kit` only).
  - The `SOURCE_DATE_EPOCH` workaround for `turso_core` (`doc/troubleshooting/turso-android-native-build-timestamps.md`);
    `libsqlite3-sys-0.41.0/sqlite3/sqlite3.c` carries a static `SQLITE_SOURCE_ID` with no `__DATE__` or `__TIME__`.
  - Direct `tokio` dependency in `truepeak-core` and `android-app/rust` (and `desktop-app` actor thread).
  - Update needed in `package/music-player/desktop-app/src/licenses_tests.rs:47` (asserts `"\nturso_core "`)
    and `.github/workflows/music-player-release.yml:644` (checks no stray `libturso` in APK).

## Code surface and unchecked items

Files that would be rewritten for Option B (including comments,
TSDoc,
and tests):

- `package/music-player/truepeak-core/src/cache.rs` (939 lines) and `cache_tests.rs` (866 lines).
- `package/music-player/desktop-app/src/peakcache_service.rs` (720 lines) and `peakcache_handle.rs` (377 lines).
- `package/music-player/android-app/rust/src/service.rs` (768 lines).

Total:
3,670 lines.
`rusqlite::Connection` is `Send` (not `Sync`),
which fits the existing single-actor-thread design
while turning `DecisionCache` synchronous.

Items **not** verified in this check:

- **Windows MSVC targets (`x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc`):**
  only `x86_64-pc-windows-gnu` (UCRT) was verified natively in the `mvm` Windows Server 2025 VM.
- **Android `arm64-v8a` on-device runtime:**
  `arm64-v8a` cross-compiled cleanly (`467 KiB` unstripped `.so`),
  `x86_64` ran on Android `17` (`16384`-byte pages),
  and macOS `arm64` ran natively on `m1`.
  `utmctl` on `m1` failed over SSH (`OSStatus error -1743: utmctl does not work from SSH sessions or before logging in`),
  so no `arm64-v8a` Android guest was launched on `m1`.
  The real remaining check is running the integrated `musicplayer_native` JNI library against app-private `filesDir` after migration.
- **Real Firefox `Profile Groups/*.sqlite` file:**
  `~/.mozilla/firefox/Profile Groups` was absent on this host.

## Recommendation

**Ranking:
Option B (`rusqlite`) > Option A (keep both) > Option C (`turso`).**

- **Option B (`rusqlite`) beats Option A (keep both)** on every measured axis:
  exact SQLite format compatibility with existing `turso` `decisions.db` files,
  `1.8x` to `2.8x` faster batched cold writes,
  `67.5x` smaller release build artifacts (`3.82 MiB` vs `258.00 MiB`),
  79 to 213 fewer reachable crate names,
  zero `cargo-about` clarify blocks,
  static reproducible `SQLITE_SOURCE_ID`,
  and removal of `branches-0-4`,
  `windres`,
  and the direct `tokio` actor.
  The cost is rewriting the isolated cache/actor layer (3,670 lines including tests and docs)
  and confirming Windows MSVC plus integrated Android `arm64-v8a` runtime during implementation.
- **Option A (keep both) beats Option C (`turso`)** because `browser-selector` only executes one synchronous
  read-only `SELECT` against live Firefox databases;
  moving it to `turso` adds 246 transitive crates,
  an async runtime,
  and experimental multiprocess WAL risk.

Adoption remains open pending your authorization.
