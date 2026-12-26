/**
 The paths of the lists that hold measured times for the push checks.

 A change to one of these lists changes only how the plan divides work over machines; it says nothing about what any
 package or task does, so no check selects a package for it. The lists and their readers are named in the package README.
 */

/**
 Every path whose change judges no package, and that no per-package selection may select a package for.
 */
export const MEASURED_TIMES_PATHS: readonly string[] = [
  'package/monorepo-task/core-exec/src/ci-push-checks-android-app-times.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-browser-tests-times.data.json',
  'package/monorepo-task/core-exec/src/ci-push-checks-browser-tests-times.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-closure-package-times.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-container-tests-times.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-fuzz-task-times.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-heavy-linux-times.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-rust-lint-times.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-times.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-tested-package-file-times.data.json',
  'package/monorepo-task/core-exec/src/ci-push-checks-tested-package-file-times.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-tested-package-times.data.json',
  'package/monorepo-task/core-exec/src/ci-push-checks-tested-package-times.data.ts',
];

/**
 Whether one path is a list of measured times.

 @param path - repository-relative path

 @returns whether the path holds measured times or is part of one such list

 @example
 ```ts
 isMeasuredTimesPath('package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-times.data.ts'); // true
 ```
 */
export function isMeasuredTimesPath(path: string,): boolean {
  return MEASURED_TIMES_PATHS.includes(path,);
}

/**
 Some changed paths without the lists of measured times, in their order.

 @param paths - repository-relative changed paths

 @returns the paths that can judge a package

 @example
 ```ts
 withoutMeasuredTimesPaths(['README.md', 'package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-times.data.ts']); // ['README.md']
 ```
 */
export function withoutMeasuredTimesPaths(paths: Iterable<string>,): readonly string[] {
  return [...paths,].filter(function isNotMeasuredTimes(path: string,): boolean {
    return !isMeasuredTimesPath(path,);
  },);
}
