/**
 Reading Google Cloud's listings.

 Every listing read here goes through the same runner and masked records as the
 rest of the backend, so no project id, address or provider link reaches a
 message.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { IncompleteListingError, } from '../../incomplete-listing.ts';
import type { VmInfo, } from '../../list.ts';
import {
  gcloudListTimeoutMs,
} from './config.ts';
import {
  askGcloudUntilItAnswers,
} from './a-gcloud-call-that-got-no-answer.ts';
import { readMachinesFromListAnswer, } from './instance-list-records.ts';
import { disksFromListAnswer, } from './records.ts';
import { sayGcloudZoneFailure, } from './zone-failures.ts';
import {
  GCLOUD_KEEP_WARNINGS,
  gcloudZonesArgument,
} from './listing-arguments.ts';
import {
  runGcloud,
  type GcloudProject,
} from './runner.ts';
import type {
  GcloudDisk,
  GcloudMachine,
} from './types.ts';

/**
 The logger surface the wait reports through.
 */
export type GcloudLog = {
  readonly debug: (message: string,) => void;
  readonly info: (message: string,) => void;
};



/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

export { listGcloudMachineTypes, } from './list-machine-types.ts';

//region Reading the listings

/**
 Safe words naming an incomplete machine listing without any machine name,
 identifier, provider text or credential.
 */
export const INCOMPLETE_GCLOUD_MACHINE_LISTING_UNAVAILABLE = 'every instance record in the selected zones';

/**
 One readable Google Cloud machine as a display row.

 @param machine - machine read from Google Cloud's listing

 @returns the display row without mvm's name prefix
 */
function displayRowOfMachine(machine: GcloudMachine,): VmInfo {
  return {
    name: machine.fullName
      .startsWith(VM_PREFIX,)
      ? machine.fullName
        .slice(VM_PREFIX.length,)
      : machine.fullName,
    region: machine.region,
    state: machine.status,
    ...((machine.terminatesAt === undefined) ? {} : { terminatesAt: machine.terminatesAt, }),
  };
}

/**
 Every readable mvm-owned Google Cloud machine and every row failure from one
 `gcloud compute instances list` call across the selected zones.

 @param project - the project the command runs in

 @param zones - zones to search

 @param deadlineMs - milliseconds the listing command may take

 @returns the readable machines and the failures of owned or unidentifiable rows

 @throws Error when the command fails, does not answer in time, or prints
 something other than the JSON list mvm reads

 @example
 ```ts
 const read = await readGcloudMachines({ project, zones });
 ```
 */
export async function readGcloudMachines({
  project,
  zones,
  deadlineMs = gcloudListTimeoutMs(),
}: {
  readonly project: GcloudProject;
  readonly zones: readonly string[];
  readonly deadlineMs?: number;
},): Promise<Awaited<ReturnType<typeof readMachinesFromListAnswer>>> {
  return await askGcloudUntilItAnswers({
    ask: async function askOnce(): Promise<Awaited<ReturnType<typeof readMachinesFromListAnswer>>> {
      /**
       What the instances listing answered.
       */
      const answer = await runGcloud({
        args: [
          'compute',
          'instances',
          'list',
          ...project.projectArgs,
          gcloudZonesArgument(zones,),
          GCLOUD_KEEP_WARNINGS,
        ],
        deadlineMs,
      },);
      return readMachinesFromListAnswer({
        answer,
        project: project.id,
      },);
    },
    what: 'the instances list',
  },);
}

/**
 Every mvm-owned Google Cloud machine, read from one `gcloud compute instances
 list` call across the selected zones.

 @param project - the project the command runs in

 @param zones - zones to search

 @param deadlineMs - milliseconds the listing command may take

 @returns every machine whose name begins mvm's prefix

 @throws Error when the command fails, does not answer in time, prints
 something other than the JSON list mvm reads, or no owned machine could be read

 @throws IncompleteListingError when readable machines stand beside an owned or
 unidentifiable record that could not be read

 @example
 ```ts
 const machines = await listGcloudMachines({ project, zones });
 ```
 */
export async function listGcloudMachines({
  project,
  zones,
  deadlineMs = gcloudListTimeoutMs(),
}: {
  readonly project: GcloudProject;
  readonly zones: readonly string[];
  readonly deadlineMs?: number;
},): Promise<readonly GcloudMachine[]> {
  return requireWholeGcloudListing(await readGcloudMachines({
    deadlineMs,
    project,
    zones,
  },),);
}

/**
 The machines of a listing read, only when nothing about it went unread.

 @param machines - readable machines of one listing

 @param problems - what went unread in that listing

 @returns every machine

 @throws Error when a failure stands and no owned machine could be read

 @throws IncompleteListingError when readable machines stand beside a failure

 @example
 ```ts
 const machines = requireWholeGcloudListing(await readGcloudMachines({ project, zones }));
 ```
 */
export function requireWholeGcloudListing({
  machines,
  problems,
}: Awaited<ReturnType<typeof readGcloudMachines>>,): readonly GcloudMachine[] {
  /**
   First failure, when the listing had any.
   */
  const [firstProblem,] = problems;
  if (firstProblem === undefined)
    return machines;
  if (machines.length === 0)
    throw firstProblem;
  for (const problem of problems) {
    sayGcloudZoneFailure({
      failure: problem,
      rl: l,
    },);
  }
  throw new IncompleteListingError({
    machines: machines.map(displayRowOfMachine,),
    unavailable: INCOMPLETE_GCLOUD_MACHINE_LISTING_UNAVAILABLE,
  },);
}

/**
 The machines holding one name, read for a command that acts on a machine it
 finds: a zone that did not answer does not keep it from a machine another zone
 showed, and is said. A name no answering zone holds, or a record that could not
 be read, stops the command as any incomplete listing does.

 @param fullName - full machine name looked for

 @param project - project the command runs in

 @param zones - zones to search

 @returns the machines holding the name, whether a zone went unread, and the
 zones to wait in for them to leave: every searched zone, or only theirs when one
 went unread, which would otherwise keep a wait from ever reading a whole listing

 @throws Error or IncompleteListingError from {@link requireWholeGcloudListing}

 @example
 ```ts
 const { found } = await gcloudMachinesHolding({ fullName: 'mvm-dev', project, zones });
 ```
 */
export async function gcloudMachinesHolding({
  fullName,
  project,
  zones,
}: {
  readonly fullName: string;
  readonly project: GcloudProject;
  readonly zones: readonly string[];
},): Promise<{
  readonly found: readonly GcloudMachine[];
  readonly settleZones: readonly string[];
}> {
  /**
   Readable machines and failures of the listing.
   */
  const read = await readGcloudMachines({
    project,
    zones,
  },);
  /**
   Readable machines of that name.
   */
  const found = read.machines
    .filter(function sameName(machine,) {
      return machine.fullName === fullName;
    },);
  if ((found.length === 0) || (!read.onlyZonesUnread))
    requireWholeGcloudListing(read,);
  for (const problem of read.problems) {
    sayGcloudZoneFailure({
      failure: problem,
      rl: l,
    },);
  }
  return {
    found,
    settleZones: (read.onlyZonesUnread && (found.length > 0))
      ? found.map(function zoneOf(machine,) {
        return machine.zone;
      },)
      : zones,
  };
}

/**
 Every disk in the selected zones, read from one `gcloud compute disks list`
 call.

 @param project - the project the command runs in

 @param zones - zones to search

 @param deadlineMs - milliseconds the listing command may take

 @returns every disk, in the order gcloud listed them

 @throws Error when the command fails, does not answer in time, or prints
 something other than the JSON list mvm reads

 @example
 ```ts
 const disks = await listGcloudDisks({ project, zones });
 ```
 */
export async function listGcloudDisks({
  project,
  zones,
  deadlineMs = gcloudListTimeoutMs(),
}: {
  readonly project: GcloudProject;
  readonly zones: readonly string[];
  readonly deadlineMs?: number;
},): Promise<readonly GcloudDisk[]> {
  return await askGcloudUntilItAnswers({
    ask: async function askOnce(): Promise<readonly GcloudDisk[]> {
      /**
       What the disks listing answered.
       */
      const answer = await runGcloud({
        args: [
          'compute',
          'disks',
          'list',
          ...project.projectArgs,
          gcloudZonesArgument(zones,),
        ],
        deadlineMs,
      },);
      return disksFromListAnswer({
        answer,
        project: project.id,
      },);
    },
    what: 'the disks list',
  },);
}

//endregion Reading the listings
