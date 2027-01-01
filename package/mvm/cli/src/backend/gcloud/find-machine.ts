/**
 Finding the one Google Cloud machine a name reaches among the selected zones.

 Compute Engine names are unique per zone and not across zones, so a follow-up
 command reads the listing for the machine's name and refuses a name no machine
 holds and a name two zones hold, naming both zones.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import { gcloudMachinesHolding, } from './machine-presence.ts';
import type { GcloudProject, } from './runner.ts';
import type { GcloudMachine, } from './types.ts';

//region Finding one machine

/**
 A listing that answered and named no machine under the name asked for.
 */
export class GcloudMachineNotFoundError extends Error {
  /**
   Name a log prints beside the words.
   */
  override readonly name = 'GcloudMachineNotFoundError';

  /**
   Project the listing asked.
   */
  readonly project: GcloudProject;

  /**
   Zones the listing searched.
   */
  readonly zones: readonly string[];

  /**
   @param message - words a person reads

   @param project - project the listing asked

   @param zones - zones the listing searched
   */
  constructor(
    message: string,
    {
      project,
      zones,
    }: {
      readonly project: GcloudProject;
      readonly zones: readonly string[];
    },
  ) {
    super(message,);
    this.project = project;
    this.zones = zones;
  }
}

/**
 Whether a machine the listing named stands as stopped or terminated, so it can
 run nothing any more and is gone for a connection that reconnects.

 @param machine - machine read from the listing

 @returns whether its status names it stopped or terminated

 @example
 ```ts
 machineStatusSaysGone({ ...machine, status: 'terminated' }); // true
 ```
 */
export function machineStatusSaysGone(machine: { readonly status: string; },): boolean {
  return (machine.status === 'stopped') || (machine.status === 'terminated');
}

/**
 Whether a machine the listing named is already being stopped or deleted, so its
 end is under way and another delete would remove the disk it boots from.

 @param machine - machine read from the listing

 @returns whether its status names a machine on its way out

 @example
 ```ts
 machineIsBeingDeleted({ ...machine, status: 'stopping' }); // true
 ```
 */
export function machineIsBeingDeleted(machine: { readonly status: string; },): boolean {
  return (machine.status === 'stopping') || (machine.status === 'pending_stop');
}

/**
 Every Google Cloud machine the listing holds under one full name.

 @param machines - machines read from the listing

 @param fullName - full machine name with mvm's prefix

 @returns matching machines, in listing order

 @example
 ```ts
 const found = gcloudMachinesNamed({ machines, fullName: 'mvm-dev' });
 ```
 */
export function gcloudMachinesNamed({
  fullName,
  machines,
}: {
  readonly fullName: string;
  readonly machines: readonly GcloudMachine[];
},): readonly GcloudMachine[] {
  return machines.filter(function sameName(machine,) {
    return machine.fullName === fullName;
  },);
}

/**
 Resolves a machine name to the one Google Cloud machine that holds it among the
 selected zones.

 @param name - VM name without the mvm- prefix

 @param project - the project the commands run in

 @param zones - ordered zones searched

 @returns the one machine the listing holds under that name

 @throws Error when no machine or more than one machine holds the name

 @example
 ```ts
 const machine = await findGcloudMachine({ name: 'dev-01', project, zones });
 ```
 */
export async function findGcloudMachine({
  name,
  project,
  zones,
}: {
  readonly name: string;
  readonly project: GcloudProject;
  readonly zones: readonly string[];
},): Promise<GcloudMachine> {
  /**
   Full machine name Compute Engine knows it by.
   */
  const fullName = `${VM_PREFIX}${name}`;
  /**
   Every machine the selected zones hold under that name.
   */
  const { found, } = await gcloudMachinesHolding({
    fullName,
    project,
    zones,
  },);
  if (found.length === 0) {
    throw new GcloudMachineNotFoundError(
      `no Google Cloud machine is named ${fullName} in the selected zones (${zones.join(', ',)}): list the machines with \`mvm --backend gcloud list\``,
      {
        project,
        zones,
      },
    );
  }
  if (found.length > 1) {
    throw new Error(
      `more than one Google Cloud machine is named ${fullName}, in zones ${found.map(function zoneOf(machine,) {
        return machine.zone;
      },)
        .join(', ',)}: mvm reaches one machine by a name, and \`mvm --backend gcloud destroy ${name}\` ends every one of them`,
    );
  }
  /**
   The single machine the listing holds under this name.
   */
  const [only,] = found;
  if (only === undefined) {
    throw new Error(`the listing for ${fullName} answered no machine which this build does not expect`,);
  }
  return only;
}

//endregion Finding one machine
