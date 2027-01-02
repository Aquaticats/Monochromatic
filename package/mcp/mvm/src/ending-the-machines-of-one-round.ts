/**
 What `destroy_vm` does with `all: true`: it ends the machines of one round, or every managed machine on purpose, or
 nothing and names the machines that stand.

 @module
 */

import {
  destroyListedMachines,
  IncompleteListingError,
  machinesOfRound,
  type Backend,
  type VmInfo,
} from '@monochromatic-dev/mvm-cli/ts';

import {
  invalidArgumentsResponse,
  textResponse,
  type TextResult,
} from './response.ts';

/**
 The machines a listing could read, and why it is not whole when it is not.
 */
type ReadableMachines = {
  readonly listingFailure?: string;
  readonly machines: readonly VmInfo[];
};

/**
 Reads the machines of one backend and keeps those an incomplete listing could still name.

 @param backend - backend asked

 @returns the readable machines, with the reason when some could not be read

 @example
 ```ts
 const { listingFailure, machines } = await readableMachinesOf(backend);
 ```
 */
async function readableMachinesOf(backend: Backend,): Promise<ReadableMachines> {
  try {
    return { machines: await backend.list(), };
  }
  catch (error: unknown) {
    if (!(error instanceof IncompleteListingError))
      throw error;
    return {
      listingFailure: error.summary,
      machines: error.machines,
    };
  }
}

/**
 Answers `destroy_vm` with `all: true`.

 @param backend - backend whose machines are meant

 @param noEnforceOneRound - whether every managed machine ends on purpose

 @param prefix - prefix of the round whose machines end, or omitted

 @returns what was ended, or why nothing was

 @example
 ```ts
 await endManyMachines({ backend, noEnforceOneRound: false, prefix: 'yd-' });
 ```
 */
export async function endManyMachines({
  backend,
  noEnforceOneRound,
  prefix,
}: {
  readonly backend: Backend;
  readonly noEnforceOneRound: boolean;
  readonly prefix?: string;
},): Promise<TextResult> {
  if (noEnforceOneRound && (prefix !== undefined)) {
    return invalidArgumentsResponse({
      tag: 'destroy_vm',
      text: '`prefix` names one round and `no_enforce_one_round` ends every machine, so the two cannot stand together: send one of them with `all: true`.',
    },);
  }
  if (noEnforceOneRound) {
    await backend.destroyAll();
    return textResponse('All VMs destroyed.',);
  }
  if (prefix !== undefined) {
    /**
     Machines the listing could read.
     */
    const {
      listingFailure,
      machines: readable,
    } = await readableMachinesOf(backend,);
    /**
     Machines of this round among them.
     */
    const { shown, } = machinesOfRound({
      machines: readable,
      prefix,
    },);
    if ((shown.length === 0) && (listingFailure === undefined))
      return textResponse('No VM begins this round\'s prefix.',);
    await destroyListedMachines({
      backend,
      machines: shown,
      ...(listingFailure === undefined ? {} : { listingFailure, }),
    },);
    return textResponse('The round\'s VMs destroyed.',);
  }
  /**
   Machines that stand, named before the refusal.
   */
  const standing = await backend.list();
  if (standing.length === 0)
    return textResponse('No VMs found.',);
  /**
   One line for each of them.
   */
  const rows = standing.map(function rowOf(vm,): string {
    return `${vm.name}  ${vm.state}`;
  },)
    .join('\n',);
  return invalidArgumentsResponse({
    tag: 'destroy_vm',
    text: `Destroy all ends no machine without a prefix. The machines that stand:\n${rows}\nName a round's prefix with \`prefix\`, or end every managed VM with \`no_enforce_one_round: true\`.`,
  },);
}
