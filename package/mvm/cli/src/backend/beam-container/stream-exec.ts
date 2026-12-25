/**
 Runs one command through `beam container exec` with both output streams passed
 straight to this process as they arrive, for a `run-commit` build that shows
 its progress while it runs.

 The command's own standard output and standard error reach the caller's
 streams, and its exit status is the Beam command's own, so a failing command
 shows what it printed before it failed.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { shellLineFromWords, } from '../../exec-shell.ts';
import {
  ExecutableNotFoundError,
  isMissingExecutable,
} from '../../spawn-errors.ts';
import {
  BEAM_REMEDY,
  beamCommand,
} from '../beam-configuration.ts';
import {
  beamContainerIdOf,
  EXEC_TIMEOUT_SECONDS,
} from './exec.ts';

//region Constants

/**
 Milliseconds in one second, matching the unit the command's timeout takes.
 */
const MILLISECONDS_PER_SECOND: number = 1_000;

/**
 Extra milliseconds the streaming wait keeps beyond the command's own timeout
 so its own deadline answer arrives before this kill.
 */
const STREAM_EXEC_GRACE_MS: number = 60_000;

/**
 Longest one streaming `beam container exec` may run before mvm stops it.
 */
const STREAM_EXEC_TIMEOUT_MS: number =
  (EXEC_TIMEOUT_SECONDS * MILLISECONDS_PER_SECOND) + STREAM_EXEC_GRACE_MS;

//endregion Constants

//region Streaming exec

/**
 Runs one command line inside a Beam container sandbox, streaming both of its
 output streams unchanged as they arrive.

 @param name - machine name without mvm's prefix

 @param words - guest command words

 @param signal - abort signal that stops the command when the run is interrupted

 @returns the guest command's exit code

 @throws {@link ExecutableNotFoundError} when the configured `beam` command cannot be started

 @example
 ```ts
 const exitCode = await streamBeamContainerCommand({ name: 'dev-01', words: ['sh', '-c', 'true'] });
 ```
 */
export async function streamBeamContainerCommand({
  name,
  signal,
  words,
}: {
  readonly name: string;
  readonly signal?: AbortSignal;
  readonly words: readonly string[];
},): Promise<number> {
  /**
   Provider identifier of the sandbox.
   */
  const containerId = await beamContainerIdOf(name,);
  /**
   Line the container's shell reads.
   */
  const line = shellLineFromWords({
    osFamily: 'linux',
    words,
  },);
  /**
   Beam command executable and any leading arguments.
   */
  const [executable, ...leading] = beamCommand();
  /**
   State of the spawned command: its refusal to start, when it had one.
   */
  const state: { startError?: unknown; } = {};
  /**
   Exit status the child reported, resolved when it closes.
   */
  // oxlint-disable-next-line promise/avoid-new -- a child process reports its end through an event; this bridge resolves once, which PP1 allows at a callback-API boundary.
  const exitCode = await new Promise<number>(function runBeamContainerExec(resolve,) {
    /**
     Child process running the beam command.
     */
    const child = startProcess(
      executable,
      [
        ...leading,
        '--no-input',
        'container',
        'exec',
        '--timeout',
        String(EXEC_TIMEOUT_SECONDS,),
        containerId,
        '--',
        '/bin/sh',
        '-c',
        line,
      ],
      {
        stdio: [
          'ignore',
          'inherit',
          'inherit',
        ],
      },
    );
    /**
     Timer that kills a command that outlives its bound.
     */
    const timeout = setTimeout(
      function stopStuckCommand(): void {
        child.kill('SIGKILL',);
      },
      STREAM_EXEC_TIMEOUT_MS,
    );
    /**
     Handler that kills the child when this run is interrupted.
     */
    function onAbort(): void {
      child.kill('SIGKILL',);
    }
    signal?.addEventListener(
      'abort',
      onAbort,
      { once: true, },
    );
    if (signal?.aborted === true)
      onAbort();
    /**
     Removes this child's listeners and timer once it closes or fails to start.
     */
    const cleanup = {
      [Symbol.dispose](): void {
        clearTimeout(timeout,);
        signal?.removeEventListener(
          'abort',
          onAbort,
        );
      },
    };
    child.once(
      'error',
      function onStartError(error: unknown,): void {
        cleanup[Symbol.dispose]();
        state.startError = error;
        resolve(1,);
      },
    );
    child.once(
      'close',
      function onClose(code: unknown,): void {
        cleanup[Symbol.dispose]();
        resolve(((typeof code) === 'number') ? code : 1,);
      },
    );
  },);
  /**
   Refusal the kernel gave when the command could not start, if it did.
   */
  const { startError, } = state;
  if (startError !== undefined) {
    if (isMissingExecutable(startError,))
      throw new ExecutableNotFoundError({
        cause: startError,
        executable,
        remedy: BEAM_REMEDY,
      },);
    if (Error.isError(startError,))
      throw startError;
    throw new Error(`the beam command could not be started: ${caughtValueText(startError,)}`,);
  }
  return exitCode;
}

//endregion Streaming exec
