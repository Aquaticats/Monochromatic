/**
 Nonce-bearing frame lines that delimit the writer's own sections and labels.

 Every frame line carries the nonce made for one whole text, so conversation
 content cannot pass for a frame or a label of the writer even when it holds
 the writer's words or frame-shaped lines. Field values are JSON literals so a
 value from session metadata cannot break the line or end the frame.

 @module
 */

import { randomBytes, } from 'node:crypto';

import { AdvisorSerializedConversationError, } from './serialized-conversation-error.ts';

//region Constants

/**
 Opening text of every frame line this writer emits.
 */
const FRAME_PREFIX = '<<< ADVISOR-SERIALIZED ' as const;

/**
 Closing text of every frame line this writer emits.
 */
const FRAME_SUFFIX = ' >>>' as const;

/**
 Bytes of randomness in a generated frame nonce.
 */
const FRAME_NONCE_BYTES = 16 as const;

//endregion Constants

//region Types

/**
 Sentinel marking a field the message does not carry, written as `null`.
 */
const FRAME_FIELD_ABSENT: unique symbol = Symbol(
  'serialized conversation frame field absent',
);

/**
 Value a frame line field may carry.

 {@link FRAME_FIELD_ABSENT} stands for an absent optional field and is written
 as the JSON literal `null`.
 */
export type FrameFieldValue = string | number | boolean | typeof FRAME_FIELD_ABSENT;

/**
 One ordered `<name>=<JSON value>` field on a frame line.
 */
export type FrameField = readonly [
  name: string,
  value: FrameFieldValue,
];

//endregion Types

//region Public API

/**
 Make a fresh random nonce for one serialized text.

 @returns lowercase hexadecimal characters from {@link FRAME_NONCE_BYTES} random bytes

 @example
 ```ts
 createFrameNonce();
 ```
 */
function createFrameNonce(): string {
  return randomBytes(FRAME_NONCE_BYTES,)
    .toString('hex',);
}

/**
 Refuse an empty injected frame nonce.

 @param frameNonce - nonce this text's frames carry

 @throws AdvisorSerializedConversationError when the nonce is empty

 @example
 ```ts
 assertFrameNonce({ frameNonce: 'nonce' });
 ```
 */
function assertFrameNonce({ frameNonce, }: { readonly frameNonce: string; },): void {
  if (frameNonce.length > 0) return;
  throw new AdvisorSerializedConversationError({
    kind: 'empty-frame-nonce',
    message: 'advisor conversation: frame nonce must not be empty',
  },);
}

/**
 Build one frame line carrying the nonce and ordered fields.

 @param tag - fixed section tag such as `ITEM BEGIN`

 @param frameNonce - nonce of the text this line belongs to

 @param fields - ordered name and value pairs written after the nonce

 @returns one line beginning with {@link FRAME_PREFIX} and ending with {@link FRAME_SUFFIX}

 @example
 ```ts
 frameLine({ tag: 'ITEM BEGIN', frameNonce: 'nonce', fields: [['item', 1]] });
 ```
 */
function frameLine({
  tag,
  frameNonce,
  fields,
}: {
  readonly tag: string;
  readonly frameNonce: string;
  readonly fields: readonly FrameField[];
},): string {
  /**
   Parts of the line in fixed order: tag, nonce and every field.
   */
  const parts: string[] = [
    `${FRAME_PREFIX}${tag}`,
    `nonce=${JSON.stringify(frameNonce,)}`,
  ];
  for (const [name, value,] of fields) {
    parts.push(`${name}=${encodeFrameFieldValue({ value, },)}`,);
  }
  return `${parts.join(' ',)}${FRAME_SUFFIX}`;
}

/**
 Wrap content in a begin and an end frame line.

 @param beginLine - frame line opening the block

 @param content - text left unescaped inside the block

 @param endLine - frame line closing the block

 @returns begin line, content and end line joined by newlines

 @example
 ```ts
 framedBlock({ beginLine: begin, content: 'body', endLine: end });
 ```
 */
function framedBlock({
  beginLine,
  content,
  endLine,
}: {
  readonly beginLine: string;
  readonly content: string;
  readonly endLine: string;
},): string {
  return [
    beginLine,
    content,
    endLine,
  ].join('\n',);
}

//endregion Public API

//region Value encoding

/**
 Encode one frame field value as a single-line JSON literal.

 @param value - value of the field, or the absence sentinel written as `null`

 @returns JSON literal text
 */
function encodeFrameFieldValue({ value, }: { readonly value: FrameFieldValue; },): string {
  if (value === FRAME_FIELD_ABSENT) return 'null';
  return JSON.stringify(value,);
}

//endregion Value encoding

export {
  FRAME_FIELD_ABSENT,
  FRAME_PREFIX,
  FRAME_SUFFIX,
  assertFrameNonce,
  createFrameNonce,
  frameLine,
  framedBlock,
};
