/**
 Turning selected session records into the ordered messages the worker's context
 holds: user messages with record-derived provenance, model thinking and text
 kept apart, tool calls joined to their results, the compaction summary,
 rendered attachments with their role and origin, and poll events delivered
 beside their result.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

import {
  appendAssistantRecord,
  appendAttachmentRecord,
  applyPendingPollEvents,
} from './conversation-assistant-and-attachment-messages.ts';
import type { MessageBuildState, } from './conversation-message-state.ts';
import { toolUseIdsOfAssistantRecord, } from './conversation-record-reading.ts';
import { appendUserRecord, } from './conversation-user-messages.ts';
import type {
  ConversationMessage,
  ConversationSkip,
} from './conversation-types.ts';
import { diagnosticLogger, } from './diagnostic-logger.ts';
import type { KnownSessionRecord, } from './record-types.ts';

/**
 Options for building conversation messages from selected records.
 */
type BuildConversationMessagesOptions = Readonly<{
  /**
   Session file the records came from.
   */
  readonly transcriptPath: string;
  /**
   Selected records in conversation order.
   */
  readonly records: readonly KnownSessionRecord[];
  /**
   Logger receiving skips and missing-file warnings.
   */
  readonly logger?: Logger;
}>;

/**
 Messages and skips one build produced.
 */
type BuiltConversationMessages = Readonly<{
  /**
   Messages in conversation order.
   */
  readonly messages: readonly ConversationMessage[];
  /**
   Skips met while building messages.
   */
  readonly skipped: readonly ConversationSkip[];
}>;

/**
 Collects the assistant records a script made and the tool call identifiers they hold.

 @param records - selected records in conversation order

 @returns script tool call identifiers and count of omitted assistant records

 @example
 ```ts
 scriptCallsOfRecords({ records });
 ```
 */
function scriptCallsOfRecords({ records, }: {
  readonly records: readonly KnownSessionRecord[];
},): Readonly<{
  readonly toolUseIds: ReadonlySet<string>;
  readonly recordCount: number;
}> {
  /**
   Tool use identifiers of calls a script made.
   */
  const toolUseIds = new Set<string>();
  /**
   Count of assistant records marked `madeBy: other`.
   */
  const count = { value: 0, };
  for (const record of records) {
    if (record.type !== 'assistant') continue;
    if (record.madeBy !== 'other') continue;
    count.value += 1;
    for (const id of toolUseIdsOfAssistantRecord(record,)) toolUseIds.add(id,);
  }
  return {
    toolUseIds,
    recordCount: count.value,
  };
}

/**
 Builds conversation messages from selected records in conversation order.

 @param transcriptPath - session file the records came from

 @param records - selected records in conversation order

 @param logger - logger receiving skips and missing-file warnings

 @returns messages and skips one build produced

 @example
 ```ts
 const built = await buildConversationMessages({ transcriptPath: '/session.jsonl', records });
 ```
 */
async function buildConversationMessages({
  transcriptPath,
  records,
  logger = diagnosticLogger,
}: BuildConversationMessagesOptions,): Promise<BuiltConversationMessages> {
  /**
   Logger tagged for this message build.
   */
  const log = tagged({
    l: logger,
    tag: buildConversationMessages.name,
  },);
  /**
   Calls a script made in the selected records, whose calls and results are left out.
   */
  const scriptCalls = scriptCallsOfRecords({ records, },);
  /**
   Mutable build state collected into the returned arrays.
   */
  const state: MessageBuildState = {
    transcriptPath,
    log,
    messages: [],
    callIndexByToolUseId: new Map<string, number>(),
    callIndexesByResultRecordUuid: new Map<string, number[]>(),
    scriptToolUseIds: scriptCalls.toolUseIds,
    omittedScriptResultCount: 0,
    pendingPollEvents: [],
    skipped: [],
    unsupportedBlockCounts: new Map<string, number>(),
  };
  for (const record of records) {
    if (record.type === 'assistant') {
      if (record.madeBy === 'other') continue;
      appendAssistantRecord({
        record,
        state,
      },);
      continue;
    }
    if (record.type === 'attachment') {
      appendAttachmentRecord({
        record,
        state,
      },);
      continue;
    }
    if (record.type === 'user') {
      /* oxlint-disable-next-line eslint/no-await-in-loop -- each result file read finishes before the next record's message position is chosen. */
      await appendUserRecord({
        record,
        state,
      },);
    }
  }
  applyPendingPollEvents(state,);
  if ((scriptCalls.recordCount > 0) || (state.omittedScriptResultCount > 0)) {
    state.skipped
      .push({
        reason: 'script-made-tool-call',
        count: scriptCalls.recordCount,
        resultCount: state.omittedScriptResultCount,
      },);
  }
  for (const [blockType, count,] of state.unsupportedBlockCounts) {
    state.skipped
      .push({
        reason: 'unsupported-content-block',
        blockType,
        count,
      },);
  }
  log.debug(`built ${state.messages
    .length} conversation messages`,);
  return {
    messages: state.messages,
    skipped: state.skipped,
  };
}

export type {
  BuildConversationMessagesOptions,
  BuiltConversationMessages,
};

export { buildConversationMessages, };
