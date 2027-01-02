/**
 The failure records one image update unit leaves for the next daily update to
 report.

 A unit that fails after `systemd-run` returned writes a small JSON record
 beside the daily update's state files. The next daily update reads the record as
 one of its problems and starts a fresh attempt for that backend.

 @module
 */

import { join, } from 'node:path';

import {
  FILE_NOT_THERE,
} from './daily-update-file-absence.ts';
import type { ImageKeepingBackend, } from './daily-update-image-machine-probe.ts';
import type {
  DailyUpdateEffects,
} from './daily-update-run-types.ts';

//region Constants

/**
 File name prefix of one backend's image update failure record under `.cache`.
 */
const FAILURE_FILE_PREFIX = 'chromapm-daily-update-mvm-failure-';

/**
 Returned when no failure record was read or it cannot be read.
 */
export const NO_IMAGE_UPDATE_FAILURE: unique symbol = Symbol('No image update failure record was read for this backend',);

/**
 Longest standard-error line kept in a failure record, in characters.

 A real mvm failure line measured 164 characters. Keeping the first 500 keeps
 the program's own words whole for such a line and leaves room for the ending,
 reason and journal command in the 1,000-character desktop notification body
 (`NOTIFICATION_BODY_CHARACTERS` in `daily-update-effects.ts`).
 */
export const IMAGE_UPDATE_FAILURE_REASON_CHARACTERS = 500;

/**
 One backend's image update failure record.
 */
export type ImageUpdateFailureRecord = {
  /**
   Backend whose update failed.
   */
  readonly backend: string;
  /**
   Exit status the update ended with.
   */
  readonly exitCode: number;
  /**
   Signal that ended the update, empty when it exited by itself.
   */
  readonly signal: string;
  /**
   When the update started, an ISO 8601 instant, absent in a record written
   before this field existed.
   */
  readonly startedAt?: string;
  /**
   When the update ended, an ISO 8601 instant, absent in a record written before
   this field existed.
   */
  readonly endedAt?: string;
  /**
   Failure lines the update printed, one for each image that failed, each
   bounded, absent in a record written before this field existed.
   */
  readonly failureLines?: readonly string[];
};

//endregion Constants

//region Paths

/**
 Absolute path of one backend's image update failure record.

 @param backend - backend whose record is kept

 @param repository - absolute repository root

 @returns the absolute path under `.cache`

 @example
 ```ts
 imageUpdateFailureFile({ backend: 'podman', repository: '/repo', });
 ```
 */
export function imageUpdateFailureFile({
  backend,
  repository,
}: {
  readonly backend: ImageKeepingBackend;
  readonly repository: string;
},): string {
  return join(
    repository,
    '.cache',
    `${FAILURE_FILE_PREFIX}${backend}.json`,
  );
}

//endregion Paths

//region Reading and clearing

/**
 One parsed failure record, or why its text cannot be read.
 */
type ParsedImageUpdateFailure =
  | {
    /**
     Whether the text held a record.
     */
    readonly kind: 'record';
    /**
     The parsed record.
     */
    readonly record: ImageUpdateFailureRecord;
  }
    | {
    /**
     Whether the text held no record.
     */
      readonly kind: 'invalid';
    /**
     Why the text cannot be read.
     */
      readonly reason: string;
    };

/**
 Parses one failure record's text.

 @param text - record file text

 @returns the record, or why the text cannot be read

 @example
 ```ts
 parseImageUpdateFailure('{"backend":"podman","exitCode":1,"signal":""}');
 ```
 */
function parseImageUpdateFailure(text: string,): ParsedImageUpdateFailure {
  try {
    /**
     Parsed record value.
     */
    const parsed: unknown = JSON.parse(text,);
    if (
      ((typeof parsed) !== 'object') || (parsed === null)
        || (!('backend' in parsed))
        || ((typeof parsed.backend) !== 'string')
        || (!('exitCode' in parsed))
        || ((typeof parsed.exitCode) !== 'number')
        || (!('signal' in parsed))
        || ((typeof parsed.signal) !== 'string')
    ) {
      return {
        kind: 'invalid',
        reason: 'record does not hold backend, exitCode and signal',
      };
    }
    if (
      (!('startedAt' in parsed))
        && (!('endedAt' in parsed))
        && (!('failureLines' in parsed))
        && (!('lastStderrLine' in parsed))
    ) {
      return {
        kind: 'record',
        record: {
          backend: parsed.backend,
          exitCode: parsed.exitCode,
          signal: parsed.signal,
        },
      };
    }
    if (
      (!('startedAt' in parsed))
        || ((typeof parsed.startedAt) !== 'string')
        || (!('endedAt' in parsed))
        || ((typeof parsed.endedAt) !== 'string')
    ) {
      return {
        kind: 'invalid',
        reason: 'record holds only some of startedAt, endedAt and failureLines',
      };
    }
    /**
     Failure lines of the record, from the new field or the single older one.
     */
    let failureLines: readonly string[] = [];
    if ('failureLines' in parsed) {
      if (
        (!Array.isArray(parsed.failureLines))
          || (!parsed.failureLines
            .every(function isText(line: unknown,) {
              return (typeof line) === 'string';
            },))
      ) {
        return {
          kind: 'invalid',
          reason: 'record failureLines is not a list of strings',
        };
      }
      failureLines = parsed.failureLines as readonly string[];
    }
    else if (('lastStderrLine' in parsed) && ((typeof parsed.lastStderrLine) === 'string')) {
      failureLines = [parsed.lastStderrLine,];
    }
    else {
      return {
        kind: 'invalid',
        reason: 'record holds only some of startedAt, endedAt and failureLines',
      };
    }
    return {
      kind: 'record',
      record: {
        backend: parsed.backend,
        exitCode: parsed.exitCode,
        failureLines,
        signal: parsed.signal,
        startedAt: parsed.startedAt,
        endedAt: parsed.endedAt,
      },
    };
  }
  catch (error: unknown) {
    return {
      kind: 'invalid',
      reason: String(error,),
    };
  }
}

/**
 Two digits of a date or time part.

 @param value - number from 0 to 99

 @returns the number as two digits

 @example
 ```ts
 twoDigits(5); // '05'
 ```
 */
function twoDigits(value: number,): string {
  return String(value,)
    .padStart(
    2,
    '0',
    );
}

/**
 Formats an ISO 8601 instant as the local date and time a person reads.

 @param iso - ISO 8601 instant

 @returns local date and time as `YYYY-MM-DD HH:MM:SS`

 @example
 ```ts
 localDateTime('2027-01-01T05:36:12.000Z');
 ```
 */
function localDateTime(iso: string,): string {
  /**
   The instant in this computer's local time.
   */
  const when = new Date(iso,);
  return `${String(when.getFullYear(),)}-${twoDigits(when.getMonth() + 1,)}-${twoDigits(when.getDate(),)} ${twoDigits(when.getHours(),)}:${twoDigits(when.getMinutes(),)}:${twoDigits(when.getSeconds(),)}`;
}

/**
 The sentence one recorded failure tells the owner.

 @param record - recorded backend failure

 @param backend - backend whose unit failed

 @returns one problem sentence for the notification and the journal

 @example
 ```ts
 imageUpdateFailureProblem({ backend: 'podman', record: { backend: 'podman', exitCode: 1, signal: '', }, });
 ```
 */
export function imageUpdateFailureProblem({
  backend,
  record,
}: {
  readonly backend: ImageKeepingBackend;
  readonly record: ImageUpdateFailureRecord;
},): string {
  /**
   How the update ended, in words the owner can act on.
   */
  const ending = record.signal === ''
    ? `exit status ${String(record.exitCode,)}`
    : `signal ${record.signal}`;
  /**
   Unit whose failed update the record names.
   */
  const unit = `mvm-daily-image-update-${backend}.service`;
  if ((record.startedAt === undefined) || (record.endedAt === undefined)
    || (record.failureLines === undefined)) {
    return `mvm images: mvm --backend ${backend} update failed in its unit ${unit} with ${ending}; its output is in that unit's journal`;
  }
  /**
   Last failure line the run printed.
   */
  const lastFailureLine = record.failureLines
    .at(-1,)
    ?? '';
  /**
   The reason clause, naming the run the line came from.
   */
  const reason = lastFailureLine === ''
    ? 'that run printed no line on standard error'
    : `its last standard-error line from that run was: ${lastFailureLine}`;
  return `mvm images: mvm --backend ${backend} update failed in its unit ${unit} with ${ending}; it started at ${localDateTime(record.startedAt,)} local time and ended at ${localDateTime(record.endedAt,)} local time; ${reason}. Show that run's journal with: \`journalctl --user --unit ${unit} --since ${record.startedAt} --until ${record.endedAt}\``;
}

/**
 Reads one backend's failure record, reports it and removes the file.

 @param effects - daily update effects for reading and removing files

 @param backend - backend whose record is read

 @param problems - where the problem sentence is collected

 @param repository - absolute repository root

 @returns the record read, absent when none was there or it cannot be read

 @example
 ```ts
 await takeImageUpdateFailure({ backend: 'podman', effects, problems: [], repository: '/repo', },);
 ```
 */
export async function takeImageUpdateFailure({
  effects,
  backend,
  problems,
  repository,
}: {
  readonly effects: DailyUpdateEffects;
  readonly backend: ImageKeepingBackend;
  readonly problems: string[];
  readonly repository: string;
},): Promise<ImageUpdateFailureRecord | typeof NO_IMAGE_UPDATE_FAILURE> {
  /**
   Absolute path of the backend's record.
   */
  const file = imageUpdateFailureFile({
    backend,
    repository,
  },);
  /**
   Text of the record, or its absence.
   */
  const text = await effects.readText(file,);
  if ((text === FILE_NOT_THERE) || (text.trim() === ''))
    return NO_IMAGE_UPDATE_FAILURE;
  await effects.removeFile(file,);
  /**
   Parsed record, or why the text cannot be read.
   */
  const parsed = parseImageUpdateFailure(text,);
  if (parsed.kind === 'invalid') {
    /**
     Sentence naming the unreadable record.
     */
    const problem = `mvm images: the failure record for ${backend} could not be read: ${parsed.reason}`;
    effects.log(problem,);
    problems.push(problem,);
    return NO_IMAGE_UPDATE_FAILURE;
  }
  /**
   Sentence naming the recorded failure.
   */
  const problem = imageUpdateFailureProblem({
    backend,
    record: parsed.record,
  },);
  effects.log(problem,);
  problems.push(problem,);
  return parsed.record;
}

/**
 Removes one backend's failure record.

 @param effects - daily update effects for removing files

 @param backend - backend whose record is removed

 @param repository - absolute repository root

 @example
 ```ts
 await clearImageUpdateFailure({ backend: 'podman', effects, repository: '/repo', },);
 ```
 */
export async function clearImageUpdateFailure({
  effects,
  backend,
  repository,
}: {
  readonly effects: DailyUpdateEffects;
  readonly backend: ImageKeepingBackend;
  readonly repository: string;
},): Promise<void> {
  await effects.removeFile(imageUpdateFailureFile({
    backend,
    repository,
  },),);
}

//endregion Reading and clearing
