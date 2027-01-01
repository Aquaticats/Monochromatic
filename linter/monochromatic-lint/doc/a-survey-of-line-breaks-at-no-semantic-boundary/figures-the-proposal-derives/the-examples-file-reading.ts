// the-examples-file-reading.ts
// Line reading, prose stripping, clause bounds and break classification for
// `the-examples-checked-against-their-files.ts`.

/**
 Characters that may close a sentence before a break point, so they are skipped when finding its last visible character.
 */
const CLOSERS: string = "\"')]}”’»›";

/**
 Characters the rule counts as a semantic boundary.
 */
const BREAK_POINTS: string = ',.;:?!';

/**
 Conjunctions whose first word starts a break that is not a semantic boundary.
 */
const CONJUNCTIONS: ReadonlySet<string> = new Set(
  (
    'and but or nor yet so for because although though while when where which who whom whose that if unless'
      + ' until since as before after whether than then plus versus via'
  ).split(' ',),
);

/**
 Characters that start an inline span when they lead the next line.
 */
const INLINE_SPAN_STARTS: string = '`*_~[!';

/**
 Characters that start a block when they lead a line.
 */
const BLOCK_MARKERS: string = '>#|';

/**
 Reads one required line by index from a line list, refusing an out-of-range index.

 @param lines - the file's lines

 @param index - zero-based line index

 @returns the line at that index

 @example
 ```ts
 lineAt({ lines: ['a', 'b',], index: 1, });
 ```
 */
export function lineAt({
  lines,
  index,
}: {
  readonly lines: readonly string[];
  readonly index: number;
},): string {
  /**
   Line at the requested index, absent when out of range.
   */
  const line = lines[index];
  if (line === undefined) {
    throw new Error(`line ${index} is outside the ${lines.length} lines read`,);
  }
  return line;
}

/**
 Strips every closing punctuation character from the end of a line.

 @param text - line to strip

 @returns the line without its trailing closers
 */
function stripClosingPunctuation({ text, }: { readonly text: string; },): string {
  /**
   The line being stripped.
   */
  let stripped: string = text.trimEnd();
  while ((stripped.length > 0) && CLOSERS.includes(stripped.slice(-1,),)) {
    stripped = stripped.slice(
      0,
      -1,
    );
  }
  return stripped;
}

/**
 Whether a line's last visible character is one the rule counts as a semantic boundary.

 @param text - line to inspect

 @returns true when the line ends at a break point after its closing punctuation
 */
function endsAtBreakPoint({ text, }: { readonly text: string; },): boolean {
  /**
   Line without trailing closing punctuation.
   */
  const stripped: string = stripClosingPunctuation({ text, },);
  return (stripped.length > 0) && BREAK_POINTS.includes(stripped.slice(-1,),);
}

/**
 The prose of a line: a Rust doc comment's markers are taken off, and any other line stands as it is.

 @param line - line to read

 @param isRust - whether the file is a Rust source file

 @returns the line's prose text

 @example
 ```ts
 prose({ line: '/// text', isRust: true, });
 ```
 */
export function prose({
  line,
  isRust,
}: {
  readonly line: string;
  readonly isRust: boolean;
},): string {
  if (!isRust) {
    return line;
  }
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed Rust doc-comment prefix over one short line; anchored with no nested quantifiers
  return line.replace(
    /^\s*\/\/\/\s?/u,
    '',
  );
}

/**
 The class of a break, read from the first token of the next line's prose and the end of the previous one's.

 @param nextProse - the line after the break

 @param previousProse - the line before the break

 @returns the break's class name

 @example
 ```ts
 classify({ nextProse: 'and more', previousProse: 'text', });
 ```
 */
export function classify({
  nextProse,
  previousProse,
}: {
  readonly nextProse: string;
  readonly previousProse: string;
},): string {
  /**
   Next line without surrounding whitespace.
   */
  const text: string = nextProse.trim();
  if (BLOCK_MARKERS.includes(text.slice(
    0,
    1,
  ),)) {
    return 'block-marker';
  }
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed block-start grammar over short Markdown lines; no nested quantifiers
  if (/^(?:```|~~~|[-*+] |\d+[.)] )/u.test(text,)) {
    return 'block-marker';
  }
  if (text.startsWith('(',)) {
    return 'parenthesis';
  }
  if (INLINE_SPAN_STARTS.includes(text.slice(
    0,
    1,
  ),)) {
    return 'inline-span';
  }
  /**
   Leading Latin-letter word of the next line, if any.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- first word of a short Markdown prose line; one anchored linear [A-Za-z]+ match
  const first = /^[A-Za-z]+/u.exec(text,);
  if ((first !== null) && CONJUNCTIONS.has(first[0]
    .toLowerCase(),)) {
    return 'conjunction';
  }
  /**
   Previous line without trailing whitespace.
   */
  const previous: string = previousProse.trimEnd();
  if (previous.endsWith('--',) || previous.endsWith('—',)
    || previous.endsWith('–',)) {
    return 'dash';
  }
  return 'ordinary';
}

/**
 First line index of the clause holding the break.

 @param fileLines - the quoted file's lines

 @param number - one-based number of the line the break ends at

 @param isRust - whether the file is a Rust source file

 @returns zero-based index of the clause's first line

 @example
 ```ts
 clauseStart({ fileLines: ['text',], number: 1, isRust: false, });
 ```
 */
export function clauseStart({
  fileLines,
  number,
  isRust,
}: {
  readonly fileLines: readonly string[];
  readonly number: number;
  readonly isRust: boolean;
},): number {
  for (let start = number - 1; start > 0; start -= 1) {
    /**
     Prose of the line immediately before the candidate start.
     */
    const prior: string = prose({
      line: lineAt({
        lines: fileLines,
        index: start - 1,
      },),
      isRust,
    },);
    if ((prior.trim()
      .length
      === 0) || endsAtBreakPoint({ text: prior, },)) {
      return start;
    }
  }
  return 0;
}

/**
 Last line index of the clause holding the break.

 @param fileLines - the quoted file's lines

 @param number - one-based number of the line the break ends at

 @param isRust - whether the file is a Rust source file

 @returns zero-based index of the clause's last line

 @example
 ```ts
 clauseEnd({ fileLines: ['text',], number: 1, isRust: false, });
 ```
 */
export function clauseEnd({
  fileLines,
  number,
  isRust,
}: {
  readonly fileLines: readonly string[];
  readonly number: number;
  readonly isRust: boolean;
},): number {
  for (let end = number; end <= fileLines.length; end += 1) {
    if (end === fileLines.length) {
      return end;
    }
    /**
     Prose of the candidate closing line.
     */
    const candidate: string = prose({
      line: lineAt({
        lines: fileLines,
        index: end,
      },),
      isRust,
    },);
    if ((candidate.trim()
      .length
      === 0) || endsAtBreakPoint({ text: candidate, },)) {
      return end;
    }
  }
  return fileLines.length;
}

/**
 How many words a text holds, as Python's `str.split` counts them.

 @param text - text to count

 @returns the word count

 @example
 ```ts
 wordCount({ text: 'two words', });
 ```
 */
export function wordCount({ text, }: { readonly text: string; },): number {
  /**
   Text without surrounding whitespace.
   */
  const trimmed: string = text.trim();
  if (trimmed.length === 0) {
    return 0;
  }
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed whitespace word split over one short line; linear scan with no nesting
  return trimmed.split(/\s+/u,)
    .length;
}
