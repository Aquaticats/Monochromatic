#!/usr/bin/env node

/**
 The scanner install of `.github/workflows/push-checks.yml`: the `forbidden-strings` release archive, verified and put on
 `PATH` for the scan step behind it.

 The install itself is `forbidden-strings-cli-install-logic.ts` beside this file; this entry reads the two runner variables
 and gives the install its three seams, so a test can drive the whole of it without `gh`, `tar` or a network. Imports only
 `node:` modules and sibling files that do, because the job runs it with the runner's Node before any dependency is
 installed.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/forbidden-strings-cli-install.ts
 ```
 */

import {
  fetchOf,
  installScanner,
  type ProgramAnswer,
  type ProgramRequest,
} from './forbidden-strings-cli-install-logic.ts';
import {
  appendToRunnerFile,
  requiredEnvironment,
  runProgram,
  runStep,
} from './github-actions-step-support.ts';

/**
 Runs one program with its own output shared with the step, as most of the install wants.

 @param request - the program, its arguments and the checkout

 @returns its status, and no captured standard output

 @example
 ```ts
 await runProgramSeam({ file: 'tar', args: ['-xzf', archive], cwd });
 ```
 */
async function runProgramSeam(request: ProgramRequest,): Promise<ProgramAnswer> {
  /**
   What the program left.
   */
  const outcome = await runProgram({
    ...request,
    captureStdout: false,
  },);
  return {
    status: outcome.status,
    stdout: outcome.stdout,
  };
}

/**
 Runs one program with its standard output kept, for the scanner's own `--version` line.

 @param request - the program, its arguments and the checkout

 @returns its status and its standard output

 @example
 ```ts
 await runCapturedSeam({ file: scanner, args: ['--version'], cwd });
 ```
 */
async function runCapturedSeam(request: ProgramRequest,): Promise<ProgramAnswer> {
  /**
   What the program left, its standard output included.
   */
  const outcome = await runProgram({
    ...request,
    captureStdout: true,
  },);
  return {
    status: outcome.status,
    stdout: outcome.stdout,
  };
}

/**
 Puts a folder on the runner's `PATH`.

 @param directory - the folder to add

 @example
 ```ts
 await appendPath(binDirectory);
 ```
 */
async function appendPath(directory: string,): Promise<void> {
  await appendToRunnerFile({
    variable: 'GITHUB_PATH',
    text: `${directory}\n`,
  },);
}

/**
 Installs the scanner for this step.

 @throws {@link StepExitError} With status 1 when the archive cannot be fetched, verified or unpacked

 @example
 ```ts
 await runScannerInstall();
 ```
 */
async function runScannerInstall(): Promise<void> {
  await installScanner({
    repository: requiredEnvironment('GITHUB_REPOSITORY',),
    runnerTemp: requiredEnvironment('RUNNER_TEMP',),
    cwd: process.cwd(),
    download: fetchOf,
    run: runProgramSeam,
    runCaptured: runCapturedSeam,
    appendPath,
  },);
}

await runStep(runScannerInstall,);
