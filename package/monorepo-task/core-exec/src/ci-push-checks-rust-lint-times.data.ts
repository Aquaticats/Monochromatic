/**
 The measured wall time of each crate's Clippy and rustfmt check, used to size and fill the Rust lint job's shards.

 `ci-push-checks-rust-lint-times.data.json` holds each crate's time in milliseconds by folder, taken while up to the
 machine's share of crates ran beside it.
 `ci-push-checks-renew-measured-times.ts` renews it each night from the newest finished whole runs of `main`,
 and a crate no run has measured takes the default.
 The entry of `package/ide/app` is the 129 s crate time that run 52367863690's Rust Clippy and rustfmt job printed for it
 on 2026-12-28 on a Namespace machine; the `869386` of run 52099269565 before it came from the full run on GitHub.

 @module
 */

import measured from './ci-push-checks-rust-lint-times.data.json' with { type: 'json', };

/**
 The estimated time of a crate no run has measured.
 */
export const DEFAULT_RUST_LINT_MILLISECONDS: number = 60_000;

/**
 The estimated time of each crate that has a figure, in milliseconds.
 */
export const RUST_LINT_MILLISECONDS: Readonly<Record<string, number>> = measured;
