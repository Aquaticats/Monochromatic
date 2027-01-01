#!/usr/bin/env node

/**
 The Linux x64 desktop end-to-end step of `.github/workflows/music-player-release.yml` and of the desktop player's
 keyboard end-to-end push check: brings up everything `package/music-player/desktop-e2e` needs on a GitHub runner, runs
 the whole suite against the unpacked release file (the release job) or through the Pants task the push check runs,
 and ends with the red checks as its last lines.

 The runner the job gives it is an ordinary user with a systemd user session already: no extra user is made, unlike
 the rented-machine trials that ran the suite as root for a user of their own. What this program adds is the Ubuntu
 packages the suite reads, the nested compositor's row of `chromapm.lock.json` (its version, address and SHA-256 are
 read from the lock entry and never typed here), a lingering user manager when the runner has none, PipeWire with a
 null sink the app plays into, and software rendering, because a GitHub runner has no render node the suite may use.

 A setup that did not come up is red, never skipped: every stage that fails ends the step with a `SETUP FAILED:` line
 naming the stage, and a suite run that recorded no summary is told as a setup that did not come up, with the tail of
 what it printed. A run whose checks failed ends with one `FAILED` line per red check.

 Reads `VERSION` and `RUNNER_TEMP` from the environment. It runs on the pinned Node the job's setup installed and
 unpacks `dist/music-player-<version>-linux-x64.tar.gz`, the file `build-linux-x64`'s packaging step wrote and the
 job downloaded as the `asset-linux-x64` artifact, so the bytes under test are the bytes about to be published and
 not a second build.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/music-player-desktop-e2e-job.ts
 node package/monorepo-task/core-exec/src/music-player-desktop-e2e-job.ts --pants-task
 ```
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import {
  appendToRunnerFile,
  requiredEnvironment,
  runProgram,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  compositorPathOf,
  packedArchiveOf,
  SetupFailedError,
  setupLineOf,
  unpackPackedProgram,
} from './music-player-desktop-e2e-job-archive.ts';
import {
  createReleaseSink,
  startAudio,
  waitForAudio,
} from './music-player-desktop-e2e-job-audio.ts';
import { archiveNameOf, } from './music-player-desktop-e2e-job-lock.ts';
import {
  installSuitePackages,
  magickShimFolder,
} from './music-player-desktop-e2e-job-packages.ts';
import { installDesktopSystemLibraries, } from './music-player-desktop-action-system-libraries.ts';
import { bringUpUserSession, } from './music-player-desktop-e2e-job-session.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';
import { verdictOf, } from './music-player-desktop-e2e-job-verdict.ts';

/**
 Everything of one step under the runner's temporary folder.
 */
type StepFolders = {
  /**
   Folder the packed file is unpacked into.
   */
  readonly extracted: string;
  /**
   Folder the suite writes screenshots, its summary and failure evidence into.
   */
  readonly output: string;
  /**
   Folder the suite uses for scratch libraries and session homes.
   */
  readonly scratch: string;
};

/**
 What one attempt of the step leaves: whether it passed and the lines to print last.
 */
type AttemptResult = {
  /**
   Whether the setup came up and every check passed.
   */
  readonly ok: boolean;
  /**
   The verdict lines printed last.
   */
  readonly lines: readonly string[];
};

/**
 Runs the step up to its verdict, ending the audio daemons before returning.

 @param version - Product version the packed file publishes

 @param runnerTemp - The runner's temporary folder

 @param folders - Where the run unpacks, writes output and keeps scratch files

 @param pantsTask - Whether the suite runs through the Pants task instead of the packed release file

 @returns Whether it passed and the lines to print last

 @example
 ```ts
 const result = await attemptStep({ version, runnerTemp, folders, pantsTask: false, });
 ```
 */
async function attemptStep(
  {
    folders,
    pantsTask,
    runnerTemp,
    version,
  }: {
    readonly folders: StepFolders;
    readonly pantsTask: boolean;
    readonly runnerTemp: string;
    readonly version: string;
  },
): Promise<AttemptResult> {
  try {
    /**
     The program path the suite runs, unpacked from the packed file: empty in the Pants-task mode, where the task
     builds the binary itself.
     */
    let program = '';
    if (pantsTask) {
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
    }
    else {
      /**
       The packed file, asked for before anything is installed.
       */
      const archive = await packedArchiveOf({ version, },);
      await installSuitePackages();
      program = await unpackPackedProgram({
        archive,
        version,
        extracted: folders.extracted,
      },);
      say(`testing the packed program ${program} from ${archiveNameOf(version,)}`);
    }
    /**
     The locked compositor, by absolute path.
     */
    const compositor = await compositorPathOf({
      folder: join(
        runnerTemp,
        'desktop-e2e-compositor',
      ),
    },);
    /**
     The job user's session environment.
     */
    const sessionEnv = await bringUpUserSession();
    /**
     The audio daemons, ended when this block exits.
     */
    await using audio = await startAudio({
      out: folders.output,
      env: sessionEnv,
    },);
    await waitForAudio({
      daemons: audio.daemons,
      env: sessionEnv,
    },);
    /**
     The null sink, created and listed.
     */
    await createReleaseSink(sessionEnv,);
    /**
     A `magick` folder to put first on the suite's search path when Ubuntu's package has no `magick` command.
     */
    const magickFolder = await magickShimFolder({ runnerTemp, },);
    /**
     The search path the suite and its sessions get.
     */
    const searchPath = `${magickFolder === '' ? '' : `${magickFolder}:`}${process.env
      .PATH
      ?? ''}`;
    /**
     The environment the suite runs with: the session's user bus, the search path with the magick shim, the compositor,
     software rendering and this run's output and scratch folders.
     */
    const suiteEnv = {
      ...sessionEnv,
      PATH: searchPath,
      E2E_COMPOSITOR: compositor,
      E2E_GPU: 'software',
      E2E_OUT: folders.output,
      E2E_TMP: folders.scratch,
    };
    /**
     What the suite left: its two streams, echoed as they arrived.
     */
    const run = pantsTask
      ? await runProgram({
        file: PANTS_PROGRAM,
        args: pantsExportCodegenArgsOf({ task: '//package/music-player/desktop-app:test.e2e', },),
        captureStdout: true,
        captureStderr: true,
        echoCaptured: true,
        cwd: process.cwd(),
        env: suiteEnv,
      },)
      : await runProgram({
        file: process.execPath,
        args: [
          resolve('package/music-player/desktop-e2e/src/cli.ts',),
          '--program',
          program,
          '--app-dir',
          resolve('package/music-player/desktop-app',),
        ],
        captureStdout: true,
        captureStderr: true,
        echoCaptured: true,
        cwd: process.cwd(),
        env: suiteEnv,
      },);
    /**
     The suite's combined output, kept beside its screenshots.
     */
    const combined = `${run.stdout}${run.stderr}`;
    await writeFile(
      join(
        folders.output,
        'run.log',
      ),
      combined,
      'utf8',
    );
    /**
     The run's verdict, from its own summary and FAILED lines.
     */
    const verdict = verdictOf({
      status: run.status,
      output: combined,
    },);
    return {
      ok: verdict.ok,
      lines: verdict.lines,
    };
  }
  catch (error) {
    if (error instanceof SetupFailedError)
      return {
        ok: false,
        lines: [error.message,],
      };
    return {
      ok: false,
      lines: [setupLineOf({
        stage: 'the desktop end-to-end step',
        reason: String(error,),
      },),],
    };
  }
}

/**
 Runs the whole step: bring up, run the suite, and print the verdict last.

 @param pantsTask - Whether the suite runs through the Pants task against this checkout instead of the packed release
   file

 @throws {@link StepExitError} With status 1 when a setup stage failed or a check is red, after its lines were printed

 @example
 ```ts
 await runDesktopE2eStep({ pantsTask: false });
 ```
 */
export async function runDesktopE2eStep({ pantsTask }: { readonly pantsTask: boolean; },): Promise<void> {
  /**
   Product version the packed file publishes, read in the release mode alone.
   */
  const version = pantsTask ? '' : requiredEnvironment('VERSION',);
  /**
   The runner's temporary folder.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  /**
   The three folders of this step.
   */
  const folders: StepFolders = {
    extracted: join(
      runnerTemp,
      'desktop-e2e-unpacked',
    ),
    output: join(
      runnerTemp,
      'desktop-e2e-out',
    ),
    scratch: join(
      runnerTemp,
      'desktop-e2e-tmp',
    ),
  };
  await mkdir(
    folders.output,
    { recursive: true, },
  );
  await mkdir(
    folders.scratch,
    { recursive: true, },
  );
  /**
   The verdict of this step's attempt.
   */
  const result = await attemptStep({
    folders,
    pantsTask,
    runnerTemp,
    version,
  },);
  for (const line of result.lines)
    say(line,);
  if (process.env
    .GITHUB_STEP_SUMMARY
    !== undefined) {
    await appendToRunnerFile({
      variable: 'GITHUB_STEP_SUMMARY',
      text: [
        '### Music player desktop end-to-end checks',
        '',
        ...result.lines
          .map(function bullet(line: string,): string {
            return `- ${line}`;
          },),
        '',
        `Output kept in ${folders.output}.`,
        '',
      ].join('\n',),
    },);
  }
  if (!result.ok)
    throw new StepExitError(1,);
}

if (import.meta.main) {
  await runStep(async function runDesktopE2e() {
    await runDesktopE2eStep({ pantsTask: process.argv
      .slice(2,)
      .includes('--pants-task',), },);
  },);
}
