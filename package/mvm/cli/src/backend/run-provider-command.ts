/**
 Running one call of a provider's own command (`gcloud`, `aws`): both streams
 captured, the wait bounded by a deadline and an optional abort signal.

 @module
 */

import nanoSpawn, { SubprocessError, } from 'nano-spawn';

import {
  ExecutableNotFoundError,
  isMissingExecutable,
} from '../spawn-errors.ts';

/**
 What one run of a provider's command answered.

 @example
 ```ts
 const answer: ProviderCommandAnswer = { status: 0, stderr: '', stdout: '[]', timedOut: false };
 ```
 */
export type ProviderCommandAnswer = {
  /**
   Exit status, or absent when the command did not end by itself (a signal, or
   the deadline stopped it).
   */
  readonly status?: number;
  /**
   Everything the command wrote on standard output.
   */
  readonly stdout: string;
  /**
   Everything the command wrote on standard error.
   */
  readonly stderr: string;
  /**
   Signal that ended the command, absent when it ended by itself.
   */
  readonly signalName?: string;
  /**
   Milliseconds of the deadline the command passed when that deadline ended it,
   absent for a command that ended another way.
   */
  readonly deadlineMs?: number;
  /**
   Whether this call's deadline or abort signal ended the command.
   */
  readonly timedOut: boolean;
  /**
   Whether no answer arrived from a provider's API at all, so the call may be
   asked again as one that got no answer.
   */
  readonly apiUnanswered?: boolean;
};

/**
 Turns a nano-spawn failure into an answer, keeping the exit status, both
 streams and the signal that ended it, or throws when the executable itself
 could not be started.

 @param error - rejection from nano-spawn

 @param executable - the configured executable, named when it is missing

 @param remedy - how to make the executable available

 @returns the answer the failed command gave

 @throws {@link ExecutableNotFoundError} when the executable is missing

 @example
 ```ts
 const answer = failureAnswer({ error, executable: 'gcloud', remedy: '' });
 ```
 */
function failureAnswer({
  error,
  executable,
  remedy,
}: {
  readonly error: unknown;
  readonly executable: string;
  readonly remedy: string;
},): ProviderCommandAnswer {
  if (isMissingExecutable(error,)) {
    throw new ExecutableNotFoundError({
      cause: error,
      executable,
      remedy,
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
 Runs a provider's command once.

 The deadline is an abort signal of this call's own, not nano-spawn's `timeout`:
 nano-spawn's `isCanceled` tells of an abort signal alone, so a command its
 `timeout` ended read as one nothing had stopped.

 @param args - words after the executable and its leading arguments

 @param command - executable followed by its leading arguments

 @param deadlineMs - milliseconds the command may run, or omitted for no bound

 @param detached - whether the command stands in a process group of its own

 @param env - variables the command gets beside this process's own

 @param forwardStdin - whether the command reads this process's standard input

 @param input - text handed to the command's standard input, which then reads nothing of this process

 @param remedy - how to make a missing executable available

 @param signal - abort signal that stops the command

 @returns the status, both streams, the signal that ended it and the deadline it passed

 @throws {@link ExecutableNotFoundError} when the command cannot be started

 @example
 ```ts
 const answer = await runProviderCommand({ args: ['--version'], command: ['aws'], remedy: '' });
 ```
 */
export async function runProviderCommand({
  args,
  command,
  deadlineMs,
  detached = false,
  env,
  forwardStdin = false,
  input,
  remedy,
  signal,
}: {
  readonly args: readonly string[];
  readonly command: readonly [
    string,
    ...string[],
  ];
  readonly deadlineMs?: number;
  readonly detached?: boolean;
  readonly env?: Readonly<Record<string, string>>;
  readonly forwardStdin?: boolean;
  readonly input?: string;
  readonly remedy: string;
  readonly signal?: AbortSignal;
},): Promise<ProviderCommandAnswer> {
  /**
   The command mvm runs for this provider.
   */
  const [executable, ...leading] = command;
  /**
   Deadline signal of this call, absent when no bound was given.
   */
  const deadline = (deadlineMs === undefined) ? undefined : AbortSignal.timeout(deadlineMs,);
  /**
   What may end the command before it ends by itself: the caller's signal and the deadline.
   */
  const ends = [
    ...((signal === undefined) ? [] : [signal,]),
    ...((deadline === undefined) ? [] : [deadline,]),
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
        // nano-spawn refuses `stdin` beside `input`: both would describe the same stream.
        ...((input === undefined)
          ? { stdin: forwardStdin ? 'inherit' as const : 'ignore' as const, }
          : { input, }),
        detached,
        ...(env === undefined ? {} : { env, }),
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
    /**
     What the failed command answered.
     */
    const answer = failureAnswer({
      error,
      executable,
      remedy,
    },);
    if ((deadlineMs !== undefined)
      && answer.timedOut
      && (deadline?.aborted === true)
      && (signal?.aborted !== true)) {
      return {
        ...answer,
        deadlineMs,
      };
    }
    return answer;
  }
}
