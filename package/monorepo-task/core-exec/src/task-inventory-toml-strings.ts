/**
 Parses TOML strings and key paths for the task inventory.

 @module
 */

/**
 One path segment list parsed from a TOML key or table header.
 */
export type ParsedKey = {
  readonly segments: readonly string[];
  readonly next: number;
};

/**
 Characters in a key-value separator.
 */
export const ASSIGNMENT = '=';

/**
 TOML quote characters.
 */
export const QUOTES = {
  double: '"',
  single: "'"
};

/**
 Length of a triple-quote delimiter and unicode digit counts.
 */
const ESCAPES = {
  triple: 3,
  short: 4,
  long: 8
};

/**
 Number of characters in `\u`.
 */
const UNICODE_ESCAPE_PREFIX = 2;

/**
 Parses the TOML string literal at one offset and decodes basic escapes.

 @param text - whole TOML source
 
 @param start - offset of the opening quote

 @returns decoded value and offset after the closing delimiter

 @example
 ```ts
 parseTomlString({ text: '"x"', start: 0 }).value; // 'x'
 ```
 */
export function parseTomlString({
  text,
  start,
}: {
  readonly text: string;
  readonly start: number;
}): {
  readonly value: string;
  readonly next: number
} {
  /**
   The quote value.
   */
  const quote = text.charAt(start,);
  /**
   The delimiter value.
   */
  const delimiter = text.slice(
    start,
    start + ESCAPES.triple,
  ) === quote.repeat(ESCAPES.triple,)
    ? quote.repeat(ESCAPES.triple,)
    : quote;
  /**
   The triple value.
   */
  const triple = delimiter.length === ESCAPES.triple;
  /**
   The state value.
   */
  const state = {
    index: start + delimiter.length,
    pieces: [] as string[],
  };
  if (triple && (text.charAt(state.index,) === '\n'))
    state.index += 1;
  while (state.index < text.length) {
    if (text.startsWith(
      delimiter,
      state.index,
    )) {
      return {
        value: state.pieces
          .join('',),
        next: state.index + delimiter.length,
      };
    }
    /**
     The character value.
     */
    const character = text.charAt(state.index,);
    if ((quote === QUOTES.double) && (character === '\\')
      && ((state.index + 1) < text.length)) {
      /**
       The escaped value.
       */
      const escaped = text.charAt(state.index + 1,);
      if (triple && ((escaped === '\n') || (escaped === '\r'))) {
        state.index += 2;
        while ([
          '\n',
          ' ',
          '\t',
          '\r',
        ].includes(text.charAt(state.index,),))
          state.index += 1;
        continue;
      }
      /**
       The escapes value.
       */
      const escapes: Readonly<Record<string, string>> = {
        b: '\b',
        t: '\t',
        n: '\n',
        f: '\f',
        r: '\r',
        '"': '"',
        '\\': '\\',
      };
      /**
       The mapped value.
       */
      const mapped = escapes[escaped];
      if (mapped !== undefined) {
        state.pieces
          .push(mapped,);
        state.index += 2;
        continue;
      }
      if ((escaped === 'u') || (escaped === 'U')) {
        /**
         The length value.
         */
        const length = escaped === 'u' ? ESCAPES.short : ESCAPES.long;
        /**
         The code point value.
         */
        const codePoint = Number.parseInt(
          text.slice(
            state.index + UNICODE_ESCAPE_PREFIX,
            state.index + UNICODE_ESCAPE_PREFIX
              + length,
          ),
          16,
        );
        state.pieces
          .push(String.fromCodePoint(codePoint,),);
        state.index += UNICODE_ESCAPE_PREFIX + length;
        continue;
      }
    }
    state.pieces
      .push(character,);
    state.index += 1;
  }
  throw new Error('task-inventory: unterminated TOML string',);
}

/**
 Skips one TOML value, including arrays and inline tables over lines.

 @param text - whole TOML source
 
 @param start - offset of the value

 @returns offset just after the value

 @example
 ```ts
 skipTomlValue({ text: '1', start: 0 }); // 1
 ```
 */
export function skipTomlValue({
  text,
  start,
}: {
  readonly text: string;
  readonly start: number;
}): number {
  /**
   The first value.
   */
  const first = text.charAt(start,);
  if ((first === QUOTES.double) || (first === QUOTES.single))
    return parseTomlString({
      text,
      start,
    },)
      .next;
  if ((first === '[') || (first === '{')) {
    /**
     The state value.
     */
    const state = {
      index: start,
      depth: 0,
    };
    while (state.index < text.length) {
      /**
       The character value.
       */
      const character = text.charAt(state.index,);
      if ((character === QUOTES.double) || (character === QUOTES.single)) {
        state.index = parseTomlString({
          text,
          start: state.index,
        },)
          .next;
        continue;
      }
      if (character === '#') {
        while ((state.index < text.length) && (text.charAt(state.index,) !== '\n'))
          state.index += 1;
        continue;
      }
      if ((character === '[') || (character === '{'))
        state.depth += 1;
      else if ((character === ']') || (character === '}')) {
        state.depth -= 1;
        if (state.depth === 0)
          return state.index + 1;
      }
      state.index += 1;
    }
    return state.index;
  }
  /**
   The line value.
   */
  const line = { index: start, };
  while ((line.index < text.length) && (text.charAt(line.index,) !== '\n')
    && (text.charAt(line.index,) !== '#'))
    line.index += 1;
  return line.index;
}

/**
 Reads a dotted TOML key path up to a terminator.

 @param text - whole TOML source
 
 @param start - offset where the key begins
 
 @param terminator - character that ends the key path

 @returns path segments and offset at the terminator

 @example
 ```ts
 parseKeyPath({ text: 'a.b=', start: 0, terminator: '=' }).segments; // ['a', 'b']
 ```
 */
export function parseKeyPath({
  text,
  start,
  terminator,
}: {
  readonly text: string;
  readonly start: number;
  readonly terminator: string;
}): ParsedKey {
  /**
   The state value.
   */
  const state = {
    index: start,
    segments: [] as string[],
  };
  while (state.index < text.length) {
    while ((text.charAt(state.index,) === ' ') || (text.charAt(state.index,) === '\t'))
      state.index += 1;
    /**
     The character value.
     */
    const character = text.charAt(state.index,);
    if ((character === QUOTES.double) || (character === QUOTES.single)) {
      /**
       The parsed value.
       */
      const parsed = parseTomlString({
        text,
        start: state.index,
      },);
      state.segments
        .push(parsed.value,);
      state.index = parsed.next;
    }
    else {
      /**
       The begin value.
       */
      const begin = state.index;
      while (state.index < text.length) {
        /**
         The key character value.
         */
        const keyCharacter = text.charAt(state.index,);
        if ((keyCharacter === '.') || (keyCharacter === ' ')
          || (keyCharacter === '\t')
          || (keyCharacter === terminator))
          break;
        state.index += 1;
      }
      if (state.index > begin)
        state.segments
          .push(text.slice(
            begin,
            state.index,
          ),);
    }
    while ((text.charAt(state.index,) === ' ') || (text.charAt(state.index,) === '\t'))
      state.index += 1;
    if (text.charAt(state.index,) === '.') {
      state.index += 1;
      continue;
    }
    return {
      segments: state.segments,
      next: state.index,
    };
  }
  return {
    segments: state.segments,
    next: state.index,
  };
}
