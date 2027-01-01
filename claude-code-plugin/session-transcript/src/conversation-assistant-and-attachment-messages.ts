/**
 Appending of assistant, attachment and script-result messages to a
 conversation build.

 @module
 */

import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import {
  blocksOfMessage,
  messageOfRecord,
  NO_MESSAGE,
} from './conversation-record-reading.ts';
import {
  NO_ORIGIN_KIND,
  NO_POLL_EVENTS,
  countUnsupportedBlock,
  isString,
  originKindOf,
  pollEventsFromAttachmentOf,
  renderedTextOf,
  type MessageBuildState,
} from './conversation-message-state.ts';
import type {
  AttachmentMessage,
  EncryptedToolResult,
  ModelTextMessage,
  ModelThinkingMessage,
  PollEventsFromAttachment,
  ProjectInstructionsMessage,
  ToolCallMessage,
} from './conversation-types.ts';
import type {
  AssistantRecord,
  AttachmentRecord,
} from './record-types.ts';

/**
 Appends the encrypted result of an `advisor_tool_result` block to its call.

 @param block - `advisor_tool_result` content block

 @param state - mutable build state

 @example
 ```ts
 appendAdvisorToolResultBlock({ block, state });
 ```
 */
function appendAdvisorToolResultBlock({
  block,
  state,
}: {
  readonly block: Readonly<{
    readonly tool_use_id?: string;
    readonly content?: unknown;
  }>;
  readonly state: MessageBuildState;
},): void {
  /**
   Tool use identifier the encrypted result answers.
   */
  const toolUseId = (isString(block.tool_use_id,) && (block.tool_use_id
    .length
    > 0))
    ? block.tool_use_id
    : undefined;
  if (toolUseId === undefined) {
    state.log
      .warn('skipping an advisor_tool_result block without a tool_use_id',);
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
      .warn(`skipping an advisor tool result whose call is not in the selected context: ${toolUseId}`,);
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
  if ((existing === undefined) || (existing.kind !== 'tool-call')) return;
  /**
   Encrypted result payload when it is a record.
   */
  const content = isRecord(block.content,) ? block.content : undefined;
  /**
   Content type string the encrypted result named, when it named one.
   */
  const contentType = ((content !== undefined) && isString(content.type,))
    ? content.type
    : undefined;
  /**
   Encrypted result joined to the call, stating that it cannot be read.
   */
  const result: EncryptedToolResult = {
    kind: 'encrypted',
    text: 'Encrypted tool result cannot be read',
    ...(contentType === undefined ? {} : { contentType, }),
  };
  state.messages[callIndex] = {
    ...existing,
    result,
  };
}

/**
 Appends the messages of one assistant record.

 @param record - assistant record on the conversation chain

 @param state - mutable build state

 @example
 ```ts
 appendAssistantRecord({ record, state });
 ```
 */
function appendAssistantRecord({
  record,
  state,
}: {
  readonly record: AssistantRecord;
  readonly state: MessageBuildState;
},): void {
  /**
   Message body of the assistant record or the absence sentinel.
   */
  const message = messageOfRecord(record,);
  if (message === NO_MESSAGE) return;
  if ((record.type === 'assistant') && isString(message.content,)) {
    /**
     Assistant message carrying a plain string content.
     */
    const textMessage: ModelTextMessage = {
      kind: 'model-text',
      text: message.content,
    };
    state.messages
      .push(textMessage,);
    return;
  }
  for (const block of blocksOfMessage(message,)) {
    if (block.type === 'thinking') {
      if (isString(block.thinking,)) {
        /**
         Thinking text of this reasoning block.
         */
        const thinkingMessage: ModelThinkingMessage = {
          kind: 'model-thinking',
          text: block.thinking,
        };
        state.messages
          .push(thinkingMessage,);
      }
      continue;
    }
    if (block.type === 'text') {
      if (isString(block.text,)) {
        /**
         Visible text of this text block.
         */
        const textMessage: ModelTextMessage = {
          kind: 'model-text',
          text: block.text,
        };
        state.messages
          .push(textMessage,);
      }
      continue;
    }
    if ((block.type === 'tool_use') || (block.type === 'server_tool_use')) {
      if (!isString(block.name,)) {
        state.log
          .warn('skipping a tool call block without a string tool name',);
        countUnsupportedBlock({
          state,
          blockType: 'tool_use-without-name',
        },);
        continue;
      }
      /**
       Tool use identifier of this call, or undefined when the block carried none.
       */
      const toolUseId = (isString(block.id,) && (block.id
        .length
        > 0))
        ? block.id
        : undefined;
      if ((toolUseId !== undefined)
        && state.callIndexByToolUseId
          .has(toolUseId,)) {
        state.log
          .debug(`tool call ${toolUseId} is already in the conversation; keeping the first record`,);
        continue;
      }
      /**
       Tool call message with its name, input and maker.
       */
      const toolCall: ToolCallMessage = {
        kind: 'tool-call',
        name: block.name,
        input: block.input,
        ...(toolUseId === undefined ? {} : { toolUseId, }),
        ...(isString(record.madeBy,) ? { madeBy: record.madeBy, } : {}),
      };
      state.messages
        .push(toolCall,);
      if (toolUseId !== undefined) {
        /**
         Index of the tool call just appended.
         */
        const callIndex = state.messages
          .length
          - 1;
        state.callIndexByToolUseId
          .set(
          toolUseId,
          callIndex,
          );
      }
      continue;
    }
    if (block.type === 'advisor_tool_result') {
      appendAdvisorToolResultBlock({
        block,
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

/**
 Sentinel standing for an attachment record whose payload is not an object.
 */
const NO_ATTACHMENT_PAYLOAD: unique symbol = Symbol('Attachment payload is not a record object',);

/**
 Appends one attachment record's message when it carries a rendered form.

 A `poll_events` attachment without `pollCall` waits to join the result record
 its parent link names. An attachment without `rendered` is left out of the
 messages.

 @param record - attachment record on the conversation chain

 @param state - mutable build state

 @example
 ```ts
 appendAttachmentRecord({ record, state });
 ```
 */
function appendAttachmentRecord({
  record,
  state,
}: {
  readonly record: AttachmentRecord;
  readonly state: MessageBuildState;
},): void {
  /**
   Attachment payload when it is a record.
   */
  const attachment = isRecord(record.attachment,) ? record.attachment : NO_ATTACHMENT_PAYLOAD;
  /**
   Attachment type string the payload named, when it named one.
   */
  const attachmentType = ((attachment !== NO_ATTACHMENT_PAYLOAD) && isString(attachment.type,))
    ? attachment.type
    : undefined;
  if ((attachmentType === 'poll_events')
    && (attachment !== NO_ATTACHMENT_PAYLOAD)
    && (attachment.pollCall === undefined)
    && isString(record.parentUuid,)
    && (record.parentUuid
      .length
      > 0)) {
    /**
     Poll event field built from the attachment payload, or the no-envelopes sentinel.
     */
    const pollEvents = pollEventsFromAttachmentOf({
      attachment,
      ...(isString(record.uuid,) ? { attachmentUuid: record.uuid, } : {}),
    },);
    if (pollEvents !== NO_POLL_EVENTS) {
      state.pendingPollEvents
        .push({
          parentUuid: record.parentUuid,
          ...(pollEvents.attachmentUuid === undefined ? {} : { attachmentUuid: pollEvents.attachmentUuid, }),
          envelopes: pollEvents.envelopes,
        },);
    }
  }
  if (record.rendered === undefined) return;
  /**
   Role the attachment's rendered form was sent in, when the record named one.
   */
  const renderedRole = isString(record.renderedRole,) ? record.renderedRole : undefined;
  /**
   Origin kind the attachment payload states, when it states one.
   */
  const originKind = (attachment === NO_ATTACHMENT_PAYLOAD)
    ? NO_ORIGIN_KIND
    : originKindOf(attachment.origin,);
  /**
   Provenance label the attachment payload supports.
   */
  const from = originKind === NO_ORIGIN_KIND ? 'attachment' : originKind;
  /**
   Whether the attachment payload carried `isMeta: true`.
   */
  const isMeta = (attachment !== NO_ATTACHMENT_PAYLOAD) && (attachment.isMeta === true);
  if (attachmentType === 'instructions') {
    /**
     Loaded project instructions message from the attachment's rendered form.
     */
    const instructionsMessage: ProjectInstructionsMessage = {
      kind: 'project-instructions',
      text: renderedTextOf(record.rendered,),
      from,
      ...(renderedRole === undefined ? {} : { renderedRole, }),
      isMeta,
    };
    state.messages
      .push(instructionsMessage,);
    return;
  }
  /**
   Other attachment message carrying its type, rendered text and provenance.
   */
  const attachmentMessage: AttachmentMessage = {
    kind: 'attachment',
    ...(attachmentType === undefined ? {} : { attachmentType, }),
    text: renderedTextOf(record.rendered,),
    from,
    ...(renderedRole === undefined ? {} : { renderedRole, }),
    isMeta,
  };
  state.messages
    .push(attachmentMessage,);
}

/**
 Joins deferred poll-event attachments to the tool results their parent links name.

 A result record can name several tool calls; a call named `Poll` is chosen
 first, otherwise the only call from that result record.

 @param state - mutable build state whose messages and pending attachments were collected

 @example
 ```ts
 applyPendingPollEvents(state);
 ```
 */
function applyPendingPollEvents(state: MessageBuildState,): void {
  for (const pending of state.pendingPollEvents) {
    /**
     Tool call indexes whose results came from the parent result record.
     */
    const indexes = state.callIndexesByResultRecordUuid
      .get(pending.parentUuid,);
    if ((indexes === undefined) || (indexes.length === 0)) continue;
    /**
     Tool call indexes that still hold a call message.
     */
    const candidates: number[] = [];
    /**
     Index of a call named `Poll`, when one exists.
     */
    const poll: { index?: number; } = {};
    for (const index of indexes) {
      /**
       Message at this call index.
       */
      const message = state.messages[index];
      if ((message === undefined) || (message.kind !== 'tool-call')) continue;
      candidates.push(index,);
      if (message.name === 'Poll') {
        poll.index = index;
        break;
      }
    }
    /**
     Chosen tool call index, absent when no call or several non-Poll calls match.
     */
    const chosenIndex = poll.index
      ?? (candidates.length === 1 ? candidates[0] : undefined);
    if (chosenIndex === undefined) continue;
    /**
     Chosen tool call message before the poll events are attached.
     */
    const chosen = state.messages[chosenIndex];
    if ((chosen === undefined) || (chosen.kind !== 'tool-call')) continue;
    if ((chosen.result === undefined)
      || (chosen.result
        .kind
        !== 'inline')) continue;
    /**
     Poll events field carrying the attachment's envelopes.
     */
    const pollEvents: PollEventsFromAttachment = {
      source: 'attachment',
      ...(pending.attachmentUuid === undefined ? {} : { attachmentUuid: pending.attachmentUuid, }),
      envelopes: pending.envelopes,
    };
    state.messages[chosenIndex] = {
      ...chosen,
      result: {
        ...chosen.result,
        pollEventsFromAttachment: pollEvents,
      },
    };
  }
}

export {
  NO_ATTACHMENT_PAYLOAD,
  appendAdvisorToolResultBlock,
  appendAssistantRecord,
  appendAttachmentRecord,
  applyPendingPollEvents,
};
