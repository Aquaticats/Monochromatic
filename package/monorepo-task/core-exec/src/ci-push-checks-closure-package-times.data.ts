/**
 The measured closure check time of each Rust package folder, used to estimate how long a matrix shard takes.

 `ci-push-checks-closure-package-times.data.json` holds each folder's time in milliseconds by package folder.
 `ci-push-checks-renew-measured-times.ts` renews it each night from the newest finished whole runs of `main`,
 and a folder no run has measured takes the default.

 @module
 */

import measured from './ci-push-checks-closure-package-times.data.json' with { type: 'json', };

/**
 The estimated time of a Rust package folder no run has measured yet: most packages added a few seconds to a shard, and
 one that brings dependencies of its own adds tens of seconds.
 */
export const CLOSURE_MEASURED_PACKAGE_MILLISECONDS: number = 20_000;

/**
 The measured check time of each Rust package folder that has one, in milliseconds.

 A folder that is absent is estimated at {@link CLOSURE_MEASURED_PACKAGE_MILLISECONDS}.
 */
export const CLOSURE_MEASURED_PACKAGE_MILLISECONDS_BY_FOLDER: Readonly<Record<string, number>> = measured;
