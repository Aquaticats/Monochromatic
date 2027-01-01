/**
 Compute Engine HTTPS read request shapes, flags and answers.

 @module
 */

import { isRecord, } from './record-fields.ts';
import type { GcloudAnswer, } from './runner.ts';

//region Constants

/**
 Environment variable overriding the Compute Engine API root, so a test can
 point the reads at a server on 127.0.0.1.
 */
export const GCLOUD_COMPUTE_API_URL_ENV = 'MVM_GCLOUD_COMPUTE_API_URL';

/**
 Root of the Compute Engine v1 REST API.
 */
export const COMPUTE_API_URL = 'https://compute.googleapis.com/compute/v1';

/**
 Largest page Compute Engine accepts for a list request.
 */
export const MAX_RESULTS_PER_PAGE = '500';

/**
 Statuses a failed request asks again for: the server did not answer.
 */
export const FIRST_SERVER_ERROR_STATUS = 500;

/**
 Last status the server failed to answer with.
 */
export const LAST_SERVER_ERROR_STATUS = 599;

/**
 HTTP status of an expired or rejected token.
 */
export const UNAUTHORIZED_STATUS = 401;

/**
 HTTP status of a rate-limited request.
 */
export const TOO_MANY_REQUESTS_STATUS = 429;

/**
 HTTP status Google Cloud also uses for rate-limit refusals.
 */
export const FORBIDDEN_STATUS = 403;

/**
 HTTP status of a malformed request.
 */
export const BAD_REQUEST_STATUS = 400;

/**
 HTTP status of a resource Google Cloud does not hold.
 */
export const NOT_FOUND_STATUS = 404;

/**
 Position of the resource name in a describe command's words.
 */
export const RESOURCE_NAME_INDEX = 3;

//endregion Constants

//region Outcomes

/**
 What one HTTPS read answered for a `gcloud` command.
 */
export type GcloudHttpsReadOutcome =
  | {
    readonly kind: 'answer';
    readonly answer: GcloudAnswer
  }
    | {
      readonly kind: 'fallback';
      readonly reason: string
    }
    | { readonly kind: 'not-read' };

/**
 What one HTTP request answered.
 */
export type HttpOutcome =
  | {
    readonly kind: 'json';
    readonly value: unknown
  }
    | {
      readonly kind: 'refusal';
      readonly status: number;
      readonly stderr: string
    }
    | {
      readonly kind: 'stop';
      readonly answer: GcloudAnswer
    };

/**
 Whether an HTTP result ends the whole read.
 
 @param outcome - result to inspect

 @returns whether it is a stop

 @example
 ```ts
 isStop();
 ```
 */
export function isStop(outcome: HttpOutcome | {
  readonly kind: 'json';
  readonly value: unknown
},): outcome is {
  readonly kind: 'stop';
  readonly answer: GcloudAnswer
} {
  return outcome.kind === 'stop';
}

/**
 The answer for a call that got no answer from the API, which the existing
 retry asks again.
 
 @param stderr - masked words saying why

 @returns the answer

 @example
 ```ts
 unansweredAnswer();
 ```
 */
export function unansweredAnswer(stderr: string,): GcloudAnswer {
  return {
    apiUnanswered: true,
    stderr,
    stdout: '',
    timedOut: false,
  };
}

/**
 The answer for a request stopped by its deadline or abort signal.
 
 @param deadlineMs - deadline the caller gave, when any

 @param deadlineEnded - whether the deadline, not a caller signal, ended it

 @returns the answer

 @example
 ```ts
 timedOutAnswer();
 ```
 */
export function timedOutAnswer({
  deadlineEnded,
  deadlineMs,
}: {
  readonly deadlineEnded: boolean;
  readonly deadlineMs?: number;
},): GcloudAnswer {
  return {
    stderr: '',
    stdout: '',
    timedOut: true,
    ...((deadlineEnded && (deadlineMs !== undefined)) ? { deadlineMs, } : {}),
  };
}

//endregion Outcomes

//region Arguments

/**
 The value of one `--name=value` flag, or its next word, in a gcloud argument
 list.

 @param args - gcloud words after `gcloud`

 @param name - flag name without dashes

 @returns the value, or empty text when absent

 @example
 ```ts
 flagValue();
 ```
 */
export function flagValue({
  args,
  name,
}: {
  readonly args: readonly string[];
  readonly name: string;
},): string {
  /**
   Prefix of the inline form.
   */
  const inline = `--${name}=`;
  for (let index = 0; index < args.length; index += 1) {
    /**
     Word at the cursor.
     */
    const word = args[index] ?? '';
    if (word.startsWith(inline,))
      return word.slice(inline.length,);
    if ((word === `--${name}`) && ((index + 1) < args.length))
      return args[index + 1] ?? '';
  }
  return '';
}

/**
 The comma-separated entries of a flag.
 
 @param args - gcloud words

 @param name - flag name

 @returns non-empty entries

 @example
 ```ts
 flagList();
 ```
 */
export function flagList({
  args,
  name,
}: {
  readonly args: readonly string[];
  readonly name: string;
},): readonly string[] {
  return flagValue({
    args,
    name,
  },)
    .split(',',)
    .map(function trimmed(entry,) {
      return entry.trim();
    },)
    .filter(function nonEmpty(entry,) {
      return entry !== '';
    },);
}

/**
 The fields a `--format=json(a,b,c)` word asks for, or none when every field is
 printed.

 @param args - gcloud words

 @returns field names, or empty when no field list is given

 @example
 ```ts
 requestedFields();
 ```
 */
export function requestedFields(args: readonly string[],): readonly string[] {
  /**
   Start of a field-list format word.
   */
  const prefix = '--format=json(';
  /**
   The format word carrying fields.
   */
  const word = args.find(function isFieldFormat(candidate,) {
    return candidate.startsWith(prefix,);
  },);
  if (word === undefined)
    return [];
  return word.slice(
    prefix.length,
    -1,
  )
    .split(',',)
    .map(function trimmed(field,) {
      return field.trim();
    },)
    .filter(function nonEmpty(field,) {
      return field !== '';
    },);
}

/**
 Keeps only the requested fields of each record, as gcloud's own JSON printer
 does.

 @param records - records to narrow

 @param fields - fields to keep, or empty to keep whole records

 @returns narrowed records

 @example
 ```ts
 selectFields();
 ```
 */
export function selectFields({
  fields,
  records,
}: {
  readonly fields: readonly string[];
  readonly records: readonly unknown[];
},): readonly unknown[] {
  if (fields.length === 0)
    return records;
  return records.map(function onlyFields(record,) {
    if (!isRecord(record,))
      return record;
    return Object.fromEntries(fields
      .filter(function present(field,) {
        return field in record;
      },)
      .map(function pair(field,) {
        return [
          field,
          record[field],
        ] as const;
      },),);
  },);
}

//endregion Arguments
