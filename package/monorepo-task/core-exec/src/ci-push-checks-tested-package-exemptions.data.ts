/**
 The unit test tasks the package tests check leaves out because a hosted runner cannot run them, each with what keeps it
 from running there.

 A test that only fails is no exemption: it stays in the check and reads red.

 @module
 */

import type { PackageTestExemption, } from './ci-push-checks-package-tests-targets.ts';

/**
 The exempt tasks.
 */
export const PACKAGE_TEST_EXEMPTIONS: readonly PackageTestExemption[] = [
  {
    task: '//package/git-policy/cli:test:unit',
    reason: 'its body is empty: it only runs the Git wrapper sidecar tests and format check, which the Rust tests and Rust lint checks run',
  },
];
