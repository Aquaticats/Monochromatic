/**
 What one Kotlin source says to the package test kinds check, read from its identifiers.

 Comments and strings are skipped by the scan, so nothing here can be satisfied by a comment or a fixture's text.

 @module
 */

//region Shapes

/**
 How many quotes open and close a Kotlin raw string.
 */
const RAW_STRING_DELIMITER_LENGTH = 3;

/**
 What one Kotlin source holds.
 */
export type KotlinFacts = {
  /**
   Every identifier the code names.
   */
  readonly identifiers: ReadonlySet<string>;
  /**
   How long the source is, so the shortest test can be named as one to copy.
   */
  readonly length: number;
};

//endregion Shapes

//region Reading one file

/**
 Whether a character can start a Kotlin identifier.

 @param character - one character

 @returns true for a letter or an underscore

 @example
 ```ts
 isKotlinIdentifierStart('_'); // true
 ```
 */
function isKotlinIdentifierStart(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || (character === '_');
}

/**
 Whether a character can continue a Kotlin identifier.

 @param character - one character

 @returns true for a letter, a digit or an underscore

 @example
 ```ts
 isKotlinIdentifierPart('7'); // true
 ```
 */
function isKotlinIdentifierPart(character: string,): boolean {
  return isKotlinIdentifierStart(character,)
    || ((character >= '0') && (character <= '9'));
}

/**
 Skips a nested block comment that opens at an offset.

 @param text - the source

 @param at - where `/*` starts

 @returns the index after the matching `*\/`

 @example
 ```ts
 blockCommentEndAt({ text: '/* a /* b *\/ c *\/x', at: 0 });
 ```
 */
function blockCommentEndAt({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  /**
   The open comments and the cursor.
   */
  const state = {
    depth: 0,
    at,
  };
  while (state.at < text.length) {
    if (text.startsWith(
      '/*',
      state.at,
    )) {
      state.depth += 1;
      state.at += 2;
    }
    else if (text.startsWith(
      '*/',
      state.at,
    )) {
      state.depth -= 1;
      state.at += 2;
      if (state.depth === 0) return state.at;
    }
    else state.at += 1;
  }
  return text.length;
}

/**
 The facts of one Kotlin source.

 @param sourceText - the source

 @returns its identifiers and length

 @example
 ```ts
 kotlinFactsOf({ sourceText: 'val bytes = liveHeapBytes()' });
 ```
 */
export function kotlinFactsOf({ sourceText, }: { readonly sourceText: string; },): KotlinFacts {
  /**
   Identifiers read so far and the cursor.
   */
  const state = {
    identifiers: new Set<string>(),
    at: 0,
  };
  while (state.at < sourceText.length) {
    /**
     Character under the cursor.
     */
    const character = sourceText.charAt(state.at,);
    if ((character === '/') && (sourceText.charAt(state.at + 1,) === '/')) {
      while ((state.at < sourceText.length) && (sourceText.charAt(state.at,) !== '\n')) state.at += 1;
      continue;
    }
    if ((character === '/') && (sourceText.charAt(state.at + 1,) === '*')) {
      state.at = blockCommentEndAt({
        text: sourceText,
        at: state.at,
      },);
      continue;
    }
    if (sourceText.startsWith(
      '"""',
      state.at,
    )) {
      state.at += RAW_STRING_DELIMITER_LENGTH;
      while ((state.at < sourceText.length) && (!sourceText.startsWith(
        '"""',
        state.at,
      ))) state.at += 1;
      // An unclosed raw string ends at the source's end.
      state.at = Math.min(
        state.at + RAW_STRING_DELIMITER_LENGTH,
        sourceText.length,
      );
      continue;
    }
    if ((character === '"') || (character === '\'')) {
      state.at += 1;
      while ((state.at < sourceText.length) && (sourceText.charAt(state.at,) !== character)) {
        if (sourceText.charAt(state.at,) === '\\') state.at += 1;
        state.at += 1;
      }
      // An unclosed string ends at the source's end.
      state.at = Math.min(
        state.at + 1,
        sourceText.length,
      );
      continue;
    }
    if (isKotlinIdentifierStart(character,)) {
      /**
       Where the identifier begins.
       */
      const start = state.at;
      state.at += 1;
      while ((state.at < sourceText.length) && isKotlinIdentifierPart(sourceText.charAt(state.at,),)) state.at += 1;
      state.identifiers
        .add(sourceText.slice(
          start,
          state.at,
        ),);
      continue;
    }
    /**
     Where the next character after this one stands.
     */
    const nextAt = state.at + 1;
    /**
     Whether the cursor stands at a backtick-quoted identifier.
     */
    const atQuotedIdentifier = (character === '`')
      && (nextAt < sourceText.length)
      && isKotlinIdentifierStart(sourceText.charAt(nextAt,),);
    if (atQuotedIdentifier) {
      /**
       Where a backtick-quoted identifier's text begins.
       */
      const start = nextAt;
      /**
       Where its closing backtick stands, or the source's end.
       */
      const closeAt = sourceText.indexOf(
        '`',
        start,
      );
      if (closeAt !== (-1)) {
        state.identifiers
          .add(sourceText.slice(
            start,
            closeAt,
          ),);
        state.at = closeAt + 1;
        continue;
      }
    }
    state.at += 1;
  }
  return {
    identifiers: state.identifiers,
    length: sourceText.length,
  };
}

//endregion Reading one file
