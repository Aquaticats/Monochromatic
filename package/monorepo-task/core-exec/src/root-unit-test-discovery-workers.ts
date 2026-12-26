/**
 How many unit test files the root unit test discovery program runs at a time: one per processor it may use, and never
 more than the files it was given.

 The push check's measured file times come from GitHub's four-processor runners, and the package tests job runs on the
 same kind of runner, so the part reckoning divides a part's file times by the discovery program's worker count there.

 @module
 */

//region How many files run at a time

/**
 Processors a GitHub-hosted four-processor runner gives a job, and so how many unit test files the discovery program
 runs at a time there when the package holds more files than that.
 */
export const PACKAGE_TESTS_RUNNER_PROCESSORS: number = 4;

/**
 How many test files the discovery program starts at a time: one per processor it may use, and never more than the
 selected files.

 @param processors - whole processors the process may use

 @param fileCount - how many test files were selected

 @returns worker count, at least one

 @example
 ```ts
 unitTestFilesAtATime({ processors: 4, fileCount: 213 }); // 4
 ```
 */
export function unitTestFilesAtATime({
  processors,
  fileCount,
}: {
  readonly processors: number;
  readonly fileCount: number;
},): number {
  return Math.max(
    1,
    Math.min(
      processors,
      fileCount,
    ),
  );
}

//endregion How many files run at a time
