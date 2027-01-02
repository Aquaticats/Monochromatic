/**
 Finding the machines of one `run-commit --name <name>` and waiting while a
 create of it is on its way.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { wait, } from '@monochromatic-dev/async-time-core/ts';

import type { PlaceNameLimits, } from '../run-commit/place-name-limits.ts';
import {
  listOperations,
  pendingTargetsOf,
  type PendingCreate,
} from './gcloud-pending-run-creates.ts';
import {
  readGcloudMachines,
  requireWholeGcloudListing,
} from './machine-presence.ts';
import { RUN_COMMIT_RUN_LABEL, } from './run-commit-disk-owner.ts';
import type { GcloudProject, } from './runner.ts';
import type { GcloudMachine, } from './types.ts';

//region Constants

/**
 Character between machine name and zone in a map key, which neither contains.
 */
const KEY_SEPARATOR = '\u0000';

//endregion Constants

//region Finding

/**
 Map key of one machine name in one zone.

 @param fullName - full Google Cloud machine name

 @param zone - zone the machine stands in or is being made in

 @returns the key

 @example
 ```ts
 placeKeyOf({ fullName: 'mvm-byname-e1a2b3c4', zone: 'us-central1-a' });
 ```
 */
function placeKeyOf({
  fullName,
  zone,
}: PendingCreate,): string {
  return `${fullName}${KEY_SEPARATOR}${zone}`;
}

/**
 What one look at Google Cloud showed of a run name.
 */
export type RunMachinesSeen = {
  /**
   Whether a zone did not answer, so a machine may stand that no list here names.
   */
  readonly incomplete: boolean;
  /**
   Listed machines whose label carries the run name.
   */
  readonly machines: readonly GcloudMachine[];
  /**
   Why the instances list could not be read, absent when it answered.
   */
  readonly machinesListFailure?: string;
  /**
   Why the operations list could not be read, absent when it answered.
   */
  readonly operationsListFailure?: string;
  /**
   Creates still on their way whose machine is not listed.
   */
  readonly pending: readonly PendingCreate[];
};

/**
 Creates of one run name Google has not finished, or why the operations list
 could not be read.

 @param head - machine name words before `-e`

 @param limits - the place's name limits

 @param project - the project the commands run in

 @param zones - zones searched

 @returns the creates and why the operations list could not be read, when it
 could not

 @example
 ```ts
 const creates = await createsOfLook({ head, limits, project, zones });
 ```
 */
async function createsOfLook({
  head,
  limits,
  project,
  zones,
}: {
  readonly head: string;
  readonly limits: PlaceNameLimits;
  readonly project: GcloudProject;
  readonly zones: readonly string[];
},): Promise<{
  readonly creating: readonly PendingCreate[];
  readonly operationsListFailure?: string;
}> {
  try {
    return {
      creating: pendingTargetsOf({
        head,
        limits,
        parsed: await listOperations({
          project,
          zones,
        },),
      },),
    };
  }
  catch (error: unknown) {
    return {
      creating: [],
      operationsListFailure: caughtValueText(error,),
    };
  }
}

/**
 Machines of one run name the instances list shows, or why it could not be
 read.

 @param project - the project the commands run in

 @param runLabel - run name the machines' labels carry

 @param zones - zones searched

 @returns the listed machines, their places, whether a zone missed the list,
 and why the list could not be read, when it could not

 @example
 ```ts
 const machines = await machinesOfLook({ project, runLabel, zones });
 ```
 */
async function machinesOfLook({
  project,
  runLabel,
  zones,
}: {
  readonly project: GcloudProject;
  readonly runLabel: string;
  readonly zones: readonly string[];
},): Promise<{
  readonly incomplete: boolean;
  readonly listed: ReadonlySet<string>;
  readonly machines: readonly GcloudMachine[];
  readonly machinesListFailure?: string;
}> {
  try {
    /**
     Listing of the selected zones, read after the creates.
     */
    const read = await readGcloudMachines({
      project,
      zones,
    },);
    /**
     Listed machines of this run name.
     */
    const machines = read.machines
      .filter(function isOfThisRun(machine,) {
        return machine.labels[RUN_COMMIT_RUN_LABEL] === runLabel;
      },);
    /**
     Every listed place, whoever owns the machine there.
     */
    const listed = new Set(
      read.machines
        .map(placeKeyOf,),
    );
    if ((machines.length === 0) || (!read.onlyZonesUnread))
      requireWholeGcloudListing(read,);
    return {
      incomplete: read.onlyZonesUnread,
      listed,
      machines,
    };
  }
  catch (error: unknown) {
    return {
      incomplete: false,
      listed: new Set(),
      machines: [],
      machinesListFailure: caughtValueText(error,),
    };
  }
}

/**
 Looks once at the creates on their way and then at the machines. The creates
 come first: a create that ends between the two reads is then in the machine
 listing, while the other order would show it in neither.

 @param head - machine name words before `-e`

 @param limits - the place's name limits

 @param project - the project the commands run in

 @param runLabel - run name the machines' labels carry

 @param zones - zones searched

 @returns what the look showed

 @example
 ```ts
 const seen = await lookForRunMachines({ head, limits, project, runLabel, zones });
 ```
 */
export async function lookForRunMachines({
  head,
  limits,
  project,
  runLabel,
  zones,
}: {
  readonly head: string;
  readonly limits: PlaceNameLimits;
  readonly project: GcloudProject;
  readonly runLabel: string;
  readonly zones: readonly string[];
},): Promise<RunMachinesSeen> {
  /**
   Creates of this run name Google has not finished, or why its list failed.
   */
  const creates = await createsOfLook({
    head,
    limits,
    project,
    zones,
  },);
  /**
   Listed machines of this run name, or why their list failed.
   */
  const machineLook = await machinesOfLook({
    project,
    runLabel,
    zones,
  },);
  /**
   Creates whose machine the listed places do not hold.
   */
  const pending = creates.creating
    .filter(function isNotListed(target,) {
      return !machineLook.listed
        .has(placeKeyOf(target,),);
    },);
  return {
    incomplete: machineLook.incomplete,
    machines: machineLook.machines,
    ...((creates.operationsListFailure === undefined) ? {} : { operationsListFailure: creates.operationsListFailure, }),
    ...((machineLook.machinesListFailure === undefined) ? {} : { machinesListFailure: machineLook.machinesListFailure, }),
    pending,
  };
}

/**
 What is known after a look in which a list failed: what the answering list
 showed and what the last look knew from the list that failed.

 @param earlier - what the last look showed

 @param later - what this look showed

 @returns the machines and creates known, with the list failures

 @example
 ```ts
 const seen = combineAfterFailedLook({ earlier, later });
 ```
 */
function combineAfterFailedLook({
  earlier,
  later,
}: {
  readonly earlier: RunMachinesSeen;
  readonly later: RunMachinesSeen;
},): RunMachinesSeen {
  /**
   Failure of the instances list, from this look or the last one.
   */
  const machinesListFailure = later.machinesListFailure ?? earlier.machinesListFailure;
  /**
   Failure of the operations list, from this look or the last one.
   */
  const operationsListFailure = later.operationsListFailure ?? earlier.operationsListFailure;
  return {
    incomplete: earlier.incomplete || later.incomplete,
    machines: (later.machinesListFailure === undefined) ? later.machines : earlier.machines,
    pending: (later.operationsListFailure === undefined) ? later.pending : earlier.pending,
    ...((machinesListFailure === undefined) ? {} : { machinesListFailure, }),
    ...((operationsListFailure === undefined) ? {} : { operationsListFailure, }),
  };
}

/**
 Whether another look can still show more: a create is on its way, no list
 failed and time is left.

 @param deadline - moment the wait gives up, in epoch milliseconds

 @param seen - what the last look showed

 @returns whether to look again

 @example
 ```ts
 isWorthAnotherLook({ deadline: Date.now(), seen: { incomplete: false, machines: [], pending: [] } }); // false
 ```
 */
function isWorthAnotherLook({
  deadline,
  seen,
}: {
  readonly deadline: number;
  readonly seen: RunMachinesSeen;
},): boolean {
  /**
   Lists that could not be read, which stop the wait, and creates on their way.
   */
  const {
    machinesListFailure,
    operationsListFailure,
    pending,
  } = seen;
  return (machinesListFailure === undefined) && (operationsListFailure === undefined)
    && (pending.length > 0)
    && (Date.now() < deadline);
}

/**
 Every machine of the run name, waiting while a create of it is on its way.

 @param look - one look at Google Cloud

 @param pollMs - delay between two looks

 @param timeoutMs - longest the wait for a create may last

 @returns what the last look showed

 @example
 ```ts
 const seen = await waitForRunMachines({ look, pollMs, timeoutMs });
 ```
 */
export async function waitForRunMachines({
  look,
  pollMs,
  timeoutMs,
}: {
  readonly look: () => Promise<RunMachinesSeen>;
  readonly pollMs: number;
  readonly timeoutMs: number;
},): Promise<RunMachinesSeen> {
  /**
   When this wait gives up.
   */
  const deadline = Date.now() + timeoutMs;
  /**
   What the last look showed.
   */
  const last = { seen: await look(), };
  while (isWorthAnotherLook({
    deadline,
    seen: last.seen,
  },)) {
    // oxlint-disable-next-line no-await-in-loop -- deliberate poll interval between two looks
    await wait(pollMs,);
    /**
     What this look showed.
     */
    // oxlint-disable-next-line no-await-in-loop -- one bounded look per poll interval
    const seen = await look();
    if ((seen.machinesListFailure !== undefined) || (seen.operationsListFailure !== undefined)) {
      last.seen = combineAfterFailedLook({
        earlier: last.seen,
        later: seen,
      },);
      break;
    }
    last.seen = seen;
  }
  return last.seen;
}

//endregion Finding
