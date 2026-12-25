/**
 The cut-call records a report reserve or turn cap puts in the summary, and the key that tells one open call from another across
 looks so a call whose abort has not ended cannot be cut twice.

 @module
 */

import type { CutCall, } from './driver-types.ts';
import type { OpenToolCall, } from './tool-call-times-of-a-feed.ts';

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
