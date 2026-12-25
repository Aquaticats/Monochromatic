/**
 Installs the Ubuntu packages a crate needs before it is compiled, and `musl-tools` for a musl build. Both the publish
 job and the build job of `.github/workflows/cargo-publish.yml` run it, so the two compile against the same set.

 @module
 */

import { aptGetUpdateArgumentsForUbuntuPackageLists, } from './apt-get-update-arguments-for-ubuntu-package-lists.ts';
import { runProgramOrEnd, } from './github-actions-step-support.ts';

/**
 Package that supplies `musl-gcc`, the C compiler a musl build's C dependencies are compiled with.
 */
const MUSL_PACKAGE = 'musl-tools';

/**
 Installs the packages, updating the package lists first; does nothing when there is nothing to install.

 @param packages - Ubuntu package names the crate's entry lists

 @param musl - Whether this job builds for a musl target

 @throws {@link StepExitError} With `apt-get`'s own status when it fails

 @example
 ```ts
 await installSystemPackages({ packages: ['pkg-config',], musl: false, },);
 ```
 */
export async function installSystemPackages(
  {
    packages,
    musl,
  }: {
    readonly packages: readonly string[];
    readonly musl: boolean;
  },
): Promise<void> {
  /**
   The `apt-get install` argument lists: `musl-tools` with what it recommends, the crate's own packages without.
   */
  const installs = [
    ...(musl ? [[MUSL_PACKAGE,],] : []),
    ...(packages.length === 0 ? [] : [[
      '--no-install-recommends',
      ...packages,
    ],]),
  ];
  if (installs.length === 0)
    return;
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'apt-get',
      ...aptGetUpdateArgumentsForUbuntuPackageLists(),
    ],
    cwd: process.cwd(),
  },);
  for (const install of installs)
    // One package manager run at a time: two would wait for the same lock.
    // oxlint-disable-next-line eslint/no-await-in-loop -- apt-get holds a lock, so the installs cannot run together.
    await runProgramOrEnd({
      file: 'sudo',
      args: [
        'apt-get',
        'install',
        '--yes',
        ...install,
      ],
      cwd: process.cwd(),
    },);
}
