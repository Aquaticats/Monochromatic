#!/usr/bin/env node

/**
 The step program for `.github/actions/music-player-windows-tests/action.yml`: one subcommand per shell step that the
 workflow shell rules moved out of YAML. It runs on the pinned Node the desktop action's setup step installed before this
 action runs.

 - `install-nextest`
 - `report-cache`
 - `print-linker`
 - `inspect-pe`
 - `run-bash-version`
 - `run-powershell-version`
 - `missing-handles`
 - `console-colors`
 - `launch-check`
 - `test-app-packages`
 - `prune`

 @example
 ```bash
 node package/monorepo-task/core-exec/src/music-player-windows-tests-action.ts print-linker
 ```
 */

import {
  runStep,
  StepExitError,
} from './github-actions-step-support.ts';
import { testWindowsAppPackages, } from './music-player-windows-tests-action-app-packages.ts';
import {
  launchAndCheckStaysUp,
  pruneWindowsTarget,
} from './music-player-windows-tests-action-launch-prune.ts';
import {
  printWindowsLinker,
  runBashVersionChecks,
} from './music-player-windows-tests-action-linker-bash.ts';
import {
  inspectWindowsPeFile,
  runConsoleColorChecks,
  runMissingStandardHandlesChecks,
  runPowerShellVersionChecks,
} from './music-player-windows-tests-action-runtime.ts';
import {
  installWindowsNextest,
  reportWindowsCacheRestore,
} from './music-player-windows-tests-action-tools.ts';

/**
 The subcommands of this program, one per converted step.
 */
const STEPS: Readonly<Record<string, () => Promise<void>>> = {
  'install-nextest': installWindowsNextest,
  'report-cache': reportWindowsCacheRestore,
  'print-linker': printWindowsLinker,
  'inspect-pe': inspectWindowsPeFile,
  'run-bash-version': runBashVersionChecks,
  'run-powershell-version': runPowerShellVersionChecks,
  'missing-handles': runMissingStandardHandlesChecks,
  'console-colors': runConsoleColorChecks,
  'launch-check': launchAndCheckStaysUp,
  'test-app-packages': testWindowsAppPackages,
  'prune': pruneWindowsTarget,
};

await runStep(async function musicPlayerWindowsTestsAction() {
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
