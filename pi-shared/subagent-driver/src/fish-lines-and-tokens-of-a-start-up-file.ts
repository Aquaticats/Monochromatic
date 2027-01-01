/**
 The logical lines and raw tokens of a fish start-up file.

 A fish line joins to the next when a backslash ends it outside single quotes, and a token keeps its quotes and escapes until
 the line's value reader turns it into text. This file answers both, so the command reader can name each variable fish
 exports.

 @module
 */

/**
 The words that end a fish token or start another command when they stand outside quotes.
 */
const FISH_OPERATORS: ReadonlySet<string> = new Set([
  ';',
  '&',
  '|',
  '<',
  '>',
],);

/**
 One logical line of a fish file and the physical line it began on.
 */
export type FishLogicalLine = {
  /**
   The line's text without its line break.
   */
  readonly text: string;

  /**
   The physical line it began on.
   */
  readonly lineNumber: number;
};

/**
 Splits a fish file into the logical lines fish reads, joining a backslash and the line break after it outside single quotes.

 @param text - the file's text

 @returns each logical line with the physical line it began on

 @example
 ```ts
 const lines = logicalFishLinesOf({ text: 'set -gx A_TOKEN=a\\\nb\n', },);
 ```
 */
export function logicalFishLinesOf({ text, }: { readonly text: string },): readonly FishLogicalLine[] {
  /**
   The lines read and the state of the physical file being read.
   */
  const state = {
    lines: [] as FishLogicalLine[],
    current: '',
    beganOn: 1,
    lineNumber: 1,
    inSingleQuotes: false,
    inDoubleQuotes: false,
  };
  for (let index = 0; index < text.length; index += 1) {
    /**
     The character being read.
     */
    const character = text[index] ?? '';
    /**
     The character after it.
     */
    const next = text[index + 1] ?? '';
    if ((!state.inSingleQuotes) && (!state.inDoubleQuotes)) {
      if (character === '\'') {
        state.inSingleQuotes = true;
        state.current += character;
        continue;
      }
      if (character === '"') {
        state.inDoubleQuotes = true;
        state.current += character;
        continue;
      }
      if ((character === '\\') && ((next === '\n') || ((next === '\r') && (text[index + 2] === '\n')))) {
        state.lineNumber += 1;
        index += ((next === '\r') ? 2 : 1);
        continue;
      }
    }
    else if (state.inSingleQuotes) {
      if ((character === '\\') && ((next === '\'') || (next === '\\'))) {
        state.current += character + next;
        index += 1;
        continue;
      }
      if (character === '\'') {
        state.inSingleQuotes = false;
      }
    }
    else {
      if ((character === '\\') && ((next === '\n') || ((next === '\r') && (text[index + 2] === '\n')))) {
        state.lineNumber += 1;
        index += ((next === '\r') ? 2 : 1);
        continue;
      }
      if (character === '\\') {
        state.current += character + next;
        index += 1;
        continue;
      }
      if (character === '"') {
        state.inDoubleQuotes = false;
      }
    }
    if (character === '\n') {
      state.lines
        .push({
          text: state.current
            .endsWith('\r',) ? state.current
              .slice(
              0,
              -1,
              ) : state.current,
          lineNumber: state.beganOn,
        },);
      state.current = '';
      state.lineNumber += 1;
      state.beganOn = state.lineNumber;
      continue;
    }
    state.current += character;
  }
  if (state.current !== '') {
    state.lines
      .push({
        text: state.current,
        lineNumber: state.beganOn,
      },);
  }
  return state.lines;
}

/**
 What tokenizing one fish command line gave: its raw words and why a quote or operator stopped it.
 */
export type FishTokenizedLine = {
  /**
   The raw words found, each with its quotes and escapes still in it.
   */
  readonly words: readonly string[];

  /**
   Why tokenizing stopped early, or empty text when it read the whole line.
   */
  readonly refused: string;
};

/**
 One token read from a line, where it ends and whether its quote did not close.

 @param line - the whole line

 @param start - where the word begins

 @returns the raw word, the index after it and the refusal of an unclosed quote
 */
function readFishToken({
  line,
  start,
}: {
  readonly line: string;
  readonly start: number
},): {
  readonly text: string;
  readonly next: number;
  readonly refused: string;
} {
  /**
   The reading position and the quote the word is inside, empty outside a quote.
   */
  const state = {
    index: start,
    quote: '',
  };
  while (state.index < line.length) {
    /**
     The character being read.
     */
    const inside = line[state.index] ?? '';
    if (state.quote === '') {
      if ((inside === ' ') || (inside === '\t')
        || FISH_OPERATORS.has(inside,)) {
        break;
      }
      if (inside === '\\') {
        state.index += ((state.index + 1) < line.length) ? 2 : 1;
        continue;
      }
      if ((inside === '\'') || (inside === '"')) {
        state.quote = inside;
      }
      state.index += 1;
      continue;
    }
    if (inside === '\\') {
      state.index += ((state.index + 1) < line.length) ? 2 : 1;
      continue;
    }
    if (inside === state.quote) {
      state.quote = '';
    }
    state.index += 1;
  }
  return {
    text: line.slice(
      start,
      state.index,
    ),
    next: state.index,
    refused: (state.quote === '') ? '' : 'the quoted value does not close',
  };
}

/**
 Splits one fish line into raw words, keeping quotes and escapes in each word for its value reader.

 @param line - one logical line

 @returns the raw words and the reason a quote or operator stopped tokenizing

 @example
 ```ts
 const tokenized = tokenizeFishLine({ line: 'set -gx EXAMPLE_TOKEN "a value"', },);
 ```
 */
export function tokenizeFishLine({ line, }: { readonly line: string },): FishTokenizedLine {
  /**
   The raw words found and the reading state.
   */
  const state = {
    words: [] as string[],
    refused: '',
    index: 0,
  };
  while (state.index < line.length) {
    /**
     The character at the current place.
     */
    const character = line[state.index] ?? '';
    if ((character === ' ') || (character === '\t')) {
      state.index += 1;
      continue;
    }
    if (character === '#') {
      break;
    }
    if (FISH_OPERATORS.has(character,)) {
      state.refused = `the line holds ${character} after its value`;
      break;
    }
    /**
     The next raw word and where it ended.
     */
    const token = readFishToken({
      line,
      start: state.index,
    },);
    state.words
      .push(token.text,);
    state.index = token.next;
    if (token.refused !== '') {
      state.refused = token.refused;
      break;
    }
    if (FISH_OPERATORS.has(line[state.index] ?? '',)) {
      state.refused = `the line holds ${line[state.index] ?? ''} after its value`;
      break;
    }
  }
  return {
    words: state.words,
    refused: state.refused,
  };
}
