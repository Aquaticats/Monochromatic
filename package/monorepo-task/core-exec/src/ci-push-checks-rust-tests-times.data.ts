/**
 The measured time of each crate's test, fetch included, on a hosted runner, which sizes and fills the Rust tests shards.

 `ci-push-checks-rust-tests-times.data.json` holds each crate's time in milliseconds by folder.
 `ci-push-checks-renew-measured-times.ts` renews it each night from the newest finished whole runs of `main`,
 and a crate no run has measured takes the default.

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
