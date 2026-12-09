/**
 Telling a last assistant message that ends in a tool call written out as text from one that merely quotes call markup in what it says.

 Some models, now and then, write the call they mean to make as the characters of their own call markup, with no call beside them:
 nothing runs, Pi settles, and a driver that read the end of that turn as the end of the run ended the run as finished in the middle
 of its work. The markup is the one four runs of 2026-12-08 ended on, kept whole in `a-call-written-as-text-fixture.ts` and named in
 `doc/the-answer-that-is-only-a-call-written-as-text-of-2026-12-08.md`: an `invoke` element that names the call and holds one
 `parameter` element for each argument, every element's name behind a marker made of two full-width vertical bars around a word
 (`DSML` in all of them), and a closing `calls` element that no opening one stands in front of. In the first run the marker of one
 `parameter` opening was printed as a special token with brackets of its own, so that opening stands as two `<` and a `>` before the
 word.

 A message ends in such a call when it holds no tool call of its own and its text, from some position to its last character, is call
 markup: the elements, their attributes, the gaps between them, and what a `parameter` element holds, which is the argument and may be
 anything at all, markup included. What stands before that position does not matter, because a model that wrote a sentence and then
 its call as text has made no call either, and the second run of this round ended that way. Words after a call, or between a call and
 the end, are the message's own: a report that quotes a call and goes on is no call that was not made. A report whose last words are a
 quoted call is read as one, which the README states as the price.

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
 What the reading holds of a call that began at some earlier tag and has not gone wrong: nothing, or the place its next tag must begin
 and where it stands.
 */
type Chain =
  | { readonly mode: 'none' }
    | {
      /**
       Between the tags of one call, or of two calls: a call has opened and not yet closed (`in-call`), or a call has closed and the
       text may end here (`between-calls`).
       */
      readonly mode: 'in-call' | 'between-calls';

      /**
       Where the next tag must begin, which is the first character after the gap that follows the last tag read.
       */
      readonly next: number;
    };

/**
 Where the reading of a text stands after the tags it has gone over: where it looks for the next `<`, the call that is standing
 between tags, and whether a call is inside an argument waiting for the closing tag of its parameter.

 The reading never looks for where the tail begins. A tail may begin at any tag that opens a call, and the readings that began at
 two such tags and stand at the same place in the same state go on as one, because what they read from there is the same. So no more
 than two stand at once: one between tags, which dies at the first character that is no tag of a call, and one inside an argument,
 which waits for a closing tag of its parameter, and every call that opens inside that argument starts a reading of its own.
 */
type Reading = {
  readonly cursor: number;
  readonly inArgument: boolean;
  readonly chain: Chain;
};

/**
 The reading with no call standing anywhere, which is where a text begins.
 */
const NO_CHAIN: Chain = { mode: 'none', };

/**
 Where the reading of every text starts.
 */
const START_OF_READING: Reading = {
  cursor: 0,
  inArgument: false,
  chain: NO_CHAIN,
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
 Where the call that was standing between tags stands after the tag at a place, or that it died.

 @param chain - the call that was standing between tags before this tag

 @param at - where the tag begins

 @param tag - the tag that begins there

 @param next - where the next tag of the call must begin if this tag belongs to it

 @returns the call after the tag, or none when the tag does not go on from where the call stood
 */
function chainContinuedBy({
  chain,
  at,
  tag,
  next,
}: {
  readonly chain: Chain;
  readonly at: number;
  readonly tag: Tag;
  readonly next: number
},): Chain {
  if ((chain.mode === 'none') || (chain.next !== at)) {
    return NO_CHAIN;
  }
  if ((chain.mode === 'between-calls') && (tag.element === 'invoke') && (!tag.closing)) {
    return {
      mode: 'in-call',
      next,
    };
  }
  // The element that holds the calls is closed with no opening one, so it stands anywhere between two calls.
  if ((chain.mode === 'between-calls') && (tag.element === 'calls')) {
    return {
      mode: 'between-calls',
      next,
    };
  }
  if ((chain.mode === 'in-call') && (tag.element === 'invoke') && tag.closing) {
    return {
      mode: 'between-calls',
      next,
    };
  }
  return NO_CHAIN;
}

/**
 Moves a reading past the one candidate for a tag it found, and past the tag when it is one.

 A tag that is no more than a `<` with words after it breaks the call that was standing, and an argument goes on over it. A tag that is
 one goes on from a call that was due at it, closes the argument that was waiting when it closes a parameter, opens an argument when
 it opens a parameter of a call that was due at it, and starts a call of its own when it opens one.

 @param text - the text read

 @param reading - where the reading stands

 @param at - where the `<` it found stands

 @param tag - the tag that begins there, or that none does

 @returns where the reading stands after it
 */
function readingAfter({
  text,
  reading,
  at,
  tag,
}: {
  readonly text: string;
  readonly reading: Reading;
  readonly at: number;
  readonly tag: Tag | typeof NOT_CALL_MARKUP
},): Reading {
  if (typeof tag === 'symbol') {
    return {
      cursor: at + 1,
      inArgument: reading.inArgument,
      chain: NO_CHAIN,
    };
  }
  /**
   Where the next tag of a call this tag belongs to must begin.
   */
  const next = endOfGap({
    text,
    from: tag.end,
  },);
  /**
   Whether this tag is the closing tag of the parameter whose argument a call is waiting inside.
   */
  const closesTheArgument = reading.inArgument && tag.closing && (tag.element === 'parameter');
  /**
   Whether this tag opens the parameter of a call that was standing between tags and due at it.
   */
  const opensAnArgument = (!tag.closing) && (tag.element === 'parameter') && (reading.chain.mode === 'in-call')
    && (reading.chain.next === at);
  /**
   The call standing between tags after this tag: one that waited for the closing tag now has it, one that was due at this tag goes
   on, and a tag that opens a call starts one, whatever stands before it.
   */
  const continued = chainContinuedBy({
    chain: reading.chain,
    at,
    tag,
    next,
  },);
  /**
   The call standing between tags when none goes on and none was waiting.
   */
  const started: Chain = ((tag.element === 'invoke') && (!tag.closing)) ? {
    mode: 'in-call',
    next,
  } : NO_CHAIN;
  return {
    cursor: tag.end,
    inArgument: (reading.inArgument && (!closesTheArgument)) || opensAnArgument,
    chain: closesTheArgument ? {
      mode: 'in-call',
      next,
    } : ((continued.mode === 'none') ? started : continued),
  };
}

/**
 Tells whether a text ends in tool call markup: some position, which may be anywhere, to its last character is one or more whole
 calls, with gaps allowed at the end.

 One pass moves a cursor from the start of the text to its end and never back. It finds each `<` with one search that resumes where
 the last tag ended, reads the tag that stands there once, and keeps in `Reading` at most one call standing between tags and one inside
 an argument, which is all that has to be remembered of the tails that may begin anywhere before the cursor. So the pass does not look
 for where the tail begins and does not read a text from each place a tail might: a long report with one call at its very end is read
 once from the start, and the call is taken for the tail when the cursor reaches it. A character is read a bounded number of times: by
 the search for `<`, by the read of the tag it stands in, and by the scan of a quoted value that opens at the nearest tag before it (at
 most one for each kind of quote), so the time is linear in the text whatever the text holds. The space is the reading's three
 fields: nothing recurses and nothing is copied.

 @param text - the text of a message

 @returns whether the last character of the text is the end of a whole call that nothing but gaps follows

 @example
 ```ts
 const written = endsInCallMarkup('plain words',);
 ```
 */
export function endsInCallMarkup(text: string,): boolean {
  for (let reading = START_OF_READING; ;) {
    /**
     Where the next candidate for a tag stands.
     */
    const at = text.indexOf(
      '<',
      reading.cursor,
    );
    if (at === -1) {
      return (reading.chain.mode === 'between-calls') && (reading.chain.next === text.length);
    }
    reading = readingAfter({
      text,
      reading,
      at,
      tag: tagAt({
        text,
        at,
      },),
    },);
  }
}

/**
 Tells whether a finished assistant message ends in a tool call written out as text: it holds no tool call of its own, and its text
 ends in call markup, whatever words stand before the markup.

 A message that made a call, whatever else its text says, is a call that was made. A message whose text is empty says nothing, which
 is a state of its own. A message whose text has words of its own after its last call is a report that quotes a call and goes on.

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
