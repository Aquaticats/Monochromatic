/**
 Time bounds for every child process task-depends waits for.

 Owner rule: "nothing should ever wait forever or indefinitely". A child that never exits (a Node process that could not
 start a thread under a full process-count ceiling sleeps in `futex_do_wait` for good, a stalled mount, a command waiting
 on input) would otherwise hold task-depends, and everything that waits for task-depends, open without end.

 @module
 */

import type { ChildProcess, } from 'node:child_process';
import { once, } from 'node:events';
import { setTimeout as delay, } from 'node:timers/promises';

import spawn, {
  type Options,
  type Result,
} from 'nano-spawn';

import {
  MS_PER_HOUR,
  MS_PER_MINUTE,
  MS_PER_SECOND,
} from '@monochromatic-dev/const-core/ts';

//region Default bounds

/**
 How long one `sh:` source, output or time-strategy command may run before task-depends ends it, in milliseconds.

 These commands only print one timestamp: measured on 2026-11-07, `git log -1` took a few milliseconds and
 `podman image exists` 0.07 s, so one minute is nearly three orders above the commands the repository's tasks use.
 Raise it per call with `--query-timeout-seconds` for a slower probe.
 */
export const DEFAULT_QUERY_TIMEOUT_MS: number = MS_PER_MINUTE;

/**
 How long the command after `--` (the build or the task the checks guard) may run before task-depends ends it, in milliseconds.

 Provisional value awaiting the owner's pick: the longest task run in this repository's records is the 20 min 51 s toolchain
 rehearsal in `doc/handover/cli-git-rust-implementation.md`, so one hour keeps every recorded task whole while ending a
 stuck one. Raise or lower it per call with `--command-timeout-seconds`.
 */
export const DEFAULT_COMMAND_TIMEOUT_MS: number = MS_PER_HOUR;

//endregion Default bounds

//region Bounded spawn and failure wording

/**
 Raised when a child outlived its bound and was ended; the thrown spawn error stays in `cause`.

 @example
 ```ts
 throw new BoundedWaitTimeoutError({ timeoutMs: 1_000, cause: new Error('killed',), },);
 ```
 */
export class BoundedWaitTimeoutError extends Error {
  /**
   The bound that was in force, in milliseconds.
   */
  readonly timeoutMs: number;

  /**
   @param timeoutMs - Bound that was in force, in milliseconds

   @param cause - Spawn error raised after the child was ended
   */
  constructor({
    timeoutMs,
    cause,
  }: {
    readonly timeoutMs: number;
    readonly cause: unknown
  },) {
    super(
      `child timed out after ${String(timeoutMs / MS_PER_SECOND,)} seconds and was ended`,
      { cause, },
    );
    this.name = 'BoundedWaitTimeoutError';
    this.timeoutMs = timeoutMs;
  }
}

/**
 Longest wait after `SIGKILL` for a process group to leave the process table, in milliseconds.

 A group killed with `SIGKILL` ended within a few milliseconds in a local run; this bound keeps a task that cannot be
 interrupted, such as one waiting in an unkillable driver call, from holding the stopped parent forever.
 */
const PROCESS_GROUP_GONE_BOUND_MS = 5_000;

/**
 Pause between two looks at a process group that was sent `SIGKILL`, in milliseconds.
 */
const PROCESS_GROUP_LOOK_INTERVAL_MS = 10;

/**
 Says whether an error reports that no such process exists.

 @param error - value a kill call threw

 @returns whether it carries the operating system's `ESRCH` code

 @example
 ```ts
 saysNoSuchProcess(error,); // true once the process group is gone
 ```
 */
function saysNoSuchProcess(error: unknown,): boolean {
  return Error.isError(error,)
    && ('code' in error)
    && (error.code === 'ESRCH');
}

/**
 Ends a child and everything it started, by killing its process group with `SIGKILL`.

 The child leads its own group (it is spawned detached), so a shell and every member of its pipeline end together
 and no member keeps the output pipe open. Windows has no process groups to signal: only the child itself ends there.

 @param child - Child started by {@link spawnBounded}; its process id is also its group id

 @example
 ```ts
 endProcessGroup({ child, },);
 ```
 */
function endProcessGroup({ child, }: { readonly child: ChildProcess; },): void {
  if ((process.platform === 'win32') || (child.pid === undefined)) {
    child.kill('SIGKILL',);
    return;
  }
  try {
    process.kill(
      -child.pid,
      'SIGKILL',
    );
  }
  catch (error) {
    // ESRCH means the group already ended on its own, which is the wanted outcome.
    if (!saysNoSuchProcess(error,))
      console.error(`[task-depends] could not end the child (process group ${String(child.pid,)}): ${String(error,)}`,);
  }
}

/**
 Says whether a process group has no member left.

 @param processGroupId - process id its leader started with, negated when passed to `process.kill`

 @returns whether the group is gone

 @example
 ```ts
 processGroupIsGone(child.pid,); // true once every member has left the process table
 ```
 */
function processGroupIsGone(processGroupId: number,): boolean {
  try {
    process.kill(
      -processGroupId,
      0,
    );
    return false;
  }
  catch (error) {
    if (saysNoSuchProcess(error,)) return true;
    console.error(`[task-depends] could not look for process group ${String(processGroupId,)}: ${String(error,)}`,);
    return true;
  }
}

/**
 Waits, bounded, until a killed child and every member of its process group are gone.

 @param child - Child whose group was sent `SIGKILL`

 @example
 ```ts
 await waitForProcessGroupGone({ child, },);
 ```
 */
async function waitForProcessGroupGone({ child, }: { readonly child: ChildProcess; },): Promise<void> {
  if ((process.platform === 'win32') || (child.pid === undefined)) {
    if ((child.exitCode === null) && (child.signalCode === null))
      await Promise.race([
        once(
          child,
          'exit',
        ),
        delay(PROCESS_GROUP_GONE_BOUND_MS,),
      ],);
    return;
  }
  /**
   When this wait stops looking.
   */
  const deadline = Date.now() + PROCESS_GROUP_GONE_BOUND_MS;
  while (Date.now() < deadline) {
    if (processGroupIsGone(child.pid,)) return;
    // oxlint-disable-next-line no-await-in-loop -- one look after another
    await delay(PROCESS_GROUP_LOOK_INTERVAL_MS,);
  }
  if (!processGroupIsGone(child.pid,))
    console.error(`[task-depends] process group ${String(child.pid,)} is still present after ${String(PROCESS_GROUP_GONE_BOUND_MS / MS_PER_SECOND,)} seconds`,);
}

/**
 Signals whose default action ends this process; each also ends the child's group first.
 */
const END_SIGNALS = [
  'SIGINT',
  'SIGTERM',
  'SIGHUP',
] as const;

/**
 What guards one running child: the bound's timer, the signal handlers, and the stop they start.
 */
type ChildGuard = Disposable & {
  /**
   Takes the child the spawn call started and ends it at once when a stop signal already arrived.
   */
  readonly attach: (child: ChildProcess,) => void;
  /**
   Ends this process with the stop signal it heard when no child was ever started.
   */
  readonly endWithoutChild: () => void;
  /**
   Whether a stop signal has been heard and its cleanup is under way.
   */
  readonly isStopping: () => boolean;
  /**
   Whether the bound has ended the child.
   */
  readonly wasEnded: () => boolean;
  /**
   Resolves once the stop cleanup has re-raised its signal; stays pending while the process ends.
   */
  readonly whenStopped: () => Promise<void>;
};

/**
 Starts the bound's timer and the signal handlers before the child starts.

 Installing the signal handlers before the spawn call closes the window in which a stop signal would otherwise end
 this process by default, leaving the detached child group behind.

 @param timeoutMs - Bound in milliseconds

 @returns The guard; disposing it stops the timer and removes the signal handlers

 @example
 ```ts
 using guard = guardChild({ timeoutMs: 1_000, },);
 ```
 */
function guardChild({ timeoutMs, }: { readonly timeoutMs: number },): ChildGuard {
  /**
   Guard state: the timer flag, the child once its start settled, the first stop signal, and its cleanup.

   `timedOut` lets the caller tell a spawn error caused by the bound from an ordinary failure. `child` is absent until
   the spawn call reports it, and `stopSignal` and `stopFinished` are absent until a stop signal arrives.
   */
  const state: {
    timedOut: boolean;
    child?: ChildProcess;
    stopSignal?: NodeJS.Signals;
    stopFinished?: Promise<void>;
  } = { timedOut: false, };

  /**
   Removes every signal handler this guard installed.
   */
  function removeSignalHandlers(): void {
    for (const {
      signal,
      handler,
    } of handlers)
      process.removeListener(
        signal,
        handler,
      );
  }

  /**
   Waits for the killed group to leave, then repeats the stop signal with its default effect.
   */
  async function finishStop(
    {
      stoppingChild,
      signal,
    }: {
      readonly stoppingChild: ChildProcess;
      readonly signal: NodeJS.Signals
    },
  ): Promise<void> {
    await waitForProcessGroupGone({ child: stoppingChild, },);
    removeSignalHandlers();
    process.kill(
      process.pid,
      signal,
    );
  }

  /**
   Kills the stopped child's group and waits for it before this process ends.
   */
  function stopChild(
    {
      stoppingChild,
      signal,
    }: {
      readonly stoppingChild: ChildProcess;
      readonly signal: NodeJS.Signals
    },
  ): void {
    endProcessGroup({ child: stoppingChild, },);
    state.stopFinished = finishStop({
      stoppingChild,
      signal,
    },);
  }

  /**
   Records the first stop signal and kills the child's group when the child is already known.

   @param signal - stop signal this process received
   */
  function requestStop(signal: NodeJS.Signals,): void {
    if (state.stopSignal !== undefined) return;
    state.stopSignal = signal;
    if (state.child !== undefined)
      stopChild({
        stoppingChild: state.child,
        signal,
      },);
  }

  /**
   Handlers by signal, kept so each can be removed again.
   */
  const handlers = END_SIGNALS.map(function handlerFor(signal,) {
    /**
     Ends the child's group, then this process with the same signal.
     */
    function handleStop(): void {
      requestStop(signal,);
    }
    process.on(
      signal,
      handleStop,
    );
    return {
      signal,
      handler: handleStop,
    };
  },);
  /**
   Timer that ends the child's group when the bound passes.
   */
  const timer = setTimeout(
    function endChildAfterBound() {
      state.timedOut = true;
      if (state.child !== undefined) endProcessGroup({ child: state.child, },);
    },
    timeoutMs,
  );
  return {
    attach(attachedChild: ChildProcess,): void {
      state.child = attachedChild;
      if (state.stopSignal !== undefined) {
        stopChild({
          stoppingChild: attachedChild,
          signal: state.stopSignal,
        },);
        return;
      }
      if (state.timedOut) endProcessGroup({ child: attachedChild, },);
    },
    endWithoutChild(): void {
      if (state.stopSignal === undefined) return;
      removeSignalHandlers();
      process.kill(
        process.pid,
        state.stopSignal,
      );
    },
    isStopping(): boolean {
      return state.stopSignal !== undefined;
    },
    wasEnded(): boolean {
      return state.timedOut;
    },
    whenStopped(): Promise<void> {
      return state.stopFinished ?? Promise.resolve();
    },
    [Symbol.dispose](): void {
      clearTimeout(timer,);
      removeSignalHandlers();
    },
  };
}

/**
 Runs a child with `nano-spawn` and ends it with its whole process group when it outlives the bound.

 `SIGKILL` guarantees the end: a child stuck before it installs any handler, or one that ignores `SIGTERM`, would
 otherwise keep the wait alive.

 @param file - Executable, or the shell command line when `options.shell` is set

 @param args - Arguments passed to the executable

 @param options - Other `nano-spawn` options; `detached` is set here

 @param timeoutMs - Bound in milliseconds

 @returns Captured result when the child finished inside the bound

 @throws {@link BoundedWaitTimeoutError} when the bound ended the child; the spawn error of an ordinary failure passes through

 @example
 ```ts
 await spawnBounded({ file: 'sleep 5 | cat', args: [], options: { shell: true, }, timeoutMs: 1_000, },); // rejects after about one second
 ```
 */
export async function spawnBounded(
  {
    file,
    args,
    options,
    timeoutMs,
  }: {
    readonly file: string;
    readonly args: readonly string[];
    readonly options: Options;
    readonly timeoutMs: number;
  },
): Promise<Result> {
  /**
   Timer and signal handlers, installed before the child starts so a stop signal cannot end this process first.
   */
  using guard = guardChild({ timeoutMs, },);
  /**
   The running child; `detached` makes it the leader of a new process group that {@link endProcessGroup} can signal.
   */
  const subprocess = spawn(
    file,
    [...args,],
    {
      ...options,
      detached: process.platform !== 'win32',
    },
  );
  /**
   Outcome of starting the child; settled, not thrown, because a failed start is reported by awaiting `subprocess` below.
   */
  const [started,] = await Promise.allSettled([subprocess.nodeChildProcess,],);
  if (started.status === 'rejected') {
    guard.endWithoutChild();
    return await subprocess;
  }
  guard.attach(started.value,);
  try {
    return await subprocess;
  }
  catch (error) {
    if (guard.isStopping()) await guard.whenStopped();
    if (guard.wasEnded()) {
      await waitForProcessGroupGone({ child: started.value, },);
      throw new BoundedWaitTimeoutError({
        timeoutMs,
        cause: error,
      },);
    }
    throw error;
  }
}

/**
 Says whether a thrown error is the bound ending the child, as one sentence for the failure message.

 @param error - Value thrown by {@link spawnBounded}

 @returns A sentence naming the bound, or an empty string when the child failed for another reason

 @example
 ```ts
 timeoutNote(new Error('x',),); // ''
 ```
 */
export function timeoutNote(error: unknown,): string {
  if (!(error instanceof BoundedWaitTimeoutError))
    return '';
  return `timed out after ${String(error.timeoutMs / MS_PER_SECOND,)} seconds and was ended`;
}

//endregion Bounded spawn and failure wording
