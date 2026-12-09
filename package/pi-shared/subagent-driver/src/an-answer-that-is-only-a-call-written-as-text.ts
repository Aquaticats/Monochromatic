/**
 Telling a last assistant message that is only a tool call written out as text from one that merely quotes call markup in what it
 says.

 Some models, now and then, write the call they mean to make as the characters of their own call markup, with no call beside them:
 nothing runs, Pi settles, and a driver that read the end of that turn as the end of the run ended the run as finished in the middle
 of its work. The markup is the one two runs of 2026-12-08 ended on, kept whole in
 `doc/the-answer-that-is-only-a-call-written-as-text-of-2026-12-08.md`: an `invoke` element that names the call and holds one
 `parameter` element for each argument, every element's name behind a marker made of two full-width vertical bars around a word
 (`DSML` in both runs), and a closing `calls` element that no opening one stands in front of. In the first run the marker of one
 `parameter` opening was printed as a special token with brackets of its own, so that opening stands as two `<` and a `>` before the
 word.

 A message is only such a call when it holds no tool call of its own and every character of its text is part of that markup: the
 elements, their attributes, the gaps between them, and what a `parameter` element holds, which is the argument and may be anything
 at all, markup included. A message whose text holds a word of its own before the markup, after it, or between two calls says
 something, so it is no call that was not made, and a report that quotes a call inside its prose is the case this tells apart.

 @module
 */

import type { PiRecord, } from './driver-types.ts';

/**
 The bar the model's marker is made of, standing on both sides of a word in every element's name.
 */
const MARKER_BAR = '｜';

/**
 The elements a call written as text is made of, by the name each stands under in its tag.
 */
type Element =
  /**
   The element that names the call and holds its parameters.
   */
  | 'invoke'
  /**
   The element that holds one argument.
   */
    | 'parameter'
  /**
   The element that holds the calls, which the captured messages close and never open.
   */
    | 'calls';

/**
 One tag read from the text: the element it names, whether it closes that element, and where the text goes on.
 */
type Tag = {
  readonly element: Element;
  readonly closing: boolean;

  /**
   Where the character after the tag stands.
   */
  readonly end: number;
};

/**
 The names a tag may give an element, each with the element it names. The model's own name for the one that holds the calls is
 `function_calls`, and the captures show its tail only, so both are read.
 */
const ELEMENT_NAMES: readonly (readonly [name: string, element: Element])[] = [
  ['invoke', 'invoke',],
  ['parameter', 'parameter',],
  ['function_calls', 'calls',],
  ['calls', 'calls',],
];

/**
 Tells whether a character may stand between the elements of a call, which is a space, a tab or a line break.

 @param character - the character, or nothing past the end of the text

 @returns whether it is such a gap
 */
function isGap(character: string | undefined,): boolean {
  return (character === ' ') || (character === '\t') || (character === '\n') || (character === '\r');
}

/**
 Tells whether a character may stand in the name of an element or of an attribute.

 @param character - the character, or nothing past the end of the text

 @returns whether it is a letter, a digit, an underscore or a hyphen
 */
function isNameCharacter(character: string | undefined,): boolean {
  return (character !== undefined) && (
    ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || ((character >= '0') && (character <= '9'))
    || (character === '_')
    || (character === '-')
  );
}

/**
 Finds where the gap that begins at a position ends.

 @param text - the text read

 @param from - where the gap may begin

 @returns the position of the first character that is no gap, which is `from` when none stands there
 */
function endOfGap({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number
},): number {
  /**
   Where the first character that is no gap stands, found by moving on from where the gap may begin.
   */
  let position = from;
  while (isGap(text[position],)) {
    position += 1;
  }
  return position;
}

/**
 Finds where a marker ends: two bars around a word that holds no gap, no bracket and no bar.

 @param text - the text read

 @param from - where the marker may begin

 @returns the position after its closing bar, or `-1` when no marker begins there
 */
function endOfMarker({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number
},): number {
  if (text[from] !== MARKER_BAR) {
    return -1;
  }
  /**
   Where the word between the bars ends, found by moving on from its first character.
   */
  let position = from + 1;
  while ((text[position] !== undefined) && (text[position] !== MARKER_BAR) && (!isGap(text[position],))
    && (text[position] !== '<') && (text[position] !== '>')) {
    position += 1;
  }
  // A marker holds a word, and ends at its second bar.
  return ((position > (from + 1)) && (text[position] === MARKER_BAR)) ? (position + 1) : -1;
}

/**
 Finds the element a tag names, which stands where the marker ended.

 @param text - the text read

 @param from - where the name may begin

 @returns the element and the position after its name, or nothing when no known name stands there
 */
function elementNamedAt({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number
},): { readonly element: Element; readonly end: number } | undefined {
  for (const [name, element,] of ELEMENT_NAMES) {
    if (text.startsWith(name, from,) && (!isNameCharacter(text[from + name.length],))) {
      return {
        element,
        end: from + name.length,
      };
    }
  }
  return undefined;
}

/**
 Finds where the attributes of an opening tag end, which is at the `>` that closes the tag.

 Each attribute is a name, an equals sign and a value in quotes, and the value may hold any character but its own quote, so a `>`
 inside a value ends nothing.

 @param text - the text read

 @param from - where the attributes may begin

 @returns the position of the `>` that closes the tag, or `-1` when what stands there is no attributes and a `>`
 */
function endOfAttributes({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number
},): number {
  /**
   Where the next attribute, or the `>` that closes the tag, may stand.
   */
  let position = endOfGap({
    text,
    from,
  },);
  while (text[position] !== '>') {
    /**
     Where the name of this attribute begins.
     */
    const nameStart = position;
    while (isNameCharacter(text[position],)) {
      position += 1;
    }
    position = endOfGap({
      text,
      from: position,
    },);
    if ((position === nameStart) || (text[position] !== '=')) {
      return -1;
    }
    position = endOfGap({
      text,
      from: position + 1,
    },);
    /**
     The quote the value opens with, which is the one that closes it.
     */
    const quote = text[position];
    if ((quote !== '"') && (quote !== '\'')) {
      return -1;
    }
    /**
     Where the value ends.
     */
    const closing = text.indexOf(quote, position + 1,);
    if (closing === -1) {
      return -1;
    }
    position = endOfGap({
      text,
      from: closing + 1,
    },);
  }
  return position;
}

/**
 Reads the tag that begins at a position, when one does.

 A tag is a `<`, an optional `/`, the marker, the name of an element, the attributes of an opening tag, and a `>`. A marker the
 model's tokenizer printed as a special token has brackets of its own after the first `<`, and one `<` and one `>` more are read
 around it.

 @param text - the text read

 @param at - where the tag may begin

 @returns the tag, or nothing when what stands there is no tag of a call
 */
function tagAt({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number
},): Tag | undefined {
  if (text[at] !== '<') {
    return undefined;
  }
  /**
   Where the tag goes on, found by moving past each part of it that stands.
   */
  let position = at + 1;
  /**
   Whether the tag closes the element it names.
   */
  const closing = text[position] === '/';
  if (closing) {
    position += 1;
  }
  /**
   Whether the marker has brackets of its own, which stand around it and end with a `>` before the element's name.
   */
  const bracketed = text[position] === '<';
  if (bracketed) {
    position += 1;
  }
  position = endOfMarker({
    text,
    from: position,
  },);
  if (position === -1) {
    return undefined;
  }
  if (bracketed) {
    if (text[position] !== '>') {
      return undefined;
    }
    position += 1;
  }
  /**
   The element the tag names.
   */
  const named = elementNamedAt({
    text,
    from: endOfGap({
      text,
      from: position,
    },),
  },);
  if (named === undefined) {
    return undefined;
  }
  /**
   Where the `>` that closes the tag stands: an opening tag of a call or of a parameter holds attributes before it.
   */
  const bracket = (closing || (named.element === 'calls'))
    ? endOfGap({
      text,
      from: named.end,
    },)
    : endOfAttributes({
      text,
      from: named.end,
    },);
  if ((bracket === -1) || (text[bracket] !== '>')) {
    return undefined;
  }
  return {
    element: named.element,
    closing,
    end: bracket + 1,
  };
}

/**
 Finds where the argument a `parameter` element holds ends, which is after the first closing tag of a `parameter` element.

 The argument may be anything at all: a payload that holds call markup of its own, closing tags of other elements included, is the
 case of the second captured message. Only the closing tag of a `parameter` ends it.

 @param text - the text read

 @param from - where the argument begins, which is the character after the opening tag

 @returns the position after the closing tag, or `-1` when the text ends first
 */
function endOfArgument({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number
},): number {
  /**
   Where the next `</` may stand, which every closing tag begins with.
   */
  let search = from;
  for (;;) {
    /**
     Where a closing tag may begin.
     */
    const at = text.indexOf('</', search,);
    if (at === -1) {
      return -1;
    }
    /**
     What stands there, which is a closing tag of a `parameter` element or something the argument holds.
     */
    const tag = tagAt({
      text,
      at,
    },);
    if ((tag !== undefined) && tag.closing && (tag.element === 'parameter')) {
      return tag.end;
    }
    search = at + 2;
  }
}

/**
 Tells whether a text is nothing but a tool call written out as call markup.

 One pass moves a position from the start of the text to its end, and never back: each tag, gap and argument is read once, a search
 for the end of an argument resumes where the last one stopped, and no step reads a character twice, so the time is linear in the
 text and the space is a handful of positions, whatever the text holds. A call opens, holds its parameters, and closes; the elements
 that hold calls may be closed with no opening one, as the captures show; and nothing but gaps stands outside a tag or an argument.

 @param text - the text of a message

 @returns whether every character of it is part of one or more calls written as text, and at least one call is whole

 @example
 ```ts
 const written = isOnlyCallMarkup('plain words',);
 ```
 */
export function isOnlyCallMarkup(text: string,): boolean {
  /**
   Where the next tag may begin.
   */
  let position = endOfGap({
    text,
    from: 0,
  },);
  /**
   Whether a call has opened and not yet closed.
   */
  let inCall = false;
  /**
   How many calls have closed.
   */
  let calls = 0;
  while (position < text.length) {
    /**
     The tag that stands here, when a tag does.
     */
    const tag = tagAt({
      text,
      at: position,
    },);
    if (tag === undefined) {
      return false;
    }
    position = tag.end;
    if (tag.element === 'parameter') {
      // A parameter opens inside a call, and its argument runs to its own closing tag.
      if (tag.closing || (!inCall)) {
        return false;
      }
      position = endOfArgument({
        text,
        from: position,
      },);
      if (position === -1) {
        return false;
      }
    }
    else if (tag.element === 'invoke') {
      if (tag.closing === (!inCall)) {
        return false;
      }
      inCall = !tag.closing;
      calls += tag.closing ? 1 : 0;
    }
    else if (inCall) {
      return false;
    }
    position = endOfGap({
      text,
      from: position,
    },);
  }
  return (!inCall) && (calls > 0);
}

/**
 Tells whether a finished assistant message is nothing but a tool call written out as text: it holds no tool call of its own, and its
 text is call markup from its first character to its last.

 A message that made a call, whatever else its text says, is a call that was made. A message whose text is empty says nothing, which
 is a state of its own. A message whose text holds words of its own around the markup is a report that quotes a call.

 @param text - what the message says, joined from its text parts

 @param parts - the message's parts, which name the tool calls it made

 @returns whether the message is only a call that was not made

 @example
 ```ts
 const notMade = isOnlyACallWrittenAsText({ text: 'done', parts: [], },);
 ```
 */
export function isOnlyACallWrittenAsText({
  text,
  parts,
}: {
  readonly text: string;
  readonly parts: readonly PiRecord[]
},): boolean {
  return (!parts.some(function isToolCall(part,) {
    return part.type === 'toolCall';
  },)) && isOnlyCallMarkup(text,);
}
