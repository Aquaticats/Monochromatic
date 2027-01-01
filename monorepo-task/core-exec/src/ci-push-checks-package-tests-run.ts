/**
 The package tests check of `.github/workflows/push-checks.yml`: running the work items of one shard and writing the run's
 last lines.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

export { testPackages, } from './ci-push-checks-package-tests-run-packages.ts';
export { summaryLinesOf, } from './ci-push-checks-package-tests-run-summary.ts';
export type { PackageTestOutcome, } from './ci-push-checks-package-tests-one-package.ts';
