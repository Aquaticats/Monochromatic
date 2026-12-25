/**
 Reads one line that `strace` wrote with `--decode-fds=path`: the call, its arguments and what it answered.

 `strace` writes a path in two ways, both with C escapes (`\"`, `\\`, `\n`, octal bytes):
 as a quoted argument, and after a file descriptor between angle brackets,
 where `<` and `>` of the name are escaped too.

 Pure text work, so it can be tested without running anything.

 @module
 */

//region Types

/**
 One finished call: its name, its arguments as written, and the text after ` = `.
 */
export type TracedCall = {
  readonly name: string;
  readonly args: readonly string[];
  readonly result: string;
};

/**
 Returned for a line that records no call: a signal, or how a process ended.
 */
export const NOT_A_CALL: unique symbol = Symbol('strace-line/line-records-no-call',);

/**
 Returned for an argument that names no path.
 */
export const NO_PATH: unique symbol = Symbol('strace-line/text-names-no-path',);

/**
 Thrown for a line that should record a call and cannot be read, since skipping it would undercount.
 */
export class UnreadableTraceLineError extends Error {
  /**
   Builds the error quoting the line.

   @param line - line as `strace` wrote it
   */
  constructor(line: string,) {
    super(`a line of strace's output could not be read, so what it records is not counted: ${JSON.stringify(line,)}`,);
    this.name = 'UnreadableTraceLineError';
  }
}

//endregion Types

//region Splitting a line

/**
 What each C escape of one letter stands for.
 */
const ESCAPED_BYTES: Readonly<Record<string, number>> = {
  '"': 34,
  '\\': 92,
  f: 12,
  n: 10,
  r: 13,
  t: 9,
  v: 11,
};

/**
 Digits an octal escape is written with, at most.
 */
const OCTAL_DIGITS = '01234567';

/**
 Longest run of digits of one octal escape.
 */
const OCTAL_LENGTH = 3;

/**
 Base of an octal escape.
 */
const OCTAL_BASE = 8;

/**
 Base of a hexadecimal escape.
 */
const HEXADECIMAL_BASE = 16;

/**
 Digits of a hexadecimal escape.
 */
const HEXADECIMAL_LENGTH = 2;

/**
 What `indexOf` answers for text that is not there.
 */
const NOT_FOUND = -1;

/**
 Brackets that open a part of an argument, whose commas do not end it.
 */
const OPENING_BRACKETS = '([{';

/**
 Brackets that close such a part.
 */
const CLOSING_BRACKETS = ')]}';

/**
 The text a string with C escapes stands for, its bytes read as UTF-8.

 @param escaped - text between the quotes or the angle brackets

 @returns the text

 @example
 ```ts
 textOfEscaped(String.raw`caf\303\251`,); // 'café'
 ```
 */
export function textOfEscaped(escaped: string,): string {
  /**
   Bytes of the text so far.
   */
  const bytes: number[] = [];
  /**
   Encoder of the characters that are written as they are.
   */
  const encoder = new TextEncoder();
  for (let index = 0; index < escaped.length;) {
    /**
     Character here.
     */
    const character = String.fromCodePoint(escaped.codePointAt(index,) ?? 0,);
    if (character !== '\\') {
      bytes.push(...encoder.encode(character,),);
      index += character.length;
      continue;
    }
    /**
     Character after the backslash.
     */
    const marked = escaped.charAt(index + 1,);
    if (marked === 'x') {
      /**
       Where the two digits of a hexadecimal escape end.
       */
      const end = index
        + 2
        + HEXADECIMAL_LENGTH;
      bytes.push(Number.parseInt(
        escaped.slice(
          index + 2,
          end,
        ),
        HEXADECIMAL_BASE,
      ),);
      index = end;
      continue;
    }
    if (OCTAL_DIGITS.includes(marked,)) {
      /**
       The octal digits after the backslash, grown one at a time.
       */
      const digits = { text: marked, };
      /**
       Where the longest escape would end.
       */
      const longest = index
        + 1
        + OCTAL_LENGTH;
      for (const digit of escaped.slice(
        index + 2,
        longest,
      )) {
        if (!OCTAL_DIGITS.includes(digit,))
          break;
        digits.text += digit;
      }
      bytes.push(Number.parseInt(
        digits.text,
        OCTAL_BASE,
      ),);
      index += 1
        + digits.text
          .length;
      continue;
    }
    bytes.push(ESCAPED_BYTES[marked]
      ?? marked.codePointAt(0,)
      ?? 0,);
    index += 2;
  }
  return new TextDecoder().decode(new Uint8Array(bytes,),);
}

/**
 The call a line records.

 Arguments are split at commas that stand outside quotes, brackets and the angle brackets of a descriptor.

 @param line - one line of a file `strace` wrote with `-ff`

 @returns the call, or {@link NOT_A_CALL} for a line about a signal or an exit

 @throws {@link UnreadableTraceLineError} when the line starts a call and cannot be read to its result

 @example
 ```ts
 tracedCallOfLine('read(3</a>, ""..., 8) = 8',); // { name: 'read', args: ['3</a>', '""...', '8'], result: '8' }
 ```
 */
export function tracedCallOfLine(line: string,): TracedCall | typeof NOT_A_CALL {
  if ((line === '')
    || line.startsWith('+++',)
    || line.startsWith('---',))
    return NOT_A_CALL;
  /**
   Where the arguments begin.
   */
  const opening = line.indexOf('(',);
  if (opening <= 0)
    throw new UnreadableTraceLineError(line,);
  /**
   Arguments read so far.
   */
  const args: string[] = [];
  /**
   Where the reader stands: how deep in brackets, and whether inside quotes or a descriptor's path.
   */
  const at = {
    depth: 0,
    quoted: false,
    angled: false,
    start: opening + 1,
  };
  for (let index = opening + 1; index < line.length; index += 1) {
    /**
     Character here.
     */
    const character = line.charAt(index,);
    if (at.quoted || at.angled) {
      if (character === '\\')
        index += 1;
      else if (at.quoted && (character === '"'))
        at.quoted = false;
      else if (at.angled && (character === '>'))
        at.angled = false;
      continue;
    }
    if (character === '"')
      at.quoted = true;
    else if ((character === '<') && isDescriptorBefore({
      line,
      index,
    },))
      at.angled = true;
    else if (OPENING_BRACKETS.includes(character,))
      at.depth += 1;
    else if (CLOSING_BRACKETS.includes(character,) && (at.depth > 0))
      at.depth -= 1;
    else if ((character === ',') && (at.depth === 0)) {
      args.push(line.slice(
        at.start,
        index,
      )
        .trim(),);
      at.start = index + 1;
    }
    else if (character === ')') {
      /**
       Last argument, absent for a call with none.
       */
      const last = line.slice(
        at.start,
        index,
      )
        .trim();
      if (last !== '')
        args.push(last,);
      /**
       Text after the closing bracket, which begins with spaces and `=`.
       */
      const tail = line.slice(index + 1,)
        .trim();
      if (!tail.startsWith('=',))
        throw new UnreadableTraceLineError(line,);
      return {
        name: line.slice(
          0,
          opening,
        ),
        args,
        result: tail.slice(1,)
          .trim(),
      };
    }
  }
  throw new UnreadableTraceLineError(line,);
}

/**
 Whether the text just before an `<` is a file descriptor, so that a path follows.

 @param line - the line

 @param index - where the `<` stands

 @returns whether a descriptor number or `AT_FDCWD` ends there

 @example
 ```ts
 isDescriptorBefore({ line: 'read(3</a>', index: 6, }); // true
 ```
 */
function isDescriptorBefore(
  {
    line,
    index,
  }: {
    readonly line: string;
    readonly index: number;
  },
): boolean {
  /**
   Character before the angle bracket.
   */
  const before = line.charAt(index - 1,);
  return ((before >= '0') && (before <= '9'))
    || line.slice(
      0,
      index,
    )
      .endsWith('AT_FDCWD',);
}

//endregion Splitting a line

//region Paths of arguments

/**
 The path a descriptor argument or result is annotated with, as `3</a/b>` or `AT_FDCWD</a>`.

 @param text - argument or result

 @returns the path, or {@link NO_PATH} when the text has no annotation or names a socket or pipe

 @example
 ```ts
 pathOfDescriptor('3</a/b>',); // '/a/b'
 ```
 */
export function pathOfDescriptor(text: string,): string | typeof NO_PATH {
  /**
   Where the annotation begins.
   */
  const opening = text.indexOf('<',);
  if ((opening === NOT_FOUND) || (!isDescriptorBefore({
    line: text,
    index: opening,
  },)))
    return NO_PATH;
  /**
   Where it ends: names escape `>`, so the first bare one closes it.
   */
  const closing = text.indexOf(
    '>',
    opening + 1,
  );
  if (closing === NOT_FOUND)
    return NO_PATH;
  /**
   Annotated name, which for a socket or a pipe is no path.
   */
  const named = textOfEscaped(text.slice(
    opening + 1,
    closing,
  ),);
  return named.startsWith('/',) ? named : NO_PATH;
}

/**
 The text of a quoted argument.

 @param text - argument as written, such as `"a/b"`

 @returns the text, or {@link NO_PATH} when the argument is not quoted

 @example
 ```ts
 textOfQuoted('"a/b"',); // 'a/b'
 ```
 */
export function textOfQuoted(text: string,): string | typeof NO_PATH {
  if (!text.startsWith('"',))
    return NO_PATH;
  for (let index = 1; index < text.length; index += 1) {
    /**
     Character here.
     */
    const character = text.charAt(index,);
    if (character === '\\')
      index += 1;
    else if (character === '"') {
      return textOfEscaped(text.slice(
        1,
        index,
      ),);
    }
  }
  return NO_PATH;
}

//endregion Paths of arguments
