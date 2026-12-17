/**
 Counts the words and grapheme clusters `RLM` counts in one rule block, skipping link destinations and indentation.
 */

import {
  RULE_CODE_LENGTH,
} from './agents-rules-types.ts';

/**
 Marks text with no closing backtick run.
 */
const NO_CLOSING_RUN: unique symbol = Symbol('backtick run has no closing delimiter',);

/**
 Marks text that is not a Markdown link or image.
 */
export const NO_LINK_SPAN: unique symbol = Symbol('parenthesis does not open a Markdown link',);

/**
 One Markdown link destination and the closing parenthesis after its title.
 */
export type DestinationSpan = {
  readonly start: number;
  readonly end: number;
  readonly closeParen: number;
};

/**
 Whether one character is a whitespace character.

 @param character - one UTF-16 code unit

 @returns whether the character is whitespace
 */
function isWhitespace(character: string,): boolean {
  return character.trim() === '';
}

/**
 Whether a character may separate a link destination from its opening parenthesis.

 @param character - one character

 @returns whether it is space, tab or newline
 */
function isLinkSpace(character: string,): boolean {
  return (character === ' ') || (character === '\t')
    || (character === '\n');
}

/**
 Whether a character may separate a link destination from its title.

 @param character - one character

 @returns whether it is space or tab
 */
function isTitleSpace(character: string,): boolean {
  return (character === ' ') || (character === '\t');
}

/**
 Whether a character is leading indentation skipped by RLM.

 @param character - one character

 @returns whether it is space or tab
 */
function isIndent(character: string,): boolean {
  return (character === ' ') || (character === '\t');
}

/**
 Advances past characters that one callback accepts.

 @param text - text to read
 
 @param index - first index to inspect
 
 @param accepts - whether one character is part of the run

 @returns the index after the run
 */
function skipWhile({
  text,
  index,
  accepts,
}: {
  readonly text: string;
  readonly index: number;
  readonly accepts: (character: string,) => boolean;
},): number {
  /**
   Cursor over the text.
   */
  const state = { cursor: index, };
  while ((state.cursor < text.length) && accepts(text[state.cursor] ?? '',)) state.cursor += 1;
  return state.cursor;
}

/**
 Finds the closing backtick run that matches an opening run.

 @param text - text to read
 
 @param from - first index after the opening run
 
 @param run - number of backticks in the opening run

 @returns the closing run's index, or {@link NO_CLOSING_RUN}
 */
function closingBacktickIndex({
  text,
  from,
  run,
}: {
  readonly text: string;
  readonly from: number;
  readonly run: number;
},): number | typeof NO_CLOSING_RUN {
  /**
   Cursor over the text.
   */
  const state = { cursor: from, };
  while (state.cursor < text.length) {
    if (text[state.cursor] === '`') {
      /**
       Length of the closing run found at the cursor.
       */
      const closing = { length: 1, };
      while (text[state.cursor + closing.length] === '`') closing.length += 1;
      if (closing.length === run) return state.cursor;
      state.cursor += closing.length;
      continue;
    }
    state.cursor += 1;
  }
  return NO_CLOSING_RUN;
}

/**
 Finds the end of one Markdown link or image destination after its opening parenthesis.

 @param text - body text being stripped
 
 @param openParen - index of the opening parenthesis

 @returns the destination span, or {@link NO_LINK_SPAN}

 @example
 ```ts
 destinationSpanOf({ text: '[x](url)', openParen: 3 });
 ```
 */
export function destinationSpanOf({
  text,
  openParen,
}: {
  readonly text: string;
  readonly openParen: number;
},): DestinationSpan | typeof NO_LINK_SPAN {
  /**
   Cursor over the text.
   */
  const state = { cursor: openParen + 1, };
  /**
   Cursor after the whitespace that may follow the opening parenthesis.
   */
  const spaceBeforeDestination = skipWhile({
    text,
    index: state.cursor,
    accepts: isLinkSpace,
  },);
  state.cursor = spaceBeforeDestination;
  /**
   Index where the destination begins.
   */
  const start = state.cursor;
  if (text[state.cursor] === '<') {
    state.cursor += 1;
    while ((state.cursor < text.length) && (text[state.cursor] !== '>')
      && (text[state.cursor] !== '\n')) {
      /**
       Current destination character.
       */
      const character = text[state.cursor] ?? '';
      if (character === '\\') state.cursor += 1;
      state.cursor += 1;
    }
    if (text[state.cursor] !== '>') return NO_LINK_SPAN;
    state.cursor += 1;
  }
  else {
    /**
     Parenthesis nesting inside the bare destination.
     */
    const depth = { value: 0, };
    while (state.cursor < text.length) {
      /**
       Current destination character.
       */
      const character = text[state.cursor] ?? '';
      if (character === '\\') {
        state.cursor += 2;
        continue;
      }
      if (character === '(') {
        depth.value += 1;
        state.cursor += 1;
        continue;
      }
      if (character === ')') {
        if (depth.value === 0) break;
        depth.value -= 1;
        state.cursor += 1;
        continue;
      }
      if (isWhitespace(character,) && (depth.value === 0)) break;
      state.cursor += 1;
    }
  }
  /**
   Index where the destination ends.
   */
  const end = state.cursor;
  /**
   Cursor after the whitespace that may precede a title.
   */
  const spaceAfterDestination = skipWhile({
    text,
    index: state.cursor,
    accepts: isTitleSpace,
  },);
  state.cursor = spaceAfterDestination;
  /**
   Character that opens an optional title, when one follows the destination.
   */
  const titleStart = text[state.cursor];
  if ((titleStart === '"') || (titleStart === "'")
    || (titleStart === '(')) {
    /**
     Character that closes the optional title.
     */
    const closer = titleStart === '(' ? ')' : titleStart;
    state.cursor += 1;
    while ((state.cursor < text.length) && (text[state.cursor] !== closer)) {
      if (text[state.cursor] === '\\') state.cursor += 1;
      state.cursor += 1;
    }
    if (text[state.cursor] !== closer) return NO_LINK_SPAN;
    state.cursor += 1;
    /**
     Cursor after the whitespace that may follow the title.
     */
    const spaceAfterTitle = skipWhile({
      text,
      index: state.cursor,
      accepts: isTitleSpace,
    },);
    state.cursor = spaceAfterTitle;
  }
  if (text[state.cursor] !== ')') return NO_LINK_SPAN;
  return {
    start,
    end,
    closeParen: state.cursor,
  };
}

/**
 Strips Markdown link destinations while keeping text, link punctuation, titles and inline code.

 @param text - body text

 @returns the text with destinations removed
 */
function stripLinkDestinations({ text, }: { readonly text: string; },): string {
  /**
   Accumulated result and cursor over the input.
   */
  const state = {
    result: '',
    index: 0,
  };
  while (state.index < text.length) {
    /**
     Current character of the body.
     */
    const character = text[state.index] ?? '';
    if (character === '`') {
      /**
       Length of the opening backtick run.
       */
      const run = { length: 1, };
      while (text[state.index + run.length] === '`') run.length += 1;
      /**
       Index of the closing backtick run, or the absent sentinel.
       */
      const close = closingBacktickIndex({
        text,
        from: state.index + run.length,
        run: run.length,
      },);
      if (close === NO_CLOSING_RUN) {
        state.result += text.slice(state.index,);
        break;
      }
      state.result += text.slice(
        state.index,
        close + run.length,
      );
      state.index = close + run.length;
      continue;
    }
    if ((character === ']') && (text[state.index + 1] === '(')) {
      /**
       Link destination span, or the absent sentinel.
       */
      const span = destinationSpanOf({
        text,
        openParen: state.index + 1,
      },);
      if (span !== NO_LINK_SPAN) {
        state.result += text.slice(
          state.index,
          span.start,
        );
        state.result += text.slice(
          span.end,
          span.closeParen + 1,
        );
        state.index = span.closeParen + 1;
        continue;
      }
    }
    state.result += character;
    state.index += 1;
  }
  return state.result;
}

/**
 Removes leading indentation from one line.

 @param line - one line of a rule body

 @returns the line without leading spaces or tabs
 */
function withoutLeadingIndentation(line: string,): string {
  return line.slice(skipWhile({
    text: line,
    index: 0,
    accepts: isIndent,
  },),);
}

/**
 Counts the words and grapheme clusters `RLM` counts in one rule block.

 @param lines - rule header and continuation lines

 @returns the word and grapheme counts of the rule body

 @example
 ```ts
 countRuleBody({ lines: ['TST:', 'one two'] });
 ```
 */
export function countRuleBody({ lines, }: { readonly lines: readonly string[]; },): {
  readonly words: number;
  readonly graphemes: number;
} {
  /**
   Rule header line.
   */
  const first = lines[0] ?? '';
  /**
   Continuation lines without their leading indentation.
   */
  const remainder = lines.slice(1,)
    .map(withoutLeadingIndentation,);
  /**
   Rule header remainder and continuation lines joined with newlines.
   */
  const joined = [
    first.slice(RULE_CODE_LENGTH + 1,),
    ...remainder,
  ].join('\n',);
  /**
   Rule text after its leading separator whitespace is skipped.
   */
  const separated = joined.slice(skipWhile({
    text: joined,
    index: 0,
    accepts: isWhitespace,
  },),);
  /**
   Rule text with Markdown link destinations stripped.
   */
  const body = stripLinkDestinations({ text: separated, },);
  /**
   Word count and whether the scan is inside a word.
   */
  const state = {
    words: 0,
    inWord: false,
  };
  for (const character of body) {
    if (isWhitespace(character,)) {
      state.inWord = false;
      continue;
    }
    if (!state.inWord) {
      state.words += 1;
      state.inWord = true;
    }
  }
  /**
   Grapheme segmenter that counts clusters as Unicode extended grapheme clusters.
   */
  const segmenter = new Intl.Segmenter(
    'en',
    { granularity: 'grapheme', },
  );
  return {
    words: state.words,
    graphemes: Array.from(segmenter.segment(body,),)
      .length,
  };
}
