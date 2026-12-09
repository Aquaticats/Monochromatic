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
 The characters the name of an element or of an attribute is made of.
 */
const NAME_CHARACTERS = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_-';

/**
 What a read of the text answers when the markup does not go on where it was asked to: no marker, no tag, no attributes, no end of
 an argument. Each such answer ends the reading with the text found to be no call.
 */
const NOT_CALL_MARKUP: unique symbol = Symbol('the text is not a call written as markup at this point',);

/**
 A place in the text, or that the markup does not go on there.
 */
type Position = number | typeof NOT_CALL_MARKUP;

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
 An element's name as a tag spells it, with the element it names.
 */
type ElementNamed = {
  readonly element: Element;

  /**
   Where the character after the name stands.
   */
  readonly end: number;
};

/**
 Where a reading of a text stands: the next place a tag may begin, whether a call is open, and how many calls have closed.
 */
type Reading = {
  position: number;
  inCall: boolean;
  calls: number;
};

/**
 The names a tag may give an element, each with the element it names. The model's own name for the one that holds the calls is
 `function_calls`, and the captures show its tail only, so both are read.
 */
const ELEMENT_NAMES: readonly {
  readonly name: string;
  readonly element: Element
}[] = [
  {
    name: 'invoke',
    element: 'invoke',
  },
  {
    name: 'parameter',
    element: 'parameter',
  },
  {
    name: 'function_calls',
    element: 'calls',
  },
  {
    name: 'calls',
    element: 'calls',
  },
];

/**
 Tells whether a character may stand between the elements of a call, which is a space, a tab or a line break.

 @param character - the character, or empty text past the end of the text

 @returns whether it is such a gap
 */
function isGap(character: string,): boolean {
  return (character === ' ') || (character === '\t')
    || (character === '\n')
    || (character === '\r');
}

/**
 Tells whether a character may stand in the name of an element or of an attribute.

 @param character - the character, or empty text past the end of the text

 @returns whether it is a letter, a digit, an underscore or a hyphen
 */
function isNameCharacter(character: string,): boolean {
  return (character !== '') && NAME_CHARACTERS.includes(character,);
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
  for (let position = from; ; position += 1) {
    if (!isGap(text.charAt(position,),)) {
      return position;
    }
  }
}

/**
 Finds where a name made of name characters ends.

 @param text - the text read

 @param from - where the name may begin

 @returns the position of the first character that is no name character, which is `from` when the name is empty
 */
function endOfName({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number
},): number {
  for (let position = from; ; position += 1) {
    if (!isNameCharacter(text.charAt(position,),)) {
      return position;
    }
  }
}

/**
 Finds where a marker ends: two bars around a word that holds no gap, no bracket and no bar.

 @param text - the text read

 @param from - where the marker may begin

 @returns the position after its closing bar, or that no marker begins there
 */
function endOfMarker({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number
},): Position {
  if (text.charAt(from,) !== MARKER_BAR) {
    return NOT_CALL_MARKUP;
  }
  for (let position = from + 1; ; position += 1) {
    /**
     The character of the word, or the bar that ends it.
     */
    const character = text.charAt(position,);
    if (character === MARKER_BAR) {
      // A marker holds a word, so two bars side by side are no marker.
      return (position > (from + 1)) ? (position + 1) : NOT_CALL_MARKUP;
    }
    if ((character === '') || isGap(character,)
      || (character === '<')
      || (character === '>')) {
      return NOT_CALL_MARKUP;
    }
  }
}

/**
 Finds the element a tag names, which stands where the marker ended.

 @param text - the text read

 @param from - where the name may begin

 @returns the element and the position after its name, or that no known name stands there
 */
function elementNamedAt({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number
},): ElementNamed | typeof NOT_CALL_MARKUP {
  for (const {
    name,
    element,
  } of ELEMENT_NAMES) {
    if (text.startsWith(
      name,
      from,
    ) && (!isNameCharacter(text.charAt(from + name.length,),))) {
      return {
        element,
        end: from + name.length,
      };
    }
  }
  return NOT_CALL_MARKUP;
}

/**
 Finds where the attributes of an opening tag end, which is at the `>` that closes the tag.

 Each attribute is a name, an equals sign and a value in quotes, and the value may hold any character but its own quote, so a `>`
 inside a value ends nothing.

 @param text - the text read

 @param from - where the attributes may begin

 @returns the position of the `>` that closes the tag, or that what stands there is no attributes and a `>`
 */
function endOfAttributes({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number
},): Position {
  for (let position = endOfGap({
    text,
    from,
  },); ;) {
    if (text.charAt(position,) === '>') {
      return position;
    }
    /**
     Where the name of this attribute ends.
     */
    const nameEnd = endOfName({
      text,
      from: position,
    },);
    /**
     Where the equals sign after the name stands.
     */
    const equalsAt = endOfGap({
      text,
      from: nameEnd,
    },);
    if ((nameEnd === position) || (text.charAt(equalsAt,) !== '=')) {
      return NOT_CALL_MARKUP;
    }
    /**
     Where the value's opening quote stands, which is the character that closes it.
     */
    const quoteAt = endOfGap({
      text,
      from: equalsAt + 1,
    },);
    /**
     The quote the value opens with.
     */
    const quote = text.charAt(quoteAt,);
    if ((quote !== '"') && (quote !== '\'')) {
      return NOT_CALL_MARKUP;
    }
    /**
     Where the value ends, or that it never does.
     */
    const valueEnd = text.indexOf(
      quote,
      quoteAt + 1,
    );
    if (valueEnd === (-1)) {
      return NOT_CALL_MARKUP;
    }
    position = endOfGap({
      text,
      from: valueEnd + 1,
    },);
  }
}

/**
 Reads the tag that begins at a position, when one does.

 A tag is a `<`, an optional `/`, the marker, the name of an element, the attributes of an opening tag, and a `>`. A marker the
 model's tokenizer printed as a special token has brackets of its own after the first `<`, and one `<` and one `>` more are read
 around it.

 @param text - the text read

 @param at - where the tag may begin

 @returns the tag, or that what stands there is no tag of a call
 */
function tagAt({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number
},): Tag | typeof NOT_CALL_MARKUP {
  if (text.charAt(at,) !== '<') {
    return NOT_CALL_MARKUP;
  }
  /**
   Whether the tag closes the element it names.
   */
  const closing = text.charAt(at + 1,) === '/';
  /**
   Where the marker, or the bracket that opens a marker with brackets of its own, may begin.
   */
  const afterSlash = closing ? (at + 2) : (at + 1);
  /**
   Whether the marker has brackets of its own, which stand around it and end with a `>` before the element's name.
   */
  const bracketed = text.charAt(afterSlash,) === '<';
  /**
   Where the marker ends.
   */
  const markerEnd = endOfMarker({
    text,
    from: bracketed ? (afterSlash + 1) : afterSlash,
  },);
  if (((typeof markerEnd) === 'symbol') || (bracketed && (text.charAt(markerEnd,) !== '>'))) {
    return NOT_CALL_MARKUP;
  }
  /**
   The element the tag names.
   */
  const named = elementNamedAt({
    text,
    from: endOfGap({
      text,
      from: bracketed ? (markerEnd + 1) : markerEnd,
    },),
  },);
  if ((typeof named) === 'symbol') {
    return NOT_CALL_MARKUP;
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
  if (((typeof bracket) === 'symbol') || (text.charAt(bracket,) !== '>')) {
    return NOT_CALL_MARKUP;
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

 @returns the position after the closing tag, or that the text ends first
 */
function endOfArgument({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number
},): Position {
  for (let search = from; ;) {
    /**
     Where a closing tag may begin, which every closing tag does with `</`.
     */
    const at = text.indexOf(
      '</',
      search,
    );
    if (at === (-1)) {
      return NOT_CALL_MARKUP;
    }
    /**
     What stands there, which is a closing tag of a `parameter` element or something the argument holds.
     */
    const tag = tagAt({
      text,
      at,
    },);
    if (((typeof tag) !== 'symbol') && tag.closing
      && (tag.element === 'parameter')) {
      return tag.end;
    }
    search = at + 2;
  }
}

/**
 Moves a reading past the one tag that stands at its position, and past what the tag holds when it opens a parameter.

 @param text - the text read

 @param reading - where the reading stands, which this moves

 @returns whether the text goes on as a call, which is false where it holds anything else
 */
function readOneTag({
  text,
  reading,
}: {
  readonly text: string;
  readonly reading: Reading
},): boolean {
  /**
   The tag that stands here, when a tag does.
   */
  const tag = tagAt({
    text,
    at: reading.position,
  },);
  if ((typeof tag) === 'symbol') {
    return false;
  }
  reading.position = tag.end;
  if (tag.element === 'parameter') {
    // A parameter opens inside a call, and its argument runs to its own closing tag.
    if (tag.closing || (!reading.inCall)) {
      return false;
    }
    /**
     Where the argument ends.
     */
    const argumentEnd = endOfArgument({
      text,
      from: reading.position,
    },);
    if ((typeof argumentEnd) === 'symbol') {
      return false;
    }
    reading.position = argumentEnd;
    return true;
  }
  if (tag.element === 'invoke') {
    // A call opens when none is open, and closes when one is.
    if (tag.closing === (!reading.inCall)) {
      return false;
    }
    reading.inCall = !tag.closing;
    reading.calls += tag.closing ? 1 : 0;
    return true;
  }
  // The element that holds the calls is closed with no opening one, so it stands anywhere outside a call.
  return !reading.inCall;
}

/**
 Tells whether a text is nothing but a tool call written out as call markup.

 One pass moves a position from the start of the text to its end, and never back: each tag and gap is read once, and a search for
 the end of an argument resumes where the last one stopped. A tag read that such a search starts covers characters no other tag read
 covers, so each character is read at most twice, once by a search and once by the read of the tag it stands in, and the time is
 linear in the text whatever the text holds. The space is a handful of positions: nothing recurses and nothing is copied. A call opens, holds its parameters, and closes; the elements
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
   Where the reading stands, which each tag moves on.
   */
  const reading: Reading = {
    position: endOfGap({
      text,
      from: 0,
    },),
    inCall: false,
    calls: 0,
  };
  while (reading.position < text.length) {
    if (!readOneTag({
      text,
      reading,
    },)) {
      return false;
    }
    reading.position = endOfGap({
      text,
      from: reading.position,
    },);
  }
  return (!reading.inCall) && (reading.calls > 0);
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
