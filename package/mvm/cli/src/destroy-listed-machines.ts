/**
 Ends each listed machine in turn, going on after one fails, and reports every
 machine that may still stand together with any listing that could not be read.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import type { Backend, } from './backend/types.ts';
import type { VmInfo, } from './list.ts';

//region The sweep

/**
 Ends listed machines one at a time, continuing past a failure.

 @param backend - backend whose destroy ends each machine

 @param machines - machines to end, in listing order

 @param listingFailure - why a listing was incomplete, when it was, so the call fails after ending what it read

 @throws Error naming every machine that may still stand with its provider's words and any missing listing

 @example
 ```ts
 await destroyListedMachines({ backend, machines });
 ```
 */
export async function destroyListedMachines({
  backend,
  listingFailure,
  machines,
}: {
  readonly backend: Backend;
  readonly listingFailure?: string;
  readonly machines: readonly VmInfo[];
},): Promise<void> {
  /**
   Sentences naming each machine whose destroy failed and the provider's words.
   */
  const failures: string[] = [];
  for (const machine of machines) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one machine at a time, so a failure names its own machine
      await backend.destroy({ word: machine.name, },);
    }
    catch (error: unknown) {
      failures.push(`${machine.name}: ${caughtValueText(error,)}`,);
    }
  }
  /**
   All the reasons the call must still fail, in the order they were met.
   */
  const reasons: string[] = [];
  if (failures.length > 0) {
    reasons.push(`could not end every machine; these may still stand: ${failures.join('; ',)}`,);
  }
  if (listingFailure !== undefined) {
    reasons.push(`the listing was incomplete, so a machine there may still stand: ${listingFailure}`,);
  }
  if (reasons.length > 0)
    throw new Error(reasons.join('. ',),);
}

//endregion The sweep
