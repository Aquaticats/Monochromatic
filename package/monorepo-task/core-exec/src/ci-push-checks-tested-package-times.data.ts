/**
 How long each package's builds and unit tests take on a GitHub-hosted runner, which sizes and fills the shards of the
 package tests check.

 Measured from the `package-time <folder> <milliseconds>` lines of whole passed packages in `package-tests` jobs.
 `ci-push-checks-renew-measured-times.ts` renews the table from the newest finished whole runs of `main`; a package no
 run measured keeps its number, and the default below covers a package the table does not name.

 The figures first committed on 2026-12-26 came from runs 51682254846, 51688631828, 51732673561, 51745387067 and
 51739404657 of 2026-12-24 and 2026-12-25; the Electron packages' times include their window tests.

 @module
 */

import measured from './ci-push-checks-tested-package-times.data.json' with { type: 'json', };

/**
 The time of a package not listed in the measurements.
 */
export const DEFAULT_TESTED_PACKAGE_MILLISECONDS = 5_500;

/**
 Each listed package's build and test time in milliseconds, by folder.
 */
export const TESTED_PACKAGE_MILLISECONDS: ReadonlyMap<string, number> = new Map(Object.entries(measured,),);
