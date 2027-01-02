/**
 Finding the pending insert operations whose machine name has the shape of one
 `run-commit --name <name>` makes.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import type { PlaceNameLimits, } from '../run-commit/place-name-limits.ts';
import { askGcloudUntilItAnswers, } from './a-gcloud-call-that-got-no-answer.ts';
import { parseGcloudJson, } from './gcloud-answer-json.ts';
import { gcloudListTimeoutMs, } from './config.ts';
import {
  GCLOUD_KEEP_WARNINGS,
  gcloudZonesArgument,
} from './listing-arguments.ts';
import {
  basenameOf,
  isRecord,
  zoneNameOf,
} from './record-fields.ts';
import {
  runGcloud,
  type GcloudProject,
} from './runner.ts';

//region Shapes

/**
 One machine name and zone a pending insert operation names.
 */
export type PendingCreate = {
  readonly fullName: string;
  readonly zone: string;
};

//endregion Shapes

//region The question

/**
 Keeps the answer to the creates Google has not finished. Google applies it
 itself: on 2027-01-01 it brought 719 bytes in 7 seconds, where the whole list
 of the same project was over 16 million bytes after 60 seconds and grows with
 every machine rented.
 */
const UNFINISHED_CREATES_FILTER = '--filter=operationType=insert AND status!=DONE';

/**
 The fields {@link pendingTargetsOf} reads.
 */
const OPERATION_FIELDS_FORMAT = '--format=json(operationType,status,targetLink,zone)';

//endregion The question

//region Reading operations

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
export function isRunMachineName({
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
export function pendingTargetsOf({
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
 Lists the insert operations Google has not finished across the selected zones.

 @param project - the project the commands run in

 @param zones - zones searched

 @returns the parsed operation records

 @throws Error when the listing fails or prints no JSON list

 @example
 ```ts
 const parsed = await listOperations({ project, zones });
 ```
 */
export async function listOperations({
  project,
  zones,
}: {
  readonly project: GcloudProject;
  readonly zones: readonly string[];
},): Promise<readonly unknown[]> {
  return await askGcloudUntilItAnswers({
    ask: async function askOnce(): Promise<readonly unknown[]> {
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
          UNFINISHED_CREATES_FILTER,
          OPERATION_FIELDS_FORMAT,
          GCLOUD_KEEP_WARNINGS,
        ],
        deadlineMs: gcloudListTimeoutMs(),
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
    },
    what: 'the operations list',
  },);
}

//endregion Reading operations
