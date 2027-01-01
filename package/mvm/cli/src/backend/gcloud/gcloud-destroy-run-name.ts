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
import { parseGcloudJson, } from './gcloud-answer-json.ts';
import {
  DESTROY_TIMEOUT_MS,
  gcloudDestroyPollMs,
  LIST_TIMEOUT_MS,
} from './config.ts';
import { destroyGcloudFound, } from './destroy-gcloud-found.ts';
import {
  GCLOUD_KEEP_WARNINGS,
  gcloudZonesArgument,
} from './listing-arguments.ts';
import {
  readGcloudMachines,
  requireWholeGcloudListing,
  type GcloudLog,
} from './machine-presence.ts';
import {
  basenameOf,
  isRecord,
  zoneNameOf,
} from './record-fields.ts';
import { RUN_COMMIT_RUN_LABEL, } from './run-commit-disk-owner.ts';
import {
  resolveGcloudProject,
  runGcloud,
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
 One machine name and zone a pending insert operation names.
 */
type PendingCreate = {
  readonly fullName: string;
  readonly zone: string;
};

/**
 Whether a machine's full name is one `run-commit --name <name>` could have
 made: the cut words, `-e`, and exactly that place's random hexadecimal digits.

 @param fullName - full Google Cloud machine name

 @param head - words before `-e`

 @param limits - the place's name limits

 @returns whether the name has the run-commit shape for those words

 @example
 ```ts
 isRunMachineName({ fullName: 'mvm-byname-e1a2b3c4', head: 'byname', limits: GCLOUD_PLACE_NAME_LIMITS }); // true
 ```
 */
function isRunMachineName({
  fullName,
  head,
  limits,
}: {
  readonly fullName: string;
  readonly head: string;
  readonly limits: PlaceNameLimits;
},): boolean {
  /**
   Part before the random digits, with mvm's prefix and the marker and hyphen.
   */
  const prefix = `${VM_PREFIX}${head}-e`;
  if (!fullName.startsWith(prefix,))
    return false;
  /**
   Characters after the marker.
   */
  const digits = fullName.slice(prefix.length,);
  if (digits.length !== limits.machineRandomHexDigits)
    return false;
  for (let index = 0; index < digits.length; index += 1) {
    if (!'0123456789abcdef'.includes(digits.charAt(index,),))
      return false;
  }
  return true;
}

/**
 The pending insert operation targets whose machine name has the run-commit shape
 of the run name asked for.

 @param parsed - parsed `operations list` answer

 @param head - words before `-e`

 @param limits - the place's name limits

 @returns the targets, in listing order

 @example
 ```ts
 const targets = pendingTargetsOf({ parsed, head: 'byname', limits: GCLOUD_PLACE_NAME_LIMITS });
 ```
 */
function pendingTargetsOf({
  head,
  limits,
  parsed,
}: {
  readonly head: string;
  readonly limits: PlaceNameLimits;
  readonly parsed: readonly unknown[];
},): readonly PendingCreate[] {
  /**
   Targets collected so far.
   */
  const targets: PendingCreate[] = [];
  for (const value of parsed) {
    if (!isRecord(value,))
      continue;
    if ((value.operationType !== 'insert') || (value.status === 'DONE'))
      continue;
    /**
     Name of the machine the operation targets, or empty text when absent.
     */
    const fullName = ((typeof value.targetLink) === 'string')
      ? basenameOf(value.targetLink,)
      : '';
    /**
     Zone of the operation, or empty text when absent.
     */
    const zone = ((typeof value.zone) === 'string')
      ? zoneNameOf(value.zone,)
      : '';
    if ((fullName === '') || (zone === '')
      || (!isRunMachineName({
        fullName,
        head,
        limits,
      },)))
      continue;
    targets.push({
      fullName,
      zone,
    },);
  }
  return targets;
}

/**
 Lists the pending insert operations across the selected zones.

 @param project - the project the commands run in

 @param zones - zones searched

 @returns the parsed operation records

 @throws Error when the listing fails or prints no JSON list

 @example
 ```ts
 const parsed = await listOperations({ project, zones });
 ```
 */
async function listOperations({
  project,
  zones,
}: {
  readonly project: GcloudProject;
  readonly zones: readonly string[];
},): Promise<readonly unknown[]> {
  /**
   What the operations listing answered.
   */
  const answer = await runGcloud({
    args: [
      'compute',
      'operations',
      'list',
      ...project.projectArgs,
      gcloudZonesArgument(zones,),
      GCLOUD_KEEP_WARNINGS,
    ],
    deadlineMs: LIST_TIMEOUT_MS,
  },);
  /**
   Parsed answer.
   */
  const parsed = parseGcloudJson({
    answer,
    project: project.id,
    what: 'operations list',
  },);
  if (!Array.isArray(parsed,))
    throw new Error('the gcloud command for operations list answered JSON that is not a list',);
  return parsed.map(function entryOf(entry: unknown,): unknown {
    return entry;
  },);
}

/**
 Every listed machine of the run name and every pending create of its name,
 waiting until a pending create is listed or its operation ends.

 @param head - machine name words before `-e`

 @param limits - the place's name limits

 @param pollMs - delay between two reads of the listing and operations

 @param project - the project the commands run in

 @param runLabel - run name the machines' labels carry

 @param timeoutMs - longest the wait for a pending create may last

 @param zones - zones searched

 @returns listed machines to end and pending creates that never resolved

 @example
 ```ts
 const { machines, pending } = await findRunMachines({ head, limits, pollMs, project, runLabel, timeoutMs, zones });
 ```
 */
async function findRunMachines({
  head,
  limits,
  pollMs,
  project,
  runLabel,
  timeoutMs,
  zones,
}: {
  readonly head: string;
  readonly limits: PlaceNameLimits;
  readonly pollMs: number;
  readonly project: GcloudProject;
  readonly runLabel: string;
  readonly timeoutMs: number;
  readonly zones: readonly string[];
},): Promise<{
  readonly machines: readonly GcloudMachine[];
  readonly pending: readonly PendingCreate[];
}> {
  /**
   Initial listing of the selected zones.
   */
  const read = await readGcloudMachines({
    project,
    zones,
  },);
  /**
   Matched listed machines, keyed by name and zone.
   */
  const matched = new Map<string, GcloudMachine>();
  for (const machine of read.machines) {
    if (machine.labels[RUN_COMMIT_RUN_LABEL] === runLabel) {
      matched.set(
        `${machine.fullName}${KEY_SEPARATOR}${machine.zone}`,
        machine,
      );
    }
  }
  if ((matched.size === 0) || (!read.onlyZonesUnread))
    requireWholeGcloudListing(read,);
  /**
   Pending creates not yet listed, keyed by name and zone.
   */
  const pending = new Map<string, PendingCreate>();
  for (const target of pendingTargetsOf({
    head,
    limits,
    parsed: await listOperations({
      project,
      zones,
    },),
  },)) {
    /**
     Key of this target.
     */
    const key = `${target.fullName}${KEY_SEPARATOR}${target.zone}`;
    if (!matched.has(key,))
      pending.set(
        key,
        target,
      );
  }
  /**
   When this wait gives up.
   */
  const deadline = Date.now() + timeoutMs;
  while ((pending.size > 0) && (Date.now() < deadline)) {
    // oxlint-disable-next-line no-await-in-loop -- deliberate poll interval between two listings
    await wait(pollMs,);
    /**
     Machines the listing holds now.
     */
    // oxlint-disable-next-line no-await-in-loop -- one bounded listing read per poll interval
    const listed = await readGcloudMachines({
      project,
      zones,
    },);
    requireWholeGcloudListing(listed,);
    for (const [key, target,] of pending) {
      /**
       Machine the listing now holds at the pending target, when any.
       */
      const machine = listed.machines
        .find(function samePlace(candidate,) {
          return (candidate.fullName === target.fullName)
            && (candidate.zone === target.zone);
        },);
      if (machine === undefined)
        continue;
      pending.delete(key,);
      if (machine.labels[RUN_COMMIT_RUN_LABEL] === runLabel) {
        matched.set(
          key,
          machine,
        );
      }
    }
    if (pending.size === 0)
      break;
    /**
     Operation records the listing holds now.
     */
    // oxlint-disable-next-line no-await-in-loop -- one bounded operations listing read per poll interval
    const operations = await listOperations({
      project,
      zones,
    },);
    /**
     Targets whose insert operations still run.
     */
    const active = new Set(pendingTargetsOf({
      head,
      limits,
      parsed: operations,
    },)
      .map(function keyOf(target,) {
        return `${target.fullName}${KEY_SEPARATOR}${target.zone}`;
      },),);
    for (const key of pending.keys()) {
      if (!active.has(key))
        pending.delete(key,);
    }
  }
  return {
    machines: [...matched.values(),],
    pending: [...pending.values(),],
  };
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
    machines,
    pending,
  } = await findRunMachines({
    head,
    limits,
    pollMs: gcloudDestroyPollMs(),
    project,
    runLabel,
    timeoutMs: DESTROY_TIMEOUT_MS,
    zones,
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
        zones,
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
  if (failures.length > 0)
    throw new Error(failures.join('\n',),);
}

//endregion Destroy
