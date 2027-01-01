/**
 Ending every Google Cloud machine a `run-commit --name <name>` made: machines
 found by the run label, and creates Google accepted whose machine is not listed
 yet, found by their pending insert operations.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { removeProviderRecord, } from '../end-with-process.ts';
import {
  GCLOUD_PLACE_NAME_LIMITS,
  type PlaceNameLimits,
} from '../run-commit/place-name-limits.ts';
import {
  machineNameHeadFor,
  namedTemplateNameFor,
  wordsOf,
} from '../run-commit/run-commit-name-words.ts';
import {
  DESTROY_TIMEOUT_MS,
  gcloudDestroyPollMs,
} from './config.ts';
import { destroyGcloudFound, } from './destroy-gcloud-found.ts';
import {
  listOperations,
  pendingTargetsOf,
  type PendingCreate,
} from './gcloud-pending-run-creates.ts';
import {
  readGcloudMachines,
  requireWholeGcloudListing,
  type GcloudLog,
} from './machine-presence.ts';
import { RUN_COMMIT_RUN_LABEL, } from './run-commit-disk-owner.ts';
import {
  resolveGcloudProject,
  type GcloudProject,
} from './runner.ts';
import type { GcloudMachine, } from './types.ts';
import { resolveGcloudZones, } from './zones.ts';

//region Constants

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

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
type RunMachinesSeen = {
  /**
   Whether a zone did not answer, so a machine may stand that no list here names.
   */
  readonly incomplete: boolean;
  /**
   Listed machines whose label carries the run name.
   */
  readonly machines: readonly GcloudMachine[];
  /**
   Creates still on their way whose machine is not listed.
   */
  readonly pending: readonly PendingCreate[];
};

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

 @throws Error when no machine of the run was found and a zone did not answer

 @example
 ```ts
 const seen = await lookForRunMachines({ head, limits, project, runLabel, zones });
 ```
 */
async function lookForRunMachines({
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
   Creates of this run name Google has not finished.
   */
  const creating = pendingTargetsOf({
    head,
    limits,
    parsed: await listOperations({
      project,
      zones,
    },),
  },);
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
  if ((machines.length === 0) || (!read.onlyZonesUnread))
    requireWholeGcloudListing(read,);
  /**
   Every listed place, whoever owns the machine there.
   */
  const listed = new Set(
    read.machines
      .map(placeKeyOf,),
  );
  return {
    incomplete: read.onlyZonesUnread,
    machines,
    pending: creating.filter(function isNotListed(target,) {
      return !listed.has(placeKeyOf(target,),);
    },),
  };
}

/**
 Whether another look can still show more: a create is on its way and time is left.

 @param deadline - moment the wait gives up, in epoch milliseconds

 @param pending - creates on their way at the last look

 @returns whether to look again

 @example
 ```ts
 isWorthAnotherLook({ deadline: Date.now(), pending: [] }); // false
 ```
 */
function isWorthAnotherLook({
  deadline,
  pending,
}: {
  readonly deadline: number;
  readonly pending: readonly PendingCreate[];
},): boolean {
  return (pending.length > 0)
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
async function waitForRunMachines({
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
    pending: last.seen
      .pending,
  },)) {
    // oxlint-disable-next-line no-await-in-loop -- deliberate poll interval between two looks
    await wait(pollMs,);
    // oxlint-disable-next-line no-await-in-loop -- one bounded look per poll interval
    last.seen = await look();
  }
  return last.seen;
}

//endregion Finding

//region Destroy

/**
 Destroys every Google Cloud machine `run-commit --name <name>` made across the
 selected zones, including a pending create Google accepted whose machine is not
 listed yet.

 @param word - run name the caller gave `run-commit --name`

 @throws Error naming each machine that could not be ended, when any

 @example
 ```ts
 await gcloudDestroyRunName({ word: 'byname-1-of-1' });
 ```
 */
export async function gcloudDestroyRunName({ word, }: { readonly word: string; },): Promise<void> {
  /**
   Logger scoped to this destroy.
   */
  const rl: GcloudLog = tagged({
    tag: gcloudDestroyRunName.name,
    l,
  },);
  /**
   The project the commands run in.
   */
  const project = await resolveGcloudProject();
  /**
   Ordered zones searched.
   */
  const zones = await resolveGcloudZones({ project, },);
  /**
   Name limits and random digit count of the Google Cloud place.
   */
  const limits = GCLOUD_PLACE_NAME_LIMITS;
  /**
   Run name the machine labels carry.
   */
  const runLabel = namedTemplateNameFor({
    limits,
    name: word,
  },);
  /**
   Machine name words before the random suffix.
   */
  const head = machineNameHeadFor({
    limits,
    words: wordsOf(word,),
  },);
  /**
   Listed machines and unresolved pending creates of this run name.
   */
  const {
    incomplete,
    machines,
    pending,
  } = await waitForRunMachines({
    look: async function look() {
      return await lookForRunMachines({
        head,
        limits,
        project,
        runLabel,
        zones,
      },);
    },
    pollMs: gcloudDestroyPollMs(),
    timeoutMs: DESTROY_TIMEOUT_MS,
  },);
  if ((machines.length === 0) && (pending.length === 0)) {
    rl.info(`no Google Cloud machine was made by run-commit ${word} any more`,);
    return;
  }
  /**
   Machines grouped by their unprefixed name, which is the name the ordinary
   destroy and the provider record use.
   */
  const byName = new Map<string, GcloudMachine[]>();
  for (const machine of machines) {
    /**
     Name without mvm's prefix.
     */
    const name = machine.fullName
      .startsWith(VM_PREFIX,)
      ? machine.fullName
        .slice(VM_PREFIX.length,)
      : machine.fullName;
    /**
     Machines already collected under that name.
     */
    const group = byName.get(name,);
    if (group === undefined)
      byName.set(
        name,
        [machine,],
      );
    else
      group.push(machine,);
  }
  /**
   Sentences naming every machine that could not be ended.
   */
  const failures: string[] = [];
  for (const [name, found,] of byName) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one machine name at a time, so a failure names its own
      await destroyGcloudFound({
        found,
        project,
        rl,
        word: name,
        // A wait over a zone that does not answer would never read a whole listing.
        zones: incomplete
          ? found.map(function zoneOf(machine,) {
            return machine.zone;
          },)
          : zones,
      },);
      // oxlint-disable-next-line no-await-in-loop -- remove the ended machine's record before the next
      await removeProviderRecord({
        kind: 'gcloud',
        name,
      },);
    }
    catch (error: unknown) {
      failures.push(`could not end the Google Cloud machine ${VM_PREFIX}${name}: ${caughtValueText(error,)}`,);
      rl.info(`could not end ${VM_PREFIX}${name}: ${caughtValueText(error,)}`,);
    }
  }
  for (const target of pending) {
    failures.push(`could not end the Google Cloud machine ${target.fullName} in ${target.zone} whose create was still on its way`,);
    rl.info(`could not end ${target.fullName} in ${target.zone} whose create was still on its way`,);
  }
  if (incomplete) {
    failures.push(
      `not every Google Cloud zone answered, so a machine of run-commit ${word} may still stand in one that did not: run the command again`,
    );
  }
  if (failures.length > 0)
    throw new Error(failures.join('\n',),);
}

//endregion Destroy
