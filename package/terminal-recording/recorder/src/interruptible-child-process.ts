/**
 Stopping a child process this run started when the replay abort signal fires.

 Both a build command and a Podman child are stopped by SIGTERM first, then
 SIGKILL after a grace period, so an interrupted replay ends promptly and
 leaves no running child behind.
 */

import type {
  ChildProcess,
} from 'node:child_process';

/**
 Why a child process was watched for interruption.
 */
export type InterruptionWatch = {
  /**
   Whether the child was stopped because the abort signal fired.
   */
  readonly interrupted: () => boolean;
  /**
   Removes the abort listener and clears the grace timer.
   */
  readonly dispose: () => void;
};

/**
 Watches one child process for the abort signal of its replay.

 @param child - spawned child process this run started

 @param signal - replay abort signal, absent when the caller supplied none

 @param graceMs - time the child gets after SIGTERM before SIGKILL follows

 @returns interruption state and its cleanup handle

 @example
 ```ts
 const watch = watchChildForInterruption({ child, signal, graceMs: 5000 });
 ```
 */
export function watchChildForInterruption({
  child,
  signal,
  graceMs,
}: {
  readonly child: ChildProcess;
  readonly signal?: AbortSignal;
  readonly graceMs: number;
},): InterruptionWatch {
  /**
   Mutable interruption state kept out of function-root `let` bindings.
   */
  const state: {
    stopped: boolean;
    forceKillTimer?: ReturnType<typeof setTimeout>;
  } = { stopped: false, };
  /**
   Stops the child when the abort signal fires.
   */
  function stopOnAbort(): void {
    if (state.stopped)
      return;
    state.stopped = true;
    child.kill('SIGTERM',);
    state.forceKillTimer = setTimeout(
      function forceKill(): void {
        child.kill('SIGKILL',);
      },
      graceMs,
    );
  }
  signal?.addEventListener(
    'abort',
    stopOnAbort,
    { once: true, },
  );
  return {
    interrupted: function wasInterrupted(): boolean {
      return state.stopped;
    },
    dispose: function dispose(): void {
      signal?.removeEventListener(
        'abort',
        stopOnAbort,
      );
      if (state.forceKillTimer !== undefined)
        clearTimeout(state.forceKillTimer,);
    },
  };
}
