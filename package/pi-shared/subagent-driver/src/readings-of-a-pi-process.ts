/**
 How a Pi process is read when it leaves and how its handles are let go: the exit status or signal the operating system gave it,
 the exit this channel marked, and whether Pi is known to have gone.

 @module
 */

import type { ChildProcess, } from 'node:child_process';
import { didPiLeave, } from './did-pi-leave.ts';
import type { PiExit, } from './driver-types.ts';

/**
 Reads how Pi ended from the process.

 @returns the exit status or signal

 @example
 ```ts
 const exit = exitOfChild({ child, },);
 ```
 */
export function exitOfChild({ child, }: { readonly child: ChildProcess },): PiExit {
  return {
    ...(child.exitCode === null ? {} : { code: child.exitCode, }),
    ...(child.signalCode === null ? {} : { signal: child.signalCode, }),
  };
}

/**
 How Pi left, as soon as the driver can know it: the exit this channel marked, or the status the operating system gave the
 process before its output ended.

 A tool Pi started can hold Pi's output open after Pi has gone, and then the close of that output, which is what this channel
 calls Pi's leaving, arrives as long as the tool lives. What a run records must not wait for that: an exit the operating system
 reported is a Pi that left.

 @returns how Pi ended, with every field absent while it runs

 @example
 ```ts
 const known = exitKnown({ child, state, },);
 ```
 */
export function exitKnown({
  child,
  state,
}: {
  readonly child: ChildProcess;
  readonly state: { readonly exit?: PiExit };
},): PiExit {
  return state.exit ?? exitOfChild({ child, },);
}

/**
 Whether this channel can say Pi has gone, which every stage of an ending waits for.

 @returns whether Pi's leaving is known, by the exit this channel marked or by the status the operating system gave the process

 @example
 ```ts
 const gone = piHasGone({ child, state, },);
 ```
 */
export function piHasGone({
  child,
  state,
}: {
  readonly child: ChildProcess;
  readonly state: { readonly exit?: PiExit };
},): boolean {
  return (state.exit !== undefined) || didPiLeave(exitOfChild({ child, },),);
}

/**
 Lets go of Pi's pipes and handle, so a process that will not end cannot keep the driver alive.

 @example
 ```ts
 releaseHandles({ child, },);
 ```
 */
export function releaseHandles({ child, }: { readonly child: ChildProcess },): void {
  // A child spawned with pipes holds all three, and a null one is let be rather than named a failure of the ending.
  child.stdin
    ?.destroy();
  child.stdout
    ?.destroy();
  child.stderr
    ?.destroy();
  child.unref();
}
