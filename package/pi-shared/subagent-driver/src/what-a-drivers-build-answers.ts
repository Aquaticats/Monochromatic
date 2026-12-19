/**
 What one start of a batch asks the driver's build for, what that start answers, and the claim it gives back, kept apart from the
 reading and building that fill them in (`./bringing-the-drivers-built-files-up-to-date.ts`).

 @module
 */

import type { RunCommand, } from './run-command.ts';

/**
 The checkout whose driver a batch runs, and how a command is run there.
 */
export type DriverBuildRequest = {
  /**
   The checkout this package lies in, whose commit the built files are brought to.
   */
  readonly checkoutFolder: string;

  /**
   How a command is run, which is how git, Pants and the bundler are asked.
   */
  readonly run: RunCommand;
};

/**
 What this start answered: the lines a reader needs, the line that stops the start, and what it holds until the batch's launcher has
 returned.
 */
export type DriversBuiltFiles = {
  /**
   The lines to print, in the order a reader needs them: what the record said, the rebuild this start made, and the state it would not
   build in.
   */
  readonly lines: readonly string[];

  /**
   The line that stops the start, present when the driver was built and the build failed, or when this work stopped on a state it did
   not expect: the batch is not started on files built before the change, and its held file waits for the pass after this one.
   */
  readonly stop?: string;

  /**
   Whether every built file this start leaves is the one the checkout's commit would produce, as far as this start could tell.
   */
  readonly current: boolean;

  /**
   The commit the checkout stood at, when git named one.
   */
  readonly head?: string;

  /**
   Gives the claim back, which is what lets the next start build: this start holds it until the launcher it built for has returned.
   */
  [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Gives back no claim, which is what a start that holds none answers with.

 @example
 ```ts
 const built = { lines: [], current: true, [Symbol.asyncDispose]: noClaimToGiveBack };
 ```
 */
export async function noClaimToGiveBack(): Promise<void> {
  // A start that took no claim has nothing to release, and the answer still disposes so a caller writes one shape for both.
}
