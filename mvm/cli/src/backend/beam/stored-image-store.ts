/**
 Listing, aging and removing the dev-tools templates the Beam backend stores.

 One `beam vm template list` call reads every template the account holds; the
 provider-neutral lifetime rules split mvm's dev-tools templates into the fresh
 ones a create may use and the expired ones to remove. A worktree run-commit
 template carries no dev-tools prefix, so the rules never use, age or remove it.
 An expired dev-tools template met while listing is removed through the same
 module.

 @module
 */

import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import type { ReadonlyDeep, } from 'type-fest';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { DATA_DIR, } from '../../config.ts';
import {
  type StoredCloudImage,
  storedImagesAt,
} from '../stored-cloud-images/index.ts';
import {
  type BeamTemplateRecord,
  storedImageOfBeamTemplateRecord,
} from './stored-image-names.ts';
import {
  isRecord,
  parseBeamJson,
} from './records.ts';
import {
  maskBeamText,
  runBeam,
} from './runner.ts';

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
 Environment variable moving the directory holding this backend's bake lock.
 */
export const BEAM_DATA_DIR_ENV = 'MVM_BEAM_DATA_DIR';

/**
 Directory holding the Beam backend's own files, unless moved.
 */
export const BEAM_DATA_DIR: string = join(
  DATA_DIR,
  'beam',
);

/**
 Longest one template listing may take before mvm treats it as unanswered.

 A template listing measured well under a second; sixty seconds matches the
 machine listing bound and is short enough that a stuck listing is reported.
 */
export const BEAM_TEMPLATE_LIST_TIMEOUT_MS = 60_000;

/**
 Longest one template removal or creation may take before mvm stops it.

 A template creation of a prepared root measured 14.7 s on 2026-12-17; five
 minutes leaves room for a slow provider.
 */
export const BEAM_TEMPLATE_TIMEOUT_MS = 300_000;

/**
 Milliseconds in one second, the unit a numeric creation time below its
 millisecond shape is read in.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Smallest numeric timestamp read as milliseconds rather than seconds.
 */
const MILLISECONDS_THRESHOLD = 1_000_000_000_000;

//endregion Constants

//region Data folder

/**
 Where the Beam backend keeps its own files, such as the bake lock: the data
 folder, or the directory {@link BEAM_DATA_DIR_ENV} names.

 @returns absolute directory path

 @example
 ```ts
 const directory = beamDataDir();
 ```
 */
export function beamDataDir(): string {
  /**
   Override from the environment, when one is set and non-empty.
   */
  const override = process.env[BEAM_DATA_DIR_ENV];
  return ((override === undefined) || (override === '')) ? BEAM_DATA_DIR : override;
}

//endregion Data folder

//region Shapes

/**
 One expired template the sweep could not remove, with why.

 @example
 ```ts
 const failure: ExpiredTemplateRemovalFailure = { name: 'mvm-dt-old', reason: 'permission denied' };
 ```
 */
export type ExpiredTemplateRemovalFailure = {
  /**
   Name of the template that stayed.
   */
  readonly name: string;
  /**
   Error text the removal failed with.
   */
  readonly reason: string;
};

/**
 What one read of the stored templates answered after the expired ones were
 swept.

 @example
 ```ts
 const state = await readBeamTemplatesAt({ nowMs: Date.now(), rl });
 ```
 */
export type BeamStoredImagesState = {
  /**
   Fresh dev-tools templates, newest first.
   */
  readonly fresh: readonly StoredCloudImage[];
  /**
   The newest usable dev-tools template, when one stands.
   */
  readonly usable?: StoredCloudImage;
  /**
   Expired dev-tools templates the listing held, removed or not.
   */
  readonly expired: readonly StoredCloudImage[];
  /**
   Names of expired dev-tools templates that were removed.
   */
  readonly removed: readonly string[];
  /**
   Expired dev-tools templates this sweep could not remove.
   */
  readonly failures: readonly ExpiredTemplateRemovalFailure[];
  /**
   Template records left after the expired dev-tools templates were removed,
   including worktree run-commit templates.
   */
  readonly remainingTemplates: readonly BeamTemplateRecord[];
};

//endregion Shapes

//region Listing

/**
 Reads the creation time a template listing record carries, in milliseconds.

 @param value - raw creation-time field from a listing record

 @returns milliseconds since the Unix epoch, or `NaN` when none can be read
 */
function createdAtMsOf(value: unknown,): number {
  if ((typeof value) === 'number') {
    if (!Number.isFinite(value,))
      return Number.NaN;
    return (Math.abs(value,) < MILLISECONDS_THRESHOLD)
      ? value * MILLISECONDS_PER_SECOND
      : value;
  }
  if ((typeof value) === 'string') {
    /**
     Trimmed text of the field.
     */
    const text = value.trim();
    if (text === '')
      return Number.NaN;
    /**
     Numeric text read as a number, or NaN.
     */
    const numeric = Number(text,);
    if (Number.isFinite(numeric,)) {
      return (Math.abs(numeric,) < MILLISECONDS_THRESHOLD)
        ? numeric * MILLISECONDS_PER_SECOND
        : numeric;
    }
    return Date.parse(text,);
  }
  return Number.NaN;
}

/**
 Reads the creation time a template listing record carries under any of the
 field names Beam pages or stand-ins use.

 @param record - listing record object

 @returns milliseconds since the Unix epoch, or `NaN` when no field carries one
 */
function recordCreatedAtMsOf(record: ReadonlyDeep<Record<string, unknown>>,): number {
  for (const key of [
    'created_at',
    'createdAt',
    'created',
    'created_at_ms',
    'created_at_unix_ms',
  ]) {
    if (!(key in record))
      continue;
    /**
     Milliseconds read from the field.
     */
    const milliseconds = createdAtMsOf(record[key],);
    if (Number.isFinite(milliseconds,))
      return milliseconds;
  }
  return Number.NaN;
}

/**
 Every template record this account holds from one `beam vm template list`
 call.

 @param deadlineMs - milliseconds the listing command may take

 @returns template records in listing order

 @throws Error when the command fails, times out, prints something other than a
 JSON list, or a row has no readable name

 @example
 ```ts
 const records = await listBeamTemplateRecords();
 ```
 */
export async function listBeamTemplateRecords({
  deadlineMs = BEAM_TEMPLATE_LIST_TIMEOUT_MS,
}: {
  readonly deadlineMs?: number;
} = {},): Promise<readonly BeamTemplateRecord[]> {
  /**
   What `beam vm template list` answered.
   */
  const answer = await runBeam({
    args: [
      'vm',
      'template',
      'list',
    ],
    deadlineMs,
  },);
  /**
   Parsed answer.
   */
  const parsed = parseBeamJson({
    answer,
    what: 'vm template list',
  },);
  if (!Array.isArray(parsed,))
    throw new Error('the beam command for vm template list answered no list',);
  /**
   Records read from the rows.
   */
  const records: BeamTemplateRecord[] = [];
  for (const row of parsed) {
    if ((!isRecord(row,)) || ((typeof row.name) !== 'string'))
      throw new Error('the beam command for vm template list answered a record with no name',);
    /**
     Description text the row carries, empty when none was.
     */
    const description = ((typeof row.description) === 'string') ? row.description : '';
    records.push({
      createdAtMs: recordCreatedAtMsOf(row,),
      description,
      name: row.name,
    },);
  }
  return records;
}

/**
 Removes one private Beam template by name.

 @param name - template name to remove

 @param deadlineMs - milliseconds the removal may take

 @throws Error when Beam refuses the removal or does not answer in time

 @example
 ```ts
 await removeBeamTemplateRecord({ name: 'mvm-dt-00000001-01234567' });
 ```
 */
export async function removeBeamTemplateRecord({
  deadlineMs = BEAM_TEMPLATE_TIMEOUT_MS,
  name,
}: {
  readonly deadlineMs?: number;
  readonly name: string;
},): Promise<void> {
  /**
   What `beam vm template rm` answered.
   */
  const answer = await runBeam({
    args: [
      'vm',
      'template',
      'rm',
      name,
    ],
    deadlineMs,
  },);
  if ((!answer.timedOut) && (answer.status === 0))
    return;
  /**
   Masked command output.
   */
  const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim(),);
  throw new Error(
    `the beam command for removing template ${name} ${
      answer.timedOut
        ? 'did not finish before its deadline'
        : `exited ${String(answer.status,)}`
    }${(said === '') ? '' : `: ${said}`}`,
  );
}

//endregion Listing

//region Aging and sweeping

/**
 Splits listed template records at one time and removes mvm's expired dev-tools
 templates, answering the fresh templates left.

 @param records - template records from one listing

 @param nowMs - current time in milliseconds since the Unix epoch

 @param rl - logger the sweep reports through

 @param deadlineMs - milliseconds each removal may take

 @returns fresh dev-tools templates, the usable one and what the sweep removed
 */
async function sweepBeamTemplateRecords({
  deadlineMs,
  nowMs,
  records,
  rl,
}: {
  readonly deadlineMs: number;
  readonly nowMs: number;
  readonly records: readonly BeamTemplateRecord[];
  readonly rl: { readonly info: (message: string,) => void; };
},): Promise<BeamStoredImagesState> {
  /**
   Template records turned into the stored-image shape the lifetime rules read.
   */
  const images = records.map(function toImage(record,) {
    return storedImageOfBeamTemplateRecord(record,);
  },);
  /**
   Images split by the lifetime rules at this time.
   */
  const at = storedImagesAt({
    images,
    nowMs,
  },);
  /**
   Names of expired templates removed.
   */
  const removed: string[] = [];
  /**
   Expired templates that could not be removed.
   */
  const failures: ExpiredTemplateRemovalFailure[] = [];
  for (const image of at.expired) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one expired template removed at a time, each reported by name
      await removeBeamTemplateRecord({
        deadlineMs,
        name: image.name,
      },);
      removed.push(image.name,);
      rl.info(`removed the expired dev-tools template ${image.name}`,);
    }
    catch (error: unknown) {
      /**
       Caught failure text.
       */
      const reason = caughtValueText(error,);
      failures.push({
        name: image.name,
        reason,
      },);
      rl.info(`could not remove the expired dev-tools template ${image.name}: ${reason}`,);
    }
  }
  return {
    expired: at.expired,
    failures,
    fresh: at.fresh,
    remainingTemplates: records.filter(function notRemovedRecord(record,) {
      return !removed.includes(record.name,);
    },),
    removed,
    ...((at.usable === undefined) ? {} : { usable: at.usable, }),
  };
}

/**
 Reads every Beam template at one time, removes mvm's expired dev-tools
 templates, and answers the fresh dev-tools templates left. A worktree
 run-commit template is never expired or removed here.

 A removal that fails is logged and kept in `failures`, so a create never fails
 because of a stored template and a listing command can still report what
 stayed.

 @param nowMs - current time in milliseconds since the Unix epoch

 @param rl - logger the sweep reports through

 @param deadlineMs - milliseconds each command may take

 @returns fresh dev-tools templates, the usable one and what the sweep removed

 @throws Error when the template listing itself cannot be read

 @example
 ```ts
 const state = await readBeamTemplatesAt({ nowMs: Date.now(), rl });
 ```
 */
export async function readBeamTemplatesAt({
  deadlineMs = BEAM_TEMPLATE_LIST_TIMEOUT_MS,
  nowMs,
  rl,
}: {
  readonly deadlineMs?: number;
  readonly nowMs: number;
  readonly rl: { readonly info: (message: string,) => void; };
},): Promise<BeamStoredImagesState> {
  /**
   Every template record the listing holds.
   */
  const records = await listBeamTemplateRecords({ deadlineMs, },);
  return await sweepBeamTemplateRecords({
    deadlineMs,
    nowMs,
    records,
    rl,
  },);
}


//endregion Aging and sweeping
