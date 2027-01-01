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
   Last non-progress line the update printed on standard error, bounded, absent
   in a record written before this field existed.
   */
  readonly lastStderrLine?: string;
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
      (!('startedAt' in parsed)) && (!('endedAt' in parsed))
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
        || (!('lastStderrLine' in parsed))
        || ((typeof parsed.lastStderrLine) !== 'string')
    ) {
      return {
        kind: 'invalid',
        reason: 'record holds only some of startedAt, endedAt and lastStderrLine',
      };
    }
    return {
      kind: 'record',
      record: {
        backend: parsed.backend,
        exitCode: parsed.exitCode,
        signal: parsed.signal,
        startedAt: parsed.startedAt,
        endedAt: parsed.endedAt,
        lastStderrLine: parsed.lastStderrLine,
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
    || (record.lastStderrLine === undefined)) {
    return `mvm images: mvm --backend ${backend} update failed in its unit ${unit} with ${ending}; its output is in that unit's journal`;
  }
  /**
   The reason clause, naming the run the line came from.
   */
  const reason = record.lastStderrLine === ''
    ? 'that run printed no line on standard error'
    : `its last standard-error line from that run was: ${record.lastStderrLine}`;
  return `mvm images: mvm --backend ${backend} update failed in its unit ${unit} with ${ending} when it ended at ${localDateTime(record.endedAt,)} local time; ${reason}. Show that run's journal with: \`journalctl --user --unit ${unit} --since ${record.startedAt} --until ${record.endedAt}\``;
}

/**
 Reads one backend's failure record, reports it and removes the file.

 @param effects - daily update effects for reading and removing files

 @param backend - backend whose record is read

 @param problems - where the problem sentence is collected

 @param repository - absolute repository root

 @returns whether a record was met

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
},): Promise<boolean> {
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
    return false;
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
    return true;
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
  return true;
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
