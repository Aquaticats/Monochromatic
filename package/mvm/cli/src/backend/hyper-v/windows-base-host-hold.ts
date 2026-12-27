/**
 Holding one Hyper-V host while a maker checks or renews its Windows bases, and
 telling in one line when the caller has to wait.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  acquireHostHold,
  releaseHostHold,
} from '../hosts/host-hold.ts';

//region Constants

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Longest wait of one immediate look at the host's hold before the caller tells
 that it waits.
 */
const HOLD_LOOK_WAIT_MS = 1;

//endregion Constants

//region Holding

/**
 Tries to take the host's hold with one immediate look, answering whether it
 was free.

 @param alias - SSH alias of the host

 @returns whether the hold was taken at once
 */
async function holdAtOnce({ alias, }: { readonly alias: string; },): Promise<boolean> {
  try {
    await acquireHostHold({
      alias,
      os: 'windows',
      waitMs: HOLD_LOOK_WAIT_MS,
    },);
    return true;
  }
  catch (error: unknown) {
    tagged({
      tag: holdAtOnce.name,
      l,
    },)
      .debug(`the host hold was not free at once: ${caughtValueText(error,)}`,);
    return false;
  }
}

/**
 Holds the host for one maker's whole work, releasing it when the work ends,
 and tells in one line when the caller has to wait.

 @param alias - SSH alias of the host

 @param onLine - one-line progress sink

 @param work - work that runs under the hold

 @returns what the work answered

 @example
 ```ts
 await whileHoldingHost({ alias: 'x13-win', onLine, work: async () => true });
 ```
 */
export async function whileHoldingHost<T>({
  alias,
  onLine,
  work,
}: {
  readonly alias: string;
  readonly onLine: (line: string,) => void;
  readonly work: () => Promise<T>;
},): Promise<T> {
  if (!await holdAtOnce({ alias, },)) {
    onLine(`waiting for the Hyper-V base on host ${alias}: another maker holds the host`,);
    await acquireHostHold({
      alias,
      os: 'windows',
    },);
  }
  /**
   Releases the hold when this scope ends.
   */
  await using released = {
    async [Symbol.asyncDispose](): Promise<void> {
      await releaseHostHold({
        alias,
        os: 'windows',
      },);
    },
  };
  return await work();
}

//endregion Holding
