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
  PollEventsFromAttachment,
  UserMessage,
} from './conversation-types.ts';

/**
 Sentinel returned when an origin object carries no usable kind string.
 */
const NO_ORIGIN_KIND: unique symbol = Symbol('Origin carries no kind string',);

/**
 Sentinel returned when a poll_events payload carries no envelopes array.
 */
const NO_POLL_EVENTS: unique symbol = Symbol('Poll events payload carries no envelopes array',);

/**
 Event envelopes waiting to join the tool result record they came with.
 */
type PendingPollEvents = Readonly<{
  /**
   Parent result record identifier named by the attachment's `parentUuid`.
   */
  readonly parentUuid: string;
  /**
   Record identifier of the attachment when it carried one.
   */
  readonly attachmentUuid?: string;
  /**
   Envelopes the attachment holds.
   */
  readonly envelopes: readonly string[];
}>;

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
   Indexes in {@link messages} of tool calls whose results came from each result record uuid.
   */
  readonly callIndexesByResultRecordUuid: Map<string, number[]>;
  /**
   Tool use identifiers of calls a script made, whose results are left out with them.
   */
  readonly scriptToolUseIds: ReadonlySet<string>;
  /**
   Count of tool result blocks left out because their call was made by a script.
   */
  omittedScriptResultCount: number;
  /**
   Poll event attachments waiting to join their parent result's tool call.
   */
  readonly pendingPollEvents: PendingPollEvents[];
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
 Reads the `kind` string of an origin object.

 @param value - origin field of a record or attachment payload

 @returns origin kind string, or {@link NO_ORIGIN_KIND} when the value carries none

 @example
 ```ts
 originKindOf({ kind: 'human' }); // 'human'
 ```
 */
function originKindOf(value: unknown,): string | typeof NO_ORIGIN_KIND {
  if (!isRecord(value,)) return NO_ORIGIN_KIND;
  /**
   Raw kind field of the origin object.
   */
  const { kind, } = value;
  if (isString(kind,) && (kind.length > 0)) return kind;
  return NO_ORIGIN_KIND;
}

/**
 Decides who a user record's text is from.

 An `origin.kind` wins; without an origin, `isMeta: true` marks the text as
 metadata; a record that states neither is `unknown`, never the owner.

 @param record - user record carrying the text

 @returns provenance label

 @example
 ```ts
 userMessageFromOf({ origin: { kind: 'human' }, isMeta: false }); // 'human'
 ```
 */
function userMessageFromOf(record: Readonly<{
  readonly origin?: unknown;
  readonly isMeta?: boolean;
}>,): string {
  /**
   Origin kind the record states, when it states one.
   */
  const originKind = originKindOf(record.origin,);
  if (originKind !== NO_ORIGIN_KIND) return originKind;
  if (record.isMeta === true) return 'meta';
  return 'unknown';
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
 Builds a user-role message with its record-derived provenance.

 @param text - user text

 @param from - who the record says the text is from

 @param isMeta - whether the source record carried `isMeta: true`

 @returns user message

 @example
 ```ts
 userMessageOf({ text: 'hi', from: 'human', isMeta: false });
 ```
 */
function userMessageOf({
  text,
  from,
  isMeta,
}: {
  readonly text: string;
  readonly from: string;
  readonly isMeta: boolean;
},): UserMessage {
  return {
    kind: 'user-message',
    text,
    from,
    isMeta,
  };
}

/**
 Collects the text entries of an array-shaped rendered value.

 @param list - rendered value, unknown until checked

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
 Builds the poll-events field of a tool result from an attachment payload.

 @param attachment - `poll_events` attachment payload

 @param attachmentUuid - record identifier of the attachment when it carried one

 @returns poll-events field, or {@link NO_POLL_EVENTS} when the payload holds no string envelope array

 @example
 ```ts
 pollEventsFromAttachmentOf({ attachment: { type: 'poll_events', envelopes: ['<event/>'] } });
 ```
 */
function pollEventsFromAttachmentOf({
  attachment,
  attachmentUuid,
}: {
  readonly attachment: Readonly<Record<string, unknown>>;
  readonly attachmentUuid?: string;
}): PollEventsFromAttachment | typeof NO_POLL_EVENTS {
  /**
   Envelopes array the attachment carries, unknown until checked.
   */
  const { envelopes, } = attachment;
  if (!Array.isArray(envelopes,)) return NO_POLL_EVENTS;
  /**
   String envelopes in order, skipping non-string entries.
   */
  const strings: string[] = [];
  for (const envelope of envelopes) {
    if (isString(envelope,)) strings.push(envelope,);
  }
  return {
    source: 'attachment',
    ...(attachmentUuid === undefined ? {} : { attachmentUuid, }),
    envelopes: strings,
  };
}

export type {
  MessageBuildState,
  PendingPollEvents,
};

export {
  NO_ORIGIN_KIND,
  NO_POLL_EVENTS,
  contentTextsOf,
  countUnsupportedBlock,
  isString,
  originKindOf,
  pollEventsFromAttachmentOf,
  renderedTextOf,
  userMessageFromOf,
  userMessageOf,
};
