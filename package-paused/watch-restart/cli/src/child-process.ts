/**
 Process-handle helpers for the child manager: the default spawn factory and
 the exit-waiting helpers.

 Kept apart from the child manager so that module stays within the line cap;
 none of these helpers reads the manager's state.
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { spawn as nodeSpawn, } from 'node:child_process';

import type {
  ExitResult,
  SpawnedChildHandle,
  SpawnFn,
} from './child-types.ts';

/**
 Builds the default {@link SpawnFn}: wraps `node:child_process.spawn` with
 `stdio: 'inherit'` and `detached: <processGroup>`.
 
 Stdio inheritance lets the Node child's logs flow through to the user's
 terminal unchanged; the watcher process does not buffer or recolor, which
 was a known failure mode under watchexec's nested-tree stdio handling.
 
 `detached` is captured at Child construction time rather than passed
 through {@link SpawnFn}'s args so the public type stays narrow (tests
 inject a recording fake that does not know or care about detachment).
 
 @param detached - forwarded to `node:child_process.spawn`'s options; when `true` the child becomes a process-group leader on POSIX
 
 @returns spawn factory
 
 @example
 ```ts
 const spawn = makeDefaultSpawn({ detached: true, },);
 const handle = spawn({ command: 'node', args: ['src/server.ts',], },);
 ```
 */
export function makeDefaultSpawn(
  {
    detached,
  }: {
    readonly detached: boolean;
  },
): SpawnFn {
  return function defaultSpawn(
    args: {
      readonly command: string;
      readonly args: readonly string[];
    },
  ): SpawnedChildHandle {
    // `ChildProcess` structurally satisfies the narrower `SpawnedChildHandle`:
    // `pid?` is optional on both, `exitCode`/`killed` line up, and the
    // overload-rich `once`/`off` plus `this`-returning `kill` are assignable to
    // the single-`exit`-event subset, so the spawn result returns directly with
    // no assertion at this integration boundary.
    return nodeSpawn(
      args.command,
      [...args.args,],
      {
        stdio: 'inherit',
        detached,
      },
    );
  };
}

/**
 Wraps a child handle's `'exit'` event in a promise that resolves with the
 `[code, signal]` pair the OS reported. Listener is `once` so it auto-removes
 after firing; the handle's EventEmitter is then eligible for GC even if the
 caller drops the returned promise.
 
 @param handle - spawned child handle
 
 @returns promise resolving with exit code and signal
 
 @example
 ```ts
 const exited = waitForExit(handle,);
 handle.kill('SIGTERM',);
 const { code, signal, } = await exited;
 ```
 */
export function waitForExit(handle: SpawnedChildHandle,): Promise<ExitResult> {
  // oxlint-disable-next-line promise/avoid-new -- EventEmitter -> Promise bridge needs the constructor form
  return new Promise(function captureExit(resolve,) {
    handle.once(
      'exit',
      function onExitForPromise(
        code,
        signal,
      ) {
        resolve({
          code,
          signal,
        },);
      },
    );
  },);
}

/**
 Awaits a promise and tags its resolution with `'exited'` so the child manager
 can distinguish "child exited" from "stopTimeout elapsed" in a `Promise.race`.
 
 @param promise - exit-watcher promise
 
 @returns string tag `'exited'`
 
 @example
 ```ts
 const tag = await tagExited(exited,);
 ```
 */
export async function tagExited(
  promise: Promise<ExitResult>,
): Promise<'exited'> {
  await promise;
  return 'exited';
}

/**
 Sleeps for the given duration then resolves to `'timeout'`. Paired with
 {@link tagExited} inside a `Promise.race` to detect SIGTERM-grace expiry.
 
 @param ms - milliseconds to wait
 
 @returns string tag `'timeout'`
 
 @example
 ```ts
 const tag = await tagTimeout(100,);
 ```
 */
export async function tagTimeout(ms: number,): Promise<'timeout'> {
  await wait(ms,);
  return 'timeout';
}
