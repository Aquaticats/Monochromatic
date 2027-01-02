/**
 The window test of a TypeScript package, judged: a `test.wayland` task that starts its own headless compositor through
 `@monochromatic-dev/electron-infra-core`. It ran only when its output says so in the harness's own line, because a task
 that ran nothing also ends with status 0.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { PANTS_RAN_NOTHING, } from './ci-push-checks-package-tests-judge.ts';
import type { PackageTestRun, } from './ci-push-checks-package-tests-task.ts';

/**
 What the line the boundary harness prints after a pass starts with: `windowBoundaryPassedMark` of
 `package-paused/electron-infra/core/src/wayland-constants.ts`, which this module cannot import. No active package has such a window test while the Electron packages are paused.
 */
export const WINDOW_BOUNDARY_PASSED_MARK = 'Window boundary test passed';

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Why one window test run is red, or an empty string when it passed: it ended with a status of its own, Pants ran no
 target, or the harness never said a window appeared and the test passed.

 @param run - the task's status and output

 @returns the reason, or an empty string

 @example
 ```ts
 windowTestRedReasonOf({ run: { status: 1, output: '' } }); // 'its window test ended with exit status 1'
 ```
 */
export function windowTestRedReasonOf({ run, }: { readonly run: PackageTestRun; },): string {
  if (run.stoppedAfterMilliseconds !== undefined) {
    return `its window test was stopped after running for ${String(run.stoppedAfterMilliseconds / MILLISECONDS_PER_SECOND,)} s`;
  }
  if (run.status !== 0) return `its window test ended with exit status ${String(run.status,)}`;
  if (run.output
    .includes(PANTS_RAN_NOTHING,)) return 'its window test ran no target';
  if (!run.output
    .includes(WINDOW_BOUNDARY_PASSED_MARK,)) return 'its window test printed no line that says it passed';
  return '';
}
