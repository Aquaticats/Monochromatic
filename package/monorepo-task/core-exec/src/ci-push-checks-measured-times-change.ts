/**
 The repository paths of the measured-time data files, and the shapes of their changes.
 */

/**
 Repository-relative path of the tested-package times list.
 */
export const TESTED_PACKAGE_TIMES_PATH = 'package/monorepo-task/core-exec/src/ci-push-checks-tested-package-times.data.json';

/**
 Repository-relative path of the tested-package-file times list.
 */
export const TESTED_PACKAGE_FILE_TIMES_PATH = 'package/monorepo-task/core-exec/src/ci-push-checks-tested-package-file-times.data.json';

/**
 Repository-relative path of the Rust tests times list.
 */
export const RUST_TESTS_TIMES_PATH = 'package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-times.data.ts';

/**
 Repository-relative path of the Rust lint times list.
 */
export const RUST_LINT_TIMES_PATH = 'package/monorepo-task/core-exec/src/ci-push-checks-rust-lint-times.data.ts';

/**
 Repository-relative path of the browser tests times list.
 */
export const BROWSER_TESTS_TIMES_PATH = 'package/monorepo-task/core-exec/src/ci-push-checks-browser-tests-times.data.json';

/**
 Repository-relative path of the container tests times list.
 */
export const CONTAINER_TESTS_TIMES_PATH = 'package/monorepo-task/core-exec/src/ci-push-checks-container-tests-times.data.ts';

/**
 Repository-relative path of the fuzz task times list.
 */
export const FUZZ_TASK_TIMES_PATH = 'package/monorepo-task/core-exec/src/ci-push-checks-fuzz-task-times.data.ts';

/**
 Repository-relative path of the Android app times list.
 */
export const ANDROID_APP_TIMES_PATH = 'package/monorepo-task/core-exec/src/ci-push-checks-android-app-times.data.ts';

/**
 Repository-relative path of the closure package times list.
 */
export const CLOSURE_PACKAGE_TIMES_PATH = 'package/monorepo-task/core-exec/src/ci-push-checks-closure-package-times.ts';

//endregion The data files

/**
 One number that moved in one data file, with the runs that moved it.
 */
export type MeasuredTimeChange = {
  /**
   Repository-relative path of the data file.
   */
  readonly path: string;
  /**
   The table key, such as a package folder or task address.
   */
  readonly key: string;
  /**
   The file name within a package folder, for the nested file-times list.
   */
  readonly file?: string;
  /**
   The committed number, absent when the key was added.
   */
  readonly oldMilliseconds?: number;
  /**
   The number written.
   */
  readonly newMilliseconds: number;
  /**
   The measurements used, newest first.
   */
  readonly measurements: readonly number[];
  /**
   The spread among those measurements.
   */
  readonly spreadMilliseconds: number;
};

/**
 One data file whose text changed.
 */
export type RenewedMeasuredTimeFile = {
  /**
   Repository-relative path of the data file.
   */
  readonly path: string;
  /**
   The text before the renewal.
   */
  readonly oldText: string;
  /**
   The text to write.
   */
  readonly newText: string;
  /**
   Each number that moved.
   */
  readonly changes: readonly MeasuredTimeChange[];
};
