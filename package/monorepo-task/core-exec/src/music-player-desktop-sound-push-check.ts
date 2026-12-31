#!/usr/bin/env node

/**
 The desktop player's sound-output push check: it installs the Ubuntu packages the desktop player's build and the
 private sound server programs read, and runs the ignored sound tests through the Pants task that matches them.

 The sound tests start their own PipeWire, WirePlumber and PulseAudio server in a short folder under `RUNNER_TEMP`,
 never the sound server of a logged-in person, and need no user session. A setup that did not come up ends the step
 with a `SETUP FAILED:` line naming the stage; a failed test keeps the tests' output and ends the step with its status.

 Reads `RUNNER_TEMP` from the environment.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/music-player-desktop-sound-push-check.ts
 ```
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  appendToRunnerFile,
  requiredEnvironment,
  runProgram,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import { installDesktopSystemLibraries, } from './music-player-desktop-action-system-libraries.ts';
import {
  SetupFailedError,
  setupLineOf,
} from './music-player-desktop-e2e-job-archive.ts';
import { installSuitePackages, } from './music-player-desktop-e2e-job-packages.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';

/**
 The Pants task that runs the desktop player's ignored sound tests.
 */
const SOUND_TASK = '//package/music-player/desktop-app:test:sound';

/**
 The folder of this step under `RUNNER_TEMP`: its output log and the short folder the sound tests' sockets live in.
 */
const OUTPUT_FOLDER_NAME = 'desktop-sound-out';

/**
 The folder under the output folder whose path the private sound servers use, short enough for a socket's name.
 */
const SOCKET_FOLDER_NAME = 'tmp';

/**
 Installs what the sound tests run with and runs them.

 @param runnerTemp - The runner's temporary folder

 @returns Whether every test passed and the lines to print last

 @example
 ```ts
 const result = await attemptSoundStep({ runnerTemp: '/home/runner/work/_temp' });
 ```
 */
async function attemptSoundStep({ runnerTemp, }: { readonly runnerTemp: string; }): Promise<{
  readonly ok: boolean;
  readonly lines: readonly string[];
}> {
  try {
    try {
      await installDesktopSystemLibraries();
    }
    catch (error) {
      throw new SetupFailedError(setupLineOf({
        stage: 'the Ubuntu build libraries',
        reason: error instanceof StepExitError
          ? `apt-get ended with status ${String(error.status,)}; its output above names the failing package or mirror.`
          : String(error,),
      },),);
    }
    await installSuitePackages();
    /**
     The step's output folder, which keeps the log of a red run.
     */
    const output = join(
      runnerTemp,
      OUTPUT_FOLDER_NAME,
    );
    /**
     The short folder the private sound servers put their sockets in.
     */
    const sockets = join(
      output,
      SOCKET_FOLDER_NAME,
    );
    await mkdir(
      sockets,
      {
        mode: 0o700,
        recursive: true,
      },
    );
    /**
     What the Pants task left.
     */
    const run = await runProgram({
      file: PANTS_PROGRAM,
      args: pantsExportCodegenArgsOf({ task: SOUND_TASK, },),
      captureStdout: true,
      captureStderr: true,
      echoCaptured: true,
      cwd: process.cwd(),
      env: { TMPDIR: sockets, },
    },);
    /**
     The tests' combined output, kept beside the private servers' folders for a red run.
     */
    const combined = `${run.stdout}${run.stderr}`;
    await writeFile(
      join(
        output,
        'run.log',
      ),
      combined,
      'utf8',
    );
    if (run.status !== 0) {
      return {
        ok: false,
        lines: [
          `FAILED music-player-desktop-sound: ${SOUND_TASK} ended with status ${String(run.status,)}; its output above and ${output} hold what failed.`,
        ],
      };
    }
    return {
      ok: true,
      lines: ['the desktop sound tests passed'],
    };
  }
  catch (error) {
    if (error instanceof SetupFailedError) {
      return {
        ok: false,
        lines: [error.message,],
      };
    }
    return {
      ok: false,
      lines: [setupLineOf({
        stage: 'the desktop sound tests step',
        reason: String(error,),
      },),],
    };
  }
}

/**
 Runs the whole step: install, run the sound tests, and print the verdict last.

 @throws {@link StepExitError} With status 1 when a setup stage failed or a test failed, after its lines were printed

 @example
 ```ts
 await runDesktopSoundStep();
 ```
 */
export async function runDesktopSoundStep(): Promise<void> {
  /**
   The runner's temporary folder.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  /**
   The verdict of this step's attempt.
   */
  const result = await attemptSoundStep({ runnerTemp, },);
  for (const line of result.lines) say(line,);
  if (process.env
    .GITHUB_STEP_SUMMARY
    !== undefined) {
    await appendToRunnerFile({
      variable: 'GITHUB_STEP_SUMMARY',
      text: [
        '### Music player desktop sound tests',
        '',
        ...result.lines
          .map(function bullet(line: string,): string {
            return `- ${line}`;
          },),
        '',
      ].join('\n',),
    },);
  }
  if (!result.ok) throw new StepExitError(1,);
}

if (import.meta.main) {
  await runStep(async function runDesktopSoundPushCheck() {
    await runDesktopSoundStep();
  },);
}
