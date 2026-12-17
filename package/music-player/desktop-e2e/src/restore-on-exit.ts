/**
 A change put back when its scope ends, however the scope ends, and optionally put back earlier once.
 
 A check that changes state for the whole session (a held modifier, the window size, the playback mode, an open
 track menu) binds its restoration to an `await using` scope, so a thrown expectation or timeout still runs it
 before the next check starts.
 
 @example
 ```ts
 import { restoredOnExit, } from './restore-on-exit.ts';
 
 await using _restored = restoredOnExit(async () => {
   await session.up('ctrl',);
 },);
 ```
 
 @packageDocumentation
 */

/**
 A restoration bound to a scope: disposing it runs the restoration, and `restore` runs it once sooner.
 */
export type RestoredOnExit = {
  readonly [Symbol.asyncDispose]: () => Promise<void>;
  /**
   Runs the restoration now, or does nothing when it already ran.
   */
  readonly restore: () => Promise<void>;
};

/**
 Binds one restoration to a scope, so leaving the scope with `await using` runs it on every exit, including a thrown
 failure.
 
 @param restore - what puts the changed state back
 
 @returns the scope handle, which also exposes `restore` to put the state back early once
 
 @example
 ```ts
 await using held = restoredOnExit(async () => {
   await session.up('shift',);
 },);
 ```
 */
export function restoredOnExit(restore: () => Promise<void>,): RestoredOnExit {
  /**
   Whether the restoration already ran, shared by both entry points.
   */
  const state = { done: false, };
  /**
   Runs the restoration once; a later call or disposal does nothing.
   */
  async function runOnce(): Promise<void> {
    if (state.done)
      return;
    state.done = true;
    await restore();
  }
  return {
    restore: runOnce,
    [Symbol.asyncDispose]: runOnce,
  };
}
