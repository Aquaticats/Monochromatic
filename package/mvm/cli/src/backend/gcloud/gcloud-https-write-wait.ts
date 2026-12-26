/**
 Waiting for one Compute Engine operation Google Cloud answered, by the
 operation's own name, through the zone's or region's operations wait call.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { timedOutAnswer, } from './gcloud-https-requests.ts';
import type { ReadContext, } from './gcloud-https-request-context.ts';
import { requestUrl, } from './gcloud-https-request-url.ts';
import { isRecord, } from './record-fields.ts';
import type { GcloudAnswer, } from './runner.ts';
import {
  operationErrorAnswer,
  unusableAnswer,
} from './gcloud-https-write-requests.ts';

/**
 How long the wait between two polls of one running operation is, in
 milliseconds.
 */
const OPERATION_POLL_MS = 500;

/**
 Goal status of an operation Google Cloud finished.
 */
const DONE_STATUS = 'DONE';


/**
 Waits for one operation Google Cloud answered by its own name, through the
 zone's or region's operations wait call, until its status is DONE.

 @param context - request context

 @param label - gcloud operation label

 @param operation - operation record the write answered

 @param project - configured project

 @param zone - zone of the write

 @param region - region of the write, absent for a zonal write

 @returns the DONE operation, or the answer that ends the write

 @example
 ```ts
 await waitForOperation({ context, label: 'compute.disks.create', operation, project, zone });
 ```
 */
export async function waitForOperation({
  context,
  label,
  operation,
  project,
  region,
  zone,
}: {
  readonly context: ReadContext;
  readonly label: string;
  readonly operation: unknown;
  readonly project: string;
  readonly region?: string;
  readonly zone?: string;
},): Promise<{
  readonly answer: GcloudAnswer
} | {
  readonly kind: 'done';
  readonly operation: Readonly<Record<string, unknown>>
}> {
  if (!isRecord(operation,)) {
    return {
      answer: unusableAnswer({
        context,
        label,
        said: 'the Google Cloud write answered no operation record',
      },),
    };
  }
  /**
   Name of the operation, which the wait calls by.
   */
  const operationName = ((typeof operation.name) === 'string') ? operation.name : '';
  if (operationName === '') {
    return {
      answer: unusableAnswer({
        context,
        label,
        said: 'the Google Cloud write answer carried an operation with no name',
      },),
    };
  }
  /**
   Path of the wait call: the zone's, the region's or the global one.
   */
  const collection = (zone === undefined)
    ? ((region === undefined) ? 'global' : `regions/${encodeURIComponent(region,)}`)
    : `zones/${encodeURIComponent(zone,)}`;
  /**
   Wait address of the operation named by the answer.
   */
  const waitPath = `/projects/${encodeURIComponent(project,)}/${collection}/operations/${encodeURIComponent(operationName,)}/wait`;
  /**
   Structure of one wait result before the error check.

   @param current - operation as last read

   @returns the done operation or the ending answer
   */
  function resultOf(current: Readonly<Record<string, unknown>>,): {
    readonly answer: GcloudAnswer
  } | {
    readonly kind: 'done';
    readonly operation: Readonly<Record<string, unknown>>
  } {
    if (isRecord(current.error,)) {
      return {
        answer: operationErrorAnswer({
          context,
          error: current.error,
          label,
        },),
      };
    }
    return {
      kind: 'done',
      operation: current,
    };
  }
  /**
   One poll of the wait call.

   @param current - operation as last read

   @param waited - whether the wait call has been made once, so every write is
   waited for by its own name even when the answer already says DONE

   @returns the wait's end

   @example
   ```ts
   await poll({ current: operation, waited: false });
   ```
   */
  async function poll({
    current,
    waited,
  }: {
    readonly current: Readonly<Record<string, unknown>>;
    readonly waited: boolean;
  },): Promise<{
    readonly answer: GcloudAnswer
  } | {
    readonly kind: 'done';
    readonly operation: Readonly<Record<string, unknown>>
  }> {
    if (waited && (current.status === DONE_STATUS))
      return resultOf(current,);
    if ((context.deadlineAt !== undefined) && (Date.now() >= context.deadlineAt)) {
      return {
        answer: timedOutAnswer({
          deadlineEnded: true,
          ...((context.deadlineMs === undefined) ? {} : { deadlineMs: context.deadlineMs, }),
        },),
      };
    }
    /**
     Response of this wait call.
     */
    const read = await requestUrl({
      context,
      label,
      method: 'POST',
      url: `${context.baseUrl}${waitPath}`,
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
    /**
     Operation this wait call answered.
     */
    const next = isRecord(read.value,) ? read.value : current;
    if (next.status === DONE_STATUS)
      return resultOf(next,);
    await wait(OPERATION_POLL_MS,);
    return await poll({
      current: next,
      waited: true,
    },);
  }
  return await poll({
    current: operation,
    waited: false,
  },);
}

//endregion Waiting
