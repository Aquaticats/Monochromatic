/**
 The tasks other checks run, which the package tests check leaves to them: the ones the catalogue names, the ones other
 jobs' steps run, and the Android app's host checks, whose list is its own.

 Imports only sibling data modules, because the check chooser runs with the runner's own Node.

 @module
 */

import { ANDROID_APP_TASKS, } from './ci-push-checks-android-app-tasks.ts';
import {
  CHECK_CATALOGUE,
} from './ci-push-checks-catalogue.ts';
import { GUARD_INSPECTION_TASK_ADDRESSES, } from './ci-push-checks-guard-inspections-cases.ts';
import type { PushCheck, } from './ci-push-checks-types.ts';

/**
 The task one catalogue check runs, or none for a check whose job runs its own steps.

 @param check - one check of the catalogue

 @returns its task, when it names one

 @example
 ```ts
 tasksOfCheck(check); // ['//package/logger/core:build']
 ```
 */
function tasksOfCheck(check: PushCheck,): readonly string[] {
  return check.task === undefined ? [] : [check.task,];
}

/**
/**
 The TypeScript type checks a job of the workflow runs among its own steps' `TASKS`, which the catalogue does not name,
 each with the check whose step runs it: the logger fuzz check and the toml-edit fuzz check. A publish to the private
 registry asks that check's record whether the type check passed.
 */
export const CHECK_OF_TYPE_CHECK_AMONG_OTHER_STEPS: ReadonlyMap<string, string> = new Map([
  [
    '//package/logger/core.fuzz:lint:types',
    'logger-fuzz',
  ],
  [
    '//package/toml-edit/core:lint:types',
    'toml-edit-fuzz',
  ],
  [
    '//package/toml-edit/core.conformance:lint:types',
    'toml-edit-fuzz',
  ],
  [
    '//package/toml-edit/core.fuzz:lint:types',
    'toml-edit-fuzz',
  ],
],);

/**
 The test tasks a job runs among its own steps, which the catalogue does not name: the logger and toml-edit fuzz checks
 and the host-evidence checks in the workflow, the Kotlin linter's publish workflow, the pnpr configuration drift
 check, and the second task of the Android app's device tests, of which the catalogue names the first.
 */
const TEST_TASKS_RUN_AMONG_OTHER_STEPS: readonly string[] = [
  '//package/logger/core:test:burst-capacity',
  '//package/logger/core.fuzz:fuzz',
  '//package/logger/core.fuzz:fuzz:coverage',
  '//package/toml-edit/core.conformance:test:conformance',
  '//package/toml-edit/core.fuzz:fuzz:coverage',
  '//package/oxlint-plugin/prefer-readonly-parameter-type:test:external-consumer-host',
  '//package/test-harness/core-matrix:test',
  '//package/search-fetch/pi-plugin:verify:extension',
  '//package/linter/kotlin:verify:publication',
  '//package/config/pnpr:check:config',
  '//package/music-player/android-app:test:instrumented:device',
  '//package/compose-from-slint/compose-support:test',
  '//package/compose-from-slint/compile-test:test',
];

/**
 The tasks other checks run, which the package tests check leaves to them: the ones the catalogue names, the ones other
 jobs' steps run, and the Android app's host checks, whose list is its own.
 */
export const OTHER_CHECKS_TASKS: readonly string[] = [
  ...CHECK_CATALOGUE.flatMap(tasksOfCheck,),
  ...CHECK_OF_TYPE_CHECK_AMONG_OTHER_STEPS.keys(),
  ...TEST_TASKS_RUN_AMONG_OTHER_STEPS,
  ...ANDROID_APP_TASKS.map(function taskOfHostCheck(hostCheck: { readonly task: string; },): string {
    return hostCheck.task;
  },),
  ...GUARD_INSPECTION_TASK_ADDRESSES,
];
