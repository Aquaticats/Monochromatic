/**
 Telling a last assistant message that ends in a tool call written as text from one that quotes call markup and goes on.

 Some models, now and then, write the call they mean to make as the characters of their own call markup, with no call beside them:
 nothing runs, Pi settles, and a driver that read the end of that turn as the end of the run ended the run as finished in the middle
 of its work. The markup is the one four runs of 2026-12-08 ended on, kept whole in `a-call-written-as-text-fixture.ts` and named in
 `doc/the-answer-that-is-only-a-call-written-as-text-of-2026-12-08.md`, and one garbled call quoted in issue 7008.

 A message is a call that was not made when it holds no tool call of its own and its text, apart from white space at its end, ends
 in a closing tag of that markup: an `invoke`, `calls` or `function_calls` element's closing tag behind a marker made of two full-width
 bars around a word. What stands before that tag does not matter, and the opening and middle of the markup are not read, so a garbled
 call still counts as one. A report that quotes a call and goes on with words ends in no such tag and is no call that was not made; a
 report whose last words are a quoted call is read as one, which the README states as the price.

 @module
 */

import type { PiRecord, } from './driver-types.ts';

/**
 The bar the model's marker is made of, standing on both sides of a word.
 */
const MARKER_BAR = '｜';

/**
 What a read of a marker answers when no marker begins at the position it was given.
 */
const NO_MARKER: unique symbol = Symbol('marker is absent at this position',);

/**
 The element names a closing tag of a call written as text may name.
 */
const CALL_ELEMENT_NAMES: readonly string[] = [
  'invoke',
  'calls',
  'function_calls',
];

/**
 Tells whether a character is white space that may stand at the end of the text or between the parts of a closing tag.

 @param character - the character, or empty text past the end of the text

 @returns whether it is a space, a tab or a line break
 */
function isWhiteSpace(character: string,): boolean {
  return (character === ' ')
    || (character === '\t')
    || (character === '\n')
    || (character === '\r')
    || (character === '\f')
    || (character === '\v');
}

/**
 Finds where a text ends once its trailing white space is set aside.

 @param text - the text read

 @returns the position after its last character that is not white space
 */
function endWithoutTrailingWhiteSpace(text: string,): number {
  for (let end = text.length; ; end -= 1) {
    if (end === 0) {
      return end;
    }
    if (!isWhiteSpace(text.charAt(end - 1,),)) {
      return end;
    }
  }
}

/**
 Finds where a gap that begins at a position before an end ends.

 @param text - the text read

 @param from - where the gap may begin

 @param end - the position that bounds the read

 @returns the first position before the end that is no white space, or the end
 */
function endOfGapWithin({
  text,
  from,
  end,
}: {
  readonly text: string;
  readonly from: number;
  readonly end: number;
},): number {
  for (let position = from; ; position += 1) {
    if (position >= end) {
      return position;
    }
    if (!isWhiteSpace(text.charAt(position,),)) {
      return position;
    }
  }
}

/**
 Finds where a marker that begins at a position ends.

 A marker is two full-width bars around a word that holds no white space, no bracket and no bar.

 @param text - the text read

 @param from - where the marker may begin

 @returns the position after its closing bar, or no position when no marker begins there
 */
function markerEndAt({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number;
},): number | typeof NO_MARKER {
  if (text.charAt(from,) !== MARKER_BAR) {
    return NO_MARKER;
  }
  for (let position = from + 1; ; position += 1) {
    /**
     The character of the word, or the bar that ends it.
     */
    const character = text.charAt(position,);
    if (character === MARKER_BAR) {
      // A marker holds a word, so two bars side by side are no marker.
      return (position > (from + 1)) ? (position + 1) : NO_MARKER;
    }
    if ((character === '')
      || isWhiteSpace(character,)
      || (character === '<')
      || (character === '>')) {
      return NO_MARKER;
    }
  }
}

/**
 Tells whether a text ends in tool call markup: apart from white space at its end, its last characters are a closing tag of an
 `invoke`, `calls` or `function_calls` element behind a marker made of two full-width bars around a word.

 The read scans the text once from its end for white space and for the `<` that must open the closing tag, and then reads only the
 tag: the time does not grow faster than the text's length and the space is constant.

 @param text - the text of a message

 @returns whether the text, apart from white space at its end, ends in a closing tag of call markup

 @example
 ```ts
 const written = endsInCallMarkup('plain words',);
 ```
 */
export function endsInCallMarkup(text: string,): boolean {
  /**
   Where the text ends once its trailing white space is set aside.
   */
  const end = endWithoutTrailingWhiteSpace(text,);
  if ((end === 0) || (text.charAt(end - 1,) !== '>')) {
    return false;
  }
  /**
   Where the closing tag's `<` stands, which is the last one before the text's end.
   */
  const at = text.lastIndexOf(
    '<',
    end - 1,
  );
  if ((at === (-1)) || (text.charAt(at + 1,) !== '/')) {
    return false;
  }
  /**
   Where the marker behind the slash ends.
   */
  const markerEnd = markerEndAt({
    text,
    from: at + 2,
  },);
  if ((typeof markerEnd) === 'symbol') {
    return false;
  }
  /**
   Where the element's name may begin, after any gap behind the marker.
   */
  const nameStart = endOfGapWithin({
    text,
    from: markerEnd,
    end,
  },);
  for (const name of CALL_ELEMENT_NAMES) {
    if (!text.startsWith(
      name,
      nameStart,
    )) {
      continue;
    }
    /**
     Where the tag's `>` must stand once any gap behind the name is passed.
     */
    const after = endOfGapWithin({
      text,
      from: nameStart + name.length,
      end,
    },);
    if (after === (end - 1)) {
      return true;
    }
  }
  return false;
}

/**
 Tells whether a finished assistant message ends in a tool call written out as text: it holds no tool call of its own, and its text
 ends in call markup, whatever words stand before the markup.

 A message that made a call, whatever else its text says, is a call that was made. A message whose text is empty says nothing, which is
 a state of its own. A message whose text has words of its own after its last call is a report that quotes a call and goes on.

 @param text - what the message says, joined from its text parts

 @param parts - the message's parts, which name the tool calls it made

 @returns whether the message is a call that was not made

 @example
 ```ts
 const notMade = endsInACallWrittenAsText({ text: 'done', parts: [], },);
 ```
 */
export function endsInACallWrittenAsText({
  text,
  parts,
}: {
  readonly text: string;
  readonly parts: readonly PiRecord[]
},): boolean {
  return (!parts.some(function isToolCall(part,) {
    return part.type === 'toolCall';
  },)) && endsInCallMarkup(text,);
}
