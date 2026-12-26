/**
 The measured time of each Android app host check task, and the dependencies whose work belongs to a task's run.

 The figures are the Pants `Completed` times of the app's host checks in milliseconds, paired with each task's
 `PASSED:` verdict; `ci-push-checks-renew-measured-times.ts` renews them from the newest finished whole runs of `main`.
 `build.native` is not one of the check's evidence tasks: `test.instrumented.build` depends on it, so each job that runs
 `test.instrumented.build` runs both tasks and pays both times. The Kotlin linter's own test has its own number below,
 from its Pants `Completed` time in the same kind of run.

 @module
 */

/**
 The estimated time of a task no run has measured.
 */
export const DEFAULT_ANDROID_APP_MILLISECONDS: number = 60_000;

/**
 The measured time of each task, by Pants task address, in milliseconds.
 */
export const ANDROID_APP_MILLISECONDS: Readonly<Record<string, number>> = {
  '//package/music-player/android-app:test:native': 106_000,
  '//package/music-player/android-app:lint:clippy': 91_000,
  '//package/music-player/android-app:test:unit:app': 792_000,
  '//package/music-player/android-app:test:unit': 1_000,
  '//package/music-player/android-app:lint:detekt': 71_000,
  '//package/music-player/android-app:lint:android': 157_000,
  '//package/music-player/android-app:build:native': 225_000,
  '//package/music-player/android-app:test:instrumented:build': 103_000,
};

/**
 The tasks Pants runs as dependencies of another task, by the task that depends on them.
 */
export const ANDROID_APP_TASK_DEPENDENCIES: Readonly<Record<string, readonly string[]>> = {
  '//package/music-player/android-app:test:instrumented:build': ['//package/music-player/android-app:build:native',],
};

/**
 The measured time of the Kotlin linter's test, which shares the linter's Gradle build output with `lint.detekt`.
 */
export const ANDROID_APP_LINTER_KOTLIN_MILLISECONDS: number = 96_000;
