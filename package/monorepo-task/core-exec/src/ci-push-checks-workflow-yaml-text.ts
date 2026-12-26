/**
 Character scans and scalar syntax for the small YAML reader of the push-checks workflow.

 Imports only `node:` modules and sibling files that do, because the plan runs with the runner's own Node.

 @module
 */

import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region The values a workflow document holds

/**
 The value a YAML null scalar holds, distinct from a missing value.
 */
export const YAML_NULL: unique symbol = Symbol('YAML document null scalar value',);

/**
 One value a workflow YAML document holds.
 */
export type YamlValue =
  | string
    | number
    | boolean
    | typeof YAML_NULL
    | YamlValue[]
    | Map<string, YamlValue>;

/**
 A document the reader could not follow.
 */
export class WorkflowYamlReadError extends Error {
  /**
   Names the failure for logs and tests.
   */
  override readonly name = 'WorkflowYamlReadError';
}

/**
 One walk over a text: its place in the characters.
 */
export type TextWalk = {
  at: number;
};

//endregion The values a workflow document holds

//region Character scans

/**
 How many hexadecimal digits a unicode escape holds.
 */
const UNICODE_ESCAPE_DIGITS = 4;
/**
 The radix a hexadecimal number is read in.
 */
const HEX_RADIX = 16;

/**
 Whether a character is YAML whitespace.

 @param character - one character, or the empty string past the end

 @returns whether it is whitespace

 @example
 ```ts
 isYamlSpace(' '); // true
 ```
 */
export function isYamlSpace(character: string,): boolean {
  return (character !== '') && (character.trim() === '');
}

/**
 Whether a character ends a flow name or plain scalar.

 @param character - one character

 @returns whether it is whitespace, a comma, a closing bracket or a closing brace

 @example
 ```ts
 isFlowNameStop(','); // true
 ```
 */
export function isFlowNameStop(character: string,): boolean {
  return isYamlSpace(character,)
    || (character === ',')
    || (character === ']')
    || (character === '}');
}

/**
 Whether a character ends a plain flow scalar.

 @param character - one character

 @returns whether it is a comma, a closing bracket or a closing brace

 @example
 ```ts
 isFlowScalarStop(']'); // true
 ```
 */
export function isFlowScalarStop(character: string,): boolean {
  return (character === ',') || (character === ']')
    || (character === '}');
}

/**
 Whether a character is a decimal digit.

 @param character - one character

 @returns whether it is a digit from 0 to 9

 @example
 ```ts
 isDecimalDigit('7'); // true
 ```
 */
export function isDecimalDigit(character: string,): boolean {
  return (character >= '0') && (character <= '9');
}

/**
 Whether a character is a hexadecimal digit.

 @param character - one character

 @returns whether it is a digit or one of a to f, either case

 @example
 ```ts
 isHexDigit('f'); // true
 ```
 */
export function isHexDigit(character: string,): boolean {
  return isDecimalDigit(character,)
    || ((character >= 'a') && (character <= 'f'))
    || ((character >= 'A') && (character <= 'F'));
}

/**
 Whether a character is a plus or a minus.

 @param character - one character

 @returns whether it is a sign

 @example
 ```ts
 isSign('-'); // true
 ```
 */
export function isSign(character: string,): boolean {
  return (character === '+') || (character === '-');
}

/**
 Whether a character is a non-zero decimal digit.

 @param character - one character

 @returns whether it is a digit from 1 to 9

 @example
 ```ts
 isNonZeroDigit('1'); // true
 ```
 */
export function isNonZeroDigit(character: string,): boolean {
  return (character >= '1') && (character <= '9');
}

//endregion Character scans

//region Scalars

/**
 The end of a valid exponent after a mantissa, or its start when none follows.

 @param text - the scalar text

 @param start - where the examine starts

 @returns where the number ends, or the start when the exponent is absent or invalid

 @example
 ```ts
 exponentEndOf({ text: '1e3', start: 1 }); // 3
 ```
 */
function exponentEndOf({
  text,
  start,
}: {
  readonly text: string;
  readonly start: number;
},): number {
  /**
   The character at the examine.
   */
  const character = text.charAt(start,);
  if ((character !== 'e') && (character !== 'E')) return start;
  /**
   The place after the exponent marker and the exponent digits counted.
   */
  const state = {
    at: start + 1,
    digits: 0,
  };
  if (isSign(text.charAt(state.at,),)) state.at += 1;
  while ((state.at < text.length) && isDecimalDigit(text.charAt(state.at,),)) {
    state.at += 1;
    state.digits += 1;
  }
  return state.digits === 0 ? start : state.at;
}

/**
 Whether a text is a YAML 1.2 core schema integer.

 @param text - the trimmed scalar text

 @returns whether it is an integer

 @example
 ```ts
 isIntegerScalar('30'); // true
 ```
 */
function isIntegerScalar(text: string,): boolean {
  if (text === '') return false;
  /**
   The place after an optional sign.
   */
  const start = isSign(text.charAt(0,),) ? 1 : 0;
  if (start >= text.length) return false;
  /**
   The first digit.
   */
  const first = text.charAt(start,);
  if (first === '0') return start === (text.length
    - 1);
  if (!isNonZeroDigit(first,)) return false;
  for (let at = start + 1; at < text.length; at += 1) {
    if (!isDecimalDigit(text.charAt(at,),)) return false;
  }
  return true;
}

/**
 Whether a text is a YAML 1.2 core schema float.

 @param text - the trimmed scalar text

 @returns whether it is a float

 @example
 ```ts
 isFloatScalar('1.5'); // true
 ```
 */
function isFloatScalar(text: string,): boolean {
  if (text === '') return false;
  /**
   The scan state: its place, the digits before and after a point, and whether a point stands here.
   */
  const state = {
    at: isSign(text.charAt(0,),) ? 1 : 0,
    before: 0,
    after: 0,
    hasPoint: false,
  };
  while ((state.at < text.length) && isDecimalDigit(text.charAt(state.at,),)) {
    state.at += 1;
    state.before += 1;
  }
  if (text.charAt(state.at,) === '.') {
    state.hasPoint = true;
    state.at += 1;
    while ((state.at < text.length) && isDecimalDigit(text.charAt(state.at,),)) {
      state.at += 1;
      state.after += 1;
    }
  }
  if ((state.before === 0) && (state.after === 0)) return false;
  /**
   Where an exponent ends, when one stands here.
   */
  const end = exponentEndOf({
    text,
    start: state.at,
  },);
  /**
   Whether the number carries an exponent.
   */
  const hasExponent = end !== state.at;
  if ((!state.hasPoint) && (!hasExponent)) return false;
  return (hasExponent ? end : state.at) === text.length;
}

/**
 A plain scalar as YAML 1.2 core schema reads it.

 @param text - the scalar's text

 @returns its value

 @example
 ```ts
 plainScalarOf('30'); // 30
 ```
 */
export function plainScalarOf(text: string,): YamlValue {
  /**
   The trimmed scalar text.
   */
  const trimmed = text.trim();
  if ((trimmed === '') || (trimmed === '~')
    || (trimmed === 'null')
    || (trimmed === 'Null')
    || (trimmed === 'NULL')) return YAML_NULL;
  if ((trimmed === 'true') || (trimmed === 'True')
    || (trimmed === 'TRUE')) return true;
  if ((trimmed === 'false') || (trimmed === 'False')
    || (trimmed === 'FALSE')) return false;
  if (isIntegerScalar(trimmed,)) return Number(trimmed,);
  if (isFloatScalar(trimmed,)) return Number(trimmed,);
  return trimmed;
}

/**
 One quoted scalar from a place in a text, advancing the walk past its closing quote.

 @param text - the text

 @param walk - its place

 @returns the scalar's value

 @throws {@link WorkflowYamlReadError} when the quote never closes or holds an escape this reader does not know

 @example
 ```ts
 const walk = { at: 0 };
 quotedAt({ text: "'a''b'", walk }); // "a'b"
 ```
 */
export function quotedAt({
  text,
  walk,
}: {
  readonly text: string;
  readonly walk: TextWalk;
},): string {
  /**
   The quote that opened it.
   */
  const quote = text.charAt(walk.at,);
  walk.at += 1;
  /**
   The value read so far.
   */
  const state = { value: '', };
  while (walk.at < text.length) {
    /**
     The character read now.
     */
    const character = text.charAt(walk.at,);
    if (quote === '\'') {
      if (character === '\'') {
        if (text.charAt(walk.at + 1,) === '\'') {
          state.value += '\'';
          walk.at += 2;
          continue;
        }
        walk.at += 1;
        return state.value;
      }
      state.value += character;
      walk.at += 1;
      continue;
    }
    if (character === '"') {
      walk.at += 1;
      return state.value;
    }
    if (character === '\\') {
      /**
       The escaped character.
       */
      const escaped = text.charAt(walk.at + 1,);
      if ((escaped === 'n') || (escaped === 'r')
        || (escaped === 't')
        || (escaped === '"')
        || (escaped === '\\')
        || (escaped === '/')) {
        state.value += escaped === 'n'
          ? '\n'
          : escaped === 'r'
            ? '\r'
            : escaped === 't'
              ? '\t'
              : escaped;
      }
      else if (escaped === 'u') {
        /**
         The digits of the code point.
         */
        const digits = text.slice(
          walk.at + 2,
          walk.at + 2
            + UNICODE_ESCAPE_DIGITS,
        );
        if (digits.length !== UNICODE_ESCAPE_DIGITS) {
          throw new WorkflowYamlReadError('a unicode escape holds no four hex digits',);
        }
        for (let at = 0; at < digits.length; at += 1) {
          if (!isHexDigit(digits.charAt(at,),)) {
            throw new WorkflowYamlReadError('a unicode escape holds no four hex digits',);
          }
        }
        state.value += String.fromCodePoint(Number.parseInt(
          digits,
          HEX_RADIX,
        ),);
        walk.at += UNICODE_ESCAPE_DIGITS;
      }
      else throw new WorkflowYamlReadError(`the escape \\${escaped} is not read`,);
      walk.at += 2;
      continue;
    }
    state.value += character;
    walk.at += 1;
  }
  throw new WorkflowYamlReadError('a quoted scalar never closes',);
}

/**
 The text before an unquoted comment: a `#` at the start or after a blank.

 @param text - one line's value text

 @returns the text without its comment

 @example
 ```ts
 withoutComment('a # b'); // 'a'
 ```
 */
export function withoutComment(text: string,): string {
  /**
   The quote state: none, single or double.
   */
  const state = { quote: '', };
  for (let at = 0; at < text.length; at += 1) {
    /**
     The character read now.
     */
    const character = text.charAt(at,);
    if (state.quote === '') {
      if ((character === '#') && ((at === 0) || isYamlSpace(text.charAt(at - 1,),))) {
        return text.slice(
          0,
          at,
        )
          .trimEnd();
      }
      if ((character === '\'') || (character === '"')) state.quote = character;
      continue;
    }
    if (state.quote === '"') {
      if (character === '\\') at += 1;
      else if (character === '"') state.quote = '';
      continue;
    }
    if (character === '\'') {
      if (text.charAt(at + 1,) === '\'') at += 1;
      else state.quote = '';
    }
  }
  return text;
}

//endregion Scalars

//region Block and anchor markers

/**
 Whether a header begins a block scalar: `|` or `>`, each with optional chomping and indent indicators.

 @param text - the trimmed value text

 @returns whether it is a block scalar header

 @example
 ```ts
 isBlockScalarHeader('|+2'); // true
 ```
 */
export function isBlockScalarHeader(text: string,): boolean {
  /**
   The first character.
   */
  const first = text.charAt(0,);
  if ((first !== '|') && (first !== '>')) return false;
  /**
   The place after the style marker.
   */
  const state = { at: 1, };
  if (isSign(text.charAt(state.at,),)) state.at += 1;
  if (isNonZeroDigit(text.charAt(state.at,),)) state.at += 1;
  if (isSign(text.charAt(state.at,),)) state.at += 1;
  return state.at === text.length;
}

/**
 The indent digit of a block scalar header, if one is written.

 @param header - the block scalar header

 @returns the digit, or the empty string when the header holds none

 @example
 ```ts
 indentDigitOf('|2'); // '2'
 ```
 */
export function indentDigitOf(header: string,): string {
  for (let at = 1; at < header.length; at += 1) {
    /**
     The character read now.
     */
    const character = header.charAt(at,);
    if (isNonZeroDigit(character,)) return character;
  }
  return '';
}

/**
 An anchor name and the value text after it.

 @param text - the trimmed value text

 @returns the anchor's name and remaining value text, or nothing when the text starts no anchor

 @example
 ```ts
 anchorHeadOf('&a 1'); // present({ name: 'a', rest: '1' })
 ```
 */
export function anchorHeadOf(text: string,): Absence<{
  readonly name: string;
  readonly rest: string;
}> {
  if (!text.startsWith('&',)) return NOTHING_FOUND;
  /**
   Where the anchor name ends.
   */
  const state = { end: 1, };
  while ((state.end < text.length) && (!isYamlSpace(text.charAt(state.end,),))) state.end += 1;
  if (state.end === 1) return NOTHING_FOUND;
  return present({
    name: text.slice(
      1,
      state.end,
    ),
    rest: text.slice(state.end,)
      .trim(),
  },);
}

//endregion Block and anchor markers

//region Comparing parsed values

/**
 The canonical text of one YAML value: mapping keys sorted, comments and block styles already resolved.

 @param value - the value

 @returns text equal for two values with the same parsed content

 @example
 ```ts
 canonicalYamlOf(new Map([['a', 1]])); // '{"a":1}'
 ```
 */
export function canonicalYamlOf(value: YamlValue,): string {
  if (value === YAML_NULL) return 'null';
  if (Array.isArray(value,)) {
    return `[${value.map(function itemOf(item: YamlValue,): string {
      return canonicalYamlOf(item,);
    },)
      .join(',',)}]`;
  }
  if (value instanceof Map) {
    return `{${[...value.entries(),]
      .toSorted(function byKey(
        left: readonly [
          string,
          YamlValue
        ],
        right: readonly [
          string,
          YamlValue
        ],
      ): number {
        return left[0]
          .localeCompare(right[0],);
      },)
      .map(function entryOf([key, item,]: readonly [
        string,
        YamlValue
      ],): string {
        return `${JSON.stringify(key,)}:${canonicalYamlOf(item,)}`;
      },)
      .join(',',)}}`;
  }
  return JSON.stringify(value,);
}

//endregion Comparing parsed values
