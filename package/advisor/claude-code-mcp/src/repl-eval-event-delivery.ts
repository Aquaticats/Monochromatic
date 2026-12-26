/**
 Reads the `repl-eval` event elements that report a script's end from later
 transcript records, ignoring bare numbers, status lines and quoted events
 inside event bodies.

 @module
 */

import type {
  KnownSessionRecord,
  UserRecord,
} from '@monochromatic-dev/claude-code-plugin-session-transcript/ts';
import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

//region Constants

/**
 Opening tag prefix of an event element.
 */
const EVENT_OPEN_PREFIX = '<event';

/**
 Closing tag of an event element.
 */
const EVENT_CLOSE_TAG = '</event>';

/**
 Attribute value of `kind` on an event that reports a script's end.
 */
const REPL_EVAL_KIND = 'repl-eval';

//endregion Constants

//region Helpers

/**
 Reports whether an index of `indexOf` is missing.

 @param index - index returned by `indexOf`

 @returns whether the index is `-1`

 @example
 ```ts
 isMissingIndex(-1); // true
 ```
 */
function isMissingIndex(index: number,): boolean {
  return (index + 1) === 0;
}

/**
 Reports whether a character separates tag attributes.

 @param character - character to check

 @returns whether the character is whitespace

 @example
 ```ts
 isWhitespace(' '); // true
 ```
 */
function isWhitespace(character: string,): boolean {
  return (character === ' ')
    || (character === '\t')
    || (character === '\n')
    || (character === '\r')
    || (character === '\f');
}

/**
 Reports whether a character ends an opening tag or separates its attributes.

 @param character - character to check

 @returns whether the character is whitespace, slash or `>`

 @example
 ```ts
 isTagSeparator(' '); // true
 ```
 */
function isTagSeparator(character: string,): boolean {
  return isWhitespace(character,) || (character === '/') || (character === '>');
}

/**
 Finds the `>` that closes an event opening tag, skipping quoted attribute
 values.

 @param text - text holding the tag

 @param start - index of `<event`

 @returns index of the closing `>` or absence

 @example
 ```ts
 openingTagEndOf({ text: '<event kind="repl-eval">', start: 0 }); // 23
 ```
 */
function openingTagEndOf({
  text,
  start,
}: {
  readonly text: string;
  readonly start: number;
},): number | undefined {
  /**
   Active quote character, or empty when outside quotes.
   */
  let quote = '';
  for (let index = start; index < text.length; index += 1) {
    /**
     Current character.
     */
    const character = text.charAt(index,);
    if (quote !== '') {
      if (character === quote) quote = '';
      continue;
    }
    if ((character === '"') || (character === "'")) {
      quote = character;
      continue;
    }
    if (character === '>') return index;
  }
  return undefined;
}

/**
 Reports whether one event's own opening tag has kind `repl-eval` and the given
 eval number, reading attributes in any order.

 @param text - text holding the tag

 @param start - index of `<event`

 @param end - index of the tag's closing `>`

 @param digits - decimal eval id text

 @returns whether the opening tag reports this eval's end

 @example
 ```ts
 eventTagDeliversEval({ text: '<event kind="repl-eval" eval="42">', start: 0, end: 34, digits: '42' }); // true
 ```
 */
function eventTagDeliversEval({
  text,
  start,
  end,
  digits,
}: {
  readonly text: string;
  readonly start: number;
  readonly end: number;
  readonly digits: string;
},): boolean {
  /**
   Offset inside the opening tag after its name.
   */
  let position = start + EVENT_OPEN_PREFIX.length;
  /**
   Whether the tag names kind `repl-eval`.
   */
  let hasKind = false;
  /**
   Whether the tag names the eval id.
   */
  let hasEval = false;
  while (position < end) {
    while ((position < end) && isWhitespace(text.charAt(position,),)) position += 1;
    if (position >= end) break;
    if (text.charAt(position,) === '/') break;
    /**
     Start of the attribute name.
     */
    const nameStart = position;
    while (position < end) {
      /**
       Character of the attribute name being scanned.
       */
      const character = text.charAt(position,);
      if ((character === '=')
        || (character === '>')
        || (character === '/')
        || isWhitespace(character,)) break;
      position += 1;
    }
    /**
     Attribute name.
     */
    const name = text.slice(
      nameStart,
      position,
    );
    while ((position < end) && isWhitespace(text.charAt(position,),)) position += 1;
    if (text.charAt(position,) !== '=') continue;
    position += 1;
    while ((position < end) && isWhitespace(text.charAt(position,),)) position += 1;
    /**
     Quote character around the value, or empty for an unquoted value.
     */
    const quote = text.charAt(position,);
    /**
     Attribute value.
     */
    let value = '';
    if ((quote === '"') || (quote === "'")) {
      position += 1;
      /**
       Start of the quoted attribute value.
       */
      const valueStart = position;
      while ((position < end) && (text.charAt(position,) !== quote)) position += 1;
      value = text.slice(
        valueStart,
        position,
      );
      if (position < end) position += 1;
    }
    else {
      /**
       Start of the unquoted attribute value.
       */
      const valueStart = position;
      while (position < end) {
        if (isTagSeparator(text.charAt(position,),)) break;
        position += 1;
      }
      value = text.slice(
        valueStart,
        position,
      );
    }
    if ((name === 'kind') && (value === REPL_EVAL_KIND)) hasKind = true;
    if ((name === 'eval') && (value === digits)) hasEval = true;
    if (hasKind && hasEval) return true;
  }
  return false;
}

/**
 Reports whether text has a top-level `<event>` opening tag of kind
 `repl-eval` with the given eval number. Text inside one event body, including
 another quoted event, is not read.

 @param text - content text from a record

 @param digits - decimal eval id text

 @returns whether an event element's own opening tag reports this eval's end

 @example
 ```ts
 eventDeliversEval({ text: '<event kind="repl-eval" eval="42">done</event>', digits: '42' }); // true
 ```
 */
function eventDeliversEval({
  text,
  digits,
}: {
  readonly text: string;
  readonly digits: string;
},): boolean {
  if (digits.length === 0) return false;
  /**
   Offset of the next scan.
   */
  let position = 0;
  /**
   Current nesting depth of event elements.
   */
  let depth = 0;
  for (;;) {
    /**
     Next opening event tag index.
     */
    const openIndex = text.indexOf(
      EVENT_OPEN_PREFIX,
      position,
    );
    /**
     Next closing event tag index.
     */
    const closeIndex = text.indexOf(
      EVENT_CLOSE_TAG,
      position,
    );
    /**
     Whether no opening tag follows.
     */
    const openMissing = isMissingIndex(openIndex,);
    /**
     Whether no closing tag follows.
     */
    const closeMissing = isMissingIndex(closeIndex,);
    if (openMissing && closeMissing) return false;
    if ((!openMissing) && (closeMissing || (openIndex < closeIndex))) {
      /**
       Character after the `<event` prefix.
       */
      const boundary = text.charAt(openIndex + EVENT_OPEN_PREFIX.length,);
      if ((boundary !== '>') && (boundary !== '/') && (!isTagSeparator(boundary,))) {
        position = openIndex + EVENT_OPEN_PREFIX.length;
        continue;
      }
      /**
       Index of this opening tag's closing `>`.
       */
      const end = openingTagEndOf({
        text,
        start: openIndex,
      },);
      if (end === undefined) return false;
      if (depth === 0) {
        /**
         Whether this event's own opening tag reports the eval end.
         */
        const delivers = eventTagDeliversEval({
          text,
          start: openIndex,
          end,
          digits,
        },);
        if (delivers) return true;
      }
      /**
       Whether the opening tag closes itself.
       */
      const selfClosing = text.charAt(end - 1,) === '/';
      if (!selfClosing) depth += 1;
      position = end + 1;
      continue;
    }
    if (depth > 0) depth -= 1;
    position = closeIndex + EVENT_CLOSE_TAG.length;
  }
}

/**
 Reports whether one user record delivers a finished eval id in a Poll result
 or tool result.

 @param record - user record

 @param digits - decimal eval id text

 @returns whether a result content string has a matching event element

 @example
 ```ts
 userRecordDeliversEvalId({ record, digits: '42' });
 ```
 */
function userRecordDeliversEvalId({
  record,
  digits,
}: {
  readonly record: UserRecord;
  readonly digits: string;
},): boolean {
  /**
   Top-level tool result payload, when it is an object.
   */
  const toolUseResult = isRecord(record.toolUseResult,)
    ? record.toolUseResult
    : {};
  for (const field of ['content', 'result',]) {
    /**
     String value of this tool result field.
     */
    const value = toolUseResult[field];
    if ((typeof value) === 'string') {
      /**
       Whether this field delivers the eval id.
       */
      const delivered = eventDeliversEval({
        text: value,
        digits,
      },);
      if (delivered) return true;
    }
  }
  /**
   User message object.
   */
  const { message, } = record;
  /**
   Message content blocks.
   */
  const blocks = message?.content;
  if (!Array.isArray(blocks,)) return false;
  for (const block of blocks) {
    if (!isRecord(block,)) continue;
    /**
     Block content string.
     */
    const blockContent = block.content;
    if ((typeof blockContent) === 'string') {
      /**
       Whether the block content delivers the eval id.
       */
      const delivered = eventDeliversEval({
        text: blockContent,
        digits,
      },);
      if (delivered) return true;
    }
  }
  return false;
}

//endregion Helpers

//region Public API

/**
 Reports whether a later record reports the given eval's end in a delivered
 `repl-eval` event element. Poll results and script results are user records,
 Poll events also arrive as `poll_events` attachments, and queued delivery
 records carry one event in their content.

 @param record - known session record

 @param digits - decimal eval id text

 @returns whether a delivered event names this eval id

 @example
 ```ts
 recordDeliversEvalId({ record, digits: '42' });
 ```
 */
function recordDeliversEvalId({
  record,
  digits,
}: {
  readonly record: KnownSessionRecord;
  readonly digits: string;
},): boolean {
  if (record.type === 'user') {
    return userRecordDeliversEvalId({
      record,
      digits,
    },);
  }
  if (record.type === 'attachment') {
    /**
     Attachment payload, when it is an object.
     */
    const attachment = isRecord(record.attachment,)
      ? record.attachment
      : {};
    if (attachment.type !== 'poll_events') return false;
    /**
     Poll event envelopes carried by this attachment.
     */
    const { envelopes, } = attachment;
    if (!Array.isArray(envelopes,)) return false;
    for (const envelope of envelopes) {
      if ((typeof envelope) !== 'string') continue;
      /**
       Whether this envelope delivers the eval id.
       */
      const delivered = eventDeliversEval({
        text: envelope,
        digits,
      },);
      if (delivered) return true;
    }
    return false;
  }
  if (record.type === 'queue-operation') {
    /**
     Queued content value.
     */
    const content = 'content' in record ? record.content : undefined;
    if ((typeof content) !== 'string') return false;
    return eventDeliversEval({
      text: content,
      digits,
    },);
  }
  return false;
}

//endregion Public API

export { recordDeliversEvalId, };
