/**
 Cloning a Beam machine with Beam's own fork.

 Beam's fork keeps the source machine's virtual CPUs and memory, and its own
 command asks for the local SSH identity under `~/.beam/ssh`. On a workstation
 whose AppArmor profile refuses `ssh-keygen` there, that refusal is what the
 fork's error carries and mvm repeats it masked.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  type NetworkMode,
  refuseNetworkNoneOnRentedMachine,
} from '../../network-mode.ts';
import { validateBeamName, } from './config.ts';
import { beamFailureText, } from './failure.ts';
import { readyLine, } from '../../ready-line.ts';
import { discardBeamMachine, } from './machine-presence.ts';
import { runBeam, } from './runner.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Longest one `beam vm fork` may take before mvm stops it and removes what it may
 have made.
 */
const CLONE_TIMEOUT_MS = 300_000;

//endregion Constants

//region Clone

/**
 Clones a Beam machine with Beam's own fork, keeping the source's size.

 @param destination - destination VM name without the mvm- prefix

 @param network - whether the guest gets a network device; a Beam machine has
 the provider's network interface, so `none` is refused here

 @param serverType - size a caller named for the clone, which a clone cannot be
 made at

 @param source - source VM name without the mvm- prefix

 @throws Error on an invalid name, a named size, a guest with no network device,
 a missing source, or a fork that failed

 @example
 ```ts
 await beamClone({ destination: 'dev-02', source: 'dev-01' });
 ```
 */
export async function beamClone({
  destination,
  network,
  serverType,
  source,
}: {
  readonly destination: string;
  readonly network?: NetworkMode;
  readonly serverType?: string;
  readonly source: string;
},): Promise<void> {
  refuseNetworkNoneOnRentedMachine({
    backend: 'beam',
    ...(network === undefined ? {} : { network, }),
  },);
  if (serverType !== undefined) {
    throw new Error(
      `a clone boots its source machine's own disk and keeps the size that disk was made for, so a size named for the clone cannot be honoured: "${serverType}" was named; a Beam clone keeps its source's virtual CPUs and memory, so drop the size and clone as the source is`,
    );
  }
  validateBeamName(destination,);
  validateBeamName(source,);
  /**
   Logger scoped to this clone so its steps are namespaced.
   */
  const rl = tagged({
    tag: beamClone.name,
    l,
  },);
  /**
   Full names Beam knows the source and destination by.
   */
  const fullSource = `${VM_PREFIX}${source}`;
  /**
   Full destination name.
   */
  const fullDestination = `${VM_PREFIX}${destination}`;
  rl.info(`forking ${fullSource} into ${fullDestination}`,);
  /**
   What Beam's fork command answered.
   */
  const answer = await runBeam({
    args: [
      'vm',
      'fork',
      fullSource,
      fullDestination,
    ],
    deadlineMs: CLONE_TIMEOUT_MS,
  },);
  if (answer.timedOut || (answer.status !== 0)) {
    /**
     What removing the destination that may have been made came to.
     */
    const removal = await discardBeamMachine({
      fullName: fullDestination,
      rl,
    },);
    throw new Error(
      `forking ${source} into ${destination} failed: ${beamFailureText(answer,)}.${
        removal.failure === ''
          ? (removal.removed ? ` ${fullDestination} was removed, so nothing is left billed.` : '')
          : ` Removing ${fullDestination} also failed: ${removal.failure}. The machine may still stand and bill; end it with: mvm --backend beam destroy ${destination}`
      }`,
    );
  }
  rl.info(readyLine({
    backend: 'beam',
    clonedFrom: source,
    name: destination,
  },),);
}

//endregion Clone
