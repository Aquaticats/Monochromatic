/**
 Readers for the whitespace, numbers, attributes, and self-closing elements of the
 Aquaticat master glyph strip SVG.

 The strip is exported from Figma, and its scanner and attribute reader live here
 so {@link ./parse-svg.ts} stays within the source line budget.

 @module
 */

//region Whitespace

/**
 Every character JavaScript's `\s` class matches: the five ASCII whitespace controls, the space,
 the line terminators, and the space separators and byte-order mark beyond ASCII.
 
 Written as one string rather than as code ranges because the class is not contiguous.
 */
const WHITESPACE_CHARACTERS = '\t\n\v\f\r \u00A0\u1680'
  + '\u2000\u2001\u2002\u2003\u2004\u2005\u2006\u2007\u2008\u2009\u200A'
  + '\u2028\u2029\u202F\u205F\u3000\uFEFF';

/**
 Reports one index as absent, which is what {@link String.prototype.indexOf} answers.
 
 The name exists because the linter reads a bare `-1` inside a comparison as a nested binary
 expression, and because every site here is asking the same question: where did this literal
 first appear, or is it not in the text at all.
 */
export const NOT_FOUND = -1;

/**
 Checks whether one character is whitespace, counting the empty string as not.
 
 The empty string is what {@link String.charAt} reports where an index falls outside the text, and
 treating it as non-whitespace is what ends a run at either edge without a bounds check.
 
 @param character - one character, or the empty string where an index falls outside the text
 
 @returns whether the character is one JavaScript's `\s` class matches
 
 @example
 ```ts
 isWhitespaceCharacter('\n'); // true
 isWhitespaceCharacter(''); // false
 ```
 */
function isWhitespaceCharacter(character: string,): boolean {
  return (character !== '')
    && WHITESPACE_CHARACTERS.includes(character,);
}

/**
 Finds where the whitespace run starting at one index ends.
 
 @param text - text to scan
 
 @param start - index the run begins at, whose character the caller already found to be whitespace
 
 @returns index one past the last whitespace character of the run
 
 @example
 ```ts
 whitespaceRunEnd({ text: '<rect  width', start: 5 }); // 7
 ```
 */
export function whitespaceRunEnd({
  text,
  start,
}: {
  readonly text: string;
  readonly start: number;
},): number {
  /**
   Index the scan has reached.
   */
  let cursor = start;
  while (isWhitespaceCharacter(text.charAt(cursor,),))
    cursor += 1;
  return cursor;
}

//endregion Whitespace

//region Numbers

/**
 Checks whether one character is an ASCII decimal digit, the only digit class the strip uses.
 
 @param character - one character, or the empty string where an index falls outside the text
 
 @returns whether the character sits in `0` through `9`
 
 @example
 ```ts
 isAsciiDigit('7'); // true
 ```
 */
function isAsciiDigit(character: string,): boolean {
  return (character >= '0')
    && (character <= '9');
}

/**
 Finds where the decimal run starting at one index ends.
 
 The shape is `\d+(?:\.\d+)?`: an integer run, then a fraction only when a point is followed by
 at least one digit. A point with no digit before or after it is left for the caller, which is
 what keeps `translate(.5)` and `translate(1.)` from reading as canonical transforms.
 
 @param text - text to scan
 
 @param start - index the integer run begins at
 
 @returns index one past the last digit of the run
 
 @example
 ```ts
 decimalRunEnd({ text: '645.5)', start: 0 }); // 5
 decimalRunEnd({ text: '645.)', start: 0 }); // 3
 decimalRunEnd({ text: '.5)', start: 0 }); // 0
 ```
 */
export function decimalRunEnd({
  text,
  start,
}: {
  readonly text: string;
  readonly start: number;
},): number {
  /**
   Index the scan has reached.
   */
  let cursor = start;
  while (isAsciiDigit(text.charAt(cursor,),))
    cursor += 1;
  // `\d+` needs one integer digit before any point belongs to the number.
  if (cursor === start)
    return start;
  if (text.charAt(cursor,) !== '.')
    return cursor;
  /**
   Index one past the last fraction digit, or one past the point when the fraction is empty.
   */
  let fractionEnd = cursor + 1;
  while (isAsciiDigit(text.charAt(fractionEnd,),))
    fractionEnd += 1;
  if (fractionEnd === (cursor + 1))
    return cursor;
  return fractionEnd;
}

/**
 Finds where one SVG path number ends: an optional sign, digits with an optional
 fraction or a leading-point fraction, and an optional exponent.
 
 @param text - text to scan
 
 @param start - index the number begins at, at its sign, first digit, or leading point
 
 @returns index one past the last character of the number, or `start` when no number starts there
 
 @example
 ```ts
 svgNumberRunEnd({ text: '.5 1e3', start: 0 }); // 2
 svgNumberRunEnd({ text: '.5 1e3', start: 3 }); // 6
 ```
 */
export function svgNumberRunEnd({
  text,
  start,
}: {
  readonly text: string;
  readonly start: number;
},): number {
  /**
   Index the scan has reached.
   */
  let cursor = start;
  /**
   Character under examination, read at each step of the grammar.
   */
  const sign = text.charAt(cursor,);
  if ((sign === '+') || (sign === '-'))
    cursor += 1;
  /**
   Integer digits before a fraction point.
   */
  let integerDigits = 0;
  while (isAsciiDigit(text.charAt(cursor,),)) {
    cursor += 1;
    integerDigits += 1;
  }
  if (text.charAt(cursor,) === '.') {
    /**
     Index one past the fraction point.
     */
    let fractionCursor = cursor + 1;
    /**
     Fraction digits after the point.
     */
    let fractionDigits = 0;
    while (isAsciiDigit(text.charAt(fractionCursor,),)) {
      fractionCursor += 1;
      fractionDigits += 1;
    }
    if ((integerDigits === 0) && (fractionDigits === 0))
      return start;
    cursor = fractionCursor;
  }
  else if (integerDigits === 0) {
    return start;
  }
  /**
   Character that may open an exponent.
   */
  const exponentMarker = text.charAt(cursor,);
  if ((exponentMarker === 'e') || (exponentMarker === 'E')) {
    /**
     Index of the exponent's first sign or digit.
     */
    let exponentCursor = cursor + 1;
    /**
     Optional exponent sign.
     */
    const exponentSign = text.charAt(exponentCursor,);
    if ((exponentSign === '+') || (exponentSign === '-'))
      exponentCursor += 1;
    /**
     Index where the exponent's digits start.
     */
    const exponentDigitsStart = exponentCursor;
    while (isAsciiDigit(text.charAt(exponentCursor,),))
      exponentCursor += 1;
    if (exponentCursor > exponentDigitsStart)
      cursor = exponentCursor;
  }
  return cursor;
}

//endregion Numbers

//region Attributes

/**
 Sentinel returned by {@link attr} when the named attribute is genuinely
 absent. A `unique symbol` because an empty string is a valid attribute
 value, so no falsy default can stand in for "not found"; callers narrow
 identity with `=== ATTRIBUTE_ABSENT`.
 */
export const ATTRIBUTE_ABSENT: unique symbol = Symbol('aquaticat/svg-attribute-not-present-in-element',);

/**
 Matches one attribute of a raw attribute string: its name, the quote that
 opens its value, and that value. Matching a whole attribute at a time keeps a
 `name=<quote>` sequence inside another attribute's value, or a name that
 merely ends with the sought one, from being read as the attribute itself.
 */
/* oxlint-disable no-restricted-syntax/no-regex -- SVG attribute tokenizer: one name of non-space, non-`=` characters, then one quoted value. The lazy value stops at the next matching quote, so every character is visited a bounded number of times; the input is one element's attribute string from a bounded master strip. */
const ATTRIBUTE_REGEX = /(?<name>[^\s=]+)\s*=\s*(?<quote>['"])(?<value>.*?)\k<quote>/gsu;
/* oxlint-enable no-restricted-syntax/no-regex */

/**
 Extracts an XML attribute value by name from a raw attribute string.
 Accepts both double- and single-quoted values: the Figma-exported master
 strip SVG this parser reads uses single quotes throughout.
 
 @param attrs - raw XML attribute string to search
 
 @param name - attribute name to extract
 
 @returns attribute value, or {@link ATTRIBUTE_ABSENT} if not found
 
 @example
 ```ts
 attr({ attrs: 'fill="red" stroke="black"', name: 'fill' }); // 'red'
 attr({ attrs: "fill='red' stroke='black'", name: 'fill' }); // 'red'
 ```
 */
export function attr({
  attrs,
  name,
}: {
  readonly attrs: string;
  readonly name: string;
},): string | typeof ATTRIBUTE_ABSENT {
  for (const match of attrs.matchAll(ATTRIBUTE_REGEX,)) {
    /**
     Name and value of the attribute the current match spans, if it captured both.
     */
    const { groups, } = match;
    if (groups?.name === name)
      return groups.value ?? '';
  }
  return ATTRIBUTE_ABSENT;
}

//endregion Attributes

//region Element scanning

/**
 One self-closing element the master strip draws.
 */
export type SelfClosingElement = {
  /**
   Element name, one of the two names the master strip uses.
   */
  readonly tag: 'rect' | 'path';
  /**
   Raw attribute text between the element name and the closing `/>`.
   */
  readonly attrs: string;
};

/**
 Element names the master strip draws, in the order the pattern this scan replaces listed them.
 */
const RECT_ELEMENT_NAME = 'rect';

/**
 Name of the other element the master strip draws; both names are the same length.
 */
const PATH_ELEMENT_NAME = 'path';

/**
 Reports the element name one opening holds, or the empty string when it holds neither name.
 
 The empty string stands in for absence here because no element name is empty, so the two cases
 cannot be confused; that is the one thing an attribute value could not promise at
 {@link ATTRIBUTE_ABSENT}.
 
 @param svgContent - full SVG file content
 
 @param start - index one past the opening `<`, where the name belongs
 
 @returns element name at that index, or the empty string when no name starts there
 
 @example
 ```ts
 elementNameAt({ svgContent: '<rect width="1" />', start: 1 }); // 'rect'
 ```
 */
function elementNameAt({
  svgContent,
  start,
}: {
  readonly svgContent: string;
  readonly start: number;
},): string {
  if (svgContent.startsWith(
    RECT_ELEMENT_NAME,
    start,
  ))
    return RECT_ELEMENT_NAME;
  if (svgContent.startsWith(
    PATH_ELEMENT_NAME,
    start,
  ))
    return PATH_ELEMENT_NAME;
  return '';
}

/**
 Reads every self-closing `<rect .../>` and `<path .../>` element in strip order.
 
 One cursor replaces the global pattern this scan used to run through `matchAll`. An element needs
 an opening `<`, a name, one whitespace character, and a `/>` terminator with no `>` between the
 name and it, so the scan resumes at the next `<` unless all of those hold. The first `>` at or
 after the name decides each attempt and that search only moves forward, so an export whose last
 opener never terminates costs one pass of the document rather than a rescan per opener.
 
 @param svgContent - full SVG file content
 
 @returns self-closing elements in the order they appear
 
 @example
 ```ts
 selfClosingElements('<rect width="1" /><path d="M0 0" />').length; // 2
 ```
 */
export function selfClosingElements(svgContent: string,): SelfClosingElement[] {
  /**
   Elements found so far, in the order they appear.
   */
  const elements: SelfClosingElement[] = [];
  /**
   Index of the next `<` the scan has not ruled out.
   */
  let cursor = 0;
  /**
   Index of the first `>` at or after the element name under examination, or `NOT_FOUND` when the
   document holds no further `>`.
   */
  let closingAngle = svgContent.indexOf('>',);
  while (cursor < svgContent.length) {
    /**
     Index of the opening `<` this attempt reads from.
     */
    const opening = svgContent.indexOf(
      '<',
      cursor,
    );
    if (opening === NOT_FOUND)
      break;
    /**
     Index one past the opening `<`, where the element name belongs.
     */
    const nameStart = opening + 1;
    /**
     Element name at the opening, or the empty string when the `<` starts something else.
     */
    const tag = elementNameAt({
      svgContent,
      start: nameStart,
    },);
    if (tag === '') {
      cursor = nameStart;
      continue;
    }
    /**
     Index one past the name, where the separator whitespace belongs.
     */
    const attrsStart = nameStart + tag.length;
    if (!isWhitespaceCharacter(svgContent.charAt(attrsStart,),)) {
      cursor = nameStart;
      continue;
    }
    if (closingAngle < attrsStart) {
      closingAngle = svgContent.indexOf(
        '>',
        attrsStart,
      );
    }
    // Without a `>` ahead no later opener can terminate either, so the scan is finished.
    if (closingAngle === NOT_FOUND)
      break;
    if (svgContent.charAt(closingAngle - 1,) !== '/') {
      cursor = nameStart;
      continue;
    }
    elements.push({
      tag: tag === RECT_ELEMENT_NAME ? 'rect' : 'path',
      attrs: svgContent.slice(
        whitespaceRunEnd({
          text: svgContent,
          start: attrsStart,
        },),
        closingAngle - 1,
      ),
    },);
    cursor = closingAngle + 1;
  }
  return elements;
}

//endregion Element scanning
