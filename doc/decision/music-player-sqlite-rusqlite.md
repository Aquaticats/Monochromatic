# Consolidate the Rust catalog on `rusqlite` and migrate `music-player` off `turso`

Decided on `2026-12-19T00:53:59-05:00` by owner approval ("Go do B.")
following [the Option B evaluation](../planning/music-player-rusqlite-option-b-check-2026-12-19.md).

## Decision

Keep one SQLite-implementing crate in `rust-catalog.toml`:
`rusqlite = ">=0.44.0"`.

- `package/browser-selector/desktop-app` stays on system `libsqlite3` (no `bundled` feature)
  for read-only queries against live Firefox Selectable Profiles databases.
- `package/music-player/truepeak-core` replaces `turso`,
  `branches`,
  and `tokio` behind its
  optional `service` feature with synchronous `rusqlite = { workspace = true, features = ["bundled"], optional = true }`
  and enables `PRAGMA journal_mode = WAL` on open so `.db-wal` and `.db-shm` sidecars match existing expectations.
- `package/music-player/desktop-app` and `package/music-player/android-app/rust` drop their direct
  `tokio` dependencies and drive `DecisionCache` from a single dedicated `std::thread`
  using `std::sync::{Arc, Condvar, Mutex}`,
  `VecDeque` queues with strict read bias,
  and `std::sync::mpsc::sync_channel(1)` reply channels.

## Removed workarounds and configuration

- `turso` and `[catalogs.branches-0-4]` removed from `rust-catalog.toml`.
- `cfg_block.clarify` removed from `package/music-player/desktop-app/about.toml`
  and `package/music-player/android-app/rust/about.toml`.
- `/usr/local/bin/windres` symlink removed from `package/music-player/desktop-app/Containerfile.windows-gnu`.
- `excludes += "**/libturso_*.so"` removed from `package/music-player/android-app/app/build.gradle.kts`.
- `package/music-player/desktop-app/src/licenses_tests.rs` checks `"\nrusqlite "` instead of `"\nturso_core "`.
- `package/music-player/desktop-app/DECISION.turso-facade-vs-core.md` marked superseded.

The negative `grep --quiet 'libturso'` guard in `.github/workflows/music-player-release.yml` stays in place
to prevent accidental reintroduction.

## Measured migration impact

Lockfile package counts (before to after):

- `package/music-player/truepeak-core/Cargo.lock`:
  `268` to `28` (`turso`,
  `branches`,
  and `tokio` absent).
- `package/music-player/android-app/rust/Cargo.lock`:
  `326` to `137` (`turso`,
  `branches`,
  and `tokio` absent).
- `package/music-player/desktop-app/Cargo.lock`:
  `797` to `694` (`turso` and `branches` absent;
  `tokio` remains only as a transitive dependency from elsewhere in the desktop graph).

Android release shared-library size (`CARGO_PROFILE_RELEASE_LTO=off`,
`CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16`,
stripped,
API 26):

- `arm64-v8a`:
  `9.1M` (compared with the `19.34 MB` stripped non-LTO note in `android-app/rust/Cargo.toml`).
- `x86_64`:
  `9.8M` (compared with `21.92 MB` in that note).
- No stray `libturso_*.so` files are emitted in `target/*/release/`.

## Verification

- `package/music-player/truepeak-core`:
  - `cargo build --release` (dep-free default surface):
    passed (`5.59 s`).
  - `cargo nextest run --release --all-features`:
    `101/101` passed (including `service::tests::resolves_on_miss_then_serves_from_cache`,
    `cache::tests::batched_writes_survive_kill_nine_with_whole_batches_only`,
    `cache::tests::row_writes_after_kill_nine_leave_partial_batches`,
    and `cache::tests::a_refused_row_does_not_discard_its_neighbours`).
  - `cargo clippy --release --all-features --all-targets -- -D warnings`:
    passed (`1.55 s`).
- `package/music-player/desktop-app`:
  - `cargo nextest run --release --lib -E "test(peakcache) | test(licenses) | test(measure)"`:
    `100/100` passed (including `the_actor_stores_a_backlog_larger_than_one_batch`,
    `parallel_sweep_measures_every_track`,
    and `upsert_persists_across_handles`).
  - `cargo clippy --release --all-targets -- -D warnings`:
    passed.
  - `cargo-about generate --frozen --fail`:
    passed (`534` entries;
    `rusqlite` and `libsqlite3-sys` present;
    `turso` and `cfg_block` absent).
- `package/music-player/android-app/rust`:
  - `cargo ndk -t arm64-v8a -t x86_64 check --all-targets`:
    passed.
  - `cargo ndk -t arm64-v8a -t x86_64 clippy --all-targets -- -D warnings`:
    passed.
  - `cargo ndk --platform 26 -t arm64-v8a -t x86_64 build --release`:
    passed (`48.68 s` and `52.86 s`).
  - `cargo-about generate --frozen --fail`:
    passed (`129` entries;
    `rusqlite` and `libsqlite3-sys` present;
    `turso`,
    `tokio`,
    and `cfg_block` absent).

Not yet re-run after wiring into the full crates:
Windows MSVC and GNU release builds of `music-player`,
Alpine `musl` full-app CI job,
and Gradle APK assembly plus on-device Android `arm64-v8a` runtime test.
