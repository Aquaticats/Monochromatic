/**
 Starts one reviewer process, writes its input and stops it on cancel or deadline.

 The process runs without a shell in its own detached process group,
 its standard input receives the whole text with backpressure,
 and cancellation or the shared deadline sends `SIGKILL` to the group and waits
 for the process to close.
 A reviewer that had exited by itself when its deadline was reached has answered,
 and its output is read like any other.

 @module
 */

import {
  spawn,
  type ChildProcess,
} from 'node:child_process';
import { Readable, } from 'node:stream';
import { pipeline, } from 'node:stream/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';

import { diagnosticLogger, } from './diagnostic-logger.ts';

//region Constants

/**
 Signal used to end a cancelled or timed-out reviewer process group.

 SIGKILL leaves no stand-in or child process behind;
 the reviewer keeps no session state to flush.
 */
const TERMINATION_SIGNAL = 'SIGKILL';

//endregion Constants

//region Types

/**
 End of one spawned reviewer process reported by Node.
 */
type ProcessEnd =
  | {
    /**
     Normal close event status.
     */
    readonly status: 'closed';
    /**
     Numeric exit code when the process exited normally.
     */
    readonly exitCode?: number;
    /**
     Termination signal name when a signal ended it.
     */
    readonly signal?: string;
  }
    | {
    /**
     Spawn error event status.
     */
      readonly status: 'spawn-error';
    /**
     Caught spawn failure value.
     */
      readonly error: unknown;
    };

/**
 Outcome of running one reviewer process.
 */
export type ReviewerProcessOutcome =
  | {
    /**
     Process closed on its own.
     */
    readonly kind: 'closed';
    /**
     Standard output decoded as UTF-8.
     */
    readonly stdoutText: string;
    /**
     Standard error decoded as UTF-8.
     */
    readonly stderrText: string;
    /**
     Wall-clock milliseconds from spawn to close.
     */
    readonly durationMs: number;
    /**
     Numeric exit code when the process exited normally.
     */
    readonly exitCode?: number;
    /**
     Termination signal name when a signal ended it.
     */
    readonly signal?: string;
  }
    | {
    /**
     Cancellation or the shared deadline stopped the process.
     */
      readonly kind: 'stopped';
    /**
     Which stop condition ended the process.
     */
      readonly reason: 'cancelled' | 'deadline';
    /**
     Wall-clock milliseconds from spawn to close.
     */
      readonly durationMs: number;
    /**
     Numeric exit code when the process exited normally.
     */
      readonly exitCode?: number;
    /**
     Termination signal name when a signal ended it.
     */
      readonly signal?: string;
    }
    | {
    /**
     Node could not spawn the executable.
     */
      readonly kind: 'spawn-error';
    /**
     Caught spawn failure value.
     */
      readonly error: unknown;
    /**
     Wall-clock milliseconds from spawn attempt to close.
     */
      readonly durationMs: number;
    };

//endregion Types

//region Public API

/**
 Run one reviewer process to its end or until stopped.

 @param executable - executable to start
 
 @param arguments - argument list passed without a shell
 
 @param cwd - working folder of the reviewer
 
 @param environment - filtered environment for the reviewer
 
 @param text - whole standard input text
 
 @param signal - caller cancellation signal
 
 @param deadlineAtMs - shared absolute deadline

 @returns process outcome with captured standard output and duration

 @example
 ```ts
 await runReviewerProcess({
   executable: 'claude',
   arguments: ['--print'],
   cwd: projectFolder,
   environment: cleanEnvironment,
   text: conversation,
   signal: controller.signal,
   deadlineAtMs: Date.now() + 600_000,
 });
 ```
 */
export async function runReviewerProcess(
  {
    executable,
    arguments: argumentList,
    cwd,
    environment,
    text,
    signal,
    deadlineAtMs,
  }: {
    readonly executable: string;
    readonly arguments: readonly string[];
    readonly cwd: string;
    readonly environment: NodeJS.ProcessEnv;
    readonly text: string;
    readonly signal: AbortSignal;
    readonly deadlineAtMs: number;
  },
): Promise<ReviewerProcessOutcome> {
  /**
   Logger tagged for one process run.
   */
  const l = tagged({
    tag: runReviewerProcess.name,
    l: diagnosticLogger,
  },);
  /**
   Wall-clock start used for the attempt duration.
   */
  const startedAt = performance.now();
  /**
   Spawned reviewer process.
   */
  const child = spawn(
    executable,
    [...argumentList,],
    {
      cwd,
      env: environment,
      stdio: [
        'pipe',
        'pipe',
        'pipe',
      ],
      shell: false,
      detached: process.platform !== 'win32',
    },
  );
  /**
   Collected standard output chunks.
   */
  const stdoutChunks: Buffer[] = [];
  /**
   Collected standard error chunks.
   */
  const stderrChunks: Buffer[] = [];
  child.stdout
    .on(
    'data',
    function onStdout(chunk: Buffer,): void {
      stdoutChunks.push(chunk,);
    },
    );
  child.stderr
    .on(
    'data',
    function onStderr(chunk: Buffer,): void {
      stderrChunks.push(chunk,);
    },
    );
  /**
   Promise resolving when the process closes or fails to spawn.
   */
  const processEnd = processEndOf(child,);
  /**
   Stop reason once the process is stopped, absent while it runs.
   */
  const stopState: { reason?: 'cancelled' | 'deadline'; } = {};
  /**
   Record the stop reason and kill the process group.

   @param reason - which stop condition ended the process
   */
  function stopFor(reason: 'cancelled' | 'deadline',): void {
    stopState.reason ??= reason;
    killReviewerProcess(child,);
  }
  /**
   Stop the process because the caller cancelled.
   */
  function onAbort(): void {
    stopFor('cancelled',);
  }
  signal.addEventListener(
    'abort',
    onAbort,
    { once: true, },
  );
  if (signal.aborted)
    onAbort();
  /**
   Remaining milliseconds before the shared deadline.
   */
  const remainingMs = deadlineAtMs - Date.now();
  /**
   Timer that stops the process at the shared deadline.
   */
  const deadlineTimer = setTimeout(
    function onDeadline(): void {
      stopFor('deadline',);
    },
    Math.max(
      0,
      remainingMs,
    ),
  );
  await Promise.all([
    writeReviewerInput({
      child,
      text,
    },),
    processEnd,
  ],);
  clearTimeout(deadlineTimer,);
  signal.removeEventListener(
    'abort',
    onAbort,
  );
  /**
   Resolved process end status.
   */
  const ended = await processEnd;
  /**
   Wall-clock milliseconds from spawn to close.
   */
  const durationMs = performance.now() - startedAt;
  /**
   Standard output decoded as UTF-8.
   */
  const stdoutText = Buffer.concat(stdoutChunks,)
    .toString('utf8',);
  /**
   Standard error decoded as UTF-8.
   */
  const stderrText = Buffer.concat(stderrChunks,)
    .toString('utf8',);
  /**
   Which stop was asked for, absent when none was.
   */
  const { reason, } = stopState;
  /**
   Whether the reviewer had exited by itself when its deadline was reached: a busy process can reach the timer
   before it has read that end, and the answer is there. A cancelled call wants no answer.
   */
  const exitedBeforeDeadlineStop = (reason === 'deadline')
    && (ended.status === 'closed')
    && (ended.exitCode !== undefined);
  if ((reason !== undefined) && (!exitedBeforeDeadlineStop)) {
    l.warn(`reviewer process stopped: ${reason}`,);
    return {
      kind: 'stopped',
      reason,
      durationMs,
      ...closedExitFields(ended,),
    };
  }
  if (ended.status === 'spawn-error') {
    l.warn(`reviewer process failed to start: ${caughtValueText(ended.error,)}`,);
    return {
      kind: 'spawn-error',
      error: ended.error,
      durationMs,
    };
  }
  return {
    kind: 'closed',
    stdoutText,
    stderrText,
    durationMs,
    ...closedExitFields(ended,),
  };
}

//endregion Public API

//region Process events

/**
 Wait for one child's spawn error or close event.

 @param child - spawned reviewer process

 @returns process end resolved once when either event arrives

 @example
 ```ts
 const ended = await processEndOf(child);
 ```
 */
function processEndOf(child: ChildProcess,): Promise<ProcessEnd> {
  /**
   Logger tagged for process event handling.
   */
  const l = tagged({
    tag: processEndOf.name,
    l: diagnosticLogger,
  },);
  /**
   Resolvers for the process end promise.
   */
  const completion = Promise.withResolvers<ProcessEnd>();
  child.once(
    'error',
    function onError(error: unknown,): void {
      l.debug(`spawn error event: ${caughtValueText(error,)}`,);
      completion.resolve({
        status: 'spawn-error',
        error,
      },);
    },
  );
  child.once(
    'close',
    function onClose(
      code,
      signal
    ): void {
      completion.resolve({
        status: 'closed',
        ...(code === null ? {} : { exitCode: code, }),
        ...(signal === null ? {} : { signal, }),
      },);
    },
  );
  return completion.promise;
}

/**
 Kill the reviewer process and every process in its detached group.

 @param child - spawned reviewer process

 @mutates child - sends the termination signal to its process group

 @example
 ```ts
 killReviewerProcess(child);
 ```
 */
function killReviewerProcess(child: ChildProcess,): void {
  /**
   Logger tagged for process termination.
   */
  const l = tagged({
    tag: killReviewerProcess.name,
    l: diagnosticLogger,
  },);
  /**
   Process id of the reviewer, absent when spawn failed.
   */
  const { pid, } = child;
  if ((pid === undefined) || (process.platform === 'win32')) {
    child.kill(TERMINATION_SIGNAL,);
    return;
  }
  try {
    process.kill(
      -pid,
      TERMINATION_SIGNAL,
    );
  }
  catch (error: unknown) {
    l.debug(`could not signal reviewer process group ${String(pid,)}: ${caughtValueText(error,)}`,);
    child.kill(TERMINATION_SIGNAL,);
  }
}

//endregion Process events

//region Input writing

/**
 Write all standard input to the child with backpressure and end the stream.

 A child that exits early closes its standard input,
 so a broken pipe or premature close is logged and ignored because the JSON
 result or exit outcome still decides the attempt.

 @param child - spawned reviewer child
 
 @param text - whole text to write

 @example
 ```ts
 await writeReviewerInput({ child, text });
 ```
 */
async function writeReviewerInput(
  {
    child,
    text,
  }: {
    readonly child: ChildProcess;
    readonly text: string;
  },
): Promise<void> {
  /**
   Logger tagged for input writing.
   */
  const l = tagged({
    tag: writeReviewerInput.name,
    l: diagnosticLogger,
  },);
  /**
   Writable standard input stream of the reviewer child.
   */
  const stdin = nonNullishOrThrow(child.stdin,);
  try {
    await pipeline(
      Readable.from([text,],),
      stdin,
    );
  }
  catch (error: unknown) {
    if (isClosedInputError(error,)) {
      l.debug(`reviewer closed standard input early: ${caughtValueText(error,)}`,);
      return;
    }
    l.warn(`writing reviewer standard input failed: ${caughtValueText(error,)}`,);
  }
}

/**
 Return whether a pipeline failure means the child closed standard input early.

 @param error - caught pipeline rejection

 @returns whether the error names a broken pipe or premature close

 @example
 ```ts
 isClosedInputError(Object.assign(new Error('write EPIPE'), { code: 'EPIPE' }));
 ```
 */
function isClosedInputError(error: unknown,): boolean {
  if ((!((typeof error) === 'object')) || (error === null))
    return false;
  /**
   Diagnostic code on the caught pipeline rejection.
   */
  const code = 'code' in error ? error.code : undefined;
  return (code === 'EPIPE')
    || (code === 'ERR_STREAM_PREMATURE_CLOSE')
    || (code === 'ERR_STREAM_DESTROYED');
}

//endregion Input writing

//region Exit fields

/**
 Read exit fields from a closed process end.

 @param ended - process end status

 @returns optional exit code and signal fields

 @example
 ```ts
 closedExitFields({ status: 'closed', exitCode: 0 });
 ```
 */
function closedExitFields(ended: ProcessEnd,): {
  readonly exitCode?: number;
  readonly signal?: string;
} {
  if (ended.status !== 'closed')
    return {};
  return {
    ...(ended.exitCode === undefined ? {} : { exitCode: ended.exitCode, }),
    ...(ended.signal === undefined ? {} : { signal: ended.signal, }),
  };
}

//endregion Exit fields
