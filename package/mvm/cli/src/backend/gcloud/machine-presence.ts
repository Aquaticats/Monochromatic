/**
 Reading Google Cloud's listings and waiting until a machine and its boot disk
 have left them.

 A destroy returns only once two reads an interval apart find the machine gone
 and its boot disk gone, and every listing read here goes through the same
 runner and masked records as the rest of the backend, so no project id,
 address or provider link reaches a message.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { IncompleteListingError, } from '../../incomplete-listing.ts';
import type { VmInfo, } from '../../list.ts';
import {
  DESTROY_TIMEOUT_MS,
  gcloudDestroyPollMs,
  gcloudListTimeoutMs,
  SETTLED_GONE_READS,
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

//region Waiting for a machine to leave

/**
 The sentence a destroy throws when it could not confirm its machine gone.

 @param name - VM name without the mvm- prefix

 @param reason - what the last read or command said, masked

 @returns the sentence naming the machine and both commands a person acts with

 @example
 ```ts
 destroyNotConfirmedMessage({ name: 'dev-01', reason: 'the listing still showed it as running' });
 ```
 */
export function destroyNotConfirmedMessage({
  name,
  reason,
}: {
  readonly name: string;
  readonly reason: string;
},): string {
  return `the destroy of ${VM_PREFIX}${name} did not confirm it gone: ${reason}. It may still stand and bill; check with \`mvm --backend gcloud list\` and end it with \`mvm --backend gcloud destroy ${name}\`.`;
}

/**
 What one read of the listings answered: the machine and its boot disk absent
 together, one of them still present, or why a listing could not be read.
 */
type GoneRead =
  | { readonly kind: 'gone' }
    | {
      readonly kind: 'present';
      readonly status: string
    }
    | {
      readonly kind: 'failed';
      readonly detail: string
    };

/**
 Reads the instance and disk listings once, turning a failure into an answer
 rather than a throw.

 @param fullName - full machine name to look for

 @param project - the project the commands run in

 @param zones - zones to search

 @returns whether the machine and its boot disk are gone, still present, or
 what kept the listings from being read
 */
async function readGone({
  fullName,
  project,
  zones,
}: {
  readonly fullName: string;
  readonly project: GcloudProject;
  readonly zones: readonly string[];
},): Promise<GoneRead> {
  try {
    /**
     Instance and disk listings read together so one poll costs one interval.
     */
    const [machines, disks] = await Promise.all([
      listGcloudMachines({
        project,
        zones,
      },),
      listGcloudDisks({
        project,
        zones,
      },),
    ],);
    /**
     The instance this wait looks for, when the listing still holds it.
     */
    const found = machines.find(function sameName(machine,) {
      return machine.fullName === fullName;
    },);
    if (found !== undefined) {
      return {
        kind: 'present',
        status: (found.status === '') ? 'listed' : found.status,
      };
    }
    /**
     The boot disk this wait looks for, when the disks listing still holds it.
     */
    const bootDisk = disks.find(function sameName(disk,) {
      return disk.name === fullName;
    },);
    if (bootDisk !== undefined) {
      return {
        kind: 'present',
        status: (bootDisk.status === '') ? 'its boot disk is still listed' : `its boot disk is listed as ${bootDisk.status}`,
      };
    }
    return { kind: 'gone', };
  }
  catch (error: unknown) {
    return {
      detail: caughtValueText(error,),
      kind: 'failed',
    };
  }
}

/**
 Waits until two reads an interval apart find the machine absent from Google
 Cloud's instance listing and its boot disk absent from the disk listing.

 @param name - VM name without the mvm- prefix

 @param project - the project the commands run in

 @param zones - zones to search

 @param rl - logger the wait reports through

 @param timeoutMs - how long to keep reading

 @param pollMs - delay between reads

 @throws Error from {@link destroyNotConfirmedMessage} when the bound passes
 before two reads in a row find it gone

 @example
 ```ts
 await waitUntilGcloudGone({ name: 'dev-01', project, rl, zones });
 ```
 */
export async function waitUntilGcloudGone({
  name,
  project,
  rl,
  zones,
  timeoutMs = DESTROY_TIMEOUT_MS,
  pollMs = gcloudDestroyPollMs(),
}: {
  readonly name: string;
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly zones: readonly string[];
  readonly timeoutMs?: number;
  readonly pollMs?: number;
},): Promise<void> {
  /**
   Full name Google Cloud lists the machine under.
   */
  const fullName = `${VM_PREFIX}${name}`;
  /**
   When this wait gives up.
   */
  const deadline = Date.now() + timeoutMs;
  /**
   State of the wait: reads in a row that found it absent, the last status that
   found it, and the last failure that could not read a listing.
   */
  const state: {
    goneReads: number;
    lastStatus: string;
    lastFailure: string;
  } = {
    goneReads: 0,
    lastFailure: '',
    lastStatus: '',
  };
  while (Date.now() < deadline) {
    /**
     What this read found, or why a listing could not be read.
     */
    // oxlint-disable-next-line no-await-in-loop -- one bounded listing read per poll interval
    const read = await readGone({
      fullName,
      project,
      zones,
    },);
    if (read.kind === 'failed') {
      state.lastFailure = read.detail;
      state.lastStatus = '';
      state.goneReads = 0;
    }
    else if (read.kind === 'present') {
      state.lastStatus = read.status;
      state.lastFailure = '';
      state.goneReads = 0;
      rl.debug(`Google Cloud still lists ${fullName}: ${read.status}`,);
    }
    else {
      state.goneReads += 1;
      state.lastFailure = '';
      if (state.goneReads >= SETTLED_GONE_READS)
        return;
    }
    // oxlint-disable-next-line no-await-in-loop -- deliberate poll interval between reads
    await wait(pollMs,);
  }
  /**
   What the bound ended on, in words.
   */
  const reason = (state.lastFailure !== '')
    ? `the listing could not be read (${state.lastFailure})`
    : (state.lastStatus !== '')
      ? `the listing still showed it as ${state.lastStatus} after ${String(timeoutMs,)}ms`
      : `the listing gave no confirming answer within ${String(timeoutMs,)}ms`;
  throw new Error(destroyNotConfirmedMessage({
    name,
    reason,
  },),);
}

//endregion Waiting for a machine to leave
