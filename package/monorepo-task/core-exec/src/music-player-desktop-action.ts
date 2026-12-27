#!/usr/bin/env node

/**
 The step program for `.github/actions/music-player-desktop/action.yml`: one subcommand per shell step that the workflow
 shell rules moved out of YAML. It runs on the pinned Node the action's setup step installs.

 - `install-toolchain`
 - `mingw-install`
 - `mingw-path`
 - `install-macos-nextest`
 - `test-app-packages`
 - `report-cache`
 - `system-libraries`
 - `build-binary`
 - `check-linker`
 - `smoke-test`
 - `package-linux`
 - `package-windows`
 - `package-macos`
 - `trim-target`

 @example
 ```bash
 node package/monorepo-task/core-exec/src/music-player-desktop-action.ts build-binary
 ```
 */

import {
  runStep,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  buildDesktopBinary,
  checkWindowsLinker,
} from './music-player-desktop-action-build.ts';
import {
  reportDesktopCacheRestore,
  trimDesktopTargetDirectory,
} from './music-player-desktop-action-cache.ts';
import { testAppPathPackages, } from './music-player-app-packages-tests.ts';
import { installMacOsNextest, } from './music-player-desktop-action-macos-tests.ts';
import { packageMacOsDiskImage, } from './music-player-desktop-action-macos.ts';
import {
  packageLinuxTarball,
  packageWindowsExecutable,
} from './music-player-desktop-action-package.ts';
import { smokeTestDesktopBinary, } from './music-player-desktop-action-smoke.ts';
import { installDesktopSystemLibraries, } from './music-player-desktop-action-system-libraries.ts';
import {
  installDesktopRustToolchain,
  installMsys2MinGW,
  putMinGwToolsOnPath,
} from './music-player-desktop-action-toolchain.ts';

/**
 The subcommands of this program, one per converted step.
 */
const STEPS: Readonly<Record<string, () => Promise<void>>> = {
  'install-toolchain': installDesktopRustToolchain,
  'mingw-install': installMsys2MinGW,
  'mingw-path': putMinGwToolsOnPath,
  'install-macos-nextest': installMacOsNextest,
  'test-app-packages': testAppPathPackages,
  'report-cache': reportDesktopCacheRestore,
  'system-libraries': installDesktopSystemLibraries,
  'build-binary': buildDesktopBinary,
  'check-linker': checkWindowsLinker,
  'smoke-test': smokeTestDesktopBinary,
  'package-linux': packageLinuxTarball,
  'package-windows': packageWindowsExecutable,
  'package-macos': packageMacOsDiskImage,
  'trim-target': trimDesktopTargetDirectory,
};

await runStep(async function musicPlayerDesktopAction() {
  /**
   The step name the action passes as the first argument.
   */
  const name = process.argv[2] ?? '';
  /**
   The work this subcommand runs, when the name is one of the steps.
   */
  const work = STEPS[name];
  if (work === undefined)
    throw new StepExitError(1,);
  await work();
},);
