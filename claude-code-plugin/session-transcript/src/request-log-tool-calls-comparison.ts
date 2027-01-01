/**
 Comparison of the tool calls a request sent against the tool calls the
 conversation layer returned, by identifier and order, with harness-added
 `Poll` calls separated from unexplained missing calls.
 
 @module
 */

import type { RequestToolCall, } from './api-request-blocks.ts';
import type { ConversationMessage, } from './conversation-types.ts';
import type {
  DisagreementKind,
  ToolCallsComparison,
} from './request-log-comparison-types.ts';

/**
 Prefix of a `Poll` call identifier the harness adds to a reply without a
 transcript record for the call.
 */
const HARNESS_ADDED_CALL_ID_PREFIX = 'poll_';

/**
 Result of comparing tool calls.
 */
type ComparedToolCalls = Readonly<{
  /**
   Counts and order verdict for the report.
   */
  readonly report: ToolCallsComparison;
  /**
   Identifiers of missing request calls the harness added.
   */
  readonly harnessAddedIds: ReadonlySet<string>;
  /**
   Disagreement kinds met by tool calls.
   */
  readonly disagreementKinds: readonly DisagreementKind[];
}>;

/**
 Compares two identifier lists element by element.

 @param left - first identifier list

 @param right - second identifier list

 @returns whether both lists hold the same identifiers in the same order
 */
function sameIdOrder({
  left,
  right,
}: {
  readonly left: readonly string[];
  readonly right: readonly string[];
}): boolean {
  if (left.length !== right.length) return false;
  return left.every(function idEquals(
    id,
    index,
  ) {
    return id === right[index];
  },);
}

/**
 Compares request tool calls with returned tool calls.

 @param requestCalls - tool call blocks the request sent

 @param messages - messages the conversation layer returned

 @returns tool call counts, harness-added identifiers and disagreement kinds

 @example
 ```ts
 const compared = compareRequestToolCalls({ requestCalls, messages });
 ```
 */
function compareRequestToolCalls({
  requestCalls,
  messages,
}: {
  readonly requestCalls: readonly RequestToolCall[];
  readonly messages: readonly ConversationMessage[];
}): ComparedToolCalls {
  /**
   Returned messages that are tool calls.
   */
  const parserCalls = messages.filter(function isToolCall(message,): message is Extract<ConversationMessage, { readonly kind: 'tool-call'; }> {
    return message.kind === 'tool-call';
  },);
  /**
   Request call identifiers in call order.
   */
  const requestIds = requestCalls.map(function idOf(call,) {
    return call.id;
  },);
  /**
   Returned call identifiers in returned order.
   */
  const parserIds: string[] = [];
  for (const call of parserCalls) {
    if (((typeof call.toolUseId) === 'string') && (call.toolUseId
      .length
      > 0)) {
      parserIds.push(call.toolUseId,);
    }
  }
  /**
   Request identifiers the layer returned.
   */
  const requestIdSet = new Set(requestIds,);
  /**
   Returned identifiers the request holds.
   */
  const parserIdSet = new Set(parserIds,);
  /**
   Request identifiers absent from returned calls.
   */
  const missingIds = requestIds.filter(function isMissing(id,) {
    return !parserIdSet.has(id,);
  },);
  /**
   Returned identifiers absent from request calls.
   */
  const extraIds = parserIds.filter(function isExtra(id,) {
    return !requestIdSet.has(id,);
  },);
  /**
   Missing request calls the harness added without a transcript record.
   */
  const harnessAddedIds = new Set(missingIds.filter(function isHarnessAdded(id,) {
    return id.startsWith(HARNESS_ADDED_CALL_ID_PREFIX,);
  },),);
  /**
   Missing request calls that are not harness-added Poll calls.
   */
  const unexplainedMissing = missingIds.filter(function isUnexplained(id,) {
    return !harnessAddedIds.has(id,);
  },);
  /**
   Returned calls a script made, by `madeBy` or a `repl_` identifier.
   */
  const scriptMadeCount = parserCalls.filter(function isScriptMade(call,) {
    if (call.madeBy === 'other') return true;
    return ((typeof call.toolUseId) === 'string')
      && call.toolUseId
        .startsWith('repl_',);
  },)
    .length;
  /**
   Request identifiers without the harness-added calls.
   */
  const recordedRequestIds = requestIds.filter(function isRecorded(id,) {
    return !harnessAddedIds.has(id,);
  },);
  /**
   Whether recorded request calls and returned calls agree in order.
   */
  const recordedOrderAgrees = sameIdOrder({
    left: recordedRequestIds,
    right: parserIds,
  },);
  /**
   Whether the full request and returned lists agree in identifier and order.
   */
  const sameOrder = sameIdOrder({
    left: requestIds,
    right: parserIds,
  },);
  /**
   Disagreement kinds found among tool calls.
   */
  const disagreementKinds: DisagreementKind[] = [];
  if (unexplainedMissing.length > 0) disagreementKinds.push('tool-call-missing',);
  if (extraIds.length > 0) disagreementKinds.push('tool-call-extra',);
  if (scriptMadeCount > 0) disagreementKinds.push('tool-call-made-by-a-script',);
  if (!recordedOrderAgrees) disagreementKinds.push('tool-call-order',);
  return {
    report: {
      inRequest: requestIds.length,
      inParser: parserIds.length,
      inRequestMissingFromParser: missingIds.length,
      inParserNotInRequest: extraIds.length,
      parserCallsMadeByAScript: scriptMadeCount,
      sameOrder,
    },
    harnessAddedIds,
    disagreementKinds,
  };
}

export type { ComparedToolCalls, };

export { HARNESS_ADDED_CALL_ID_PREFIX, };
export { compareRequestToolCalls, };
