/**
 Building one package's recorded program from current source.

 A package's `asset/readme/recordings.json` declares build commands that run in
 the repository root before its scenarios are replayed.
 */

import {
  spawn,
} from 'node:child_process';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  isAbortSignalAborted,
} from './abort-signal-state.ts';
import {
  environmentWithoutGithubToken,
} from './child-environment.ts';
import {
  RecordingBuildError,
  RecordingInterruptedError,
} from './errors.ts';
import {
  watchChildForInterruption,
} from './interruptible-child-process.ts';
import type {
  ReplayBuildStep,
  ReplayManifest,
} from './replay-manifest.ts';

/**
 How one build child ended.
 */
type BuildOutcome = {
  readonly exitedCode?: number;
  readonly signalName?: string;
  readonly spawnError?: unknown;
};

/**
 Time a build child gets to exit after SIGTERM before SIGKILL follows.

 A build child that ignores SIGTERM would otherwise hold an interrupted replay
 open; 5 s leaves a compiler a moment to stop while bounding shutdown.
 */
const BUILD_STOP_GRACE_MS = 5_000;

/**
 Runs one declared build command in the repository root.

 @param step - build command from the package manifest

 @param cwd - repository root

 @throws RecordingBuildError when the program cannot start or exits nonzero
 */
async function runReplayBuildStep({
  step,
  cwd,
  signal,
}: {
  readonly step: ReplayBuildStep;
  readonly cwd: string;
  readonly signal?: AbortSignal;
},): Promise<void> {
  if (isAbortSignalAborted(signal,)) {
    throw new RecordingInterruptedError(
      `build command ${step.program} was not started because the replay was interrupted`,
    );
  }
  /**
   Human-readable command text used in failure messages.
   */
  const commandText = [
    step.program,
    ...step.arguments,
  ].join(' ',);
  /**
   Spawned build child process.
   */
  const child = spawn(
    step.program,
    [...step.arguments,],
    {
      cwd,
      env: environmentWithoutGithubToken(process.env,),
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Text chunks collected from standard output.
   */
  const stdoutChunks: string[] = [];
  /**
   Text chunks collected from standard error.
   */
  const stderrChunks: string[] = [];
  child.stdout
    .setEncoding('utf8',);
  child.stderr
    .setEncoding('utf8',);
  child.stdout
    .on(
    'data',
    function onStdout(chunk: string,): void {
      stdoutChunks.push(chunk,);
    },
    );
  child.stderr
    .on(
    'data',
    function onStderr(chunk: string,): void {
      stderrChunks.push(chunk,);
    },
    );
  /**
   Deferred outcome of the spawned build command.
   */
  const outcome = Promise.withResolvers<BuildOutcome>();
  /**
   Interruption watch stopping this build child when its abort signal fires.
   */
  const interruption = watchChildForInterruption({
    child,
    graceMs: BUILD_STOP_GRACE_MS,
    ...signal === undefined ? {} : { signal, },
  },);
  child.once(
    'error',
    function onError(error,): void {
      interruption.dispose();
      outcome.resolve({ spawnError: error, },);
    },
  );
  child.once(
    'close',
    function onClose(
      code,
      signalName,
    ): void {
      interruption.dispose();
      if (interruption.interrupted()) {
        outcome.resolve({ signalName: signalName ?? 'SIGTERM', },);
        return;
      }
      outcome.resolve({
        ...(code === null) ? {} : { exitedCode: code, },
        ...(signalName === null) ? {} : { signalName, },
      },);
    },
  );
  /**
   How the build child ended.
   */
  const finished = await outcome.promise;
  if (interruption.interrupted()) {
    throw new RecordingInterruptedError(
      `build command "${commandText}" was stopped because the replay was interrupted`,
    );
  }
  if (finished.spawnError !== undefined) {
    throw new RecordingBuildError(
      `cannot start build command "${commandText}": ${caughtValueText(finished.spawnError,)}`,
    );
  }
  if ((finished.exitedCode !== 0) || (finished.signalName !== undefined)) {
    /**
     Trimmed child output naming what failed.
     */
    const detail = [
      stderrChunks.join('',),
      stdoutChunks.join('',),
    ].map(function trim(part,): string {
      return part.trim();
    },)
      .filter(function nonEmpty(part,): boolean {
        return part.length > 0;
      },)
      .join('\n',);
    /**
     How the build command ended.
     */
    const ending = finished.signalName === undefined
      ? `exited ${String(finished.exitedCode,)}`
      : `ended on ${finished.signalName}`;
    throw new RecordingBuildError(
      `build command "${commandText}" ${ending}${detail === '' ? '' : `: ${detail}`}`,
    );
  }
}

/**
 Builds one package's program from current source.

 @param manifest - package recordings manifest

 @param repositoryRoot - repository root where build commands run

 @throws RecordingBuildError when any declared step fails

 @example
 ```ts
 await buildPackageProgram({ manifest, repositoryRoot });
 ```
 */
export async function buildPackageProgram({
  manifest,
  repositoryRoot,
  signal,
}: {
  readonly manifest: ReplayManifest;
  readonly repositoryRoot: string;
  readonly signal?: AbortSignal;
},): Promise<void> {
  for (const step of manifest.build) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- build steps run in declared order.
    await runReplayBuildStep({
      step,
      cwd: repositoryRoot,
      ...signal === undefined ? {} : { signal, },
    },);
  }
}
