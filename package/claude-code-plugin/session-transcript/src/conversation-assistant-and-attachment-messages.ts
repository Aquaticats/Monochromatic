/**
 Appending of assistant, attachment and queue-operation messages to a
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
  countUnsupportedBlock,
  instructionsTextOf,
  isString,
  ownerMessageOf,
  renderedTextOf,
  type MessageBuildState,
} from './conversation-message-state.ts';
import type {
  AttachmentMessage,
  ModelTextMessage,
  ModelThinkingMessage,
  ProjectInstructionsMessage,
  ToolCallMessage,
} from './conversation-types.ts';
import type {
  AssistantRecord,
  AttachmentRecord,
  QueueOperationRecord,
} from './record-types.ts';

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
    if (block.type === 'tool_use') {
      if (!isString(block.name,)) {
        state.log
          .warn('skipping a tool_use block without a string tool name',);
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
        > 0)) ? block.id : undefined;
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
 Appends one attachment record's message.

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
  if (attachmentType === 'instructions') {
    /**
     Loaded project instructions message.
     */
    const instructionsMessage: ProjectInstructionsMessage = {
      kind: 'project-instructions',
      text: attachment === NO_ATTACHMENT_PAYLOAD
        ? ''
        : instructionsTextOf({
          attachment,
          rendered: record.rendered,
        },),
    };
    state.messages
      .push(instructionsMessage,);
    return;
  }
  /**
   Other attachment message carrying its type and rendered text.
   */
  const attachmentMessage: AttachmentMessage = {
    kind: 'attachment',
    ...(attachmentType === undefined ? {} : { attachmentType, }),
    text: renderedTextOf(record.rendered,),
  };
  state.messages
    .push(attachmentMessage,);
}

/**
 Appends the owner message of a queue-operation record that enqueued content.

 @param record - queue-operation record on the conversation chain

 @param state - mutable build state

 @example
 ```ts
 appendQueueOperationRecord({ record, state });
 ```
 */
function appendQueueOperationRecord({
  record,
  state,
}: {
  readonly record: QueueOperationRecord;
  readonly state: MessageBuildState;
},): void {
  if (record.operation !== 'enqueue') return;
  if (!isString(record.content,)) return;
  state.messages
    .push(ownerMessageOf({
      text: record.content,
      delivery: 'mid-turn',
      isMeta: false,
    },),);
}

export {
  NO_ATTACHMENT_PAYLOAD,
  appendAssistantRecord,
  appendAttachmentRecord,
  appendQueueOperationRecord,
};
