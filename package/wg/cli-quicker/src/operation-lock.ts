import { spawn as spawnChild, } from 'node:child_process';
import { once, } from 'node:events';
import { createInterface, } from 'node:readline';
import { text, } from 'node:stream/consumers';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { isErrnoException, } from './errors.ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

/**
 Module logger for the operation lock.
 */
const l = tagged({ tag: 'operation-lock', },);

/**
 Creates domain-specific error for operation-lock failures.
 */
export type OperationLockErrorFactory = (message: string) => Error;

/**
 Exit status distinguishing lock contention from command failure.
 */
const LOCK_CONFLICT_EXIT_CODE = 75;

/**
 Readiness line emitted only after `flock` acquires operation lock.
 */
const LOCK_READY_LINE = 'wg-quicker-operation-lock-ready';

/**
 Interval at which holder verifies owning process still exists.
 */
const LOCK_PARENT_PROBE_MS = 100;

/**
 Milliseconds the claim waits for the holder to write its readiness line.

 The holder is `flock` and a short Node program, so its readiness is its own start:
 measured on this host over ten rounds it answered in 16 to 18 ms,
 with one round at 309 ms while the machine was busy.
 Ten seconds is thirty-two times that slowest round,
 and it is a stall detector rather than a target:
 a holder that needs longer has not started, and the lifecycle that waits for it must fail and roll back.
 */
export const OPERATION_LOCK_READY_DEADLINE_MILLISECONDS = 10_000;

/**
 Milliseconds a release waits for the holder to end after `SIGTERM`,
 and again after `SIGKILL`.

 Measured on this host over ten rounds, the holder ended 0 to 1 ms after the polite signal.
 Two seconds is the point where it has not answered and must be killed,
 and the second wait is the point where even a kill has not been answered by the kernel.
 */
export const OPERATION_LOCK_RELEASE_DEADLINE_MILLISECONDS = 2_000;

/**
 Milliseconds between checks of whether the holder ended while the lock is released.
 */
const RELEASE_POLL_MILLISECONDS = 10;

/**
 Sentinel standing for a holder that ended by a signal, which has no exit status.
 */
const ENDED_BY_SIGNAL: unique symbol = Symbol('the holder ended by a signal',);

/**
 Sentinel standing for a holder whose status the acknowledgement window missed.
 */
const STATUS_NOT_READ: unique symbol = Symbol('the holder status was not delivered in time',);

/**
 Milliseconds the claim waits for the holder's own exit status after its output closed.

 A stream closes before the process's exit status is delivered, so a claim that
 read the status immediately saw `null` and reported that instead of the conflict,
 which is the one answer a caller has to tell "busy" from "broken".
 Measured on this host, the status arrives within a few milliseconds of the close;
 five hundred is the point where it is not coming.
 */
const HOLDER_EXIT_SETTLE_MILLISECONDS = 500;

/**
 JavaScript run after `flock --no-fork` acquires lock.

 The owner's process number arrives as the first argument after the source,
 so a holder that runs as a child of a stand-in lock command still watches
 the process that asked for the lock.
 Holder exits through uncaught error when its owner disappears,
 releasing kernel lock after caller crash.
 */
const LOCK_HOLDER_SOURCE = `const ownerPid = Number(process.argv[1]); if (!Number.isSafeInteger(ownerPid) || ownerPid <= 0) throw new Error('wg-quicker operation-lock owner process number is invalid'); process.stdout.write('${LOCK_READY_LINE}\\n'); setInterval(function verifyOwner() { if (process.ppid !== ownerPid) throw new Error('wg-quicker operation-lock owner disappeared'); }, ${String(LOCK_PARENT_PROBE_MS,)});`;

/**
 Acquires crash-safe kernel lock through readiness-signaled holder.
 
 @param lockPath - Stable advisory lock path.
 
 @param conflictMessage - Diagnostic when another holder owns lock.
 
 @param errorFactory - Domain error constructor for lock failures.
 
 @returns Guard terminating holder on disposal.
 
 @throws Error returned by `errorFactory` on conflict or holder failure.
 
 @example
 ```ts
 await using lock = await claimOperationLock({
   lockPath: '/run/x.lock',
   conflictMessage: 'busy',
   errorFactory: message => new Error(message),
 });
 ```
 */
export async function claimOperationLock(
  {
    lockPath,
    conflictMessage,
    errorFactory,
    deadlineMilliseconds = OPERATION_LOCK_READY_DEADLINE_MILLISECONDS,
    releaseDeadlineMilliseconds = OPERATION_LOCK_RELEASE_DEADLINE_MILLISECONDS,
  }: {
    readonly lockPath: string;
    readonly conflictMessage: string;
    readonly errorFactory: OperationLockErrorFactory;
    readonly deadlineMilliseconds?: number;
    readonly releaseDeadlineMilliseconds?: number;
  },
): Promise<AsyncDisposable> {
  /**
   Primitive path snapshot passed through unresolved spawn boundary.
   */
  const pathUnits: string[] = [];
  /**
   UTF-16 cursor preserving path exactly without sharing caller container.
   */
  const pathCursor = { index: 0, };
  while (pathCursor.index < lockPath.length) {
    pathUnits[pathCursor.index] = lockPath.charAt(pathCursor.index,);
    pathCursor.index += 1;
  }
  /**
   Isolated path reconstructed from primitive code units.
   */
  const commandLockPath = pathUnits.join('',);
  /**
   Lock process becoming Node after kernel lock acquisition.
   */
  const holder = spawnChild(
    'flock',
    [
      '--exclusive',
      '--nonblock',
      '--conflict-exit-code',
      String(LOCK_CONFLICT_EXIT_CODE,),
      '--no-fork',
      commandLockPath,
      process.execPath,
      '--input-type=module',
      '--eval',
      LOCK_HOLDER_SOURCE,
      String(process.pid,),
    ],
    {
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Spawn failures captured without unhandled process event.
   */
  const spawnFailureMessages: string[] = [];
  holder.once(
    'error',
    function captureSpawnFailure(error: Readonly<Error>,): void {
      spawnFailureMessages[0] = error.message;
    },
  );
  /**
   Reads the holder's diagnostics,
   or answers a sentence saying they could not be read,
   so a failed read never becomes an unhandled rejection.

   @returns The holder's standard error, or the sentence saying it could not be read.
   */
  async function readHolderDiagnostics(): Promise<string> {
    try {
      return await text(holder.stderr,);
    }
    catch (error: unknown) {
      return `the holder's standard error could not be read: ${String(error,)}`;
    }
  }
  /**
   Diagnostics of the holder, read while the readiness line is awaited.
   */
  const stderr = readHolderDiagnostics();
  /**
   Sends a signal to the holder, tolerating one that has already ended.
   */
  function signalHolder({ signal, }: { readonly signal: NodeJS.Signals; },): void {
    try {
      holder.kill(signal,);
    }
    catch (error: unknown) {
      // A holder that is already gone needs no signal.
      if ((!isErrnoException(error,)) || (error.code !== 'ESRCH'))
        throw error;
    }
  }
  /**
   The holder's own exit status, once it has ended.

   @returns The status, or one of the two sentinels when a signal ended it or the status was not delivered.
   */
  async function holderExitCode(): Promise<number | typeof ENDED_BY_SIGNAL | typeof STATUS_NOT_READ> {
    if ((holder.exitCode === null) && (holder.signalCode === null)) {
      await Promise.race([
        once(
          holder,
          'exit',
        ),
        wait(HOLDER_EXIT_SETTLE_MILLISECONDS,),
      ],);
    }
    if (holder.exitCode !== null)
      return holder.exitCode;
    if (holder.signalCode !== null)
      return ENDED_BY_SIGNAL;
    return STATUS_NOT_READ;
  }
  /**
   Waits, bounded, for the holder to end.

   @param milliseconds - Longest time to wait.

   @returns Whether the holder ended within that time.
   */
  async function holderEndsWithin({ milliseconds, }: { readonly milliseconds: number; },): Promise<boolean> {
    /**
     When the wait gives up.
     */
    const deadline = performance.now() + milliseconds;
    while (performance.now() < deadline) {
      if ((holder.exitCode !== null) || (holder.signalCode !== null))
        return true;
      // oxlint-disable-next-line eslint/no-await-in-loop -- The holder's end is polled within one bound.
      await wait(RELEASE_POLL_MILLISECONDS,);
    }
    return (holder.exitCode !== null) || (holder.signalCode !== null);
  }
  /**
   Readiness lines from acquired lock holder.
   */
  const lines = createInterface({ input: holder.stdout, },);
  /**
   Whether the readiness deadline passed,
   which is what ends a wait that nothing else ends.
   */
  const waited = { pastDeadline: false, };
  /**
   The readiness deadline: a holder that has not answered by then has not started,
   and the lifecycle waiting for it fails instead of waiting for ever.
   */
  const deadline = setTimeout(
    function giveUp(): void {
      waited.pastDeadline = true;
      signalHolder({ signal: 'SIGKILL', },);
      lines.close();
    },
    deadlineMilliseconds,
  );
  /**
   The refusal for a holder that passed its readiness bound.

   @returns The refusal to report.
   */
  function deadlineRefusal(): Error {
    return errorFactory(
      `The operation-lock holder did not write its readiness line within ${String(deadlineMilliseconds,)} ms for ${lockPath}, so it was killed and the lifecycle did not wait for it.`,
    );
  }
  for await (const line of lines) {
    // Every refusal below ends this call, so the readiness deadline is cleared before each:
    // a timer left behind would hold the process open for its whole remaining bound,
    // which is ten seconds in production.
    if (line !== LOCK_READY_LINE) {
      clearTimeout(deadline,);
      signalHolder({ signal: 'SIGKILL', },);
      throw errorFactory(`Unexpected operation-lock readiness output: ${line}`,);
    }
    // A line that arrives after the bound belongs to a holder that was already killed,
    // and a lock nobody holds is not a lock this call may report.
    if (waited.pastDeadline) {
      clearTimeout(deadline,);
      throw deadlineRefusal();
    }
    clearTimeout(deadline,);
    lines.close();
    return {
      /**
       Terminates holder so kernel releases lock.
       */
      async [Symbol.asyncDispose](): Promise<void> {
        if ((holder.exitCode !== null) || (holder.signalCode !== null))
          return;
        signalHolder({ signal: 'SIGTERM', },);
        if (await holderEndsWithin({ milliseconds: releaseDeadlineMilliseconds, },))
          return;
        signalHolder({ signal: 'SIGKILL', },);
        if (await holderEndsWithin({ milliseconds: releaseDeadlineMilliseconds, },))
          return;
        l.error(
          `operation-lock holder PID ${String(holder.pid,)} did not end within ${String(releaseDeadlineMilliseconds,)} ms after SIGKILL; it may still hold ${lockPath}`,
        );
      },
    };
  }
  clearTimeout(deadline,);
  if (waited.pastDeadline) {
    // The holder's own diagnostic is not waited for here: the wait has already passed its bound.
    throw deadlineRefusal();
  }
  /**
   The holder's exit status, waited for within a bound because its output closes first.
   */
  const exitCode = await holderExitCode();
  /**
   Diagnostic after holder exits without readiness.
   */
  const diagnostic = await stderr;
  /**
   First spawn failure when child could not start.
   */
  const [spawnFailureMessage,] = spawnFailureMessages;
  if (spawnFailureMessage !== undefined)
    throw errorFactory(`Cannot start operation-lock holder: ${spawnFailureMessage}`,);
  if (exitCode === LOCK_CONFLICT_EXIT_CODE)
    throw errorFactory(conflictMessage,);
  throw errorFactory(
    `Operation-lock holder exited ${endedWords({ exitCode, },)} before readiness: ${diagnostic}`,
  );
}

/**
 Says how the holder ended, for the refusal that reports it.

 @param exitCode - Its status, or the sentinel that stands for a signal or an unread status.

 @returns The words.
 */
function endedWords(
  { exitCode, }: { readonly exitCode: number | typeof ENDED_BY_SIGNAL | typeof STATUS_NOT_READ; },
): string {
  if (exitCode === ENDED_BY_SIGNAL)
    return 'by a signal';
  if (exitCode === STATUS_NOT_READ)
    return 'without a status this program could read';
  return `with status ${String(exitCode,)}`;
}
