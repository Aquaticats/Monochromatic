/**
 Programs the Flatpak job's window check keeps running while it looks at them, each in a process group of its own that
 ends when its `await using` scope does, and the wait that looks until something holds.

 @module
 */

import {
  spawn,
  type ChildProcess,
} from 'node:child_process';
import { open, } from 'node:fs/promises';
import { setTimeout, } from 'node:timers/promises';

import { say, } from './github-actions-step-support.ts';

/**
 How often a wait looks again, in milliseconds.
 */
const LOOK_MILLISECONDS = 250;

/**
 How long a program asked to end may take before it is killed, in milliseconds.
 */
const END_MILLISECONDS = 3_000;

/**
 A program running in the background.
 */
export type BackgroundProgram = {
  /**
   Whether it is over, also when it never started.
   */
  readonly hasEnded: () => boolean;
  /**
   Ends it, and what it started, when the scope ends.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Waits until something holds, looking again after a pause, or says that it never did.

 @param holds - What is waited for

 @param ended - Whether the program that would make it hold has ended, which ends the wait; when left out, nothing
   ends the wait early

 @param deadline - How long to wait, in milliseconds

 @returns whether it came to hold

 @example
 ```ts
 const there = await waitFor({ holds, ended, deadline: 1000, },);
 ```
 */
export async function waitFor(
  {
    holds,
    ended,
    deadline,
  }: {
    readonly holds: () => Promise<boolean>;
    readonly ended?: () => boolean;
    readonly deadline: number;
  },
): Promise<boolean> {
  /**
   When the wait gives up.
   */
  const end = performance.now() + deadline;
  while (performance.now() < end) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- one look at a time, a pause between them
    if (await holds())
      return true;
    if (ended?.() === true)
      return false;
    // oxlint-disable-next-line eslint/no-await-in-loop -- the pause between two looks
    await setTimeout(LOOK_MILLISECONDS,);
  }
  return false;
}

/**
 Whether a child process is over.

 @param child - The process

 @returns true once it has ended, or when it never started

 @example
 ```ts
 const over = isOver(child,);
 ```
 */
function isOver(child: ChildProcess,): boolean {
  return (child.pid === undefined)
    || (child.exitCode !== null)
    || (child.signalCode !== null);
}

/**
 Ends a child process and everything in its process group: asked first, killed when it does not go.

 @param child - The process, started as a group leader

 @example
 ```ts
 await endGroup(child,);
 ```
 */
async function endGroup(child: ChildProcess,): Promise<void> {
  if ((child.pid === undefined) || isOver(child,))
    return;
  // A group id is the negated process id of its leader.
  process.kill(
    -child.pid,
    'SIGTERM',
  );
  /**
   Whether the process ended on being asked.
   */
  const over = await waitFor({
    holds: async function gone() {
      return await Promise.resolve(isOver(child,),);
    },
    ended: isOver.bind(
      undefined,
      child,
    ),
    deadline: END_MILLISECONDS,
  },);
  if (!over)
    process.kill(
      -child.pid,
      'SIGKILL',
    );
}

/**
 Starts a program in a process group of its own, with both its streams in one log file.

 @param command - The program and its arguments

 @param env - Variables added to this process's own

 @param log - File that receives the output

 @returns the running program, to be held by `await using`

 @example
 ```ts
 await using weston = await startInBackground({ command: ['weston',], env: {}, log: '/tmp/weston.log', },);
 ```
 */
export async function startInBackground(
  {
    command,
    env,
    log,
  }: {
    readonly command: readonly [
      string,
      ...string[],
    ];
    readonly env: Readonly<Record<string, string>>;
    readonly log: string;
  },
): Promise<BackgroundProgram> {
  /**
   The log file, which the child keeps open after this process closes its own handle.
   */
  await using file = await open(
    log,
    'w',
  );
  /**
   The program and what it is given.
   */
  const [program, ...args] = command;
  /**
   The running process.
   */
  const child = spawn(
    program,
    args,
    {
      detached: true,
      env: {
        ...process.env,
        ...env,
      },
      stdio: [
        'ignore',
        file.fd,
        file.fd,
      ],
    },
  );
  child.on(
    'error',
    function sayStartFailure({ message, }: { readonly message: string; },) {
      say(`::error::${program} could not be started (${message}). Install it on the runner before this step.`,);
    },
  );
  return {
    hasEnded: function hasEnded(): boolean {
      return isOver(child,);
    },
    [Symbol.asyncDispose]: async function dispose(): Promise<void> {
      await endGroup(child,);
    },
  };
}
