/**
 Framed tool result blocks for every parser result kind, with poll events that
 arrived beside an inline result and results that could not be read.

 @module
 */

import type {
  EncryptedToolResult,
  FileToolResult,
  InlineToolResult,
  MissingToolResultFile,
  ToolResult,
} from '@monochromatic-dev/claude-code-plugin-session-transcript/ts';

import { AdvisorSerializedConversationError, } from './serialized-conversation-error.ts';
import {
  FRAME_FIELD_ABSENT,
  frameLine,
  framedBlock,
  type FrameField,
} from './serialized-conversation-frame.ts';
import { renderPollEventsBlock, } from './serialized-conversation-poll-events-block.ts';

//region Public API

/**
 Render the result block for any parser result kind.

 @param result - result joined to the tool call

 @param messageIndex - one-based conversation position of the message

 @param frameNonce - nonce every frame line of this text carries

 @returns framed result block, with poll events when an inline result carries them

 @throws AdvisorSerializedConversationError when the result kind is unknown

 @example
 ```ts
 renderToolResultBlock({ result: inlineResult, messageIndex: 1, frameNonce: 'nonce' });
 ```
 */
function renderToolResultBlock({
  result,
  messageIndex,
  frameNonce,
}: {
  readonly result: ToolResult;
  readonly messageIndex: number;
  readonly frameNonce: string;
},): string {
  if (result.kind === 'inline') {
    return renderInlineToolResult({
      result,
      messageIndex,
      frameNonce,
    },);
  }
  if (result.kind === 'file') {
    return renderFileToolResult({
      result,
      messageIndex,
      frameNonce,
    },);
  }
  if (result.kind === 'missing-file') {
    return renderMissingToolResult({
      result,
      messageIndex,
      frameNonce,
    },);
  }
  if (result.kind === 'encrypted') {
    return renderEncryptedToolResult({
      result,
      messageIndex,
      frameNonce,
    },);
  }
  /**
   Result kind text read from the unexpected value.
   */
  const resultKind = readResultKind(result as object,);
  throw new AdvisorSerializedConversationError({
    kind: 'unknown-tool-result-kind',
    message: `advisor conversation: unsupported tool result kind ${JSON.stringify(resultKind,)} at item ${String(messageIndex,)}`,
  },);
}

//endregion Public API

//region Result blocks

/**
 Render an inline result block and any poll events delivered beside it.

 @param result - inline result joined to the call

 @param messageIndex - one-based conversation position of the message

 @param frameNonce - nonce every frame line of this text carries

 @returns framed result block with its event frames

 @example
 ```ts
 renderInlineToolResult({ result: inlineResult, messageIndex: 1, frameNonce: 'nonce' });
 ```
 */
function renderInlineToolResult({
  result,
  messageIndex,
  frameNonce,
}: {
  readonly result: InlineToolResult;
  readonly messageIndex: number;
  readonly frameNonce: string;
},): string {
  /**
   Fields identifying an inline result.
   */
  const fields: readonly FrameField[] = [
    [
      'item',
      messageIndex,
    ],
    [
      'resultKind',
      result.kind,
    ],
    [
      'readable',
      true,
    ],
  ];
  /**
   Lines of the result block in order.
   */
  const lines: string[] = [
    frameLine({
      tag: 'TOOL RESULT BEGIN',
      frameNonce,
      fields,
    },),
    result.text,
  ];
  if (result.pollEventsFromAttachment !== undefined) {
    lines.push(renderPollEventsBlock({
      pollEvents: result.pollEventsFromAttachment,
      messageIndex,
      frameNonce,
    },),);
  }
  lines.push(frameLine({
    tag: 'TOOL RESULT END',
    frameNonce,
    fields,
  },),);
  return lines.join('\n',);
}

/**
 Render a result read from a file in the session's tool-results folder.

 @param result - file result joined to the call

 @param messageIndex - one-based conversation position of the message

 @param frameNonce - nonce every frame line of this text carries

 @returns framed result block naming the file and holding its whole text

 @example
 ```ts
 renderFileToolResult({ result: fileResult, messageIndex: 1, frameNonce: 'nonce' });
 ```
 */
function renderFileToolResult({
  result,
  messageIndex,
  frameNonce,
}: {
  readonly result: FileToolResult;
  readonly messageIndex: number;
  readonly frameNonce: string;
},): string {
  /**
   Fields naming the file and stating the result was read.
   */
  const fields: readonly FrameField[] = [
    [
      'item',
      messageIndex,
    ],
    [
      'resultKind',
      result.kind,
    ],
    [
      'readable',
      true,
    ],
    [
      'path',
      result.path,
    ],
  ];
  return framedBlock({
    beginLine: frameLine({
      tag: 'TOOL RESULT BEGIN',
      frameNonce,
      fields,
    },),
    content: result.text,
    endLine: frameLine({
      tag: 'TOOL RESULT END',
      frameNonce,
      fields,
    },),
  },);
}

/**
 Render a result whose named file was missing or could not be read.

 @param result - missing-file result joined to the call

 @param messageIndex - one-based conversation position of the message

 @param frameNonce - nonce every frame line of this text carries

 @returns framed result block naming the file and holding the record text

 @example
 ```ts
 renderMissingToolResult({ result: missingResult, messageIndex: 1, frameNonce: 'nonce' });
 ```
 */
function renderMissingToolResult({
  result,
  messageIndex,
  frameNonce,
}: {
  readonly result: MissingToolResultFile;
  readonly messageIndex: number;
  readonly frameNonce: string;
},): string {
  /**
   Fields naming the unread result file and stating it could not be read.
   */
  const fields: readonly FrameField[] = [
    [
      'item',
      messageIndex,
    ],
    [
      'resultKind',
      result.kind,
    ],
    [
      'readable',
      false,
    ],
    [
      'path',
      result.path,
    ],
  ];
  return framedBlock({
    beginLine: frameLine({
      tag: 'TOOL RESULT BEGIN',
      frameNonce,
      fields,
    },),
    content: result.recordText,
    endLine: frameLine({
      tag: 'TOOL RESULT END',
      frameNonce,
      fields,
    },),
  },);
}

/**
 Render an encrypted result that cannot be read.

 @param result - encrypted result joined to the call

 @param messageIndex - one-based conversation position of the message

 @param frameNonce - nonce every frame line of this text carries

 @returns framed result block stating it cannot be read and naming its content type

 @example
 ```ts
 renderEncryptedToolResult({ result: encryptedResult, messageIndex: 1, frameNonce: 'nonce' });
 ```
 */
function renderEncryptedToolResult({
  result,
  messageIndex,
  frameNonce,
}: {
  readonly result: EncryptedToolResult;
  readonly messageIndex: number;
  readonly frameNonce: string;
},): string {
  /**
   Fields naming the unreadable encrypted result and its content type when named.
   */
  const fields: readonly FrameField[] = [
    [
      'item',
      messageIndex,
    ],
    [
      'resultKind',
      result.kind,
    ],
    [
      'readable',
      false,
    ],
    [
      'contentType',
      result.contentType ?? FRAME_FIELD_ABSENT,
    ],
  ];
  return framedBlock({
    beginLine: frameLine({
      tag: 'TOOL RESULT BEGIN',
      frameNonce,
      fields,
    },),
    content: result.text,
    endLine: frameLine({
      tag: 'TOOL RESULT END',
      frameNonce,
      fields,
    },),
  },);
}

//endregion Result blocks

//region Unexpected result kind

/**
 Read the `kind` text of an unexpected result value.

 @param result - unexpected result value at run time

 @returns its `kind` string, or `unknown` when it carries none
 */
function readResultKind(result: object,): string {
  /**
   Kind property read from the unexpected object.
   */
  const { kind, } = result as { readonly kind?: unknown; };
  return (typeof kind) === 'string' ? kind : 'unknown';
}

//endregion Unexpected result kind

export { renderToolResultBlock, };
