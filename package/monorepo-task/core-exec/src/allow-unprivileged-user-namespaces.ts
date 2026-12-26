/**
 Lifts Ubuntu's AppArmor restriction on unprivileged user namespaces when the kernel has that setting. A kernel that has
 no setting file, such as the one a Namespace machine runs, does not restrict them through AppArmor, so nothing is
 changed there.

 Imports only `node:` modules and sibling files that do, because the prepare-runner steps run with the runner's Node
 before any dependency is installed.

 @example
 ```ts
 await allowUnprivilegedUserNamespaces();
 ```
 */

import {
  pathFacts,
  runProgramOrEnd,
  say,
} from './github-actions-step-support.ts';

/**
 The sysctl setting Linux kernels with Ubuntu's AppArmor restriction use to control unprivileged user namespaces.
 */
const APPARMOR_RESTRICT_UNPRIVILEGED_USERNS_SETTING = '/proc/sys/kernel/apparmor_restrict_unprivileged_userns';

/**
 Lifts Ubuntu's AppArmor restriction on unprivileged user namespaces when this kernel has that setting, and says why it
 did nothing on a kernel without one.

 @param settingPath - Path of the kernel setting to look for and write

 @example
 ```ts
 await allowUnprivilegedUserNamespaces();
 ```
 */
export async function allowUnprivilegedUserNamespaces({
  settingPath = APPARMOR_RESTRICT_UNPRIVILEGED_USERNS_SETTING,
}: {
  readonly settingPath?: string;
} = {},): Promise<void> {
  /**
   Whether this kernel has the AppArmor setting at all.
   */
  const { exists, } = await pathFacts(settingPath,);
  if (!exists) {
    say(`This kernel has no ${settingPath}, so AppArmor does not restrict unprivileged user namespaces`,);
    return;
  }
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'sysctl',
      '--write',
      'kernel.apparmor_restrict_unprivileged_userns=0',
    ],
    cwd: process.cwd(),
  },);
}
