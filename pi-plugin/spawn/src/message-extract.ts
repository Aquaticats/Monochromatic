/**
 Message extraction helpers for child Pi result forwarding.
 
 @module
 */

import { messageContentText, } from '@monochromatic-dev/agent-harness-shared-text-scan/ts';

//region Types

/**
 Minimal assistant message shape needed by spawn-pi.
 */
type AssistantMessageLike = {
  /**
   Message role discriminator.
   */
  readonly role: 'assistant';
  /**
   Assistant content blocks or legacy plain text.
   */
  readonly content: string | readonly unknown[];
};

//endregion Types

//region Type guards

/**
 Detects assistant messages in unknown Pi message arrays.
 
 @param value - message candidate.
 
 @returns whether value is assistant message.
 
 @example
 ```typescript
 isAssistantMessage({ role: 'assistant', content: [] });
 ```
 */
function isAssistantMessage(value: unknown,): value is AssistantMessageLike {
  if ((value === null) || ((typeof value) !== 'object'))
    return false;
  return ('role' in value)
    && (value.role === 'assistant')
    && ('content' in value)
    && (((typeof value.content) === 'string') || Array.isArray(value.content,));
}

//endregion Type guards

//region Extraction

/**
 Extracts text from assistant message content.
 
 @param content - {@link AssistantMessageLike} content.
 
 @returns joined text blocks, or content itself for legacy string content.
 
 @example
 ```typescript
 assistantContentText([{ type: 'text', text: 'done' }]);
 ```
 */
function assistantContentText(content: AssistantMessageLike['content'],): string {
  return messageContentText({
    content,
    emptyText: 'keep',
  },);
}

/**
 Extracts last assistant text from Pi agent-end messages, using {@link isAssistantMessage} to
 filter candidates.
 
 @param messages - messages emitted by agent loop.
 
 @returns last assistant text, or empty string when no text exists.
 
 @example
 ```typescript
 extractLastAssistantText([{ role: 'assistant', content: [{ type: 'text', text: 'done' }] }]);
 ```
 */
function extractLastAssistantText(messages: readonly unknown[],): string {
  for (const candidate of messages.toReversed()) {
    if (!isAssistantMessage(candidate,))
      continue;

    /**
     Text content emitted by candidate assistant message.
     */
    const text = assistantContentText(candidate.content,);
    if (text.length > 0)
      return text;
  }

  return '';
}

//endregion Extraction

export {
  assistantContentText,
  extractLastAssistantText,
  isAssistantMessage,
};

export type {
  AssistantMessageLike,
};

export {
  isTextBlock,
  type TextBlockLike,
} from '@monochromatic-dev/agent-harness-shared-text-scan/ts';
