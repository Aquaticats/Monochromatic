/**
 How long each package's builds and unit tests take on a GitHub-hosted runner, which sizes and fills the shards of the
 package tests check.

 Measured on 2026-12-24 in runs 51682254846 and 51688631828 of `push-checks.yml`, from the `package-time` lines, taking the
 later run's time where both measured a package. The packages whose other test tasks the job began to run were measured
 again on 2026-12-25 in runs 51732673561 and 51745387067, taking the longer of the two, since one of them built from
 nothing what the other had cached. `ci-push-checks-tested-package-times.data.json` holds each package that took ten
 seconds or more, in milliseconds by folder; the others averaged a little over five seconds.

 The two Electron packages' times are of run 51739404657 of 2026-12-25 and include their window tests. The one that runs
 first in a leg builds the nested compositor, about three minutes of its time, which the other then finds built.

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
