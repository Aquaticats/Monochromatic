/**
 Masking and judging one rented step's captured output: the placeholders a kept log carries, nextest's failed names and
 summary sentences, and the scratch script's own rule for a red step.

 Unapproved and non-final: the owner declares completion.

 @module
 */

/**
 The code point a terminal colour escape begins with.
 */
const ANSI_ESCAPE_CODE_POINT = 27;

/**
 The character a terminal colour escape starts with, which no log line keeps.
 */
const ANSI_ESCAPE_CHARACTER = String.fromCodePoint(ANSI_ESCAPE_CODE_POINT,);

/**
 The escape sequence a compiler or test runner's colour starts with.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- why: a terminal colour escape is an escape byte, one bracket and digits, which no string API spells; input: one command's captured output; backtracking: one digit class with no nested repetition
const ANSI_ESCAPE = new RegExp(
  `${ANSI_ESCAPE_CHARACTER}\\[[0-9;]*m`,
  'gu',
);

/* oxlint-disable no-restricted-syntax/no-regex -- why: nextest's failure line fixes its words, one bracketed duration, an optional progress parenthesis and one trailing test name; input: one step's captured output; backtracking: every class is bounded by a bracket or the line's end, so no repetition nests */
/**
 Nextest's failure line, with the test name its last word.
 */
const NEXTEST_FAILURE_LINE
  = /^\s+(?:FAIL|TIMEOUT|SIG\w+) \[[^\]]*\] (?:\([^)]*\) )?\S+ (?:\S+ )?(?<testName>\S+)$/gmu;
/* oxlint-enable no-restricted-syntax/no-regex */

/**
 Nextest's summary sentence on the line that carries it.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- why: nextest writes its summary from the word Summary to the line's end, which a string search followed by an index scan would restate; input: one step's captured output; backtracking: one line-bounded class, so no repetition nests
const SUMMARY_LINE = /Summary[^\r\n]*/gu;

/**
 Nextest's count of the tests a run started, which a test step needs before it counts as having run anything.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- why: nextest's run count is digits followed by the fixed words tests run, which a scan would restate as a loop over digits; input: one test step's captured output; backtracking: one digit run between fixed words, so no repetition nests
const TESTS_RUN_COUNT = /[1-9]\d* tests? run/u;

/**
 The captured output with machine names, addresses and provider identifiers replaced.

 @param text - what a command printed

 @param letters - the lint machine's two letters

 @param testLetters - the test machine's two letters

 @returns the text with terminal colours stripped and those values replaced

 @example
 ```ts
 maskMachineText({ text: 'qr-r1 active\n', letters: 'qr', testLetters: 'qs' }); // '<machine> active\n'
 ```
 */
export function maskMachineText({
  text,
  letters,
  testLetters,
}: {
  readonly text: string;
  readonly letters: string;
  readonly testLetters: string;
},): string {
  /**
   The text without terminal colour escapes.
   */
  const plain = text.replaceAll(
    ANSI_ESCAPE,
    '',
  );
  /**
   The text with machine names of either prefix replaced.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the two prefixes are read from the settings at run time, and a machine name is a word boundary followed by the prefix and name characters; input: one step's captured output; backtracking: the prefix is two letters and the name class one line's word characters, so no repetition nests
  const namePattern = new RegExp(
    `\\b(?:mvm-)?(?:${letters}|${testLetters})-[A-Za-z0-9-]+`,
    'gu',
  );
  /**
   The text with machine names of either prefix replaced.
   */
  const withoutMachines = plain.replaceAll(
    namePattern,
    '<machine>',
  );
  /**
   The text with IPv4 addresses replaced.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: an address is four dot-separated numbers, which only a pattern reads as one span; input: one step's captured output; backtracking: each number class is bounded to three digits and the four groups are fixed, so no repetition nests
  const addressPattern = /\b\d{1,3}(?:\.\d{1,3}){3}\b/gu;
  /**
   The text with addresses replaced.
   */
  const withoutAddresses = withoutMachines.replaceAll(
    addressPattern,
    '<address>',
  );
  /**
   The provider identifier pattern, a hyphenated UUID or a long run of hexadecimal digits.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: a provider identifier is a hyphenated UUID or a long run of hexadecimal digits, which only a pattern reads as one span; input: one step's captured output; backtracking: each class is fixed width or one greedy class with no nested repetition
  const identifierPattern = /\b(?:[0-9a-f]{8}-[0-9a-f-]{20,}|[0-9a-f]{32,})\b/gu;
  return withoutAddresses.replaceAll(
    identifierPattern,
    '<id>',
  );
}

/**
 The test names one step's output named as failed, timed out or ended by a signal, each once and sorted.

 @param text - the masked output of one step

 @returns the distinct test names, sorted as Python's `sorted(set(...))` sorted them

 @example
 ```ts
 const names = failedTestNamesOf({ text: '        FAIL [ 0.500s] (2/2) crate a_module::a_test\n' });
 ```
 */
export function failedTestNamesOf({ text, }: { readonly text: string; },): readonly string[] {
  /**
   Every name the failure lines carried, in the order they appeared.
   */
  const names = new Set<string>();
  for (const match of text.matchAll(NEXTEST_FAILURE_LINE,)) {
    /**
     The test name the line carried.
     */
    const testName = match.groups
      ?.testName;
    if (testName !== undefined)
      names.add(testName,);
  }
  return [...names,].toSorted();
}

/**
 The failed test names no known-failure pattern matches.

 @param failed - every failed test name

 @param known - the patterns of tests known to fail there

 @returns the failed names that are no known failure, in their given order

 @example
 ```ts
 newFailedTestNamesOf({ failed: ['a::b', 'c::d'], known: [/^a::/,] }); // ['c::d']
 ```
 */
export function newFailedTestNamesOf({
  failed,
  known,
}: {
  readonly failed: readonly string[];
  readonly known: readonly RegExp[];
},): readonly string[] {
  return failed.filter(function isNew(name: string,): boolean {
    return !known.some(function matches(pattern: RegExp,): boolean {
      return pattern.test(name,);
    },);
  },);
}

/**
 Every summary sentence one step's output carries, in the order the output wrote them.

 @param text - the masked output of one step

 @returns nextest's summary sentences, each from `Summary` to the end of its line

 @example
 ```ts
 const lines = summaryLinesOf({ text: '   Summary [ 24.037s] 298 tests run: 298 passed\n' });
 ```
 */
export function summaryLinesOf({ text, }: { readonly text: string; },): readonly string[] {
  return [...text.matchAll(SUMMARY_LINE,),]
    .map(function matched(entry: RegExpMatchArray,): string {
      return entry[0];
    },);
}

/**
 Whether one step is red by the scratch script's rule.

 A non-test step is red when it exited nonzero and has a new failure or named no failure; a test step is red when it ran
 no test.

 @param what - the action word

 @param status - the action's exit status

 @param failed - every failure name its output named

 @param newFailed - the failure names no known pattern excused

 @param text - the masked output of the step

 @returns whether this step makes the run red

 @example
 ```ts
 stepIsBad({ what: 'test', status: 0, failed: [], newFailed: [], text: 'Summary [ 1s] 2 tests run' }); // false
 ```
 */
export function stepIsBad({
  what,
  status,
  failed,
  newFailed,
  text,
}: {
  readonly what: string;
  readonly status: number;
  readonly failed: readonly string[];
  readonly newFailed: readonly string[];
  readonly text: string;
},): boolean {
  /**
   Whether a failed exit leaves a new failure or names none at all.
   */
  const failedBadly = (status !== 0) && ((newFailed.length > 0) || (failed.length === 0));
  /**
   Whether a test action reported that it ran no test at all.
   */
  const ranNoTest = what.startsWith('test',) && (!TESTS_RUN_COUNT.test(text,));
  return failedBadly || ranNoTest;
}
