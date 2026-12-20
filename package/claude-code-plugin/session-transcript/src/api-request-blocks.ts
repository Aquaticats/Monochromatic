/**
 Flattening of replayed API request messages into role-tagged content blocks
 and the request-side call, result, thinking and text lists the comparison
 reads.
 
 @module
 */

import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import { toolResultContentText, } from './conversation-tool-results.ts';
import type { SessionMessage, } from './record-types.ts';

/**
 One content block of a request message, carrying its message role.
 */
type RequestBlock = Readonly<Record<string, unknown>> & {
  /**
   Role of the message the block came from.
   */
  readonly role: string;
};

/**
 One tool call block of a request, with the identifier and name it states.
 */
type RequestToolCall = Readonly<{
  /**
   Tool use identifier of the call.
   */
  readonly id: string;
  /**
   Tool name the call states.
   */
  readonly name: string;
}>;

/**
 One tool result block of a request, with its answered call and text.
 */
type RequestToolResult = Readonly<{
  /**
   Result block kind: `tool_result` or `advisor_tool_result`.
   */
  readonly kind: 'tool_result' | 'advisor_tool_result';
  /**
   Tool use identifier the block answers, when it states one.
   */
  readonly toolUseId?: string;
  /**
   Result text the block holds, empty for an encrypted advisor result.
   */
  readonly text: string;
}>;

/**
 One user- or system-role text block of a request.
 */
type RequestContextText = Readonly<{
  /**
   Message role: user or system.
   */
  readonly role: 'user' | 'system';
  /**
   Text of the block.
   */
  readonly text: string;
}>;

/**
 Flattens replayed request messages into role-tagged content blocks.

 String message content becomes one text block. Array content keeps each record
 entry with the message's role added.
 
 @param messages - replayed request messages in request order
 
 @returns flattened blocks in request order

 @example
 ```ts
 const blocks = flattenRequestBlocks({ messages });
 ```
 */
function flattenRequestBlocks({ messages, }: {
  readonly messages: readonly SessionMessage[];
},): readonly RequestBlock[] {
  /**
   Flattened blocks in request order.
   */
  const blocks: RequestBlock[] = [];
  for (const message of messages) {
    /**
     Role the message states, or `unknown` when absent.
     */
    const role = (((typeof message.role) === 'string') && (message.role
      .length
      > 0))
      ? message.role
      : 'unknown';
    if (((typeof message.content) === 'string')) {
      blocks.push({
        role,
        type: 'text',
        text: message.content,
      },);
      continue;
    }
    if (!Array.isArray(message.content,)) continue;
    for (const entry of message.content) {
      if (!isRecord(entry,)) continue;
      blocks.push({
        ...entry,
        role,
      },);
    }
  }
  return blocks;
}

/**
 Collects tool call blocks of a request.

 @param blocks - flattened request blocks

 @returns tool calls carrying a string identifier and name

 @example
 ```ts
 const calls = requestToolCallsOf({ blocks });
 ```
 */
function requestToolCallsOf({ blocks, }: {
  readonly blocks: readonly RequestBlock[];
},): readonly RequestToolCall[] {
  /**
   Tool calls found in block order.
   */
  const calls: RequestToolCall[] = [];
  for (const block of blocks) {
    if ((block.type !== 'tool_use') && (block.type !== 'server_tool_use')) continue;
    if (((typeof block.id) !== 'string') || (block.id
      .length
      === 0)) continue;
    calls.push({
      id: block.id,
      name: ((typeof block.name) === 'string') ? block.name : '',
    },);
  }
  return calls;
}

/**
 Collects tool result blocks of a request, including advisor encrypted results.

 @param blocks - flattened request blocks

 @returns tool results in block order

 @example
 ```ts
 const results = requestToolResultsOf({ blocks });
 ```
 */
function requestToolResultsOf({ blocks, }: {
  readonly blocks: readonly RequestBlock[];
},): readonly RequestToolResult[] {
  /**
   Tool result blocks found in block order.
   */
  const results: RequestToolResult[] = [];
  for (const block of blocks) {
    if ((block.type !== 'tool_result') && (block.type !== 'advisor_tool_result')) continue;
    /**
     Tool use identifier the block answers, when it states one.
     */
    const toolUseId = (((typeof block.tool_use_id) === 'string') && (block.tool_use_id
      .length
      > 0))
      ? block.tool_use_id
      : undefined;
    results.push({
      kind: block.type,
      ...(toolUseId === undefined ? {} : { toolUseId, }),
      text: toolResultContentText({ content: block.content, },),
    },);
  }
  return results;
}

/**
 Collects the thinking texts of a request.

 @param blocks - flattened request blocks

 @returns thinking text per thinking block, in order

 @example
 ```ts
 const texts = requestThinkingTextsOf({ blocks });
 ```
 */
function requestThinkingTextsOf({ blocks, }: {
  readonly blocks: readonly RequestBlock[];
},): readonly string[] {
  /**
   Thinking texts in block order.
   */
  const texts: string[] = [];
  for (const block of blocks) {
    if (block.type !== 'thinking') continue;
    texts.push(((typeof block.thinking) === 'string') ? block.thinking : '',);
  }
  return texts;
}

/**
 Collects the visible model texts of assistant-role request blocks.

 @param blocks - flattened request blocks

 @returns model text per assistant text block, in order

 @example
 ```ts
 const texts = requestModelTextsOf({ blocks });
 ```
 */
function requestModelTextsOf({ blocks, }: {
  readonly blocks: readonly RequestBlock[];
},): readonly string[] {
  /**
   Model texts in block order.
   */
  const texts: string[] = [];
  for (const block of blocks) {
    if ((block.role !== 'assistant') || (block.type !== 'text')
      || ((typeof block.text) !== 'string')) continue;
    texts.push(block.text,);
  }
  return texts;
}

/**
 Collects texts the request sent in the user and system roles.

 @param blocks - flattened request blocks

 @returns role-tagged text blocks in block order

 @example
 ```ts
 const texts = requestContextTextsOf({ blocks });
 ```
 */
function requestContextTextsOf({ blocks, }: {
  readonly blocks: readonly RequestBlock[];
},): readonly RequestContextText[] {
  /**
   User and system role texts in block order.
   */
  const texts: RequestContextText[] = [];
  for (const block of blocks) {
    if ((block.type !== 'text') || ((typeof block.text) !== 'string')) continue;
    if ((block.role !== 'user') && (block.role !== 'system')) continue;
    texts.push({
      role: block.role,
      text: block.text,
    },);
  }
  return texts;
}

/**
 Collects every text the request sent: visible texts and tool result texts.

 @param blocks - flattened request blocks

 @returns request texts in block order

 @example
 ```ts
 const texts = requestTextCorpusOf({ blocks });
 ```
 */
function requestTextCorpusOf({ blocks, }: {
  readonly blocks: readonly RequestBlock[];
},): readonly string[] {
  /**
   Text pieces collected in block order.
   */
  const texts: string[] = [];
  for (const block of blocks) {
    if ((block.type === 'text') && ((typeof block.text) === 'string')) {
      texts.push(block.text,);
    }
    else if ((block.type === 'tool_result') || (block.type === 'advisor_tool_result')) {
      texts.push(toolResultContentText({ content: block.content, },),);
    }
  }
  return texts;
}

export type {
  RequestBlock,
  RequestContextText,
  RequestToolCall,
  RequestToolResult,
};

export {
  flattenRequestBlocks,
  requestContextTextsOf,
  requestModelTextsOf,
  requestTextCorpusOf,
  requestThinkingTextsOf,
  requestToolCallsOf,
  requestToolResultsOf,
};
