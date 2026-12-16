/**
 What a watched command ends with, and the waits for its own end or for the answer that it never started.

 `an-add-watched-while-it-runs.ts` re-exports the ending type and uses the waits beside the watch loop.

 @module
 */

import { setTimeout as wait, } from 'node:timers/promises';
import type { CommandOutput, } from './run-command.ts';
import type { QuietEnding, } from './the-line-a-launcher-writes-when-an-add-shows-no-work.ts';

//region Constants

/**
 Milliseconds the last bytes of a command's pipes are given after the command itself has ended.

 A command whose own children hold its pipes leaves them open when it is ended, so the end of its streams is a wait with no bound of
 its own: the answer is the command's own exit, and what a pipe still held a moment later is read for that moment and then left.
 */
const STREAM_DRAIN_MILLISECONDS = 250;

//endregion Constants

/**
 What a watched command answered, and what ended it when it was ended for showing no sign of work.
 */
export type WatchedCommandEnding = {
  /**
   What it printed and how it ended.
   */
  readonly output: CommandOutput;

  /**
   What the launcher saw, when the silence bound is what ended it.
   */
  readonly quietEnding?: QuietEnding;
};

/**
 Waits for a process to end, then answers that it did.

 @param closed - the promise the process's own close resolves, which waits for every stream it wrote to close as well

 @param exited - the promise the process's own exit resolves

 @returns what ended the wait for its end

 @example
 ```ts
 const ending = await endedWhenClosed({ closed, exited });
 ```
 */
export async function endedWhenClosed({
  closed,
  exited,
}: {
  readonly closed: Promise<unknown[]>;
  readonly exited: Promise<unknown[]>;
},): Promise<'ended'> {
  await Promise.race([
    exited,
    closed,
  ],);
  // The streams of a command whose own children hold them may never close, so the last bytes of a pipe are given this grace and no
  // more: an add that was ended for its silence is answered at once rather than when its Git children finally go.
  await Promise.race([
    closed,
    wait(STREAM_DRAIN_MILLISECONDS,),
  ],);
  return 'ended';
}

/**
 Waits for the operating system to answer that a program could not be started at all.

 @param started - the promise the process's own error resolves

 @returns what ended the wait for its end

 @example
 ```ts
 const ending = await neverStarted({ started });
 ```
 */
export async function neverStarted({ started, }: { readonly started: Promise<unknown[]> },): Promise<'not-started'> {
  await started;
  return 'not-started';
}
