/**
 Reading one tag of call markup out of a text: the marker, the element's name, its quoted attributes, and the bracket that closes it.

 A tag is a `<`, an optional `/`, an optional second `<` (the first captured message printed one marker as a special token with
 brackets of its own), a marker made of two full-width bars around a word, the name of an element, the attributes of an opening tag,
 and a `>`. The elements are the ones four runs of 2026-12-08 wrote their calls as text with, kept in `a-call-written-as-text-fixture.ts`.
 Every read here moves forward from the place it is given and reads each character it passes once.

 @module
 */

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
export const NOT_CALL_MARKUP: unique symbol = Symbol('the text is not a call written as markup at this point',);

/**
 A place in the text, or that the markup does not go on there.
 */
type Position = number | typeof NOT_CALL_MARKUP;

/**
 The elements a call written as text is made of, by the name each stands under in its tag.
 */
export type Element =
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
export type Tag = {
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

 @example
 ```ts
 const next = endOfGap({ text: 'a  b', from: 1, },);
 ```
 */
export function endOfGap({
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

 @example
 ```ts
 const tag = tagAt({ text: 'plain words', at: 0, },);
 ```
 */
export function tagAt({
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
