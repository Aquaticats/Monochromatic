#!/usr/bin/env node

/**
 The test step of both Windows crate-test jobs of `.github/workflows/push-checks.yml`.

 This entry reads the plan's `PACKAGES` list, switches the runner's firewall on and prints its state before and after
 when `SWITCH_FIREWALL_ON` is `true`, tests each crate through `ci-push-checks-windows-crate-tests.ts`, writes the state
 token the record step carries and turns a red crate into the step's status. Imports only `node:` modules and sibling
 files that do, because the jobs run it with the runner's Node.

 The crates share one build folder under the runner's temporary folder, so a dependency two of them use is built once,
 and they are built without incremental caches and debugging data, which only cost the job time and disk. A panic still
 names its file and line.

 @example
 ```bash
 PACKAGES='package/windows-firewall/rule-core-rust' node package/monorepo-task/core-exec/src/ci-push-checks-windows-crate-tests-changed.ts
 ```

 @module
 */

import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { encodePackageRecordState, } from './ci-push-checks-per-package-record-state.ts';
import {
  MEASURED_TIMES_NEXTEST_CONFIG,
  outcomeSummaryLinesOf,
  switchFirewallOn,
  testWindowsCrates,
  type CrateOutcome,
} from './ci-push-checks-windows-crate-tests.ts';
import {
  appendToRunnerFile,
  failWith,
  requiredEnvironment,
  runProgram,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 Runs the Windows crate tests for this step.

 @throws {@link StepExitError} With status 1 when the check chooser selected no crate or a crate is red

 @example
 ```ts
 await runWindowsCrateTests();
 ```
 */
async function runWindowsCrateTests(): Promise<void> {
  // A `pwsh` step hands its `PSModulePath` through this program, Cargo and nextest to the Windows PowerShell a test
  // starts, which then loads PowerShell 7's modules and cannot use them
  // (doc/troubleshooting/windows-powershell-started-through-another-program-from-pwsh-cannot-load-its-modules.md).
  // Without the variable Windows PowerShell makes its own.
  delete process.env
    .PSModulePath;
  /**
   The checkout root.
   */
  const cwd = process.cwd();
  /**
   The crate folders the check chooser selected.
   */
  const folders = requiredEnvironment('PACKAGES',)
    .split(' ',)
    .filter(function isFolder(word: string,): boolean {
      return word !== '';
    },);
  if (folders.length === 0) {
    failWith({
      message: '::error::The check chooser selected no crate, so no test would run and this job must not pass.',
      status: 1,
    },);
  }
  /**
   The runner's temporary folder, which holds the build folder and the added nextest settings.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  /**
   The file of the settings this job adds to nextest.
   */
  const toolConfig = join(
    runnerTemp,
    'windows-crate-tests-nextest.toml',
  );
  await writeFile(
    toolConfig,
    MEASURED_TIMES_NEXTEST_CONFIG,
    'utf8',
  );
  /**
   What every program of this step runs with, and prints what it wrote as it arrives.

   @param request - the program, its arguments and folder

   @returns its status and what it wrote

   @example
   ```ts
   await run({ file: 'cargo', args: ['--version'], cwd });
   ```
   */
  async function run(request: {
    readonly file: string;
    readonly args: readonly string[];
    readonly cwd: string;
  },): Promise<{
    readonly status: number;
    readonly stdout: string;
    readonly stderr: string;
  }> {
    return await runProgram({
      ...request,
      captureStdout: true,
      captureStderr: true,
      echoCaptured: true,
      env: {
        CARGO_INCREMENTAL: '0',
        CARGO_PROFILE_DEV_DEBUG: '0',
        CARGO_TARGET_DIR: join(
          runnerTemp,
          'windows-crate-tests-target',
        ),
        CARGO_TERM_COLOR: 'never',
      },
    },);
  }
  if (process.env
    .SWITCH_FIREWALL_ON
    === 'true') {
    await switchFirewallOn({
      cwd,
      run,
    },);
  }
  /**
   What became of each crate.
   */
  const outcomes = await testWindowsCrates({
    folders,
    cwd,
    toolConfig,
    run,
  },);
  /**
   One line per crate with its nextest summary.
   */
  const lines = outcomeSummaryLinesOf(outcomes,);
  for (const line of lines) say(line,);
  /**
   The crates that are red after this run.
   */
  const red = outcomes.filter(function isRed(outcome: CrateOutcome,): boolean {
    return outcome.problem !== '';
  },)
    .map(function folderOf(outcome: CrateOutcome,): string {
      return outcome.folder;
    },);
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `record-state=${encodePackageRecordState(red,)}\n`,
  },);
  await appendToRunnerFile({
    variable: 'GITHUB_STEP_SUMMARY',
    text: `### Windows crate tests\n${lines.map(function item(line: string,): string {
      return `- ${line}`;
    },)
      .join('\n',)}\n`,
  },);
  if (red.length > 0) throw new StepExitError(1,);
}

await runStep(runWindowsCrateTests,);
