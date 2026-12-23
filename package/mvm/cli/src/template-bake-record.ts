/**
 The recipe and base image one baked template was made from, recorded beside the
 template so an update that renews only what changed can tell whether the template
 still matches its base image and the way it is baked.

 The record is written only by `update`: a template baked by a create has no
 record until an update adopts it, and a template baked before records existed is
 also adopted when its base image did not change.

 @module
 */

import {
  readFile,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import { basename, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { writeCacheFileIntoPlace, } from './write-cache-file-into-place.ts';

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
 Ending added to a template path to name its bake record.
 */
export const TEMPLATE_BAKE_RECORD_SUFFIX: string = '.bake.json';

/**
 Record format version written into each record.
 */
export const TEMPLATE_BAKE_RECORD_VERSION: number = 1;

/**
 Shape of the ISO bake stamp a dated template name carries, with a digit where
 each numeric field stands.
 */
const BAKE_STAMP_SHAPE = '0000-00-00T00-00-00.000Z';

/**
 Length of the ISO bake stamp a dated template name carries, in characters.
 */
const BAKE_STAMP_LENGTH = BAKE_STAMP_SHAPE.length;

/**
 Position the bake stamp's date ends at.
 */
const BAKE_STAMP_DATE_END = BAKE_STAMP_SHAPE.indexOf('T',);

/**
 Position of the dash between the bake stamp's hour and minute.
 */
const BAKE_STAMP_HOUR_END = BAKE_STAMP_SHAPE.indexOf(
  '-',
  BAKE_STAMP_DATE_END,
);

/**
 Position of the dash between the bake stamp's minute and second.
 */
const BAKE_STAMP_MINUTE_END = BAKE_STAMP_SHAPE.indexOf(
  '-',
  BAKE_STAMP_HOUR_END + 1,
);

/**
 Returned when no readable bake record stands beside a template.
 */
export const NO_TEMPLATE_BAKE_RECORD: unique symbol = Symbol(
  'sidecar JSON recording the selected image bytes and baking steps is absent or unparseable',
);

/**
 Returned when a template file name carries no ISO bake stamp.
 */
const NO_BAKE_STAMP: unique symbol = Symbol(
  'file name carries no complete timestamp with date and millisecond clock',
);

//endregion Constants

//region Shapes

/**
 What one template was baked from.

 @example
 ```ts
 const record: TemplateBakeRecord = { bakeRecipeDigest: 'a'.repeat(64), bakedAt: '2026-12-23T05:00:00.000Z', baseImageDigest: 'b'.repeat(64), version: 1 };
 ```
 */
export type TemplateBakeRecord = {
  /**
   Digest of the recipe that prepared the template, naming the way it is baked.
   */
  readonly bakeRecipeDigest: string;
  /**
   ISO time the bake published the template.
   */
  readonly bakedAt: string;
  /**
   Digest of the base image bytes the bake started from.
   */
  readonly baseImageDigest: string;
  /**
   Record format version.
   */
  readonly version: typeof TEMPLATE_BAKE_RECORD_VERSION;
};

//endregion Shapes

//region Reading and writing

/**
 Path of the bake record kept beside one template.

 @param templatePath - template whose record is named

 @returns path of the record file

 @example
 ```ts
 templateBakeRecordPathOf('/cache/mvm/images/template-windows.qcow2');
 ```
 */
export function templateBakeRecordPathOf(templatePath: string,): string {
  return `${templatePath}${TEMPLATE_BAKE_RECORD_SUFFIX}`;
}

/**
 Whether a parsed value has the shape of a bake record.

 @param value - parsed JSON value

 @returns whether every field is present with its expected type
 */
function isTemplateBakeRecord(value: unknown,): value is TemplateBakeRecord {
  if (((typeof value) !== 'object') || (value === null))
    return false;
  return ('bakeRecipeDigest' in value)
    && ((typeof value.bakeRecipeDigest) === 'string')
    && ('bakedAt' in value)
    && ((typeof value.bakedAt) === 'string')
    && ('baseImageDigest' in value)
    && ((typeof value.baseImageDigest) === 'string')
    && ('version' in value)
    && (value.version === TEMPLATE_BAKE_RECORD_VERSION);
}

/**
 Reads the bake record beside one template.

 @param templatePath - template whose record is read

 @returns the record, or {@link NO_TEMPLATE_BAKE_RECORD} when absent or unreadable

 @example
 ```ts
 const record = await readTemplateBakeRecord('/cache/mvm/images/template-windows.qcow2');
 ```
 */
export async function readTemplateBakeRecord(
  templatePath: string,
): Promise<TemplateBakeRecord | typeof NO_TEMPLATE_BAKE_RECORD> {
  try {
    /**
     Parsed contents of the record file.
     */
    const parsed: unknown = JSON.parse(await readFile(
      templateBakeRecordPathOf(templatePath,),
      'utf8',
    ),);
    if (!isTemplateBakeRecord(parsed,))
      return NO_TEMPLATE_BAKE_RECORD;
    return parsed;
  }
  catch (error: unknown) {
    tagged({
      tag: readTemplateBakeRecord.name,
      l,
    },)
      .debug(`the bake record beside ${templatePath} could not be read: ${String(error,)}`,);
    return NO_TEMPLATE_BAKE_RECORD;
  }
}

/**
 Writes the bake record beside a template whose bytes are already whole.

 @param templatePath - template the record belongs to

 @param record - base image and bake recipe digests

 @throws Error when the record cannot be written

 @example
 ```ts
 await writeTemplateBakeRecord({ templatePath: '/cache/template-windows.qcow2', record });
 ```
 */
export async function writeTemplateBakeRecord({
  record,
  templatePath,
}: {
  readonly record: TemplateBakeRecord;
  readonly templatePath: string;
},): Promise<void> {
  await writeCacheFileIntoPlace({
    destPath: templateBakeRecordPathOf(templatePath,),
    write: async function writeRecord(temporaryPath,) {
      await writeFile(
        temporaryPath,
        `${JSON.stringify(record,)}\n`,
      );
    },
  },);
}

/**
 Removes a template's bake record when its template is gone.

 @param templatePath - template whose record is removed

 @example
 ```ts
 await removeTemplateBakeRecord('/cache/template-windows.qcow2');
 ```
 */
export async function removeTemplateBakeRecord(templatePath: string,): Promise<void> {
  await rm(
    templateBakeRecordPathOf(templatePath,),
    { force: true, },
  );
}

//endregion Reading and writing

//region When a template was baked

/**
 Whether one character is a decimal digit.

 @param character - character to inspect

 @returns whether it lies from zero to nine
 */
function isDigit(character: string,): boolean {
  return (character >= '0') && (character <= '9');
}

/**
 Whether a file name carries a complete ISO bake stamp at one position.

 @param text - file name to inspect

 @param start - position the stamp would start at

 @returns whether a well-formed stamp starts there
 */
function isBakeStampAt({
  start,
  text,
}: {
  readonly start: number;
  readonly text: string;
},): boolean {
  /**
   Candidate stamp text.
   */
  const candidate = text.slice(
    start,
    start + BAKE_STAMP_LENGTH,
  );
  if (candidate.length !== BAKE_STAMP_LENGTH)
    return false;
  for (let index = 0; index < BAKE_STAMP_LENGTH; index += 1) {
    /**
     Character the stamp shape expects at this position.
     */
    const expected = BAKE_STAMP_SHAPE.charAt(index,);
    /**
     Character the file name holds at this position.
     */
    const actual = candidate.charAt(index,);
    if (expected === '0') {
      if (!isDigit(actual,))
        return false;
    }
    else if (actual !== expected) {
      return false;
    }
  }
  return true;
}

/**
 Finds the ISO bake stamp a dated template name carries.

 @param text - file name to search

 @returns the stamp, or {@link NO_BAKE_STAMP} when none is whole
 */
function bakeStampOf(text: string,): string | typeof NO_BAKE_STAMP {
  for (let start = 0; (start + BAKE_STAMP_LENGTH) <= text.length; start += 1) {
    if (isBakeStampAt({
      start,
      text,
    },))
      return text.slice(
        start,
        start + BAKE_STAMP_LENGTH,
      );
  }
  return NO_BAKE_STAMP;
}

/**
 The moment a template was baked, read from its record, from the bake stamp in its
 name, or failing both from its file's modification time.

 @param templatePath - template file whose age is asked about

 @param record - its bake record, or {@link NO_TEMPLATE_BAKE_RECORD}

 @returns milliseconds since the Unix epoch

 @example
 ```ts
 const bakedAt = await templateBakedAtMs({ templatePath, record });
 ```
 */
export async function templateBakedAtMs({
  record,
  templatePath,
}: {
  readonly record: TemplateBakeRecord | typeof NO_TEMPLATE_BAKE_RECORD;
  readonly templatePath: string;
},): Promise<number> {
  if (record !== NO_TEMPLATE_BAKE_RECORD) {
    /**
     The record's own clock reading.
     */
    const recorded = Date.parse(record.bakedAt,);
    if (!Number.isNaN(recorded,))
      return recorded;
  }
  /**
   Bake stamp found in the template's name, when it carries one.
   */
  const stamp = bakeStampOf(basename(templatePath,),);
  if (stamp !== NO_BAKE_STAMP) {
    /**
     The stamp with the clock's dashes put back as colons.
     */
    const isoTime = [
      stamp.slice(
        0,
        BAKE_STAMP_HOUR_END,
      ),
      stamp.slice(
        BAKE_STAMP_HOUR_END + 1,
        BAKE_STAMP_MINUTE_END,
      ),
      stamp.slice(BAKE_STAMP_MINUTE_END + 1,),
    ].join(':',);
    /**
     The moment the stamp names.
     */
    const stamped = Date.parse(isoTime,);
    if (!Number.isNaN(stamped,))
      return stamped;
  }
  return (await stat(templatePath,)).mtimeMs;
}

//endregion When a template was baked
