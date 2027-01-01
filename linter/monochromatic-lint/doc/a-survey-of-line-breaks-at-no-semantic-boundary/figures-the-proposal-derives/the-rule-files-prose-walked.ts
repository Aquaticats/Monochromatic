// the-rule-files-prose-walked.ts
// Counts the breaks inside paragraphs of one Markdown file and classes each break that falls at no
// semantic boundary, by the first token of the next line's prose. It reads a copy of the file at the
// survey commit, made with `git show bc5b4ca2ba:AGENTS.md > <root>/AGENTS.md`.
// This is a line walker, not the linter: it reads no syntax tree and lays no paragraph out, so its
// figures are indicative and the survey's rustdoc reader is what counts for the corpus.
// Run: node the-rule-files-prose-walked.ts <root>
// This is the TypeScript the round of 2026-11-28 rewrote from `the-rule-files-prose-walked.py`;
// both print the same bytes on the same copy.

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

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
 Maximum characters of each break line printed in the listing.
 */
const PRINTED_TEXT_CHARACTERS = 110;

/**
 Path of the copied Markdown file to walk, taken from the script's first argument.
 */
const path: string = join(
  process.argv[2] ?? '',
  'AGENTS.md',
);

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
 Whether a line starts a block rather than continuing a paragraph.

 @param text - line to inspect

 @returns true when the line is a block-start line
 */
function startsBlock({ text, }: { readonly text: string; },): boolean {
  /**
   Line without surrounding whitespace.
   */
  const stripped: string = text.trim();
  if (stripped.length === 0) {
    return false;
  }
  if (BLOCK_MARKERS.includes(stripped.slice(
    0,
    1,
  ),)) {
    return true;
  }
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed block-start grammar over short Markdown lines; the pattern has no nested quantifiers and scans linearly
  return /^(?:```|~~~|[-*+] |\d+[.)]|[A-Z0-9]{3}:)/u.test(stripped,);
}

/**
 The class of a break, read from the first token of the next line and the end of the one before it.

 @param nextText - the line after the break

 @param previousText - the line before the break

 @returns the break's class name
 */
function classify({
  nextText,
  previousText,
}: {
  readonly nextText: string;
  readonly previousText: string;
},): string {
  /**
   Next line without surrounding whitespace.
   */
  const text: string = nextText.trim();
  if (startsBlock({ text, },)) {
    return 'block-marker';
  }
  if (text.startsWith('(',)) {
    return 'parenthesis';
  }
  if ((text.length > 0) && INLINE_SPAN_STARTS.includes(text.slice(
    0,
    1,
  ),)) {
    return 'inline-span';
  }
  /**
   First Latin-letter word of the next line, if any.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- first word of a short Markdown prose line; one linear [A-Za-z]+ match
  const first = /[A-Za-z]+/u.exec(text,);
  if ((first !== null) && CONJUNCTIONS.has(first[0]
    .toLowerCase(),)) {
    return 'conjunction';
  }
  /**
   Previous line without trailing whitespace.
   */
  const previous: string = previousText.trimEnd();
  if (previous.endsWith('--',) || previous.endsWith('—',)
    || previous.endsWith('–',)) {
    return 'dash';
  }
  return 'ordinary';
}

/**
 Whether a line continues a paragraph: not blank, not a block start and not a thematic break.

 @param line - line to inspect

 @returns true when the line belongs to a paragraph
 */
function isParagraphLine(line: string,): boolean {
  /**
   Line without surrounding whitespace.
   */
  const stripped: string = line.trim();
  return (stripped.length > 0)
    && (!startsBlock({ text: stripped, },))
    && (!stripped.startsWith('---',));
}

/**
 Whether a line ends in a dash.

 @param line - line to inspect

 @returns true when the trimmed line ends in a dash
 */
function endsInDash(line: string,): boolean {
  /**
   Line without surrounding whitespace.
   */
  const stripped: string = line.trim();
  return stripped.endsWith('--',) || stripped.endsWith('—',)
    || stripped.endsWith('–',);
}

/**
 Reads one required line by index from a line list, refusing an out-of-range index.

 @param lines - the file's lines

 @param index - zero-based line index

 @returns the line at that index
 */
function lineAt({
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
 One break at no semantic boundary: the line it ends at, its class and the line's trimmed text.
 */
type BreakAtNoBoundary = {
  readonly line: number;
  readonly kind: string;
  readonly text: string;
};

/**
 The file's text.
 */
const text: string = await readFile(
  path,
  'utf8',
);
/**
 Lines of the file.
 */
const lines: string[] = text.split('\n',);
/**
 Whether each line belongs to a paragraph.
 */
const paragraph: readonly boolean[] = lines.map(isParagraphLine,);
/**
 Every adjacent paragraph-line pair as a break, with its end index.
 */
const breakIndexes: readonly number[] = lines
  .slice(1,)
  .flatMap(function paragraphBreak(
    _line: string,
    offset: number,
  ): readonly number[] {
    return ((paragraph[offset + 1] === true) && (paragraph[offset] === true)) ? [offset + 1,] : [];
  },);
/**
 Every break that is not at a semantic boundary.
 */
const noBoundary: readonly BreakAtNoBoundary[] = breakIndexes
  .filter(function noSemanticBoundary(index: number,): boolean {
    return !endsAtBreakPoint({
      text: lineAt({
        lines,
        index: index - 1,
      },),
    },);
  },)
  .map(function describeBreak(index: number,): BreakAtNoBoundary {
    /**
     Line before the break.
     */
    const previous: string = lineAt({
      lines,
      index: index - 1,
    },);
    /**
     Line after the break.
     */
    const next: string = lineAt({
      lines,
      index,
    },);
    return {
      line: index,
      kind: classify({
        nextText: next,
        previousText: previous,
      },),
      text: previous.trim(),
    };
  },);
/**
 Count of breaks by class.
 */
const counts: Map<string, number> = new Map<string, number>();
for (const entry of noBoundary) {
  counts.set(
    entry.kind,
    (counts.get(entry.kind,) ?? 0) + 1,
  );
}
/**
 Lines ending in a dash.
 */
const dashes: number = lines
  .filter(endsInDash,)
  .length;
console.log(`file: ${path}`,);
console.log(`breaks inside paragraphs: ${breakIndexes.length}`,);
console.log(`breaks at no boundary: ${noBoundary.length}`,);
for (const kind of [
  'block-marker',
  'conjunction',
  'dash',
  'inline-span',
  'ordinary',
  'parenthesis',
]) {
  console.log(`  ${kind}: ${counts.get(kind,) ?? 0}`,);
}
console.log(`lines ending in a dash: ${dashes}`,);
console.log();
console.log('each break at no boundary, with the line it ends:',);
for (const entry of noBoundary) {
  /**
   Trimmed line text cut to the printed prefix.
   */
  const shown: string = entry.text
    .slice(
    0,
    PRINTED_TEXT_CHARACTERS,
    );
  console.log(`  line ${entry.line} [${entry.kind}] ${shown}`,);
}
console.log();
console.log(
  "a break before a conjunction or a parenthesis is not a break the rule's fixer writes: it writes only",
);
console.log('after one of its six characters, so those two kinds cannot be its output in this file',);
