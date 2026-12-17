// forced-clauses-a-rewrap-cannot-clear.ts
// Existence check: a forced clause (120 characters or wider once joined) of three words or fewer has no
// rewrap that clears a finding of the short-line or the short-next-line predicate, because every line of
// such a rewrap holds one or two words and ends at no boundary. If every position a break could take in
// the clause is of a class some answer to the kinds question permits, then that answer clears it.
// Reads copies of the files at the survey commit under <root>/doc-audit (made with git show, one file a
// basename). Run: node forced-clauses-a-rewrap-cannot-clear.ts <root>
// This is the TypeScript the round of 2026-11-28 rewrote from
// `forced-clauses-a-rewrap-cannot-clear.py`; both print the same bytes on the same copies.

import {
  readdir,
  readFile,
} from 'node:fs/promises';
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
 Width in characters at or above which a joined clause is forced.
 */
const LIMIT: number = 120;

/**
 Largest word count of a short forced clause.
 */
const SHORT_CLAUSE_WORDS = 3;

/**
 Largest word count of a five-word-or-fewer forced clause.
 */
const FIVE_WORD_CLAUSE_WORDS = 5;

/**
 Characters that start an inline span when they lead the next line.
 */
const INLINE_SPAN_STARTS: string = '`*_~[!';

/**
 Characters that start a block when they lead a line.
 */
const BLOCK_MARKERS: string = '>#|';

/**
 Folder holding the copied Markdown files, taken from the script's first argument.
 */
const root: string = join(
  process.argv[2] ?? '',
  'doc-audit',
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
  if (BLOCK_MARKERS.includes(stripped.slice(
    0,
    1,
  ),)) {
    return true;
  }
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed block-start grammar over short Markdown lines; the pattern has no nested quantifiers and scans linearly
  return /^(?:```|~~~|[-*+] |\d+[.)] )/u.test(stripped,);
}

/**
 The class of a break, read from the first token of the next line's prose and the end of the previous one's.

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
  const previous: string = previousText.trimEnd();
  if (previous.endsWith('--',) || previous.endsWith('—',)
    || previous.endsWith('–',)) {
    return 'dash';
  }
  return 'ordinary';
}

/**
 A clause: the file it is in, the line its first line is, its width and its words.
 */
type Clause = {
  readonly name: string;
  readonly firstLine: number;
  readonly width: number;
  readonly words: readonly string[];
};

/**
 One clause found in a source file: where it starts and the lines it holds.
 */
type RawClause = {
  readonly name: string;
  readonly firstLine: number;
  readonly lines: readonly string[];
};

/**
 Splits one Markdown file into its multi-line clauses.

 @param name - basename of the file

 @returns every clause of two or more lines, in line order
 */
async function clausesOf({ name, }: { readonly name: string; },): Promise<readonly RawClause[]> {
  /**
   Lines of the file.
   */
  const lines: string[] = (await readFile(
    join(
      root,
      name,
    ),
    'utf8',
  ))
    .split('\n',);
  /**
   Every clause found in this file.
   */
  const clauses: RawClause[] = [];
  /**
   Whether the walk is inside a paragraph.
   */
  let inParagraph: boolean = false;
  /**
   Lines of the clause being collected.
   */
  let clause: string[] = [];
  for (let index = 0; index < lines.length; index += 1) {
    /**
     Current line.
     */
    const line: string = lines[index] ?? '';
    /**
     Current line without surrounding whitespace.
     */
    const stripped: string = line.trim();
    /**
     Whether this line is a block start or thematic break.
     */
    const block: boolean = startsBlock({ text: stripped, },) || stripped.startsWith('---',);
    if (stripped.length === 0) {
      inParagraph = false;
      continue;
    }
    if (block) {
      inParagraph = false;
      continue;
    }
    if (!inParagraph) {
      inParagraph = true;
      clause = [];
    }
    clause.push(line,);
    if (endsAtBreakPoint({ text: line, },)) {
      if (clause.length >= 2) {
        clauses.push({
          name,
          firstLine: (index - clause.length) + 2,
          lines: clause,
        },);
      }
      clause = [];
    }
  }
  if (inParagraph && (clause.length >= 2)) {
    clauses.push({
      name,
      firstLine: (lines.length - clause.length) + 1,
      lines: clause,
    },);
  }
  return clauses;
}

/**
 Turns a raw clause into its forced width and word list.

 @param entry - raw clause from a file

 @returns the clause with its width and words
 */
function measuredClause({ entry, }: { readonly entry: RawClause; },): Clause {
  /**
   Trimmed lines of the clause.
   */
  const texts: readonly string[] = entry.lines
    .map(function trimmed(item: string,): string {
      return item.trim();
    },);
  /**
   Sum of the trimmed line lengths.
   */
  const characters: number = texts.reduce(
    function addLength(
      total: number,
      item: string,
    ): number {
      return total + item.length;
    },
    0,
  );
  /**
   Words of the trimmed clause, split on whitespace.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed whitespace split over clause text; linear scan with no nesting
  const words: readonly string[] = texts
    .join(' ',)
    .split(/\s+/u,);
  return {
    name: entry.name,
    firstLine: entry.firstLine,
    width: characters + (texts.length - 1),
    words,
  };
}

/**
 Lists the break class at every word boundary of one clause.

 @param words - words of the clause

 @returns one class per position before the second and later words
 */
function positionClasses({ words, }: { readonly words: readonly string[]; },): readonly string[] {
  /**
   Joined clause text.
   */
  const joined: string = words.join(' ',);
  /**
   Class at each cut position.
   */
  const positions: string[] = [];
  for (let cut = 1; cut < words.length; cut += 1) {
    /**
     Character offset of the break before word `cut`.
     */
    const start: number = words
      .slice(
      0,
      cut,
      )
      .join(' ',)
      .length;
    positions.push(classify({
      nextText: joined.slice(start + 1,),
      previousText: joined.slice(
        0,
        start,
      ),
    },),);
  }
  return positions;
}

/**
 How Python prints a list of strings, which is what this script's positions line shows.

 @param items - strings to print

 @returns the Python list literal
 */
function pythonList({ items, }: { readonly items: readonly string[]; },): string {
  if (items.length === 0) {
    return '[]';
  }
  return `['${items.join("', '",)}']`;
}

/**
 Reads every file, measures its forced clauses and prints the figures and each short forced clause.
 */
async function main(): Promise<void> {
  /**
   Basenames of the copied Markdown files, sorted as the earlier script sorted them.
   */
  const files: readonly string[] = (await readdir(root,)).toSorted();
  /**
   Every raw clause across all files, in file order.
   */
  const rawClauses: readonly RawClause[] = (await Promise.all(
    files.map(function clausesForFile(name: string,): Promise<readonly RawClause[]> {
      return clausesOf({ name, },);
    },),
  )).flat();
  /**
   Every clause with its measured width and words.
   */
  const clauses: readonly Clause[] = rawClauses.map(function measured(entry: RawClause,): Clause {
    return measuredClause({ entry, },);
  },);
  /**
   Clauses at or above the forced width.
   */
  const forced: readonly Clause[] = clauses.filter(function isForced(item: Clause,): boolean {
    return item.width >= LIMIT;
  },);
  console.log(
    `files read: ${files.length}; clauses of two or more lines: ${clauses.length}; of those forced (width at least ${LIMIT}): ${forced.length}`,
  );
  /**
   Forced clauses of three words or fewer.
   */
  const short: readonly Clause[] = forced.filter(function threeOrFewer(item: Clause,): boolean {
    return item.words
      .length
      <= SHORT_CLAUSE_WORDS;
  },);
  /**
   Forced clauses of five words or fewer.
   */
  const five: readonly Clause[] = forced.filter(function fiveOrFewer(item: Clause,): boolean {
    return item.words
      .length
      <= FIVE_WORD_CLAUSE_WORDS;
  },);
  console.log(
    `forced clauses of three words or fewer: ${short.length}; of five words or fewer: ${five.length}`,
  );
  console.log();
  console.log('each forced clause of three words or fewer: the class of the break it would hold at each position',);
  for (const item of short) {
    /**
     Class at each break position of this clause.
     */
    const positions: readonly string[] = positionClasses({ words: item.words, },);
    /**
     Whether every position is ordinary-class.
     */
    const onlyOrdinary: boolean = positions.every(function isOrdinary(position: string,): boolean {
      return position === 'ordinary';
    },);
    console.log(
      `${item.name}:${item.firstLine} width ${item.width}, ${item.words
        .length} words: ${pythonList({ items: positions, },)}${onlyOrdinary ? '   NO REWRAP CLEARS IT UNDER ANY ANSWER' : ''}`,
    );
  }
  console.log();
  /**
   Clauses of two or more words whose every position is ordinary-class.
   */
  const everyPositionOrdinary: number = short
    .filter(function hasTwoWords(item: Clause,): boolean {
      return item.words
        .length
        > 1;
    },)
    .filter(function everyPositionOrdinaryClass(item: Clause,): boolean {
      return positionClasses({ words: item.words, },)
        .every(function isOrdinary(position: string,): boolean {
          return position === 'ordinary';
        },);
    },)
    .length;
  console.log(
    `of the ${short.length}, clauses whose every position is ordinary-class: ${everyPositionOrdinary}`,
  );
}

if (import.meta.main) {
  await main();
}
