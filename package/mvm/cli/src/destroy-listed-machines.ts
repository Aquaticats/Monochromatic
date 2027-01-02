/**
 Ends each listed machine in turn, going on after one fails, and reports every
 machine that may still stand together with any listing that could not be read.

 @module
 */

import type { Backend, } from './backend/types.ts';
import {
  endEveryMachine,
  standingMachinesSentence,
} from './backend/destroy-every-machine.ts';
import type { VmInfo, } from './list.ts';

//region The sweep

/**
 Names one listed machine for a sweep failure.

 @param machine - machine the listing returned

 @returns its unprefixed name

 @example
 ```ts
 machineName({ name: 'dev-01', state: 'running' }); // 'dev-01'
 ```
 */
function machineName(machine: VmInfo,): string {
  return machine.name;
}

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
  const failures = await endEveryMachine({
    end: async function endOne(machine) {
      await backend.destroy({ word: machine.name, },);
    },
    machines,
    nameOf: machineName,
  },);
  /**
   All the reasons the call must still fail, in the order they were met.
   */
  const reasons: string[] = [];
  if (failures.length > 0)
    reasons.push(standingMachinesSentence(failures,),);
  if (listingFailure !== undefined) {
    reasons.push(`the listing was incomplete, so a machine there may still stand: ${listingFailure}`,);
  }
  if (reasons.length > 0)
    throw new Error(reasons.join('. ',),);
}

//endregion The sweep
