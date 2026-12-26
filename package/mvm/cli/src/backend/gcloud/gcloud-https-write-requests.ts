/**
 One Compute Engine HTTPS write request, its request id, and reading a
 resource record back.

 Every request carries a `requestId` query parameter (Compute Engine API
 request IDs, https://cloud.google.com/compute/docs/api/how-tos/api-requests-responses#request_ids),
 made as a random UUID once per wish, so a retry of the same wish sends the
 same id and makes nothing twice while the next wish takes a new one.

 @module
 */

import { randomUUID, } from 'node:crypto';

import { requestUrl, } from './gcloud-https-request-url.ts';
import { refusalAnswer, } from './gcloud-https-refusal.ts';
import type { ReadContext, } from './gcloud-https-request-context.ts';
import { isRecord, } from './record-fields.ts';
import type { GcloudAnswer, } from './runner.ts';

//region Constants

/**
 Goal status of an operation Google Cloud finished.
 */

/**
 HTTP status a failed operation's error names when it carries no numeric code.
 */
const BAD_REQUEST_STATUS = 400;

/**
 Status a failed operation's error names when its own words are missing.
 */
const INTERNAL_ERROR_STATUS = 500;

//endregion Constants

//region Request id

/**
 A fresh request id for one wish to make, delete or label something. Compute
 Engine requires a non-zero UUID and answers one id with the first operation it
 saw, so each new wish takes a new uuid and only a retry of the same wish reuses
 it.

 @returns a random UUID

 @example
 ```ts
 newWriteRequestId();
 ```
 */
export function newWriteRequestId(): string {
  return randomUUID();
}

//endregion Request id

//region Answers

/**
 Builds a refusal answer from an error object's own fields.

 @param context - request context whose tokens are masked

 @param error - error object the provider answered

 @param label - gcloud operation label

 @returns the refused answer

 @example
 ```ts
 operationErrorAnswer({ context, error, label: 'compute.disks.create' });
 ```
 */
export function operationErrorAnswer({
  context,
  error,
  label,
}: {
  readonly context: ReadContext;
  readonly error: Readonly<Record<string, unknown>>;
  readonly label: string;
},): GcloudAnswer {
  /**
   Status the error carries, or the API's bad-request status when it names none.
   */
  const status = ((typeof error.code) === 'number') ? error.code : BAD_REQUEST_STATUS;
  /**
   Refusal words built from the error's own fields.
   */
  const refusal = refusalAnswer({
    inBody: JSON.stringify({ error, },),
    label,
    provider: context.provider,
    status,
  },);
  return {
    status: 1,
    stderr: refusal.stderr,
    stdout: '',
    timedOut: false,
  };
}

/**
 A refusal answer telling that the provider answered no usable record.

 @param context - request context whose tokens are masked

 @param label - gcloud operation label

 @param said - what could not be read

 @returns the refused answer

 @example
 ```ts
 unusableAnswer({ context, label: 'compute.disks.create', said: 'no record' });
 ```
 */
export function unusableAnswer({
  context,
  label,
  said,
}: {
  readonly context: ReadContext;
  readonly label: string;
  readonly said: string;
},): GcloudAnswer {
  return operationErrorAnswer({
    context,
    error: {
      code: INTERNAL_ERROR_STATUS,
      errors: [{
        code: 'INTERNAL_ERROR',
        message: said,
        reason: 'INTERNAL_ERROR',
      },],
      message: said,
    },
    label,
  },);
}

//endregion Answers

//region Requests

/**
 Sends one write request with its request id and returns its JSON body or the
 answer ending the write.

 @param body - JSON body to send, absent for none

 @param context - request context

 @param label - gcloud operation label

 @param method - HTTP method

 @param path - request path below the API root

 @param requestId - request id of the wish, absent to make a new one

 @returns parsed JSON, or the ending answer

 @example
 ```ts
 await sendWrite({ context, label: 'compute.disks.delete', method: 'DELETE', path });
 ```
 */
export async function sendWrite({
  body,
  context,
  label,
  method,
  path,
  requestId = newWriteRequestId(),
}: {
  readonly body?: string;
  readonly context: ReadContext;
  readonly label: string;
  readonly method: string;
  readonly path: string;
  readonly requestId?: string;
},): Promise<{
  readonly answer: GcloudAnswer
} | {
  readonly kind: 'json';
  readonly value: unknown
}> {
  /**
   What the request answered.
   */
  const outcome = await requestUrl({
    ...((body === undefined) ? {} : { body, }),
    context,
    label,
    method,
    url: `${context.baseUrl}${path}?requestId=${requestId}`,
  },);
  if (outcome.kind === 'stop')
    return { answer: outcome.answer, };
  if (outcome.kind === 'refusal') {
    return {
      answer: {
        status: 1,
        stderr: outcome.stderr,
        stdout: '',
        timedOut: false,
      },
    };
  }
  return {
    kind: 'json',
    value: outcome.value,
  };
}

/**
 Reads one resource record over HTTPS, returning it or the answer ending the
 write.

 @param context - request context

 @param label - gcloud operation label

 @param path - resource path below the API root

 @returns the record, or the ending answer

 @example
 ```ts
 await readRecord({ context, label: 'compute.disks.update', path });
 ```
 */
export async function readRecord({
  context,
  label,
  path,
}: {
  readonly context: ReadContext;
  readonly label: string;
  readonly path: string;
},): Promise<{
  readonly answer: GcloudAnswer
} | {
  readonly kind: 'record';
  readonly value: Readonly<Record<string, unknown>>
}> {
  /**
   Outcome of the read.
   */
  const read = await requestUrl({
    context,
    label,
    url: `${context.baseUrl}${path}`,
  },);
  if (read.kind === 'stop')
    return { answer: read.answer, };
  if (read.kind === 'refusal') {
    return {
      answer: {
        status: 1,
        stderr: read.stderr,
        stdout: '',
        timedOut: false,
      },
    };
  }
  if (!isRecord(read.value,)) {
    return {
      answer: unusableAnswer({
        context,
        label,
        said: 'the Google Cloud read answered no resource record',
      },),
    };
  }
  return {
    kind: 'record',
    value: read.value,
  };
}

//endregion Requests
