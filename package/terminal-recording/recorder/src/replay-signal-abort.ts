/**
 Aborting running replays when the `replay` command receives SIGINT or SIGTERM.

 The first signal aborts the shared abort signal so every running recording
 stops, removes its container and removes its staging folder, and later
 signals do not replace the first one. Disposing the handle removes both
 process listeners.
 */

import {
  constants as osConstants,
} from 'node:os';

/**
 Signals that interrupt a `replay` run.
 */
export type ReplaySignalName = 'SIGINT' | 'SIGTERM';

/**
 Exit status base of a process ended by a signal, following the shell.
 */
const SHELL_SIGNAL_EXIT_BASE = 128;

/**
 Exit status a shell reports for a process ended by the given signal.

 @param signalName - signal that ended the process

 @returns 128 plus the signal's number on this platform

 @example
 ```ts
 const status = interruptedExitStatus('SIGINT');
 ```
 */
export function interruptedExitStatus(signalName: ReplaySignalName,): number {
  return SHELL_SIGNAL_EXIT_BASE + (osConstants.signals[signalName] ?? 0);
}

/**
 Which signal interrupted a replay run, when one did.
 */
export type ReplayInterruption = {
  readonly signalName?: ReplaySignalName;
};

/**
 Abort signal that fires on the first interrupt signal and its cleanup handle.
 */
export type ReplaySignalAbort = {
  /**
   Signal passed to the replay run; aborted when an interrupt arrives.
   */
  readonly signal: AbortSignal;
  /**
   Signal that interrupted the run, when one did.
   */
  readonly interruption: () => ReplayInterruption;
  /**
   Removes both process signal listeners when the `using` binding ends.
   */
  readonly [Symbol.dispose]: () => void;
};

/**
 Starts watching SIGINT and SIGTERM so running replays stop and clean up.

 @returns abort signal, first interrupted signal reader and cleanup handle

 @example
 ```ts
 using abort = replaySignalAbort();
 const report = await replayRecordings({ ..., signal: abort.signal });
 ```
 */
export function replaySignalAbort(): ReplaySignalAbort {
  /**
   Shared abort controller for the replay run.
   */
  const controller = new AbortController();
  /**
   Mutable first-signal state kept out of function-root `let` bindings.
   */
  const state: { signalName?: ReplaySignalName } = {};
  /**
   Records the first signal and aborts every running replay.

   @param signalName - received interrupt signal
   */
  function stopOnSignal(signalName: ReplaySignalName,): void {
    state.signalName ??= signalName;
    controller.abort();
  }
  /**
   SIGINT listener.
   */
  function onSigint(): void {
    stopOnSignal('SIGINT',);
  }
  /**
   SIGTERM listener.
   */
  function onSigterm(): void {
    stopOnSignal('SIGTERM',);
  }
  process.on(
    'SIGINT',
    onSigint,
  );
  process.on(
    'SIGTERM',
    onSigterm,
  );
  return {
    signal: controller.signal,
    interruption: function currentInterruption(): ReplayInterruption {
      return state.signalName === undefined
        ? {}
        : { signalName: state.signalName, };
    },
    [Symbol.dispose]: function dispose(): void {
      process.off(
        'SIGINT',
        onSigint,
      );
      process.off(
        'SIGTERM',
        onSigterm,
      );
    },
  };
}
