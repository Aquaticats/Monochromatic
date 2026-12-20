/**
 Shared mutable build state and text helpers for turning selected session
 records into conversation messages.

 @module
 */

import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';
import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import type {
  ConversationMessage,
  ConversationSkip,
  OwnerMessage,
} from './conversation-types.ts';

/**
 Mutable state one message build accumulates.
 */
type MessageBuildState = {
  /**
   Session file the records came from, used to resolve result files.
   */
  readonly transcriptPath: string;
  /**
   Logger tagged for the message build.
   */
  readonly log: Logger;
  /**
   Messages built so far in conversation order.
   */
  readonly messages: ConversationMessage[];
  /**
   Index in {@link messages} of each tool call by its tool use identifier.
   */
  readonly callIndexByToolUseId: Map<string, number>;
  /**
   Skips met while building messages.
   */
  readonly skipped: ConversationSkip[];
  /**
   Unsupported content block kinds counted by their type string.
   */
  readonly unsupportedBlockCounts: Map<string, number>;
};

/**
 Reports whether a value is a string.

 @param value - value to test

 @returns whether the value is a string

 @example
 ```ts
 isString('x'); // true
 ```
 */
function isString(value: unknown,): value is string {
  return (typeof value) === 'string';
}

/**
 Counts a content block kind the layer does not turn into a message.

 @param state - mutable build state receiving the count

 @param blockType - block type string the block carried

 @example
 ```ts
 countUnsupportedBlock({ state, blockType: 'image' });
 ```
 */
function countUnsupportedBlock({
  state,
  blockType,
}: {
  readonly state: MessageBuildState;
  readonly blockType: string;
},): void {
  /**
   Count before this occurrence.
   */
  const previous = state.unsupportedBlockCounts
    .get(blockType,)
    ?? 0;
  state.unsupportedBlockCounts
    .set(
    blockType,
    previous + 1,
    );
}

/**
 Builds an owner message for owner text.

 @param text - owner text

 @param delivery - whether the text was typed or queued mid-turn

 @param isMeta - whether the source user record carried `isMeta: true`

 @returns owner message

 @example
 ```ts
 ownerMessageOf({ text: 'hi', delivery: 'typed', isMeta: false });
 ```
 */
function ownerMessageOf({
  text,
  delivery,
  isMeta,
}: {
  readonly text: string;
  readonly delivery: 'typed' | 'mid-turn';
  readonly isMeta: boolean;
},): OwnerMessage {
  return {
    kind: 'owner-message',
    text,
    delivery,
    isMeta,
  };
}

/**
 Collects the text entries of an array-shaped rendered or files value.

 @param list - rendered or files value, unknown until checked

 @returns text entries in order

 @example
 ```ts
 contentTextsOf([{ content: 'instructions text' }]); // ['instructions text']
 ```
 */
function contentTextsOf(list: unknown,): readonly string[] {
  if (!Array.isArray(list,)) return [];
  /**
   Text entries collected in order.
   */
  const texts: string[] = [];
  for (const item of list) {
    if (!isRecord(item,)) continue;
    if (isString(item.content,)) texts.push(item.content,);
    else if (isString(item.text,)) texts.push(item.text,);
  }
  return texts;
}

/**
 Reads the rendered text of an attachment record.

 @param rendered - rendered field of an attachment record

 @returns rendered text joined by newlines, empty when none is present

 @example
 ```ts
 renderedTextOf([{ content: 'rendered text' }]); // 'rendered text'
 ```
 */
function renderedTextOf(rendered: unknown,): string {
  if (isString(rendered,)) return rendered;
  /**
   Rendered text entries in order.
   */
  const texts = contentTextsOf(rendered,);
  return texts.join('\n',);
}

/**
 Reads the loaded project instructions text of an `instructions` attachment.

 The probe records show the text in `attachment.files[].content` and in
 `rendered[].content`; the files entries are preferred so the text is not held twice.

 @param attachment - attachment payload of the record

 @param rendered - rendered field of the record

 @returns instruction text

 @example
 ```ts
 instructionsTextOf({ attachment: { type: 'instructions', files: [{ content: 'rule' }] }, rendered: [] }); // 'rule'
 ```
 */
function instructionsTextOf({
  attachment,
  rendered,
}: {
  readonly attachment: Readonly<Record<string, unknown>>;
  readonly rendered: unknown;
},): string {
  /**
   Texts held by the attachment files entries.
   */
  const fileTexts = contentTextsOf(attachment.files,);
  if (fileTexts.length > 0) return fileTexts.join('\n',);
  return renderedTextOf(rendered,);
}

export type { MessageBuildState, };

export {
  contentTextsOf,
  countUnsupportedBlock,
  instructionsTextOf,
  isString,
  ownerMessageOf,
  renderedTextOf,
};
