/**
 The lines a landing prints, and the text it reads from the programs it runs: the wall-clock prefix the session's scratch
 scripts put on each line, the removal of terminal colour codes from a program's output, and the spelling of a list.

 @module
 */

/**
 Writes one line of a command's report.

 @param line - the line, without its newline
 */
export type Report = (line: string) => void;

/**
 The rate one second is counted at, for turning a time span into a whole number of seconds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The length of the `HH:MM:SS` prefix a line carries, as `%T` in the scratch scripts wrote it.
 */
const CLOCK_TEXT_LENGTH = 8;

/**
 The character code of the control that starts a terminal escape sequence.
 */
const ESCAPE_CODE = 0x1B;

/**
 The character code of the eight-bit form of the same control.
 */
const EIGHT_BIT_ESCAPE_CODE = 0x9B;

/**
 The character code of the left bracket that follows an escape control.
 */
const BRACKET_CODE = 0x5B;

/**
 The character code of a semicolon inside a colour sequence.
 */
const SEMICOLON_CODE = 0x3B;

/**
 The character code of the letter that ends a colour sequence.
 */
const COLOUR_END_CODE = 0x6D;

/**
 The character code of `0`.
 */
const DIGIT_ZERO_CODE = 0x30;

/**
 The character code of `9`.
 */
const DIGIT_NINE_CODE = 0x39;

/**
 The character code of a backslash.
 */
const BACKSLASH_CODE = 0x5C;

/**
 The character code of a single quote.
 */
const SINGLE_QUOTE_CODE = 0x27;

/**
 The backslash character.
 */
const BACKSLASH = String.fromCodePoint(BACKSLASH_CODE,);

/**
 The single quote character.
 */
const SINGLE_QUOTE = String.fromCodePoint(SINGLE_QUOTE_CODE,);

/**
 The escaped single quote a list spelling carries.
 */
const ESCAPED_SINGLE_QUOTE = `${BACKSLASH}${SINGLE_QUOTE}`;

/**
 The doubled backslash a list spelling carries.
 */
const DOUBLED_BACKSLASH = `${BACKSLASH}${BACKSLASH}`;

/**
 Says what time a line was written at, as the session's scratch scripts wrote it.

 @param now - the moment, which a test fixes

 @returns the local time as `HH:MM:SS`

 @example
 ```ts
 const stamp = clockTextOf(new Date('2026-12-18T12:34:56-05:00'),);
 ```
 */
export function clockTextOf(now: Date = new Date(),): string {
  return now.toTimeString()
    .slice(
    0,
    CLOCK_TEXT_LENGTH,
    );
}

/**
 Puts a line's wall-clock prefix on it.

 @param line - the line and the moment, which a test fixes
 
 @param now - one of the fields the request names.

 @returns the line with its `HH:MM:SS ` prefix

 @example
 ```ts
 const line = timedLineOf({ line: 'LANDED feat/a-finished-branch', },);
 ```
 */
export function timedLineOf({
  line,
  now = new Date(),
}: {
  readonly line: string;
  readonly now?: Date;
},): string {
  return `${clockTextOf(now,)} ${line}`;
}

/**
 Says whether a character code is a digit.
 
 @param code - the character code
 
 @returns whether it is `0` through `9`
 */
function isDigitCode(code: number,): boolean {
  return (code >= DIGIT_ZERO_CODE) && (code <= DIGIT_NINE_CODE);
}

/**
 Reads the length of a terminal colour sequence starting at a position, when one starts there.

 @param text - the text being read

 @param index - where the escape control is

 @returns the number of characters the sequence takes, or zero when it is not a colour sequence

 @example
 ```ts
 const length = colourSequenceLengthAt({ text: '\u001B[31mred', index: 0, });
 ```
 */
function colourSequenceLengthAt({
  text,
  index,
}: {
  readonly text: string;
  readonly index: number;
},): number {
  /**
   The character code at the escape control.
   */
  const code = (text.codePointAt(index,) ?? (-1));
  if ((code !== ESCAPE_CODE) && (code !== EIGHT_BIT_ESCAPE_CODE)) {
    return 0;
  }
  if ((text.codePointAt(index + 1,) ?? (-1)) !== BRACKET_CODE) {
    return 0;
  }
  for (let position = index + 2; position < text.length; position += 1) {
    /**
     The character code being read.
     */
    const current = (text.codePointAt(position,) ?? (-1));
    if (current === COLOUR_END_CODE) {
      return (position - index) + 1;
    }
    if ((!isDigitCode(current,)) && (current !== SEMICOLON_CODE)) {
      return 0;
    }
  }
  return 0;
}

/**
 Removes terminal colour codes from a program's output, as the scratch scripts did before printing it.

 @param text - what the program printed

 @returns the same text without colour codes

 @example
 ```ts
 const plain = withoutTerminalColors('\u001B[31mred\u001B[0m',);
 ```
 */
export function withoutTerminalColors(text: string,): string {
  /**
   The characters built without their colour sequences.
   */
  const plain: string[] = [];
  for (let index = 0; index < text.length;) {
    /**
     How many characters a colour sequence at this position takes.
     */
    const length = colourSequenceLengthAt({
      text,
      index,
    },);
    if (length > 0) {
      index += length;
      continue;
    }
    plain.push(text.charAt(index,),);
    index += 1;
  }
  return plain.join('',);
}

/**
 Turns a list of words into the bracketed, quoted form a Python list prints in, so the command's lines keep the words of
 the scripts it replaces.

 @param values - the words to show

 @returns the bracketed list

 @example
 ```ts
 const shown = bracketedListTextOf(['one', 'two'],);
 ```
 */
export function bracketedListTextOf(values: readonly string[],): string {
  return `[${values.map(function quoted(value,) {
    return `'${value.replaceAll(
      BACKSLASH,
      DOUBLED_BACKSLASH,
    )
      .replaceAll(
        SINGLE_QUOTE,
        ESCAPED_SINGLE_QUOTE,
      )}'`;
  },)
    .join(', ',)}]`;
}

/**
 The seconds a span took, shown to one decimal place as the scratch scripts showed it.

 @param milliseconds - the span, in milliseconds

 @returns the span in seconds, written to one decimal place

 @example
 ```ts
 const seconds = secondsTextOf(1_250,);
 ```
 */
export function secondsTextOf(milliseconds: number,): string {
  return (milliseconds / MILLISECONDS_PER_SECOND).toFixed(1,);
}
