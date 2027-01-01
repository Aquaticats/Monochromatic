/**
 Comparison of what the conversation layer returns for a session file against
 one request of that file's own request log: counts, kinds and verdict only,
 with no session text.
 
 @module
 */

import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

import {
  flattenRequestBlocks,
  requestContextTextsOf,
  requestModelTextsOf,
  requestTextCorpusOf,
  requestThinkingTextsOf,
  requestToolCallsOf,
  requestToolResultsOf,
} from './api-request-blocks.ts';
import {
  NO_COMPACTION_BOUNDARY,
  NO_COMPARABLE_REQUEST,
  NO_END_RECORD,
  conversationEndRecordBefore,
  latestCompactionBoundaryBefore,
  readLineRecords,
  messagesOfRequest,
  replayApiRequests,
  selectComparableRequest,
  type RequestSelector,
} from './api-request-log-reading.ts';
import type { ConversationSkip, } from './conversation-types.ts';
import { silentLogger, } from './diagnostic-logger.ts';
import type {
  DisagreementKind,
  RequestLogComparisonReport,
} from './request-log-comparison-types.ts';
import { compareOwnerLabels, } from './request-log-owner-comparison.ts';
import {
  compareContextTexts,
  compareExtraTexts,
  compareThinkingAndModelTexts,
} from './request-log-texts-comparison.ts';
import { compareRequestToolCalls, } from './request-log-tool-calls-comparison.ts';
import { compareRequestToolResults, } from './request-log-tool-results-comparison.ts';
import { readConversationContext, } from './read-conversation-context.ts';

/**
 Options for comparing the conversation layer with one logged request.
 */
type CompareSessionTranscriptOptions = Readonly<{
  /**
   Session file to read.
   */
  readonly transcriptPath: string;
  /**
   Which logged request to compare.
   */
  readonly selector: RequestSelector;
  /**
   Logger receiving reader warnings; silent by default so no session identifier reaches output.
   */
  readonly logger?: Logger;
}>;

/**
 Counts conversation-layer skips by reason without carrying their identifiers.

 @param skipped - skips the layer reported

 @returns counts by skip reason

 @example
 ```ts
 countLayerSkips({ skipped: [{ reason: 'unreadable-line', count: 2 }] }); // { 'unreadable-line': 2 }
 ```
 */
function countLayerSkips({ skipped, }: {
  readonly skipped: readonly ConversationSkip[];
},): Readonly<Record<string, number>> {
  /**
   Counts by reason string.
   */
  const counts: Record<string, number> = {};
  for (const skip of skipped) {
    /**
     Number this skip adds under its reason.
     */
    const add = (('count' in skip) && ((typeof skip.count) === 'number'))
      ? skip.count
      : 1;
    counts[skip.reason] = (counts[skip.reason] ?? 0) + add;
  }
  return counts;
}

/**
 Compares the conversation layer with one request of the session file's log.

 @param transcriptPath - session file to read

 @param selector - which logged request to compare

 @param logger - receiver for reader warnings; silent by default

 @returns counts, kinds and verdict, or a plain no-comparable report

 @throws Error when the session file cannot be read

 @example
 ```ts
 const report = await compareSessionTranscriptAgainstRequestLog({ transcriptPath: '/session.jsonl', selector: 'latest' });
 ```
 */
async function compareSessionTranscriptAgainstRequestLog({
  transcriptPath,
  selector,
  logger = silentLogger,
}: CompareSessionTranscriptOptions,): Promise<RequestLogComparisonReport> {
  /**
   Known records with physical line numbers.
   */
  const records = await readLineRecords({
    transcriptPath,
    logger,
  },);
  /**
   Replayed requests in file order.
   */
  const requests = replayApiRequests({ records, },);
  /**
   Count of requests whose every message has a blob.
   */
  const comparableRequestCount = requests.filter(function isComplete(request,) {
    return request.complete;
  },)
    .length;
  if (requests.length === 0) {
    return {
      status: 'no-request-log',
      selector,
      message: 'No request of the session file can be compared: the file holds no api-request records.',
      apiRequestCount: 0,
      comparableRequestCount,
    };
  }
  /**
   Latest compaction boundary in the file, for selection.
   */
  const selectionBoundary = latestCompactionBoundaryBefore({
    records,
    beforeLine: Number.POSITIVE_INFINITY,
  },);
  /**
   Chosen comparable request, when one matches the selector.
   */
  const chosen = selectComparableRequest({
    requests,
    boundary: selectionBoundary,
    selector,
  },);
  if (chosen === NO_COMPARABLE_REQUEST) {
    return {
      status: 'no-comparable-request',
      selector,
      message: (comparableRequestCount === 0)
        ? 'No request of the session file can be compared: every replayed request names a message hash with no api-request-blob record.'
        : `No request of the session file can be compared for selector ${selector}: ${comparableRequestCount} requests are comparable under another selection.`,
      apiRequestCount: requests.length,
      comparableRequestCount,
    };
  }
  /**
   Newest conversation record written before the chosen request.
   */
  const endRecord = conversationEndRecordBefore({
    records,
    beforeLine: chosen.line,
  },);
  /**
   Messages and skips the conversation layer returned.
   */
  const layer = ((endRecord !== NO_END_RECORD) && ((typeof endRecord.record
    .uuid) === 'string'))
    ? await readConversationContext({
      transcriptPath,
      endRecordUuid: endRecord.record
        .uuid,
      logger,
    },)
    : {
      messages: [],
      skipped: [] as readonly ConversationSkip[],
    };
  /**
   Messages of the one request compared.
   */
  const requestMessages = messagesOfRequest({
    records,
    line: chosen.line,
  },);
  /**
   Flattened content blocks of the replayed request.
   */
  const blocks = flattenRequestBlocks({ messages: requestMessages, },);
  /**
   Tool call comparison.
   */
  const toolCalls = compareRequestToolCalls({
    requestCalls: requestToolCallsOf({ blocks, },),
    messages: layer.messages,
  },);
  /**
   Tool result comparison.
   */
  const toolResults = compareRequestToolResults({
    requestResults: requestToolResultsOf({ blocks, },),
    messages: layer.messages,
    harnessAddedIds: toolCalls.harnessAddedIds,
  },);
  /**
   Thinking and model text comparison.
   */
  const thinkingAndModel = compareThinkingAndModelTexts({
    requestThinkingTexts: requestThinkingTextsOf({ blocks, },),
    requestModelTexts: requestModelTextsOf({ blocks, },),
    messages: layer.messages,
  },);
  /**
   User- and system-role text comparison.
   */
  const contextTexts = compareContextTexts({
    requestContextTexts: requestContextTextsOf({ blocks, },),
    messages: layer.messages,
  },);
  /**
   Returned text comparison.
   */
  const extraTexts = compareExtraTexts({
    requestTextCorpus: requestTextCorpusOf({ blocks, },),
    messages: layer.messages,
  },);
  /**
   Latest compaction boundary before the chosen request.
   */
  const contextBoundary = latestCompactionBoundaryBefore({
    records,
    beforeLine: chosen.line,
  },);
  /**
   Owner provenance comparison.
   */
  const owner = compareOwnerLabels({
    records,
    requestLine: chosen.line,
    boundary: contextBoundary,
    messages: layer.messages,
  },);
  /**
   All disagreement kinds found.
   */
  const disagreementKinds: readonly DisagreementKind[] = [
    ...toolCalls.disagreementKinds,
    ...toolResults.disagreementKinds,
    ...thinkingAndModel.disagreementKinds,
    ...contextTexts.disagreementKinds,
    ...extraTexts.disagreementKinds,
    ...owner.disagreementKinds,
  ];
  return {
    status: disagreementKinds.length === 0 ? 'agreement' : 'disagreement',
    selector,
    requestLine: chosen.line,
    requestMessageCount: requestMessages.length,
    parserMessageCount: layer.messages
      .length,
    ...(contextBoundary === NO_COMPACTION_BOUNDARY ? {} : { compactionBoundaryLine: contextBoundary.line, }),
    ...(endRecord === NO_END_RECORD ? {} : { endRecordLine: endRecord.line, }),
    toolCalls: toolCalls.report,
    harnessAdded: {
      calls: toolCalls.harnessAddedIds
        .size,
      textHeldByTheParser: toolResults.harnessTextHeldCount,
    },
    toolResults: toolResults.report,
    thinking: thinkingAndModel.thinking,
    modelText: thinkingAndModel.modelText,
    texts: contextTexts.report,
    extraTexts: extraTexts.report,
    who: owner.report,
    layerSkips: countLayerSkips({ skipped: layer.skipped, },),
    disagreementKinds,
  };
}

export type { CompareSessionTranscriptOptions, };

export {
  compareSessionTranscriptAgainstRequestLog,
  countLayerSkips,
};
