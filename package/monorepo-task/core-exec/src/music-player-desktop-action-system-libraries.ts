/**
 The Linux system-library install step of `.github/actions/music-player-desktop/action.yml`.

 @module
 */

import {
  aptGetUpdateArgumentsForUbuntuPackageLists,
} from './apt-get-update-arguments-for-ubuntu-package-lists.ts';
import {
  runProgramOrEnd,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 Installs the Linux development libraries the desktop build reads, the "Install system libraries (Linux)" step.

 @throws {@link StepExitError} With apt-get's status

 @example
 ```ts
 await installDesktopSystemLibraries();
 ```
 */
export async function installDesktopSystemLibraries(): Promise<void> {
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'apt-get',
      ...aptGetUpdateArgumentsForUbuntuPackageLists(),
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'apt-get',
      'install',
      '-y',
      '--no-install-recommends',
      'pkg-config',
      'clang',
      'libclang-dev',
      'cmake',
      'libpipewire-0.3-dev',
      'libspa-0.2-dev',
      'libfontconfig1-dev',
      'libfreetype-dev',
    ],
    cwd: process.cwd(),
  },);
}
