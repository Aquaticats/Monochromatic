/**
 How long each browser suite's builds and tests take on a GitHub-hosted runner, which sizes and fills the shards of the
 browser tests check.

 Measured in run 51718066724 of `push-checks.yml` on 2026-12-25 UTC, from the `package-time` lines of its two legs,
 and `package/dom/core`, the suite of end-to-end files, in run 51729054385 the same day.
 `ci-push-checks-browser-tests-times.data.json` holds them in milliseconds by folder; a suite whose leg built the harness
 page's packages first carries that build.

 @module
 */

import measured from './ci-push-checks-browser-tests-times.data.json' with { type: 'json', };

/**
 The time of a suite not listed in the measurements: about the longest one measured.
 */
export const DEFAULT_BROWSER_SUITE_MILLISECONDS = 32_000;

/**
 Each listed suite's build and test time in milliseconds, by folder.
 */
export const BROWSER_SUITE_MILLISECONDS: ReadonlyMap<string, number> = new Map(Object.entries(measured,),);
