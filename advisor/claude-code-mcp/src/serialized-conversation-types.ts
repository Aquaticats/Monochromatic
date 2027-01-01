/**
 Inputs, items and parts of the serialized conversation text the reviewer reads.

 @module
 */

import type { WholeMessageFit, } from '@monochromatic-dev/advisor-evidence-size/ts';
import type {
  ConversationMessage,
  ConversationReadResult,
} from '@monochromatic-dev/claude-code-plugin-session-transcript/ts';

//region Types

/**
 One ordered conversation item handed to whole-message fitting.

 The `text` holds the item's own nonce-bearing frame and its message content;
 `messageKind` and `messageIndex` let a caller inspect which message an item is.
 */
export type SerializedConversationItem = Readonly<{
  /**
   Complete framed text of this one message.
   */
  readonly text: string;
  /**
   Message kind from the parser's conversation union.
   */
  readonly messageKind: ConversationMessage['kind'];
  /**
   One-based position of this message in the conversation.
   */
  readonly messageIndex: number;
}>;

/**
 Serialized conversation parts before whole-message fitting joins them.

 `opening` holds the conversation-begin frame and the explanation of what the
 reviewer reads; `items` holds one framed item per message; `closing` holds the
 closing frame, the focus question when one exists, and what was left out.
 */
export type SerializedConversation = Readonly<{
  /**
   Random value unique to this text and carried by every one of its frame lines.
   */
  readonly frameNonce: string;
  /**
   Opening frame and fixed explanation of the text.
   */
  readonly opening: string;
  /**
   Framed items in conversation order, one per parser message.
   */
  readonly items: readonly SerializedConversationItem[];
  /**
   Closing frame with the question and the account of what was left out.
   */
  readonly closing: string;
}>;

/**
 Options for building the serialized conversation parts.

 @example
 ```ts
 serializeConversation({ conversation: read, question: 'Is the plan sound?' });
 ```
 */
export type SerializeConversationOptions = Readonly<{
  /**
   What `readConversationContext` returned for the calling conversation.
   */
  readonly conversation: ConversationReadResult;
  /**
   Optional focus question the caller supplied.
   */
  readonly question?: string;
  /**
   Frame nonce injected by a test; a fresh random value is made when absent.
   */
  readonly frameNonce?: string;
}>;

/**
 Options for joining the opening, a fit's kept items with its marker, and the closing.
 */
export type JoinSerializedConversationOptions = Readonly<{
  /**
   Serialized parts the items and closing came from.
   */
  readonly serialized: SerializedConversation;
  /**
   Whole-message fit whose entries the joined text follows.
   */
  readonly fit: WholeMessageFit<SerializedConversationItem>;
}>;

//endregion Types
