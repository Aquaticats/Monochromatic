/**
 Running the `podman` command and answering its status and both streams.

 One runner captures both streams and bounds the wait with an optional deadline,
 turning a missing executable into the advice every backend gives.

 @module
 */

import nanoSpawn, { SubprocessError, } from 'nano-spawn';

import {
  ExecutableNotFoundError,
  isMissingExecutable,
} from '../../spawn-errors.ts';
import { excerptOfCommandOutput, } from '../command-output-excerpt.ts';
import {
  PODMAN_REMEDY,
  podmanCommand,
} from './config.ts';

//region Types

/**
 What one run of the `podman` command answered.
 */
export type PodmanAnswer = {
  /**
   Exit status, or absent when a signal or the deadline ended the command.
   */
  readonly status?: number;
  /**
   Everything written on standard output.
   */
  readonly stdout: string;
  /**
   Everything written on standard error.
   */
  readonly stderr: string;
  /**
   Signal that ended the command, absent when it ended by itself.
   */
  readonly signalName?: string;
  /**
   Whether this call's deadline or abort signal ended the command.
   */
  readonly timedOut: boolean;
};

//endregion Types

//region Output

/**
 The words of a Podman answer as an error quotes them: its beginning and its end
 when long, so no message quotes a whole output.

 @param answer - what one run of the command answered

 @returns the quoted output

 @example
 ```ts
 const said = podmanOutputExcerpt({ stderr: 'Error: no such container', stdout: '' });
 ```
 */
export function podmanOutputExcerpt(answer: Pick<PodmanAnswer, 'stderr' | 'stdout'>,): string {
  return excerptOfCommandOutput(`${answer.stderr}${answer.stdout}`.trim(),);
}

//endregion Output

//region Running

/**
 Turns a nano-spawn failure into a Podman answer, keeping the status and both
 streams, or throws when the executable itself could not be started.

 @param error - rejection from nano-spawn

 @param executable - configured executable, named when missing

 @returns the answer the failed command gave

 @throws {@link ExecutableNotFoundError} when the executable is missing

 @example
 ```ts
 const answer = failureAnswer({ error, executable: 'podman' });
 ```
 */
function failureAnswer({
  error,
  executable,
}: {
  readonly error: unknown;
  readonly executable: string;
},): PodmanAnswer {
  if (isMissingExecutable(error,)) {
    throw new ExecutableNotFoundError({
      cause: error,
      executable,
      remedy: PODMAN_REMEDY,
    },);
  }
  if (error instanceof SubprocessError) {
    return {
      stderr: error.stderr,
      stdout: error.stdout,
      ...(error.exitCode === undefined ? {} : { status: error.exitCode, }),
      ...(error.signalName === undefined ? {} : { signalName: error.signalName, }),
      timedOut: error.isCanceled,
    };
  }
  throw error;
}

/**
 Runs the `podman` command once, captures both streams, and bounds the wait with
 an optional deadline and abort signal.

 @param args - words after the executable's own

 @param deadlineMs - milliseconds the command may run, or omitted for no bound

 @param forwardStdin - whether the command reads this process's own standard input

 @param signal - abort signal that stops the command

 @returns the status and both streams

 @throws {@link ExecutableNotFoundError} when the `podman` command cannot be started

 @example
 ```ts
 const answer = await runPodman({ args: ['ps', '--all', '--format', 'json'], deadlineMs: 60_000 });
 ```
 */
export async function runPodman({
  args,
  deadlineMs,
  forwardStdin = false,
  signal,
}: {
  readonly args: readonly string[];
  readonly deadlineMs?: number;
  readonly forwardStdin?: boolean;
  readonly signal?: AbortSignal;
},): Promise<PodmanAnswer> {
  /**
   Command mvm runs for Podman, read at call time.
   */
  const [executable, ...leading] = podmanCommand();
  // The deadline is an abort signal of this call's own, not nano-spawn's `timeout`: nano-spawn's `isCanceled` tells of
  // an abort signal alone, so a command that `timeout` ended read as one nothing had stopped.
  /**
   What may end the command before it ends by itself: the caller's signal and the deadline.
   */
  const ends = [
    ...((signal === undefined) ? [] : [signal,]),
    ...((deadlineMs === undefined) ? [] : [AbortSignal.timeout(deadlineMs,),]),
  ];
  try {
    /**
     What the successful command printed.
     */
    const result = await nanoSpawn(
      executable,
      [
        ...leading,
        ...args,
      ],
      {
        stdin: forwardStdin ? 'inherit' : 'ignore',
        ...(deadlineMs === undefined ? {} : { killSignal: 'SIGKILL' as const, }),
        ...((ends.length === 0) ? {} : { signal: AbortSignal.any(ends,), }),
      },
    );
    return {
      stderr: result.stderr,
      status: 0,
      stdout: result.stdout,
      timedOut: false,
    };
  }
  catch (error: unknown) {
    return failureAnswer({
      error,
      executable,
    },);
  }
}

//endregion Running
