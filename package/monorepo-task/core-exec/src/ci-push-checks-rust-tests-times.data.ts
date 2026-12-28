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
 The entry of `package/git-policy/cli` is the `measured-time rust-tests package/git-policy/cli 2028626` line of run
 52299716029 on 2026-12-28, on a GitHub machine with the longer limit of `ci-push-checks-rust-job-prerequisites.data.ts`:
 16,106 tests. The `846986` of run 52211180476 before it came from a suite of 13,834 tests, and the usual limit of
 1,200 s stopped the task in the runs between the two.
 The entry of `package/ide/app` is the `measured-time rust-tests package/ide/app 1498343` line of run 52367863690 on
 2026-12-28, on a GitHub machine, where the dev build alone took 10m 21s; the `616217` of run 52099269565 before it
 came from the test task's old release profile, which the newer push runs never replaced.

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
