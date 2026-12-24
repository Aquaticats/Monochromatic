/**
 What a package's tests need of the runner before they start, one line for each package with its reason.

 `user-manager` is a lingering systemd user manager for the job's account, `tool:<name>` a tool the repository-tools step
 installs from `chromapm.lock.json`, and `apt:<package>` an Ubuntu package.

 @module
 */

import type { PackageRunnerNeed, } from './ci-push-checks-package-tests-runner-needs.ts';

/**
 The packages that need something of the runner.
 */
export const PACKAGE_TEST_RUNNER_NEEDS: readonly PackageRunnerNeed[] = [
  {
    folder: 'package/pi-shared/subagent-driver',
    needs: [
      'user-manager',
      'tool:age',
      'tool:sops',
    ],
    reason: 'its tests ask the user manager about the units and scopes a run starts, and its test target runs age and sops',
  },
  {
    folder: 'package/rgffplay/cli',
    needs: [
      'apt:ffmpeg',
      'apt:ripgrep',
      'apt:xdg-user-dirs',
    ],
    reason: 'its test target runs ffplay, rg and xdg-user-dir',
  },
];
