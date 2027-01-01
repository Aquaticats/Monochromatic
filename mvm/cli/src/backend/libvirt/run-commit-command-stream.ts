/**
 Runs one guest command line for the local `run-commit` port through the QEMU
 guest agent, writing its captured streams onward and letting an interruption
 answer the shell status of `SIGINT`.

 @module
 */

import { once, } from 'node:events';

import type { ExecResult, } from '../../exec.ts';

//region Constants

/**
 Exit status a shell reports for a command ended by `SIGINT`: 128 plus signal 2.
 */
const SIGINT_EXIT_STATUS = 130;

//endregion Constants

//region Shapes

/**
 One settled command run: its answer, its failure, or the interruption.
 */
type SettledRun =
  | {
    readonly error: unknown;
    readonly kind: 'failed'
  }
    | { readonly kind: 'aborted'; }
    | {
      readonly kind: 'answered';
      readonly result: ExecResult
    };

//endregion Shapes

//region Helpers

/**
 Waits for one abort signal to fire, or answers at once when it already fired.

 @param signal - abort signal of this run

 @returns the aborted marker after the signal fires
 */
async function abortedRun(signal: AbortSignal,): Promise<{ readonly kind: 'aborted'; }> {
  if (signal.aborted)
    return { kind: 'aborted', };
  /**
   Promise that settles when the signal fires.
   */
  const fired = once(
    signal,
    'abort',
  );
  if (signal.aborted)
    return { kind: 'aborted', };
  await fired;
  return { kind: 'aborted', };
}

//endregion Helpers

//region Streaming

/**
 Runs one guest command line through the local backend's guest-agent exec,
 writing its captured standard output and error onward and answering its exit
 code; an aborted run answers `130`.

 @param name - machine name without mvm's prefix

 @param signal - abort signal that stops waiting for the command when the run is interrupted

 @param words - guest command words

 @param execute - the local backend's exec operation

 @returns the guest command's exit code, or `130` when the run was aborted

 @throws The exec operation's failure, when it threw before answering

 @example
 ```ts
 const exitCode = await streamLocalRunCommitCommand({ execute, name: 'wt-e1a2b3c4', words: ['true'] });
 ```
 */
export async function streamLocalRunCommitCommand({
  execute,
  name,
  signal,
  words,
}: {
  readonly execute: (args: {
    readonly name: string;
    readonly words: readonly string[];
  },) => Promise<ExecResult>;
  readonly name: string;
  readonly signal?: AbortSignal;
  readonly words: readonly string[];
},): Promise<number> {
  if (signal?.aborted === true)
    return SIGINT_EXIT_STATUS;
  /**
   The command's answer as one settled value, so an abort can race it safely.
   */
  const settled = (async function settleCommand(): Promise<SettledRun> {
    try {
      /**
       Captured answer of the one guest command.
       */
      const result = await execute({
        name,
        words,
      },);
      return {
        kind: 'answered',
        result,
      };
    }
    catch (error: unknown) {
      return {
        error,
        kind: 'failed',
      };
    }
  })();
  /**
   Aborted marker that wins the race when the run is interrupted while the
   command runs.
   */
  const aborted = (signal === undefined)
    ? undefined
    : abortedRun(signal,);
  /**
   The settled run or the abort, whichever answers first.
   */
  const winner = (aborted === undefined)
    ? await settled
    : await Promise.race([
      settled,
      aborted,
    ],);
  if (winner.kind === 'aborted')
    return SIGINT_EXIT_STATUS;
  if (winner.kind === 'failed')
    throw winner.error;
  /**
   The command's result.
   */
  const { result, } = winner;
  if (result.stdout !== '')
    process.stdout
      .write(result.stdout,);
  if (result.stderr !== '')
    process.stderr
      .write(result.stderr,);
  return result.exitCode;
}

//endregion Streaming
