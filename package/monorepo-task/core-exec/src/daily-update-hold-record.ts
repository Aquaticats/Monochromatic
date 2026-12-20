/**
 What a run keeps about the families it held back, so the next night can say when a hold started and a person can read why
 one is standing.

 The record lives beside the update's other state, `.cache/chromapm-daily-update-holds.json`, and never in the repository's
 tracked files: the hold itself is a retry the run performs, and a night on which the family moves again leaves nothing
 behind but a deleted record. A record that cannot be read is not a failure: the run says so in one line and continues, with
 the hold it meets tonight starting tonight.

 @module
 */

import {
  FILE_NOT_THERE,
  type FileText,
} from './daily-update-file-absence.ts';
import type { HeldAtVersion, } from './daily-update-catalog-hold.ts';

//region Types

/**
 One family a run held back, as the record keeps it.
 */
export type RecordedHold = {
  /**
   The packages put back, in the order the run held them.
   */
  readonly packages: readonly string[];
  /**
   The version each was kept at.
   */
  readonly kept: Readonly<Record<string, string>>;
  /**
   When the hold was first written down, as the clock read then.
   */
  readonly firstHeldAt: string;
};

/**
 Everything one machine has held back and not yet moved again.
 */
export type HoldRecord = {
  /**
   One entry per family, in the order the runs wrote them.
   */
  readonly holds: readonly RecordedHold[];
};

//endregion Types

//region Constants

/**
 Answer of {@link firstHeldAtOf} for a record that names none of the packages asked about.
 A `unique symbol`; callers narrow with `=== NO_FIRST_HELD_AT`.
 */
export const NO_FIRST_HELD_AT: unique symbol = Symbol('the record names no package',);

/**
 Answer of {@link withHolds} for a run that held nothing, whose record must go.
 A `unique symbol`; callers narrow with `=== NO_HOLD_RECORD`.
 */
export const NO_HOLD_RECORD: unique symbol = Symbol('the run holds no family, so no record stands',);

/**
 The record with nothing in it, which a machine that never held anything has.
 */
export const NO_HOLDS: HoldRecord = { holds: [], };

/**
 Spaces one nesting level of the record is indented by, so the file reads as a person's own edits would.
 */
const INDENT = 2;

//endregion Constants

//region Reading

/**
 Whether a value read from the record has the shape of a recorded hold.

 @param value - one entry of the parsed record

 @returns true when it names packages, the version each was kept at, and when it started
 */
function isRecordedHold(value: unknown,): value is RecordedHold {
  if ((typeof value) !== 'object')
    return false;
  if (value === null)
    return false;
  if ((!('packages' in value)) || (!('kept' in value))
    || (!('firstHeldAt' in value)))
    return false;
  return Array.isArray(value.packages,)
    && value.packages
      .every(function isName(entry,) {
        return (typeof entry) === 'string';
      },)
    && ((typeof value.kept) === 'object')
    && (value.kept !== null)
    && Object.values(value.kept,)
      .every(function isVersion(entry,) {
        return (typeof entry) === 'string';
      },)
    && ((typeof value.firstHeldAt) === 'string');
}

/**
 Reads what the record holds.

 @param text - the record's text, or `FILE_NOT_THERE` when no run has written one

 @returns the record, empty when there is none or when what is there cannot be read

 @example
 ```ts
 holdRecordOf(FILE_NOT_THERE); // { holds: [] }
 ```
 */
export function holdRecordOf(text: FileText,): HoldRecord {
  if (text === FILE_NOT_THERE)
    return NO_HOLDS;
  try {
    /**
     What the file parses to.
     */
    const parsed: unknown = JSON.parse(text,);
    if (((typeof parsed) !== 'object') || (parsed === null)
      || (!('holds' in parsed)))
      return NO_HOLDS;
    if (!Array.isArray(parsed.holds,))
      return NO_HOLDS;
    return {
      holds: parsed.holds
        .filter(isRecordedHold,),
    };
  }
  catch (error) {
    if (!Error.isError(error,))
      throw error;
    // A record that cannot be read holds nothing this run can act on, and the hold it meets tonight stands on its own.
    return NO_HOLDS;
  }
}

/**
 The night a family's hold was first written down, when an earlier night wrote it.

 @param record - the record as it stood

 @param names - the packages this run held

 @returns the earliest night any record naming one of these packages carries, or {@link NO_FIRST_HELD_AT} when none
   does

 @example
 ```ts
 firstHeldAtOf({ record, names: ['@luma.gl/engine',], }); // '2026-11-29T22:55:39-05:00'
 ```
 */
export function firstHeldAtOf({
  record,
  names,
}: {
  readonly record: HoldRecord;
  readonly names: readonly string[];
},): string | typeof NO_FIRST_HELD_AT {
  /**
   Every night a record naming one of these packages carries, in the record's order.
   */
  const nights: string[] = [];
  for (const hold of record.holds) {
    if (hold.packages
      .some(function namesOne(entry,) {
        return names.includes(entry,);
      },))
      nights.push(hold.firstHeldAt,);
  }
  return nights.toSorted()
    .at(0,)
    ?? NO_FIRST_HELD_AT;
}

//endregion Reading

//region Writing

/**
 The record's text, as a person and the next night read it.

 @param record - what to write

 @returns the text, ending in a newline

 @example
 ```ts
 recordText(NO_HOLDS); // '{\n  "holds": []\n}\n'
 ```
 */
export function recordText(record: HoldRecord,): string {
  return `${JSON.stringify(
    record,
    null,
    INDENT,
  )}\n`;
}

/**
 The record with this run's holds in it: a family already recorded keeps the night it was first held, and a family that
 moved again is dropped.

 @param record - the record as it stood

 @param held - what this run held back

 @param now - the clock this night reads

 @returns the record to write, or {@link NO_HOLD_RECORD} when it holds nothing and the file must go

 @example
 ```ts
 withHolds({ record: NO_HOLDS, held, now: new Date('2026-11-30T07:04:13-05:00'), });
 ```
 */
export function withHolds({
  record,
  held,
  now,
}: {
  readonly record: HoldRecord;
  readonly held: readonly HeldAtVersion[];
  readonly now: Date;
},): HoldRecord | typeof NO_HOLD_RECORD {
  /**
   The families this run held, each with the night it started.
   */
  const written = held.map(function recordOne(entry,): RecordedHold {
    /**
     The night an earlier record gave this family, or this night when none did.
     */
    /**
     The night an earlier record gave this family, or {@link NO_FIRST_HELD_AT} when none did.
     */
    const recorded = firstHeldAtOf({
      record,
      names: [entry.name,],
    },);
    /**
     The night this family's hold is dated from: the one an earlier record gave it, or this night.
     */
    const firstHeldAt = (recorded === NO_FIRST_HELD_AT) ? now.toISOString() : recorded;
    return {
      packages: [entry.name,],
      kept: { [entry.name]: entry.kept, },
      firstHeldAt,
    };
  },);
  return written.length === 0 ? NO_HOLD_RECORD : { holds: written, };
}

//endregion Writing
