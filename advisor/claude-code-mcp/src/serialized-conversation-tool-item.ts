/**
 Framed tool-call message text: call name and input, then the joined result
 block from {@link renderToolResultBlock} when one joined the call.

 @module
 */

import type { ToolCallMessage, } from '@monochromatic-dev/claude-code-plugin-session-transcript/ts';

import {
  FRAME_FIELD_ABSENT,
  frameLine,
  framedBlock,
  type FrameField,
} from './serialized-conversation-frame.ts';
import { renderToolResultBlock, } from './serialized-conversation-tool-result-item.ts';

//region Public API

/**
 Render one tool call message with its input and joined result.

 @param message - tool call from the parser's conversation union

 @param messageIndex - one-based conversation position of the message

 @param frameNonce - nonce every frame line of this text carries

 @returns complete framed item text for the tool call

 @example
 ```ts
 renderToolCallItem({ message: toolCall, messageIndex: 3, frameNonce: 'nonce' });
 ```
 */
function renderToolCallItem({
  message,
  messageIndex,
  frameNonce,
}: {
  readonly message: ToolCallMessage;
  readonly messageIndex: number;
  readonly frameNonce: string;
},): string {
  /**
   Header fields naming the call and the result kind when a result joined it.
   */
  const fields: readonly FrameField[] = [
    [
      'item',
      messageIndex,
    ],
    [
      'kind',
      message.kind,
    ],
    [
      'name',
      message.name,
    ],
    [
      'toolUseId',
      message.toolUseId ?? FRAME_FIELD_ABSENT,
    ],
    [
      'madeBy',
      message.madeBy ?? FRAME_FIELD_ABSENT,
    ],
    [
      'resultKind',
      message.result
        ?.kind
        ?? FRAME_FIELD_ABSENT,
    ],
  ];
  /**
   Lines of the item body in fixed order: input, then result when joined.
   */
  const bodyBlocks: string[] = [
    renderToolInputBlock({
      input: message.input,
      messageIndex,
      frameNonce,
    },),
  ];
  if (message.result !== undefined) {
    bodyBlocks.push(renderToolResultBlock({
      result: message.result,
      messageIndex,
      frameNonce,
    },),);
  }
  return [
    frameLine({
      tag: 'ITEM BEGIN',
      frameNonce,
      fields,
    },),
    ...bodyBlocks,
    frameLine({
      tag: 'ITEM END',
      frameNonce,
      fields: [[
        'item',
        messageIndex,
      ],],
    },),
  ].join('\n',);
}

//endregion Public API

//region Input block

/**
 Render the tool call input block with the parsed JSON input as text.

 @param input - parsed JSON input value of the call

 @param messageIndex - one-based conversation position of the message

 @param frameNonce - nonce every frame line of this text carries

 @returns framed block holding the input text unescaped
 */
function renderToolInputBlock({
  input,
  messageIndex,
  frameNonce,
}: {
  readonly input: unknown;
  readonly messageIndex: number;
  readonly frameNonce: string;
},): string {
  /**
   JSON text of the input, or its string form when JSON serialization yields none.
   */
  const serializedInput = JSON.stringify(
    input,
    null,
    2,
  ) ?? String(input,);
  /**
   Fields identifying the block.
   */
  const fields: readonly FrameField[] = [[
    'item',
    messageIndex,
  ],];
  return framedBlock({
    beginLine: frameLine({
      tag: 'TOOL INPUT BEGIN',
      frameNonce,
      fields,
    },),
    content: serializedInput,
    endLine: frameLine({
      tag: 'TOOL INPUT END',
      frameNonce,
      fields,
    },),
  },);
}

//endregion Input block

export { renderToolCallItem, };
