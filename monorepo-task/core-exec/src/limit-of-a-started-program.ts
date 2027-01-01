/**
 Holds a started program to a time limit: ends it with everything it started when the limit passes, and gives up on output
 that something else still holds once the program is gone.

 Pants starts each task in a process group of its own, and a type-aware linter starts programs of its own, so the end of the
 program alone leaves them running, holding the output its caller waits for. Two processes outlive the limit: one whose
 parent has ended, and a container, which Podman runs outside its own tree. They cannot hold the caller.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import type { ChildProcess, } from 'node:child_process';

import {
  endEverythingOf,
  HELD_OUTPUT_MILLISECONDS,
} from './end-a-process-and-everything-below-it.ts';

/**
 A program's limit, cleared when the scope that holds it ends.
 */
export type ProgramLimit = Disposable & {
  /**
   Whether the limit passed while the program ran.
   */
  readonly passed: () => boolean;
};

/**
 A timer that is cleared when the scope that holds it ends.

 @param milliseconds - when it goes off

 @param onEnd - what it does then

 @returns the timer, disposable

 @example
 ```ts
 using _timer = disposableTimer({ milliseconds: 1000, onEnd: () => {} });
 ```
 */
function disposableTimer({
  milliseconds,
  onEnd,
}: {
  readonly milliseconds: number;
  readonly onEnd: () => void;
},): Disposable {
  /**
   The running timer.
   */
  const timer = setTimeout(
    onEnd,
    milliseconds,
  );
  return {
    [Symbol.dispose](): void {
      clearTimeout(timer,);
    },
  };
}

/**
 Holds one program to its limit.

 @param child - the program, started with `detached` so that it leads a group of its own

 @param limitMilliseconds - how long it may run

 @param heldOutputMilliseconds - how long its output may stay open once it is gone

 @param onHeldOutput - told when that time is over, before the output is closed

 @returns the limit, which the caller keeps with `using` until the program's output has closed

 @example
 ```ts
 using limit = limitOfProgram({ child, limitMilliseconds: 1000, onHeldOutput: () => {} });
 await once(child, 'close');
 if (limit.passed()) throw new Error('it ran too long');
 ```
 */
export function limitOfProgram({
  child,
  limitMilliseconds,
  heldOutputMilliseconds = HELD_OUTPUT_MILLISECONDS,
  onHeldOutput,
}: {
  readonly child: ChildProcess;
  readonly limitMilliseconds: number;
  readonly heldOutputMilliseconds?: number;
  readonly onHeldOutput: () => void;
},): ProgramLimit {
  /**
   Whether the limit passed.
   */
  const state = { passed: false, };
  /**
   The timers that run, cleared together.
   */
  const timers = new DisposableStack();
  timers.use(disposableTimer({
    milliseconds: limitMilliseconds,
    onEnd: function stopEverything(): void {
      if ((child.pid === undefined) || (child.exitCode !== null)) return;
      state.passed = true;
      void endEverythingOf(child.pid,);
    },
  },),);
  /**
   Closes output that something else still holds.
   */
  function stopReading(): void {
    onHeldOutput();
    child.stdout
      ?.destroy();
    child.stderr
      ?.destroy();
  }
  child.once(
    'exit',
    function boundHeldOutput(): void {
      timers.use(disposableTimer({
        milliseconds: heldOutputMilliseconds,
        onEnd: stopReading,
      },),);
    },
  );
  return {
    passed: function passed(): boolean {
      return state.passed;
    },
    [Symbol.dispose](): void {
      timers.dispose();
    },
  };
}
