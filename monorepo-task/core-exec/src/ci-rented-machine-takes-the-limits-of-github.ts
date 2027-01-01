/**
 The limits of the system a machine of GitHub has and a rented one does not (doc/decision/ci-provider.md).

 Imports only `node:` modules and sibling files that do, because the step runs with a Node that has no package installed
 yet.

 @module
 */

import { runProgramOrEnd, } from './github-actions-step-support.ts';

/**
 The settings as GitHub's own image has them, from `images/ubuntu/scripts/build/configure-environment.sh` of
 `actions/runner-images`, read on 2027-01-01. Ubuntu lets one user watch for changes in 128 places at once. Several crates
 whose tests do that reach it together, and then a watcher answers "Too many open files".
 */
const LIMITS_OF_GITHUB = [
  'fs.inotify.max_user_watches=655360',
  'fs.inotify.max_user_instances=1280',
] as const;

/**
 Raises the limits for this machine until it ends.

 @example
 ```ts
 await takeTheLimitsOfGitHub();
 ```
 */
export async function takeTheLimitsOfGitHub(): Promise<void> {
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'sysctl',
      '--write',
      ...LIMITS_OF_GITHUB,
    ],
    cwd: process.cwd(),
  },);
}
