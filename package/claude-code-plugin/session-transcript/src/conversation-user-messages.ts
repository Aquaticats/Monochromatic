/**
 Appending of user messages, compaction summaries and tool results, including
 joining each result to its tool call and reading saved result files.

 @module
 */

import {
  blocksOfMessage,
  isCompactSummaryRecord,
  messageOfRecord,
  NO_MESSAGE,
} from './conversation-record-reading.ts';
import {
  countUnsupportedBlock,
  isString,
  userMessageFromOf,
  userMessageOf,
  type MessageBuildState,
} from './conversation-message-state.ts';
import {
  NO_RESULT_FILE_REFERENCE,
  extractResultFileReference,
  readSavedToolResult,
  toolResultContentText,
} from './conversation-tool-results.ts';
import type {
  CompactionSummaryMessage,
  ToolResult,
} from './conversation-types.ts';
import type {
  SessionMessage,
  UserRecord,
} from './record-types.ts';

/**
 Collects the text of a message body, whether string or text blocks.

 @param message - message body of a summary record

 @returns message text

 @example
 ```ts
 messageTextOf({ content: 'summary text' }); // 'summary text'
 ```
 */
function messageTextOf(message: SessionMessage,): string {
  if (isString(message.content,)) return message.content;
  /**
   Text pieces collected from text blocks.
   */
  const pieces: string[] = [];
  for (const block of blocksOfMessage(message,)) {
    if (isString(block.text,)) pieces.push(block.text,);
  }
  return pieces.join('\n',);
}

/**
 Joins one tool result block to its tool call, reading a saved result file when the record names one.

 @param block - tool_result content block of a user record

 @param state - mutable build state

 @example
 ```ts
 await appendToolResultBlock({ block, state });
 ```
 */
async function appendToolResultBlock({
  block,
  recordUuid,
  state,
}: {
  readonly block: Readonly<{
    readonly tool_use_id?: string;
    readonly content?: unknown;
  }>;
  readonly recordUuid?: string;
  readonly state: MessageBuildState;
},): Promise<void> {
  /**
   Tool use identifier the result names, or undefined when it carried none.
   */
  const toolUseId = (isString(block.tool_use_id,) && (block.tool_use_id
    .length
    > 0))
    ? block.tool_use_id
    : undefined;
  /**
   Result text the record itself holds.
   */
  const recordText = toolResultContentText({ content: block.content, },);
  /**
   Saved result file reference read from the record text, or the absence sentinel.
   */
  const reference = extractResultFileReference({ text: recordText, },);
  /**
   Result joined to the tool call message, filled below.
   */
  const result: { value?: ToolResult } = {};
  if (reference === NO_RESULT_FILE_REFERENCE) {
    result.value = {
      kind: 'inline',
      text: recordText,
    };
  }
  else {
    /**
     Outcome of reading the saved result file.
     */
    const read = await readSavedToolResult({
      transcriptPath: state.transcriptPath,
      reference,
      recordText,
      ...(toolUseId === undefined ? {} : { toolUseId, }),
      logger: state.log,
    },);
    result.value = read.result;
    if (read.skipped !== undefined) state.skipped
      .push(read.skipped,);
  }
  if (toolUseId === undefined) {
    state.log
      .warn('skipping a tool_result block without a tool_use_id',);
    state.skipped
      .push({ reason: 'tool-result-without-call', },);
    return;
  }
  /**
   Index in the message list of the tool call this result answers.
   */
  const callIndex = state.callIndexByToolUseId
    .get(toolUseId,);
  if (callIndex === undefined) {
    state.log
      .warn(`skipping a tool result whose tool call is not in the selected context: ${toolUseId}`,);
    state.skipped
      .push({
        reason: 'tool-result-without-call',
        toolUseId,
      },);
    return;
  }
  /**
   Message at the call index before the result is joined.
   */
  const existing = state.messages[callIndex];
  if ((existing === undefined)
    || (existing.kind !== 'tool-call')
    || (result.value === undefined)) {
    return;
  }
  state.messages[callIndex] = {
    ...existing,
    result: result.value,
  };
  if (recordUuid !== undefined) {
    /**
     Existing call indexes already recorded for this result record.
     */
    const indexes = state.callIndexesByResultRecordUuid
      .get(recordUuid,)
      ?? [];
    if (!indexes.includes(callIndex,)) indexes.push(callIndex,);
    state.callIndexesByResultRecordUuid
      .set(
      recordUuid,
      indexes,
      );
  }
}

/**
 Appends the messages of one user record, including the compaction summary and tool results.

 @param record - user record on the conversation chain

 @param state - mutable build state

 @example
 ```ts
 await appendUserRecord({ record, state });
 ```
 */
async function appendUserRecord({
  record,
  state,
}: {
  readonly record: UserRecord;
  readonly state: MessageBuildState;
},): Promise<void> {
  /**
   Message body of the user record or the absence sentinel.
   */
  const message = messageOfRecord(record,);
  if (isCompactSummaryRecord(record,)) {
    /**
     Compaction summary message leading the selected context.
     */
    const summaryMessage: CompactionSummaryMessage = {
      kind: 'compaction-summary',
      text: message === NO_MESSAGE ? '' : messageTextOf(message,),
      from: 'compaction-summary',
    };
    state.messages
      .push(summaryMessage,);
    return;
  }
  if (message === NO_MESSAGE) return;
  /**
   Whether the source record carried `isMeta: true`.
   */
  const isMeta = record.isMeta === true;
  /**
   Provenance label the record supports.
   */
  const from = userMessageFromOf(record,);
  if (isString(message.content,)) {
    state.messages
      .push(userMessageOf({
        text: message.content,
        from,
        isMeta,
      },),);
    return;
  }
  for (const block of blocksOfMessage(message,)) {
    if (block.type === 'text') {
      if (isString(block.text,)) {
        state.messages
          .push(userMessageOf({
            text: block.text,
            from,
            isMeta,
          },),);
      }
      continue;
    }
    if (block.type === 'tool_result') {
      if (isString(block.tool_use_id,)
        && state.scriptToolUseIds
          .has(block.tool_use_id,)) {
        state.omittedScriptResultCount += 1;
        continue;
      }
      /* oxlint-disable-next-line eslint/no-await-in-loop -- each result file read finishes before the next block's message position is chosen. */
      await appendToolResultBlock({
        block,
        ...(isString(record.uuid,) ? { recordUuid: record.uuid, } : {}),
        state,
      },);
      continue;
    }
    countUnsupportedBlock({
      state,
      blockType: isString(block.type,) ? block.type : 'untyped',
    },);
  }
}

export {
  appendToolResultBlock,
  appendUserRecord,
  messageTextOf,
};
