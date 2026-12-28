/**
 The measured time of each crate's test, fetch included, on a hosted runner, which sizes and fills the Rust tests shards.

 `ci-push-checks-rust-tests-times.data.json` holds each crate's time in milliseconds by folder.
 `ci-push-checks-renew-measured-times.ts` renews it each night from the newest finished whole runs of `main`,
 and a crate no run has measured takes the default.

 The entries of `package/forbidden-strings/cli`, `package/linter/monochromatic-lint`,
 `package/git-policy/cli.container-tests`, `package/git-policy/cli.e2e` and `package/git-policy/cli.mutation`
 are the Pants task times those crates took in the jobs `heavy-linux-scanner-and-linter` and `heavy-linux-git-wrapper`
 of run 51959640711 on 2026-12-26 (their logs in the run's saved log), because the Rust tests check ran their tests in
 other checks before, and the nightly renewal corrects them from the Rust tests check's own runs.
 The entry of `package/fy/cli-rust` is the time its suite took in the job `heavy-linux` of run 51761382025 on
 2026-12-25, because the Rust tests check ran it under the removed `rust-cli-fy` check before.
 The entry of `package/git-policy/cli` is one millisecond past the 1,200 s task limit (`1200001`) because the job
 `Rust crate tests (1/1)` of run 52285001172 on 2026-12-28 stopped its test task at that limit, the line
 `package/git-policy/cli is red: its test task was stopped after running for 1200 s` in the job log. The earlier
 `846986` was the `measured-time rust-tests package/git-policy/cli 846986` line of run 52211180476 on 2026-12-28,
 whose suite ran 13,834 tests where this run ran 16,093, so it was too stale to say the task ends inside the limit.

 @module
 */

import measured from './ci-push-checks-rust-tests-times.data.json' with { type: 'json', };

/**
 The time of a crate no run has measured: near the median of the measured ones.
 */
export const DEFAULT_CRATE_TEST_MILLISECONDS: number = 30_000;

/**
 The measured times, by crate folder.
 */
export const CRATE_TEST_MILLISECONDS: Readonly<Record<string, number>> = measured;
