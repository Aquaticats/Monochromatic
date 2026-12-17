// the-examples-checked-against-their-files.ts
// Checks, for every break the proposal quotes, that the line the proposal names is the line the break
// ends at, that the quotation the proposal prints is that file's own lines, and measures the class,
// the clause width, the forced flag and the word counts.
// The quoted text is read from the file here, never retyped, so this output is the text to quote.
// Reads copies of the files at the survey commit: make them with
//   git show bc5b4ca2ba:<path> > <root>/<path>
// and pass <root>. Run: node the-examples-checked-against-their-files.ts <root>
// This is the TypeScript the round of 2026-11-28 rewrote from
// `the-examples-checked-against-their-files.py`; both print the same bytes on the same copies.

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  type Example,
  EXAMPLES,
} from './the-examples-checked-against-their-files.data.ts';
import {
  classify,
  clauseEnd,
  clauseStart,
  lineAt,
  prose,
  wordCount,
} from './the-examples-file-reading.ts';

/**
 Width in characters at or above which a joined clause is forced.
 */
const LIMIT: number = 120;

/**
 Argument slot holding the copies root.
 */
const ROOT_ARGUMENT = 2;

/**
 Root holding the copies of files at the survey commit, taken from the script's first argument.
 */
const root: string = process.argv[ROOT_ARGUMENT] ?? '';

/**
 Sentinel standing for a figure the proposal printed none of.
 */
const NO_PRINTED_FIGURE: unique symbol = Symbol('proposal printed no figure for this measurement');

/**
 One line of output for one example, plus whether any measurement differed from the proposal.
 */
type ExampleResult = {
  readonly lines: readonly string[];
  readonly problems: number;
};

/**
 How Python's `repr` writes a value this script compares.

 @param value - value to print, or the no-figure sentinel

 @returns the Python literal
 */
function pythonRepr({
  value,
}: {
  readonly value: number | boolean | string | typeof NO_PRINTED_FIGURE;
},): string {
  if (value === NO_PRINTED_FIGURE) {
    return 'None';
  }
  if ((typeof value) === 'boolean') {
    return value ? 'True' : 'False';
  }
  if ((typeof value) === 'number') {
    return value.toString();
  }
  return `'${value}'`;
}

/**
 Which line a clause opens on and the trimmed prose of all its lines.

 @param fileLines - quoted file's lines

 @param example - quoted break

 @param isRust - whether the quoted file is a Rust source file

 @returns clause start, clause end, trimmed lines, and the break's class
 */
function readClause({
  fileLines,
  example,
  isRust,
  own,
  next,
}: {
  readonly fileLines: readonly string[];
  readonly example: Example;
  readonly isRust: boolean;
  readonly own: string;
  readonly next: string;
},): {
  readonly start: number;
  readonly end: number;
  readonly clause: readonly string[];
  readonly kind: string;
} {
  /**
   First line of the clause holding the break.
   */
  const start: number = clauseStart({
    fileLines,
    number: example.number,
    isRust,
  },);
  /**
   Last line of the clause holding the break.
   */
  const end: number = clauseEnd({
    fileLines,
    number: example.number,
    isRust,
  },);
  /**
   Trimmed prose lines of the clause.
   */
  const clauseWindow: readonly string[] = fileLines.slice(
    start,
    end + 1,
  );
  /**
   Trimmed prose lines of the clause.
   */
  const clause: readonly string[] = clauseWindow.map(function trimmedProse(line: string,): string {
    /**
     Prose of one clause line before trimming.
     */
    const lineProse: string = prose({
      line,
      isRust,
    },);
    return lineProse.trim();
  },);
  /**
   Class of the quoted break.
   */
  const kind: string = classify({
    nextProse: next,
    previousProse: own,
  },);
  return {
    start,
    end,
    clause,
    kind,
  };
}

/**
 Checks one example and builds its output lines.

 @param example - the quoted break and the figures the proposal printed

 @returns the lines to print and the count of differing measurements
 */
async function checkExample({ example, }: { readonly example: Example; },): Promise<ExampleResult> {
  /**
   Whether the quoted file is a Rust source file.
   */
  const isRust: boolean = example.path
    .endsWith('.rs',);
  /**
   Lines of the quoted file, as read from the copies root.
   */
  const fileLines: readonly string[] = (await readFile(
    join(
      root,
      example.path,
    ),
    'utf8',
  )).split('\n',);
  /**
   Prose of the cited line.
   */
  const own: string = prose({
    line: lineAt({
      lines: fileLines,
      index: example.number - 1,
    },),
    isRust,
  },);
  /**
   Prose of the next line.
   */
  const next: string = prose({
    line: lineAt({
      lines: fileLines,
      index: example.number,
    },),
    isRust,
  },);
  /**
   Clause bounds, trimmed lines and break class.
   */
  const {
    start,
    end,
    clause,
    kind,
  } = readClause({
    fileLines,
    example,
    isRust,
    own,
    next,
  },);
  /**
   Sum of the clause lines' prose character counts.
   */
  const clauseCharacters: number = clause.reduce(
    function addLength(
      total: number,
      item: string,
    ): number {
      return total + item.length;
    },
    0,
  );
  /**
   Clause width in characters.
   */
  const width: number = (clauseCharacters + (clause.length - 1)) + (isRust ? 1 : 0);
  /**
   Whether the clause opens on the line the break ends at.
   */
  const ownStartsClause: boolean = start === (example.number - 1);
  /**
   The five measurements compared with the figures the proposal printed.
   */
  const measured: readonly (readonly [
    string,
    number | boolean | string,
    number | boolean | string | typeof NO_PRINTED_FIGURE
  ])[] = [
    [
      'class',
      kind,
      example.wantClass ?? NO_PRINTED_FIGURE,
    ],
    [
      'clause width',
      width,
      example.wantWidth ?? NO_PRINTED_FIGURE,
    ],
    [
      'forced',
      width >= LIMIT,
      example.wantForced ?? NO_PRINTED_FIGURE,
    ],
    [
      'own-line words',
      wordCount({ text: own, },),
      example.wantOwn ?? NO_PRINTED_FIGURE,
    ],
    [
      'next-line words',
      wordCount({ text: next, },),
      example.wantNext ?? NO_PRINTED_FIGURE,
    ],
  ];
  /**
   Lines naming each measurement that differs from the proposal.
   */
  const differences: readonly string[] = measured
    .filter(function differs([, value, printed,]: readonly [
      string,
      number | boolean | string,
      number | boolean | string | typeof NO_PRINTED_FIGURE,
    ],): boolean {
      return (printed !== NO_PRINTED_FIGURE) && (value !== printed);
    },)
    .map(function describeDifference([what, value, printed,]: readonly [
      string,
      number | boolean | string,
      number | boolean | string | typeof NO_PRINTED_FIGURE,
    ],): string {
      return `   DIFFERS: ${what} measured ${pythonRepr({ value, },)}, the proposal printed ${pythonRepr({ value: printed, },)}`;
    },);
  /**
   Lines printed for this example.
   */
  const lines: readonly string[] = [
    `== ${example.label}  ${example.path}:${example.number}`,
    '   the quoted text, read from the file:',
    ...fileLines
      .slice(
      example.first - 1,
      example.last,
      )
      .map(function quotedLine(line: string,): string {
        return `   |${line}`;
      },),
    `   the break ends at line ${example.number} (the quotation's line ${(example.number - example.first) + 1} of ${(example.last - example.first) + 1})`,
    `   class ${kind}; clause ${width} characters (lines ${start + 1}..${end + 1}); forced ${width >= LIMIT ? 'True' : 'False'}`,
    `   own line ${wordCount({ text: own, },)} words; next line ${wordCount({ text: next, },)} words; the clause opens on the break line: ${ownStartsClause ? 'True' : 'False'}`,
    ...differences,
    '',
  ];
  return {
    lines,
    problems: differences.length,
  };
}

/**
 Every example's result, kept in the proposal's order.
 */
const results: readonly ExampleResult[] = await Promise.all(
  EXAMPLES.map(function checkOne(example: Example,): Promise<ExampleResult> {
    return checkExample({ example, },);
  },),
);
for (const result of results) {
  for (const line of result.lines) {
    console.log(line,);
  }
}
/**
 Total measurements that differ from the proposal.
 */
const problems: number = results.reduce(
  function addProblems(
    total: number,
    result: ExampleResult,
  ): number {
    return total + result.problems;
  },
  0,
);
console.log(`measurements that differ from the proposal: ${problems}`,);
console.log(
  "the parenthesis class's clause width is the one figure the review did not check; it is measured here",
);
