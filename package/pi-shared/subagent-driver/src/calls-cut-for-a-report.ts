/**
 The cut-call records a report reserve or turn cap puts in the summary, the key that tells one open call from another across
 looks so a call whose abort has not ended cannot be cut twice, and the abort that ends the calls before the report is asked for.

 @module
 */

import type { CutCall, } from './driver-types.ts';
import {
  outcomeTextOf,
  takenByPi,
} from './pi-answer-outcome.ts';
import type { OpenToolCall, } from './tool-call-times-of-a-feed.ts';
import type { WatchRequest, } from './watch-request.ts';

/**
 Builds the cut-call records the summary carries from the calls Pi still holds open.

 @param open - the calls Pi still holds open, oldest first

 @param elapsed - how long the run has lasted on the record's clock

 @returns one cut call per open call, oldest first

 @example
 ```ts
 const calls = cutCallsOf({ open: [], elapsed: 0, });
 ```
 */
export function cutCallsOf({
  open,
  elapsed,
}: {
  readonly open: readonly OpenToolCall[];
  readonly elapsed: number;
},): readonly CutCall[] {
  return open.map(function cutCallOf(call,) {
    return {
      tool: call.tool,
      ...(call.toolCallId === undefined ? {} : { toolCallId: call.toolCallId, }),
      ...(call.command === undefined ? {} : { command: call.command, }),
      argumentsPreview: call.argumentsPreview,
      openMilliseconds: Math.max(
        0,
        elapsed - call.startedMilliseconds,
      ),
    };
  },);
}

/**
 The key that tells one open call from another across looks, so a call whose abort has not ended cannot be cut twice.

 @param call - the open call

 @returns a key for that call

 @example
 ```ts
 const key = keyOfCall({ tool: 'bash', startedMilliseconds: 1, argumentsPreview: '', });
 ```
 */
export function keyOfCall(call: OpenToolCall,): string {
  return `${call.tool}${
    (call.toolCallId === undefined)
      ? `:${String(call.startedMilliseconds,)}`
      : `:${call.toolCallId}`
  }`;
}

/**
 Aborts the calls a report prompt cut and records the abort, when any call was cut.

 @param watch - the watch of the run

 @param calls - the calls cut for the report

 @param abortKind - feed kind of the abort line

 @param deadline - when the wait for the abort's answer must be over

 @example
 ```ts
 await abortCutCalls({ watch, calls: [], abortKind: 'call_cut_abort', deadline: Date.now(), });
 ```
 */
export async function abortCutCalls({
  watch,
  calls,
  abortKind,
  deadline,
}: {
  readonly watch: WatchRequest;
  readonly calls: readonly CutCall[];
  readonly abortKind: string;
  readonly deadline: number;
},): Promise<void> {
  if (calls.length === 0) {
    return;
  }
  /**
   Pi's answer to the abort, which ends the call before the report is asked for.
   */
  const aborted = await watch.connection
    .send({
      command: { type: 'abort', },
      deadline,
    },);
  watch.record
    .note({
      kind: abortKind,
      success: takenByPi(aborted,),
      error: outcomeTextOf(aborted,),
    },);
}
