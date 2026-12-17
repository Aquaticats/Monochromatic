import {
  readFileSync,
} from 'node:fs';
import {
  resolve,
} from 'node:path';
import {
  runInNewContext,
} from 'node:vm';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { fixturePackageRoot, } from '@monochromatic-dev/oxlint-plugin-test-support/ts';

import { classifySymbolDescription, } from '../dist/final/node/index.mjs';

/** Data directory holding the calibration corpora and the benchmark page. */
const DATA_ROOT = resolve(
  fixturePackageRoot({ fixturePackageName: 'oxlint-no-restricted-syntax', },),
  'data',
);

/** HTML page carrying a second copy of the corpora and classifier. */
const BENCHMARK_PAGE_PATH = resolve(
  DATA_ROOT,
  'no-low-information-symbol-description.benchmark.html',
);

/** Labeled pass corpus that the benchmark page must mirror. */
const PASS_CORPUS_PATH = resolve(
  DATA_ROOT,
  'no-low-information-symbol-description.pass.txt',
);

/** Labeled fail corpus that the benchmark page must mirror. */
const FAIL_CORPUS_PATH = resolve(
  DATA_ROOT,
  'no-low-information-symbol-description.fail.txt',
);

/** Declaration introducing the page's embedded entry array. */
const ENTRIES_PREFIX = 'const entries = ';

/** Opening of the pure classifier half of the page script. */
const PAGE_FUNCTIONS_START = 'function charKind(';

/** Opening of the threshold half that follows the pure classifier functions. */
const PAGE_FUNCTIONS_END = 'function currentThreshold(';

/** Sentinel returned when a checked benchmark property agrees with its recomputation. */
const NO_MISMATCH: unique symbol = Symbol('benchmark page matches its recomputation');

/**
 Expected label written into each benchmark entry.
 */
type ExpectedLabel = 'pass' | 'fail';

/**
 One embedded benchmark entry.
 */
type BenchmarkEntry = {
  /**
   Expected label from the corpus file.
   */
  readonly expected: string;
  /**
   Symbol description text.
   */
  readonly description: string;
  /**
   String length of the description.
   */
  readonly length: number;
  /**
   Number of page-tokenized words.
   */
  readonly wordCount: number;
  /**
   Number of distinct lowercased words.
   */
  readonly distinct: number;
  /**
   Type-token ratio.
   */
  readonly ttr: number;
  /**
   Page-tokenized words.
   */
  readonly words: readonly string[];
};

/**
 Corpus row as compared against a benchmark entry.
 */
type CorpusRow = {
  /**
   Expected label of the row.
   */
  readonly expected: ExpectedLabel;
  /**
   Symbol description text.
   */
  readonly description: string;
};

/**
 Page classifier result shape the comparison reads.
 */
type PageClassification = {
  /**
   Whether the page classifier accepted the description.
   */
  readonly pass: boolean;
  /**
   Human-readable page reason naming the branch taken.
   */
  readonly reason: string;
};

/**
 Pure functions the page script defines and the test evaluates.
 */
type PageFunctions = {
  /**
   Splits a description into words the way the page does.
   */
  readonly splitWords: (text: string) => readonly string[];
  /**
   Classifies a description the way the page does.
   */
  readonly classifyDescription: (description: string) => PageClassification;
};

/**
 Maps each page reason string to the production classifier's verdict name.
 */
const PRODUCTION_VERDICT_BY_PAGE_REASON: Readonly<Record<string, string>> = {
  'passes classifier': 'pass',
  'too few words': 'tooFewWords',
  'all words uppercase': 'allUppercase',
  'bare camel identifier': 'bareCamelIdentifier',
  'repeated meaningful word': 'repeatedMeaningfulWord',
  'namespaced tail too short': 'shortNamespacedTail',
  'starts with no without marker': 'startsWithNoWithoutMarker',
  'starts with not without marker': 'startsWithNotWithoutMarker',
  'short phrase lacks specificity marker': 'shortPhraseLacksSpecificityMarker',
};

/**
 Reports whether a parsed value has the benchmark entry shape.
 
 @param value - parsed JSON value
 
 @returns whether the value is a benchmark entry
 
 @example
 ```ts
 isBenchmarkEntry({ expected: 'pass', description: 'x', length: 1, wordCount: 1, distinct: 1, ttr: 1, words: ['x'] });
 ```
 */
function isBenchmarkEntry(value: unknown,): value is BenchmarkEntry {
  if ((typeof value) !== 'object')
    return false;
  if (value === null)
    return false;
  return ('expected' in value) && ((typeof value.expected) === 'string')
    && ('description' in value) && ((typeof value.description) === 'string')
    && ('length' in value) && ((typeof value.length) === 'number')
    && ('wordCount' in value) && ((typeof value.wordCount) === 'number')
    && ('distinct' in value) && ((typeof value.distinct) === 'number')
    && ('ttr' in value) && ((typeof value.ttr) === 'number')
    && ('words' in value) && Array.isArray(value.words)
    && value.words.every(function isWord(word,): boolean {
      return (typeof word) === 'string';
    },);
}

/**
 Reports whether an evaluated value exposes the page classifier functions.
 
 @param value - value returned from the page script evaluation
 
 @returns whether the value carries the two functions the comparison calls
 
 @example
 ```ts
 isPageFunctions({ splitWords: (text) => [text], classifyDescription: () => ({ pass: true, reason: 'passes classifier' }) });
 ```
 */
function isPageFunctions(value: unknown,): value is PageFunctions {
  if ((typeof value) !== 'object')
    return false;
  if (value === null)
    return false;
  return ('splitWords' in value) && ((typeof value.splitWords) === 'function')
    && ('classifyDescription' in value) && ((typeof value.classifyDescription) === 'function');
}

/**
 Reads the non-empty lines of one calibration corpus file.
 
 @param filePath - absolute path of the corpus `.txt` file
 
 @returns descriptions in file order
 
 @example
 ```ts
 readCorpusRows(resolve(DATA_ROOT, 'no-low-information-symbol-description.pass.txt'));
 ```
 */
function readCorpusRows(filePath: string,): readonly string[] {
  return readFileSync(filePath, 'utf8',)
    .split('\n',)
    .filter(function nonEmpty(line,): boolean {
      return line.length > 0;
    },);
}

/**
 Parses the entry array embedded in the benchmark page.
 
 @param html - whole benchmark page text
 
 @returns the page's embedded entries
 
 @throws {@link Error} when the entry array is missing or malformed
 
 @example
 ```ts
 parseBenchmarkEntries(readFileSync(BENCHMARK_PAGE_PATH, 'utf8'));
 ```
 */
function parseBenchmarkEntries(html: string,): readonly BenchmarkEntry[] {
  /**
   Position of the entry declaration inside the page script.
   */
  const declarationIndex = html.indexOf(ENTRIES_PREFIX,);
  if (declarationIndex === (-1))
    throw new Error(`Benchmark page has no ${ENTRIES_PREFIX} declaration`,);
  /**
   Position where the embedded JSON array starts.
   */
  const arrayStart = declarationIndex + ENTRIES_PREFIX.length;
  /**
   Position of the array's closing bracket and statement semicolon.
   */
  const arrayEnd = html.indexOf('];', arrayStart,);
  if (arrayEnd === (-1))
    throw new Error('Benchmark page entry array has no closing bracket',);
  /**
   Parsed JSON value of the entry array.
   */
  const parsed: unknown = JSON.parse(html.slice(
    arrayStart,
    arrayEnd + 1,
  ),);
  if (!Array.isArray(parsed,))
    throw new Error('Benchmark page entry declaration is not an array',);
  /**
   Entries that passed the shape guard.
   */
  const entries: BenchmarkEntry[] = [];
  parsed.forEach(function collectEntry(value, index,): void {
    if (!isBenchmarkEntry(value,))
      throw new Error(`Benchmark entry ${String(index,)} has an unexpected shape`,);
    entries.push(value,);
  },);
  return entries;
}

/**
 Evaluates the page's pure classifier functions.
 
 @param html - whole benchmark page text
 
 @returns page tokenizer and classifier
 
 @throws {@link Error} when the page functions are missing or do not evaluate to the expected surface
 
 @example
 ```ts
 evaluatePageFunctions(readFileSync(BENCHMARK_PAGE_PATH, 'utf8'));
 ```
 */
function evaluatePageFunctions(html: string,): PageFunctions {
  /**
   Start of the pure classifier function block.
   */
  const start = html.indexOf(PAGE_FUNCTIONS_START,);
  if (start === (-1))
    throw new Error(`Benchmark page has no ${PAGE_FUNCTIONS_START} function`,);
  /**
   End of the pure classifier function block.
   */
  const end = html.indexOf(PAGE_FUNCTIONS_END, start,);
  if (end === (-1))
    throw new Error(`Benchmark page has no ${PAGE_FUNCTIONS_END} function`,);
  /**
   Evaluated page functions in a clean context.
   */
  const evaluated: unknown = runInNewContext(
    [
      html.slice(start, end,),
      '({ splitWords, classifyDescription });',
    ].join('\n',),
    {},
  );
  if (!isPageFunctions(evaluated,))
    throw new Error('Benchmark page classifier block did not expose its functions',);
  return evaluated;
}

/**
 Sorts corpus rows by description then expected label for order-independent comparison.
 
 @param rows - corpus rows to sort
 
 @returns sorted copy of the rows
 
 @example
 ```ts
 sortCorpusRows(rows);
 ```
 */
function sortCorpusRows(rows: readonly CorpusRow[],): readonly CorpusRow[] {
  return [...rows,].toSorted(function byDescription(left, right,): number {
    if (left.description !== right.description)
      return left.description < right.description ? -1 : 1;
    return left.expected < right.expected ? -1 : 1;
  },);
}

/**
 Turns one benchmark entry into its corpus row pair.
 
 @param entry - embedded benchmark entry
 
 @returns expected label and description pair
 
 @example
 ```ts
 corpusRowOf(entry);
 ```
 */
function corpusRowOf(entry: BenchmarkEntry,): CorpusRow {
  if ((entry.expected !== 'pass') && (entry.expected !== 'fail'))
    throw new Error(`Benchmark entry has unexpected label: ${entry.expected}`,);
  return {
    expected: entry.expected,
    description: entry.description,
  };
}

/**
 Compares one embedded entry's derived fields against recomputation from its own text.
 
 @param params - entry and page tokenizer
 
 @returns description of mismatched fields, or {@link NO_MISMATCH} when the entry agrees
 
 @example
 ```ts
 derivedFieldsMismatch({ entry, page });
 ```
 */
function derivedFieldsMismatch({
  entry,
  page,
}: {
  readonly entry: BenchmarkEntry;
  readonly page: PageFunctions;
},): string | typeof NO_MISMATCH {
  /**
   Words the page tokenizer produces for this description.
   */
  const words = page.splitWords(entry.description,);
  /**
   Lowercased page words used for the distinct count.
   */
  const lowered = words.map(function lower(word,): string {
    return word.toLowerCase();
  },);
  /**
   Distinct lowercased word count.
   */
  const distinct = new Set(lowered,).size;
  /**
   Recomputed type-token ratio.
   */
  const ttr = distinct / words.length;
  if (entry.length !== entry.description.length)
    return `${entry.description}: length ${String(entry.length,)} differs from ${String(entry.description.length,)}`;
  if (entry.wordCount !== words.length)
    return `${entry.description}: wordCount ${String(entry.wordCount,)} differs from ${String(words.length,)}`;
  if ((entry.words.length !== words.length)
    || entry.words.some(function differentWord(word, index,): boolean {
      return word !== words[index];
    },)) {
    return `${entry.description}: words ${JSON.stringify(entry.words,)} differ from ${JSON.stringify(words,)}`;
  }
  if (entry.distinct !== distinct)
    return `${entry.description}: distinct ${String(entry.distinct,)} differs from ${String(distinct,)}`;
  if (entry.ttr !== ttr)
    return `${entry.description}: ttr ${String(entry.ttr,)} differs from ${String(ttr,)}`;
  return NO_MISMATCH;
}

/**
 Compares one embedded entry's page classifier branch with the production classifier branch.
 
 @param params - entry and page classifier
 
 @returns description of the mismatch, or {@link NO_MISMATCH} when both take the same branch
 
 @example
 ```ts
 classifierBranchMismatch({ entry, page });
 ```
 */
function classifierBranchMismatch({
  entry,
  page,
}: {
  readonly entry: BenchmarkEntry;
  readonly page: PageFunctions;
},): string | typeof NO_MISMATCH {
  /**
   Page classifier result for this entry.
   */
  const pageResult = page.classifyDescription(entry.description,);
  /**
   Production classifier verdict for this entry.
   */
  const productionVerdict = classifySymbolDescription({ description: entry.description, },);
  /**
   Production verdict name in page reason vocabulary.
   */
  const productionName = productionVerdict.status === 'pass'
    ? 'pass'
    : productionVerdict.messageId;
  /**
   Expected verdict name from the page reason string.
   */
  const pageName = PRODUCTION_VERDICT_BY_PAGE_REASON[pageResult.reason];
  if (pageName === undefined)
    return `${entry.description}: page classifier returned an unknown reason: ${pageResult.reason}`;
  if (pageName !== productionName)
    return `${entry.description}: page branch ${pageResult.reason} (${pageName}) differs from production ${productionName}`;
  if (pageResult.pass !== (entry.expected === 'pass'))
    return `${entry.description}: page classifier disagrees with the expected label ${entry.expected}`;
  return NO_MISMATCH;
}

await describe({
  name: 'symbol description benchmark page stays in sync',
  children: [
    it({
      name: 'embeds exactly the descriptions the two calibration corpora list, with their labels',
      fn: async () => {
        const entries = parseBenchmarkEntries(readFileSync(BENCHMARK_PAGE_PATH, 'utf8',),);
        /**
         Corpus rows derived from the two labeled `.txt` files.
         */
        const corpusRows: CorpusRow[] = [
          ...readCorpusRows(PASS_CORPUS_PATH,).map(function passRow(description,): CorpusRow {
            return { expected: 'pass', description, };
          },),
          ...readCorpusRows(FAIL_CORPUS_PATH,).map(function failRow(description,): CorpusRow {
            return { expected: 'fail', description, };
          },),
        ];
        const pageRows = entries.map(corpusRowOf,);
        expect(sortCorpusRows(pageRows,),).toEqual(sortCorpusRows(corpusRows,),);
      },
    },),
    it({
      name: 'keeps every embedded entry derived field equal to its recomputation',
      fn: async () => {
        const entries = parseBenchmarkEntries(readFileSync(BENCHMARK_PAGE_PATH, 'utf8',),);
        const page = evaluatePageFunctions(readFileSync(BENCHMARK_PAGE_PATH, 'utf8',),);
        const mismatches = entries
          .map(function mismatchOf(entry,): string | typeof NO_MISMATCH {
            return derivedFieldsMismatch({ entry, page, },);
          },)
          .filter(function hasMismatch(mismatch,): boolean {
            return mismatch !== NO_MISMATCH;
          },);
        expect(mismatches,).toEqual([],);
      },
    },),
    it({
      name: 'makes the page classifier take the production classifier branch on every corpus row',
      fn: async () => {
        const entries = parseBenchmarkEntries(readFileSync(BENCHMARK_PAGE_PATH, 'utf8',),);
        const page = evaluatePageFunctions(readFileSync(BENCHMARK_PAGE_PATH, 'utf8',),);
        const mismatches = entries
          .map(function compareBranch(entry,): string | typeof NO_MISMATCH {
            return classifierBranchMismatch({ entry, page, },);
          },)
          .filter(function hasMismatch(mismatch,): boolean {
            return mismatch !== NO_MISMATCH;
          },);
        expect(mismatches,).toEqual([],);
      },
    },),
  ],
},);
