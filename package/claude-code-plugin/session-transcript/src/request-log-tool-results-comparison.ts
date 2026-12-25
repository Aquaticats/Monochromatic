/**
 Comparison of request tool results with the results the conversation layer
 joined to its calls: equal text, text held beside the result in attached
 events or queued notices, text inside the returned result payload, or a
 disagreement.
 
 @module
 */

import type { RequestToolResult, } from './api-request-blocks.ts';
import type {
  ConversationMessage,
  ToolCallMessage,
  ToolResult,
} from './conversation-types.ts';
import type {
  DisagreementKind,
  ToolResultsComparison,
} from './request-log-comparison-types.ts';
import {
  resultTextsWhoseLinesAreHeld,
  returnedTextIndex,
} from './request-log-text-matching.ts';

/**
 Result of comparing request tool results.
 */
type ComparedToolResults = Readonly<{
  /**
   Counts and classes for the report.
   */
  readonly report: ToolResultsComparison;
  /**
   Harness-added results whose request text returned events or notices hold.
   */
  readonly harnessTextHeldCount: number;
  /**
   Disagreement kinds met by tool results.
   */
  readonly disagreementKinds: readonly DisagreementKind[];
}>;

/**
 Reads the text field of a conversation message when it carries one.

 @param message - conversation message

 @returns message text, or empty string when the kind carries none

 @example
 ```ts
 messageTextOf({ message });
 ```
 */
function messageTextOf({ message, }: {
  readonly message: ConversationMessage;
},): string {
  /**
   Message viewed as a record to read its optional text field.
   */
  const record: Readonly<Record<string, unknown>> = { ...message, };
  /**
   Text field of the message record.
   */
  const {text} = record;
  return (((typeof text) === 'string') && (text.length > 0))
    ? text
    : '';
}

/**
 Collects the strings returned beside results: message texts and attached poll
 event envelopes.

 @param messages - messages the conversation layer returned

 @returns returned strings for line and substring membership checks

 @example
 ```ts
 const strings = returnedStringsOf({ messages });
 ```
 */
function returnedStringsOf({ messages, }: {
  readonly messages: readonly ConversationMessage[];
},): readonly string[] {
  /**
   Strings collected in message order.
   */
  const strings: string[] = [];
  for (const message of messages) {
    /**
     Visible or rendered text of this message, when it carries one.
     */
    const text = messageTextOf({ message, },);
    if (text.length > 0) strings.push(text,);
    if (message.kind !== 'tool-call') continue;
    /**
     Result joined to this call, when present.
     */
    const {result} = message;
    if ((result === undefined) || (result.kind !== 'inline')) continue;
    /**
     Poll events attached to the inline result, when present.
     */
    const pollEvents = result.pollEventsFromAttachment;
    if (pollEvents === undefined) continue;
    for (const envelope of pollEvents.envelopes) {
      strings.push(envelope,);
    }
  }
  return strings;
}

/**
 Reads the text a returned result holds, including a missing file's record text.

 @param result - returned result joined to a call, when any

 @returns result text, or empty string when absent

 @example
 ```ts
 resultTextOf({ result });
 ```
 */
function resultTextOf({ result, }: {
  readonly result?: ToolResult;
},): string {
  if (result === undefined) return '';
  if (result.kind === 'missing-file') return result.recordText;
  return result.text;
}

/**
 Serializes one returned tool result for substring checks.

 @param result - returned result joined to a call, when any

 @returns JSON text of the result, or empty string when absent

 @example
 ```ts
 serializedResultOf({ result });
 ```
 */
function serializedResultOf({ result, }: {
  readonly result?: ToolResult;
},): string {
  if (result === undefined) return '';
  return JSON.stringify(result,);
}

/**
 Compares request tool results with results joined to returned calls.

 @param requestResults - tool result blocks the request sent

 @param messages - messages the conversation layer returned

 @param harnessAddedIds - missing request calls the harness added

 @returns tool result counts, harness text count and disagreement kinds

 @example
 ```ts
 const compared = compareRequestToolResults({ requestResults, messages, harnessAddedIds });
 ```
 */
function compareRequestToolResults({
  requestResults,
  messages,
  harnessAddedIds,
}: {
  readonly requestResults: readonly RequestToolResult[];
  readonly messages: readonly ConversationMessage[];
  readonly harnessAddedIds: ReadonlySet<string>;
}): ComparedToolResults {
  /**
   Returned tool calls by tool use identifier.
   */
  const callsById = new Map<string, ToolCallMessage>();
  for (const message of messages) {
    if (message.kind !== 'tool-call') continue;
    if (((typeof message.toolUseId) !== 'string') || (message.toolUseId
      .length
      === 0)) continue;
    callsById.set(
      message.toolUseId,
      message,
    );
  }
  /**
   Index over all returned text and attached envelopes.
   */
  const returnedIndex = returnedTextIndex({ returnedStrings: returnedStringsOf({ messages, },), },);
  /**
   Results whose text only its lines can explain: a harness-added call's, which
   no returned call answers, and a Poll's that differs from the recorded one.
   Asked about together, so returned text is read once for all of them.
   */
  const askingLines = requestResults.filter(function needsLines(requestResult,) {
    /**
     Returned call answering this result, when present.
     */
    const call = (requestResult.toolUseId === undefined)
      ? undefined
      : callsById.get(requestResult.toolUseId,);
    if (call === undefined)
      return (requestResult.toolUseId !== undefined) && harnessAddedIds.has(requestResult.toolUseId,);
    return (call.name === 'Poll')
      && (resultTextOf(call.result === undefined ? {} : { result: call.result, },) !== requestResult.text);
  },);
  /**
   Whether every line of each such text is held.
   */
  const linesHeld = resultTextsWhoseLinesAreHeld({
    texts: askingLines.map(function textOf(requestResult,) {
      return requestResult.text;
    },),
    returnedLines: returnedIndex.returnedLines,
    returnedText: returnedIndex.returnedText,
  },);
  /**
   The results their lines explain.
   */
  const explainedByLines = new Set(askingLines.filter(function isHeld(
    _requestResult,
    index,
  ) {
    return linesHeld[index] === true;
  },),);
  /**
   Mutable counts collected into the report.
   */
  const counts = {
    equal: 0,
    eventsAndNotices: 0,
    insideResult: 0,
    different: 0,
    callMissing: 0,
    unexpectedCallMissing: 0,
    harnessTextHeld: 0,
  };
  for (const requestResult of requestResults) {
    /**
     Returned call answering this result, when present.
     */
    const call = (requestResult.toolUseId === undefined)
      ? undefined
      : callsById.get(requestResult.toolUseId,);
    /**
     Result joined to the returned call, when present.
     */
    const callResult = call?.result;
    if ((requestResult.kind === 'advisor_tool_result')
      && (callResult !== undefined)
      && (callResult.kind === 'encrypted')) {
      counts.equal += 1;
      continue;
    }
    if (call === undefined) {
      counts.callMissing += 1;
      /**
       Whether this missing call is a harness-added Poll call.
       */
      const harnessAdded = (requestResult.toolUseId !== undefined)
        && harnessAddedIds.has(requestResult.toolUseId,);
      if (!harnessAdded) {
        counts.unexpectedCallMissing += 1;
        continue;
      }
      if (explainedByLines.has(requestResult,)) {
        counts.harnessTextHeld += 1;
      }
      continue;
    }
    /**
     Request text the result block sent.
     */
    const wanted = requestResult.text;
    /**
     Result text the layer joined to the call.
     */
    const held = resultTextOf(callResult === undefined ? {} : { result: callResult, },);
    if (held === wanted) {
      counts.equal += 1;
      continue;
    }
    /**
     Whether the call is a Poll call whose request text may be held beside the record text.
     */
    const isPoll = call.name === 'Poll';
    if (isPoll && explainedByLines.has(requestResult,)) {
      counts.eventsAndNotices += 1;
      continue;
    }
    /**
     Serialized returned result, including attached poll events.
     */
    const serialized = serializedResultOf(callResult === undefined ? {} : { result: callResult, },);
    /**
     Request text with JSON string escapes removed for substring checks.
     */
    const escapedWanted = JSON.stringify(wanted,)
      .slice(
      1,
      -1,
      );
    if ((wanted.length > 0)
      && (held.includes(wanted,) || serialized.includes(escapedWanted,))) {
      counts.insideResult += 1;
      continue;
    }
    counts.different += 1;
  }
  /**
   Disagreement kinds met by results.
   */
  const disagreementKinds: DisagreementKind[] = [];
  if (counts.different > 0) disagreementKinds.push('tool-result-different',);
  if (counts.unexpectedCallMissing > 0) disagreementKinds.push('tool-result-call-missing',);
  return {
    report: {
      inRequest: requestResults.length,
      equal: counts.equal,
      heldBesideTheResult: counts.eventsAndNotices + counts.insideResult,
      heldBesideKinds: {
        eventsAndNotices: counts.eventsAndNotices,
        insideResult: counts.insideResult,
      },
      different: counts.different,
      callMissing: counts.callMissing,
      unexpectedCallMissing: counts.unexpectedCallMissing,
    },
    harnessTextHeldCount: counts.harnessTextHeld,
    disagreementKinds,
  };
}

export type { ComparedToolResults, };

export { compareRequestToolResults, };
export { messageTextOf, };
export {
  resultTextOf,
  serializedResultOf,
};
export { returnedStringsOf, };
