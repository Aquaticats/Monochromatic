/**
 Building the opening, ordered framed items and closing of a conversation the
 reviewer reads, all under one random frame nonce.

 @module
 */

import {
  buildConversationClosing,
  buildConversationOpening,
} from './serialized-conversation-closing.ts';
import {
  assertFrameNonce,
  createFrameNonce,
} from './serialized-conversation-frame.ts';
import { serializeConversationItem, } from './serialized-conversation-item.ts';
import type {
  SerializeConversationOptions,
  SerializedConversation,
} from './serialized-conversation-types.ts';

//region Public API

/**
 Serialize the parser's conversation into its opening, ordered items and closing.

 The writer reads no file and starts no reviewer. Every frame line of the
 returned parts carries one nonce: the injected `frameNonce` or a fresh random
 value. Whole-message fitting may drop items later, and
 {@link joinSerializedConversation} joins the kept parts back into one text.

 @param conversation - result of `readConversationContext`

 @param question - optional focus question supplied by the caller

 @param frameNonce - nonce injected by a test; random when absent

 @returns serialized opening, one item per message, and closing

 @throws AdvisorSerializedConversationError when the nonce is empty or a message kind is unknown

 @example
 ```ts
 const serialized = serializeConversation({ conversation: read });
 ```
 */
function serializeConversation({
  conversation,
  question,
  frameNonce,
}: SerializeConversationOptions,): SerializedConversation {
  /**
   Nonce every frame line of this text carries.
   */
  const resolvedFrameNonce = frameNonce ?? createFrameNonce();
  assertFrameNonce({ frameNonce: resolvedFrameNonce, },);
  /**
   One framed item per message in conversation order.
   */
  const items = conversation.messages
    .map(function serializeMessage(
      message,
      index: number,
    ) {
      return serializeConversationItem({
        message,
        messageIndex: index + 1,
        frameNonce: resolvedFrameNonce,
      },);
    },);
  return {
    frameNonce: resolvedFrameNonce,
    opening: buildConversationOpening({ frameNonce: resolvedFrameNonce, },),
    items,
    closing: buildConversationClosing({
      conversation,
      ...(question === undefined ? {} : { question, }),
      frameNonce: resolvedFrameNonce,
    },),
  };
}

//endregion Public API

export { serializeConversation, };
