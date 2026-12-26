/**
 Reading the Rust tests job logs of one run: each crate's test time plus its window test time when the crate passed both.

 A crate that was red, was not looked at or had its window test fail contributes nothing. The crate's own time comes from
 `rust-test-time`, and its window test's from `rust-window-test-time`; both are printed by the runner before the verdict
 line.

 @module
 */

import {
  errorTextOf,
  wholeNumberTextOf,
  type LogEntry,
} from './ci-push-checks-measured-times-log-lines.ts';

/**
 The job display-name prefix of the Rust tests check.
 */
const RUST_TESTS_JOB_PREFIX = 'Rust crate tests ';

/**
 Where the window test line's task names its folder.
 */
const WINDOW_TASK_PREFIX = '//';

/**
 Where a window test line's task name ends before its target.
 */
const WINDOW_TARGET_SEPARATOR = ':test.wayland';

/**
 A folder from a verdict line's label when it reads as a crate folder.

 @param label - the label before ` in ` or an error's colon

 @returns the folder, or nothing for another line

 @example
 ```ts
 crateFolderOf('package/a/core'); // 'package/a/core'
 ```
 */
function crateFolderOf(label: string,): string | undefined {
  return label.startsWith('package/',) ? label : undefined;
}

/**
 A folder from a window test's task address.

 @param label - the label before ` in `, such as `//package/a/core:test.wayland`

 @returns the folder, or nothing for another task

 @example
 ```ts
 windowFolderOf('//package/a/core:test.wayland'); // 'package/a/core'
 ```
 */
function windowFolderOf(label: string,): string | undefined {
  if (!label.startsWith(WINDOW_TASK_PREFIX,)) return undefined;
  /**
   Where the target name begins.
   */
  const separatorAt = label.indexOf(WINDOW_TARGET_SEPARATOR,);
  if (separatorAt < 0) return undefined;
  return label.slice(
    WINDOW_TASK_PREFIX.length,
    separatorAt,
  );
}

/**
 The measured crate test times of one run's Rust tests jobs.

 @param entries - the run log's entries

 @returns milliseconds by crate folder, test and passed window test together

 @example
 ```ts
 rustTestsMeasurementsOfLog({ entries: [] });
 ```
 */
export function rustTestsMeasurementsOfLog({ entries, }: {
  readonly entries: readonly LogEntry[];
},): ReadonlyMap<string, number> {
  /**
   Crate test times by folder.
   */
  const testTimes = new Map<string, number>();
  /**
   Window test times by folder.
   */
  const windowTimes = new Map<string, number>();
  /**
   Folders whose crate test printed a pass.
   */
  const testPassed = new Set<string>();
  /**
   Folders whose window test printed a pass.
   */
  const windowPassed = new Set<string>();
  /**
   Folders whose crate or window test was red or not looked at.
   */
  const redFolders = new Set<string>();
  for (const entry of entries) {
    if (!entry.job.startsWith(RUST_TESTS_JOB_PREFIX,)) continue;
    /**
     This line's message.
     */
    const message = entry.message;
    if (message.startsWith('rust-test-time ',) || message.startsWith('rust-window-test-time ',)) {
      /**
       The line's words.
       */
      const words = message.split(' ',);
      /**
       The crate folder.
       */
      const folder = words[1] ?? '';
      /**
       The time in milliseconds.
       */
      const milliseconds = wholeNumberTextOf(words[2] ?? '',);
      if ((milliseconds === undefined) || (!folder.startsWith('package/',))) continue;
      if (message.startsWith('rust-test-time ',)) testTimes.set(
        folder,
        milliseconds,
      );
      else windowTimes.set(
        folder,
        milliseconds,
      );
      continue;
    }
    if (message.startsWith('Passed ',)) {
      /**
       Where the label ends and the seconds begin.
       */
      const inAt = message.indexOf(' in ',);
      if (inAt === (-1)) continue;
      /**
       The label before the seconds.
       */
      const label = message.slice(
        'Passed '.length,
        inAt,
      );
      /**
       The crate folder of a crate test pass.
       */
      const folder = crateFolderOf(label,);
      if (folder !== undefined) {
        testPassed.add(folder,);
        continue;
      }
      /**
       The crate folder of a window test pass.
       */
      const windowFolder = windowFolderOf(label,);
      if (windowFolder !== undefined) windowPassed.add(windowFolder,);
      continue;
    }
    /**
     What follows an error annotation's mark, when this line is one.
     */
    const errorText = errorTextOf(message,);
    if (errorText === undefined) continue;
    /**
     What follows the error command.
     */
    const rest = errorText;
    /**
     Where the error's label ends.
     */
    const redAt = rest.indexOf(' is red:',);
    /**
     Where a not-looked-at error's label ends.
     */
    const notLookedAtAt = rest.indexOf(' was not looked at:',);
    /**
     The end of the folder label.
     */
    const end = redAt !== (-1) ? redAt : notLookedAtAt;
    if (end <= 0) continue;
    /**
     The folder the error names.
     */
    const folder = rest.slice(
      0,
      end,
    );
    if (folder.startsWith('package/',)) redFolders.add(folder,);
  }
  /**
   Crate totals that passed both their test and their window test when one ran.
   */
  const measured = new Map<string, number>();
  for (const folder of testPassed) {
    if (redFolders.has(folder,)) continue;
    /**
     The crate test time.
     */
    const test = testTimes.get(folder,);
    if (test === undefined) continue;
    /**
     The window test time, absent for a crate without a window test.
     */
    const window = windowTimes.get(folder,);
    if ((window !== undefined) && (!windowPassed.has(folder,))) continue;
    measured.set(
      folder,
      test + (window ?? 0),
    );
  }
  return measured;
}
