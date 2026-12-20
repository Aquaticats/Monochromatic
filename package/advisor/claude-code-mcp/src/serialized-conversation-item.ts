/**
 Framing of one parser conversation message as an ordered serialized item.

 Each item carries a header frame naming what the message is and who it is
 from, then the message content left unescaped between the item frames. Tool
 calls carry their input and joined result inside nested frames.

 @module
 */

import type { ConversationMessage, } from '@monochromatic-dev/claude-code-plugin-session-transcript/ts';

import { AdvisorSerializedConversationError, } from './serialized-conversation-error.ts';
import {
  FRAME_FIELD_ABSENT,
  frameLine,
  type FrameField,
} from './serialized-conversation-frame.ts';
import { renderToolCallItem, } from './serialized-conversation-tool-item.ts';
import type { SerializedConversationItem, } from './serialized-conversation-types.ts';

//region Public API

/**
 Build the framed item for one conversation message.

 @param message - message from the parser's conversation union

 @param messageIndex - one-based position of the message in conversation order

 @param frameNonce - nonce every frame line of this text carries

 @returns item text and the message identity it was built from

 @throws AdvisorSerializedConversationError when the message carries an unknown kind

 @example
 ```ts
 serializeConversationItem({ message, messageIndex: 1, frameNonce: 'nonce' });
 ```
 */
function serializeConversationItem({
  message,
  messageIndex,
  frameNonce,
}: {
  readonly message: ConversationMessage;
  readonly messageIndex: number;
  readonly frameNonce: string;
},): SerializedConversationItem {
  if (message.kind === 'tool-call') {
    return {
      text: renderToolCallItem({
        message,
        messageIndex,
        frameNonce,
      },),
      messageKind: message.kind,
      messageIndex,
    };
  }
  /**
   Header fields and content body for the simple message kinds.
   */
  const described = describeSimpleMessage({ message, },);
  return {
    text: [
      frameLine({
        tag: 'ITEM BEGIN',
        frameNonce,
        fields: [
          [
            'item',
            messageIndex,
          ],
          ...described.fields,
        ],
      },),
      message.text,
      frameLine({
        tag: 'ITEM END',
        frameNonce,
        fields: [[
          'item',
          messageIndex,
        ],],
      },),
    ].join('\n',),
    messageKind: message.kind,
    messageIndex,
  };
}

//endregion Public API

//region Simple message headers

/**
 Header fields for one message kind other than a tool call.

 @param message - conversation message other than a tool call

 @returns fixed header fields and no body for the item
 */
function describeSimpleMessage({
  message,
}: {
  readonly message: Exclude<ConversationMessage, { readonly kind: 'tool-call'; }>;
},): Readonly<{ readonly fields: readonly FrameField[]; }> {
  if (message.kind === 'user-message') {
    return {
      fields: [
        [
          'what',
          ownerOrUserRole({ message, },),
        ],
        [
          'kind',
          message.kind,
        ],
        [
          'from',
          message.from,
        ],
        [
          'isMeta',
          message.isMeta,
        ],
      ],
    };
  }
  if (message.kind === 'attachment') {
    return {
      fields: [
        [
          'what',
          'harness text',
        ],
        [
          'kind',
          message.kind,
        ],
        [
          'attachmentType',
          message.attachmentType ?? FRAME_FIELD_ABSENT,
        ],
        [
          'from',
          message.from,
        ],
        [
          'renderedRole',
          message.renderedRole ?? FRAME_FIELD_ABSENT,
        ],
        [
          'isMeta',
          message.isMeta,
        ],
      ],
    };
  }
  if (message.kind === 'project-instructions') {
    return {
      fields: [
        [
          'what',
          'project instructions',
        ],
        [
          'kind',
          message.kind,
        ],
        [
          'from',
          message.from,
        ],
        [
          'renderedRole',
          message.renderedRole ?? FRAME_FIELD_ABSENT,
        ],
        [
          'isMeta',
          message.isMeta,
        ],
      ],
    };
  }
  if (message.kind === 'compaction-summary') {
    return {
      fields: [
        [
          'what',
          'compaction summary',
        ],
        [
          'kind',
          message.kind,
        ],
        [
          'from',
          message.from,
        ],
      ],
    };
  }
  if (message.kind === 'model-thinking') {
    return {
      fields: [
        [
          'what',
          'model thinking',
        ],
        [
          'kind',
          message.kind,
        ],
      ],
    };
  }
  if (message.kind === 'model-text') {
    return {
      fields: [
        [
          'what',
          'model text',
        ],
        [
          'kind',
          message.kind,
        ],
      ],
    };
  }
  /**
   Kind text read from the unexpected message value.
   */
  const messageKind = readMessageKind(message as object,);
  throw new AdvisorSerializedConversationError({
    kind: 'unknown-message-kind',
    message: `advisor conversation: unsupported message kind ${JSON.stringify(messageKind,)}`,
  },);
}

/**
 Name who a user-role message is from in fixed words.

 @param message - user-role conversation message

 @returns `owner's words` for a non-meta human origin, `harness text` for meta text, otherwise `user-role text`
 */
function ownerOrUserRole({
  message,
}: {
  readonly message: {
    readonly from: string;
    readonly isMeta: boolean;
  };
},): string {
  if ((message.from === 'human') && (!message.isMeta)) return "owner's words";
  if ((message.from === 'meta') || message.isMeta) return 'harness text';
  return 'user-role text';
}

/**
 Read the `kind` text of an unexpected message value.

 @param message - unexpected message value at run time

 @returns its `kind` string, or `unknown` when it carries none
 */
function readMessageKind(message: object,): string {
  /**
   Kind property read from the unexpected object.
   */
  const { kind, } = message as { readonly kind?: unknown; };
  return (typeof kind) === 'string' ? kind : 'unknown';
}

//endregion Simple message headers

export { serializeConversationItem, };
