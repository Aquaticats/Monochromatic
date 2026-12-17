/**
 Comparing a post's text for word changes while keeping code block whitespace.

 Outside fenced code blocks, runs of white space and line breaks collapse to a
 single space, so moving words between lines or margins changes nothing. Inside
 a fenced code block every character is kept, because indentation and spacing
 are content there.

 @module
 */

/**
 Opening fence line of a fenced code block, with up to three leading spaces.
 */
const FENCE_OPEN = /^( {0,3})(`{3,}|~{3,})(.*)$/;

/**
 Trailing carriage return kept out of fence checks, so a CRLF file closes its
 fences the same way an LF file does.
 */
const CARRIAGE_RETURN = '\r';

/**
 Run of white space collapsed to one space outside code blocks.
 */
const WHITESPACE_RUN = /\s+/gu;

/**
 Closing fence line of the code block opened with the given marker.
 */
function isClosingFence(
  {
    line,
    fenceChar,
    fenceLength,
  }: {
    readonly line: string;
    readonly fenceChar: string;
    readonly fenceLength: number;
  },
): boolean {
  /**
   Leading spaces before the closing marker, at most three.
   */
  let at = 0;
  while ((at < line.length) && (at < 3) && (line[at] === ' '))
    at += 1;
  if (line[at] !== fenceChar)
    return false;
  /**
   Count of consecutive fence characters at the marker's start.
   */
  let markerLength = 0;
  while (line[at + markerLength] === fenceChar)
    markerLength += 1;
  if (markerLength < fenceLength)
    return false;
  /**
   Remaining text after the marker, which may hold only spaces or tabs.
   */
  const rest = line.slice(at + markerLength,);
  return rest
    .split('',)
    .every(function isTrailingWhitespace(character,) {
      return (character === ' ') || (character === '\t');
    },);
}

/**
 Collapses each white-space run outside fenced code blocks to one space and
 keeps every character inside them exactly.

 @param text - post source text to normalise

 @returns text whose only remaining differences are words and code content

 @example
 ```ts
 wordsOutsideCodeBlocks('one\ntwo\n\n```ts\n  x\n```\n');
 ```
 */
export function wordsOutsideCodeBlocks(text: string,): string {
  /**
   Lines split on LF while keeping any CR for exact code-block comparison.
   */
  const lines = text.split('\n',);
  /**
   Normalised output assembled in source order.
   */
  const output: string[] = [];
  /**
   Consecutive prose lines waiting to be collapsed together.
   */
  let prose = '';
  /**
   Active fenced code block, absent outside one.
   */
  let fence: {
    readonly char: string;
    readonly length: number;
  } | undefined;

  /**
   Appends the pending prose as one collapsed span, so line breaks between
   prose lines collapse together with their other white space.
   */
  function flushProse(): void {
    /**
     Prose with every white-space run collapsed and its ends trimmed.
     */
    const collapsed = prose.replace(WHITESPACE_RUN, ' ',)
      .trim();
    if (collapsed.length > 0)
      output.push(collapsed, '\n',);
    prose = '';
  }

  for (const rawLine of lines) {
    /**
     Line without its trailing CR, used for fence recognition.
     */
    const line = rawLine.endsWith(CARRIAGE_RETURN,)
      ? rawLine.slice(
        0,
        -1,
      )
      : rawLine;

    if (fence === undefined) {
      /**
       Opening fence match on this prose line, if any.
       */
      const opening = FENCE_OPEN.exec(line,);
      if ((opening !== null)
        && !((opening[2]?.[0] === '`') && (opening[3]?.includes('`',) === true))) {
        flushProse();
        output.push(
          line.replace(WHITESPACE_RUN, ' ',)
            .trim(),
          '\n',
        );
        fence = {
          char: opening[2]?.[0] ?? '',
          length: opening[2]?.length ?? 0,
        };
        continue;
      }
      prose += `${line}\n`;
      continue;
    }

    if (isClosingFence({
      line,
      fenceChar: fence.char,
      fenceLength: fence.length,
    },)) {
      output.push(
        line.replace(WHITESPACE_RUN, ' ',)
          .trim(),
        '\n',
      );
      fence = undefined;
    }
    else {
      output.push(rawLine, '\n',);
    }
  }

  flushProse();
  return output.join('',);
}

/**
 Reports whether two versions of a post differ in words rather than only in
 white space outside code blocks.

 @param before - earlier post text

 @param after - later post text

 @returns `true` when a word or a code block character changed

 @example
 ```ts
 textChangedWords({ before: 'one\ntwo\n', after: 'one two\n' }); // false
 ```
 */
export function textChangedWords(
  {
    before,
    after,
  }: {
    readonly before: string;
    readonly after: string;
  },
): boolean {
  return wordsOutsideCodeBlocks(before,)
    !== wordsOutsideCodeBlocks(after,);
}
