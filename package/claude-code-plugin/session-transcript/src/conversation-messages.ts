/**
 Turning selected session records into the ordered messages the worker's context
 holds: owner messages, model thinking and text kept apart, tool calls joined to
 their results, the compaction summary, project instructions and other
 attachments.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

import {
  appendAssistantRecord,
  appendAttachmentRecord,
  appendQueueOperationRecord,
} from './conversation-assistant-and-attachment-messages.ts';
import type { MessageBuildState, } from './conversation-message-state.ts';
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
   Mutable build state collected into the returned arrays.
   */
  const state: MessageBuildState = {
    transcriptPath,
    log,
    messages: [],
    callIndexByToolUseId: new Map<string, number>(),
    skipped: [],
    unsupportedBlockCounts: new Map<string, number>(),
  };
  for (const record of records) {
    if (record.type === 'assistant') {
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
    if (record.type === 'queue-operation') {
      appendQueueOperationRecord({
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
      continue;
    }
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
