// Shared line and count readers for guard test runner summaries.
/**
 The sentinel for an integer that a summary line does not carry.
 */
export const NO_INTEGER: unique symbol = Symbol('summary line states no trailing integer');

/**
 The sentinel for a category count absent from a summary line.
 */
export const NO_CATEGORY_COUNT: unique symbol = Symbol('summary line states no category count');

/**
 Removes terminal colour escapes from a captured run.
 
 @returns the text without colour escapes
 
 @param text - captured output
 
 @internal
 */
export function withoutTerminalColors(text: string): string {
  /**
   The text collected so far and the index read next.
   */
  const state = {
    result: '',
    index: 0
  };
  while (state.index < text.length) {
    if ((text[state.index] === '\u001B') && (text[state.index + 1] === '[')) {
      state.index += 2;
      while ((state.index < text.length) && (text[state.index] !== 'm')) state.index++;
      if (state.index < text.length) state.index++;
      continue;
    }
    state.result += text[state.index] ?? '';
    state.index++;
  }
  return state.result;
}

/**
 Finds where the trailing run of decimal digits begins.
 
 @returns the digit start index, or the string length when there are none
 
 @param text - trimmed text to read
 
 @internal
 */
function trailingDigitsStart(text: string): number {
  for (let index = text.length - 1; index >= 0; index--) {
    /**
     The character read at this index.
     */
    const character = text[index] ?? '';
    if ((character < '0') || (character > '9')) return index + 1;
  }
  return 0;
}

/**
 Reads the integer at the end of a trimmed string.
 
 @returns the trailing integer, or its absence sentinel
 
 @param text - text to read
 
 @internal
 */
export function trailingInteger(text: string): number | typeof NO_INTEGER {
  /**
   The trimmed text.
   */
  const trimmed = text.trim();
  /**
   Where the trailing digits begin.
   */
  const start = trailingDigitsStart(trimmed);
  if (start === trimmed.length) return NO_INTEGER;
  return Number(trimmed.slice(start));
}

/**
 Finds where one token's trailing punctuation begins.
 
 @returns the index after its last punctuation character
 
 @param token - whitespace token
 
 @internal
 */
function tokenPunctuationStart(token: string): number {
  for (let index = token.length - 1; index >= 0; index--) {
    /**
     The character read at this index.
     */
    const character = token[index] ?? '';
    if (!';,.'.includes(character)) return index + 1;
  }
  return token.length;
}

/**
 Trims punctuation from one whitespace token.
 
 @returns the token without trailing punctuation
 
 @param token - whitespace token
 
 @internal
 */
function withoutTokenPunctuation(token: string): string {
  /**
   Where the token's punctuation begins.
   */
  const end = tokenPunctuationStart(token);
  return token.slice(
    0,
    end
  );
}

/**
 Reads the count before a word in a whitespace-separated summary, such as `1 passed`.
 
 @returns the count, or its absence sentinel
 
 @param input - summary line and the word after the count
 
 @internal
 */
export function countBeforeWord(input: {
  readonly line: string;
  readonly word: string;
}): number | typeof NO_CATEGORY_COUNT {
  /**
   The summary split on spaces.
   */
  const tokens = input.line
    .split(' ');
  for (let index = 1; index < tokens.length; index++) {
    /**
     The token with punctuation removed.
     */
    const token = withoutTokenPunctuation(tokens[index] ?? '');
    if (token !== input.word) continue;
    /**
     The count before the word.
     */
    const count = Number(withoutTokenPunctuation(tokens[index - 1] ?? ''));
    if (!Number.isNaN(count)) return count;
  }
  return NO_CATEGORY_COUNT;
}

/**
 Reads the count of a category from comma-separated summary tokens, such as `1 passed`.
 
 @returns the count, or its absence sentinel
 
 @param input - comma-separated tokens and the category word after the count
 
 @internal
 */
export function countInCommaTokens(input: {
  readonly tokens: readonly string[];
  readonly word: string;
}): number | typeof NO_CATEGORY_COUNT {
  for (const token of input.tokens) {
    /**
     The token's whitespace-separated parts.
     */
    const parts = token.trim()
      .split(' ');
    if (parts.at(-1) !== input.word) continue;
    /**
     The count before the category word.
     */
    const count = Number(parts[0] ?? '');
    if (!Number.isNaN(count)) return count;
  }
  return NO_CATEGORY_COUNT;
}
