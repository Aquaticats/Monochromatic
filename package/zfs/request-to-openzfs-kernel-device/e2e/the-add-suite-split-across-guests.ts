// Splitting the add suite across guests by measured time and writing one combined log and summary.
//
// What:  assigns every test of the add suite to one of a few guests, builds the exact nextest filterset each guest
//        runs, and joins their logs into one log with one nextest-shaped `Summary [` line and any `FAIL` lines.
// Why measured times: one test of the suite takes about 95 s and two more over 50 s on a rented guest, so a hash
//        partition can put two of them in one guest while another finishes early. Longest-first filling onto the
//        lightest guest uses the measured `step10-suite.log` times.

import {
  MEASURED_ADD_SUITE_SECONDS,
} from './measured-add-suite-times.ts';

//region Constants

/**
 The most guest shares one run may make beside the archive machine and the account guest.
 The measured add suite takes 648 s over two shares, about 324 s each, so a third share would save about 108 s;
 guest preparation measured 349 to 512 s per guest in proof-run-6, so a further guest costs more preparation than
 it saves in tests.
 */
export const MAX_ADD_SUITE_GUESTS = 2;

/**
 The guest share count the suite step uses when the run names none.
 Two balanced shares put the measured 648 s suite near 324 s each; with the dedicated account guest and the one
 archive machine that is four rents at once.
 */
export const DEFAULT_ADD_SUITE_GUESTS = 2;

/**
 Measured seconds an unknown test is given when balancing.
 A test absent from the measured ordinary run costs a few seconds; the value is near the ordinary run's mean.
 */
const UNKNOWN_TEST_SECONDS = 5;

/**
 The threshold nextest used for the `(N slow)` count in the measured logs.
 */
const SLOW_TEST_SECONDS = 60;

/**
 Seconds without a change in a guest's nextest log before its share is cut off.
 Three times the slowest measured add test, 94.4 s in the alpha.147 log and 95.7 s in the closed-hole log, so a test
 that is still finishing is never cut off and a stalled run ends in about five minutes.
 */
export const ADD_SUITE_NO_PROGRESS_SECONDS = 300;

/**
 Milliseconds a guest share's transport may take before mvm exec is stopped.
 Eleven times the measured largest share, 162.2 s from 648.351 s over four guests, so the in-guest no-progress bound acts
 first on a stalled share and a share still finishing tests has room to finish.
 */
export const ADD_SUITE_TRANSPORT_LIMIT_MS = 1_800_000;

/**
 The extra words a nextest summary adds when a share was cut off by its limit.
 */
const CUT_OFF_SUMMARY_WORDS = 'cut off by the limit';

/**
 How many decimal places the reported elapsed seconds keep.
 */
const ELAPSED_DECIMAL_PLACES = 3;

/**
 The separator nextest prints before its summary line.
 */
const SUMMARY_SEPARATOR = '────────────';

/**
 The marker after which a nextest result row names its test.
 */
const NATIVE_BINARY_MARKER = '::native_binary ';

/**
 The prefix of a test module name in the add suite.
 */
const ADD_TEST_PREFIX = 'zfs_add_guest::';

/**
 The index `indexOf` answers when it finds nothing.
 */
const NOT_FOUND_INDEX = -1;

//endregion Constants

//region Assigning tests to guests

/**
 Weight of one test for balancing.

 @param name - full nextest test name, as the list archive names it

 @returns measured seconds when the test ran in the measured ordinary run, otherwise the unknown-test weight

 @example
 ```ts
 weightOfTest('zfs_add_guest::a_dirty_checkout_add_counts_the_git_listings_it_starts');
 ```
 */
export function weightOfTest(name: string,): number {
  /**
   The name below the module prefix the measured map keys use.
   */
  const short = name.startsWith(ADD_TEST_PREFIX,) ? name.slice(ADD_TEST_PREFIX.length,) : name;
  return MEASURED_ADD_SUITE_SECONDS[short] ?? UNKNOWN_TEST_SECONDS;
}

/**
 Assign every test to one guest, filling the lightest guest first after sorting longest first.

 @param names - every test name the archive lists in the add suite

 @param guestCount - how many guests the tests are shared over

 @returns one list of test names per guest, in the order the guests are named

 @throws Error when no guest was asked for or a guest count above the bound is named

 @example
 ```ts
 partitionAddSuiteTests({ names, guestCount: 2 });
 ```
 */
export function partitionAddSuiteTests({
  names,
  guestCount,
}: {
  readonly names: readonly string[];
  readonly guestCount: number;
},): readonly (readonly string[])[] {
  if ((guestCount < 1) || (guestCount > MAX_ADD_SUITE_GUESTS))
    throw new Error(`the add suite runs over 1 to ${MAX_ADD_SUITE_GUESTS} guests, and ${guestCount} was named`,);
  /**
   The load each guest has so far, in measured seconds.
   */
  const loads = Array.from(
    { length: guestCount, },
    function emptyLoad(): number {
      return 0;
    },
  );
  /**
   The tests assigned to each guest.
   */
  const parts: string[][] = Array.from(
    { length: guestCount, },
    function emptyPart(): string[] {
      return [];
    },
  );
  /**
   Every test, longest first, with name as the tie-breaker so the split is deterministic.
   */
  const ordered = names.toSorted(function longestFirst(
    left: string,
    right: string,
  ): number {
    /**
     The difference of the measured loads, largest first.
     */
    const byWeight = weightOfTest(right,) - weightOfTest(left,);
    return (byWeight !== 0) ? byWeight : left.localeCompare(right,);
  },);
  for (const name of ordered) {
    /**
     The guest with the least load so far, the first one on a tie.
     */
    const lightest = loads.reduce(
      function lightestIndex(
        best: number,
        load: number,
        index: number,
      ): number {
        /**
         The load the best guest holds so far.
         */
        const bestLoad = loads[best] ?? 0;
        return (load < bestLoad) ? index : best;
      },
      0,
    );
    /**
     This guest's test list.
     */
    const part = parts[lightest];
    if (part === undefined)
      throw new Error('the add suite partition lost its guest list',);
    part.push(name,);
    loads[lightest] = (loads[lightest] ?? 0) + weightOfTest(name,);
  }
  return parts;
}

/**
 Build one exact nextest filterset union for the tests assigned to one guest.

 @param names - full nextest names assigned to this guest

 @returns a filterset expression selecting exactly those tests

 @example
 ```ts
 addSuiteFiltersetOf(['zfs_add_guest::a_test']);
 ```
 */
export function addSuiteFiltersetOf(names: readonly string[],): string {
  return names.map(function exactTest(name: string,): string {
    return `test(=${name})`;
  },)
    .join(' | ',);
}

//endregion Assigning tests to guests

//region Gathering logs and summary

/**
 One guest's log and the tests that guest was given.
 */
export type AddSuitePartLog = {
  /**
   The guest name or part label a reader sees in the combined log.
   */
  readonly label: string;
  /**
   Every test assigned to this guest, as full nextest names.
   */
  readonly assignedNames: readonly string[];
  /**
   The guest's nextest log, or absent when the guest never returned its share.
   */
  readonly text?: string;
  /**
   What kept this guest from returning a log, when {@link text} is absent.
   */
  readonly failureReason?: string;
  /**
   Whether this guest's share was ended by its no-progress bound.
   */
  readonly cutOff?: boolean;
};

/**
 The combined log, its summary, and the test names that did not pass.
 */
export type MergedAddSuiteLog = {
  readonly text: string;
  readonly failedNames: readonly string[];
  readonly passedNames: readonly string[];
  readonly neverRanNames: readonly string[];
};

/**
 Whether one line is nextest's separator before the summary.

 @param line - one line of a nextest log

 @returns whether the line holds only the separator character
 */
function isSummarySeparator(line: string,): boolean {
  if (line.length === 0)
    return false;
  for (const character of line) {
    if (character !== SUMMARY_SEPARATOR.charAt(0,))
      return false;
  }
  return true;
}

/**
 Whether one line is nextest's summary line.

 @param line - one line of a nextest log

 @returns whether the line starts with nextest's summary marker
 */
function isSummaryLine(line: string,): boolean {
  return line.trimStart()
    .startsWith('Summary [',);
}

/**
 Read the test name out of one nextest PASS or FAIL row.

 @param line - one line of a nextest log

 @returns the full test name, or empty text when the line is not a result row

 @example
 ```ts
 resultNameOf('        PASS [   1.000s] (  1/1) monochromatic-git-policy-cli::native_binary zfs_add_guest::a_test');
 ```
 */
export function resultNameOf(line: string,): string {
  /**
   The line without its leading spaces.
   */
  const trimmed = line.trimStart();
  if ((!trimmed.startsWith('PASS [',)) && (!trimmed.startsWith('FAIL [',)))
    return '';
  /**
   Where the binary marker starts in the line.
   */
  const markerAt = line.indexOf(NATIVE_BINARY_MARKER,);
  if (markerAt === NOT_FOUND_INDEX)
    return '';
  /**
   The text after the binary marker.
   */
  const after = line.slice(markerAt + NATIVE_BINARY_MARKER.length,)
    .trim();
  /**
   Where the test name ends.
   */
  const nameEnd = after.indexOf(' ',);
  if (nameEnd === NOT_FOUND_INDEX)
    return after;
  return after.slice(
    0,
    nameEnd,
  );
}

/**
 Read the duration in seconds out of one nextest PASS row.

 @param line - one line of a nextest log

 @returns the duration, or a negative number when the line holds none

 @example
 ```ts
 resultSecondsOf('        PASS [   1.234s] (  1/1) monochromatic-git-policy-cli::native_binary zfs_add_guest::a_test');
 ```
 */
export function resultSecondsOf(line: string,): number {
  /**
   Where the result line's bracket opens.
   */
  const openAt = line.indexOf('[',);
  if (openAt === NOT_FOUND_INDEX)
    return NOT_FOUND_INDEX;
  /**
   Where the duration bracket closes.
   */
  const closeAt = line.indexOf(
    ']',
    openAt,
  );
  if (closeAt === NOT_FOUND_INDEX)
    return NOT_FOUND_INDEX;
  /**
   The text inside the bracket, trimmed.
   */
  const inside = line.slice(
    openAt + 1,
    closeAt,
  )
    .trim();
  if (!inside.endsWith('s',))
    return NOT_FOUND_INDEX;
  /**
   The seconds text without its `s` suffix.
   */
  const secondsText = inside.slice(
    0,
    -1,
  );
  /**
   The seconds value as a number.
   */
  const seconds = Number(secondsText,);
  return Number.isFinite(seconds,) ? seconds : NOT_FOUND_INDEX;
}

/**
 Whether a log text prints SKIP or UNRUN at the start of a line.

 @param text - a guest nextest log

 @returns whether any line starts with those words

 @example
 ```ts
 logHasSkipOrUnrun('SKIP zfs_add_guest::a_test');
 ```
 */
export function logHasSkipOrUnrun(text: string,): boolean {
  for (const line of text.split('\n',)) {
    if (line.startsWith('SKIP ',) || line.startsWith('UNRUN ',))
      return true;
  }
  return false;
}

/**
 Whether a log text has a PASS row for exactly one test name.

 @param text - a guest nextest log

 @param name - the exact full nextest test name

 @returns whether the log has that PASS row

 @example
 ```ts
 logHasPass({ text: log, name: 'zfs_add_guest::a_test' });
 ```
 */
export function logHasPass({
  text,
  name,
}: {
  readonly text: string;
  readonly name: string;
}): boolean {
  for (const line of text.split('\n',)) {
    /**
     The test name this result row names.
     */
    const rowName = resultNameOf(line,);
    /**
     Whether this result row starts with PASS.
     */
    const trimmed = line.trimStart();
    if ((rowName === name) && trimmed.startsWith('PASS [',))
      return true;
  }
  return false;
}

/**
 Narrow the add-suite test names to those whose full name holds `only`, refusing a word that matches no test.

 @param allNames - every test name the archive listed

 @param only - the word `--suite-only` named, or `undefined` for every test

 @returns the selected names

 @throws Error when the word is empty or matches no test
 */
export function narrowAddSuiteTests(
  allNames: readonly string[],
  only: string | undefined,
): readonly string[] {
  if (only === undefined)
    return [...allNames];
  if (only === '')
    throw new Error('--suite-only must name a word of a test, and it was empty',);
  const selected = allNames.filter(function named(name: string,): boolean {
    return name.includes(only,);
  },);
  if (selected.length === 0)
    throw new Error(`--suite-only '${only}' matches no zfs_add_guest test`,);
  return selected;
}

/**
 Join every guest's log into one log and append one summary line in nextest's own words.

 Missing tests of a lost guest become `FAIL` rows; tests a cut-off share never ran are named as never ran and are not
 counted as failed. The reboot and power-cut arms are named as not run because this command runs on a cloud backend
 that cannot cycle its guest.

 @param parts - each guest's log and assigned tests

 @param expectedNames - every test the ordinary run of the suite contains

 @param splitArmNames - the reboot and power-cut tests named as not run

 @param elapsedSeconds - wall-clock seconds the suite took from the first guest start to the last guest end

 @param accountFailure - why the separate delegated account arm failed, when it did

 @param accountName - the full nextest name of the delegated account test

 @returns the combined log text, failed names, passed names and never-ran names

 @example
 ```ts
 mergeAddSuiteLogs({ parts, expectedNames, splitArmNames, elapsedSeconds: 300 });
 ```
 */
export function mergeAddSuiteLogs({
  parts,
  expectedNames,
  splitArmNames,
  elapsedSeconds,
  accountFailure,
  accountName,
  wholeTestCount,
}: {
  readonly parts: readonly AddSuitePartLog[];
  readonly expectedNames: readonly string[];
  readonly splitArmNames: readonly string[];
  readonly elapsedSeconds: number;
  readonly accountFailure?: string;
  readonly accountName?: string;
  readonly wholeTestCount?: number;
}): MergedAddSuiteLog {
  /**
   Every line of the combined log.
   */
  const lines: string[] = [];
  /**
   The highest measured duration seen for each passing test.
   */
  const elapsedByName = new Map<string, number>();
  /**
   Tests a guest or the account arm failed.
   */
  const failed = new Set<string>();
  /**
   Tests whose cut-off share never ran them.
   */
  const neverRan = new Set<string>();
  for (const part of parts) {
    lines.push(`==== guest ${part.label} ====`,);
    if (part.text === undefined) {
      /**
       Why no log came back.
       */
      const reason = part.failureReason ?? 'no log came back';
      for (const name of part.assignedNames) {
        lines.push(`        FAIL [   0.000s] (  1/1) monochromatic-git-policy-cli::native_binary ${name} (guest ${part.label} did not finish: ${reason})`,);
        failed.add(name,);
      }
      continue;
    }
    /**
     The test names that produced a result row in this guest's log.
     */
    const seenInPart = new Set<string>();
    /**
     This guest's log text, split into lines for the loop.
     */
    const { text: partText } = part;
    if (partText === undefined)
      continue;
    /**
     Every line of this guest's log.
     */
    const partLines = partText.split('\n',);
    for (const line of partLines) {
      if (isSummarySeparator(line,) || isSummaryLine(line,))
        continue;
      lines.push(line,);
      /**
       The test name this row names, if it is a result row.
       */
      const name = resultNameOf(line,);
      if (name === '')
        continue;
      seenInPart.add(name,);
      if (line.trimStart()
        .startsWith('FAIL [',)) {
        failed.add(name,);
        continue;
      }
      /**
       The duration nextest printed for this passing test.
       */
      const seconds = resultSecondsOf(line,);
      /**
       The longest duration seen so far for this test.
       */
      const previous = elapsedByName.get(name,) ?? 0;
      if (seconds > previous)
        elapsedByName.set(
          name,
          seconds,
        );
    }
    if (part.cutOff === true) {
      for (const name of part.assignedNames) {
        if (!seenInPart.has(name,))
          neverRan.add(name,);
      }
    }
    for (const name of part.assignedNames) {
      if ((!seenInPart.has(name,)) && (part.cutOff !== true)) {
        lines.push(`        FAIL [   0.000s] (  1/1) monochromatic-git-policy-cli::native_binary ${name} (guest ${part.label} returned no row for it)`,);
        failed.add(name,);
      }
    }
  }
  for (const name of splitArmNames)
    lines.push(`NOT RUN ${name}: the reboot and power-cut arms need libvirt; zfs-add-boot-* and zfs-add-power-* run them there`,);
  if ((accountFailure !== undefined) && (accountName !== undefined)) {
    lines.push(`        FAIL [   0.000s] (  1/1) monochromatic-git-policy-cli::native_binary ${accountName} (the delegated account arm failed: ${accountFailure})`,);
    failed.add(accountName,);
  }
  /**
   Every expected test whose cut-off share never ran it.
   */
  const neverRanNames = expectedNames.filter(function neverRanOne(name: string,): boolean {
    /**
     Whether this test failed in a guest or the account arm.
     */
    const didFail = failed.has(name,);
    /**
     Whether some sharing guest passed this test.
     */
    const didPass = elapsedByName.has(name,);
    return (neverRan.has(name,))
      && (!didFail)
      && (!didPass);
  },);
  /**
   Every expected test that neither failed nor missed a PASS row.
   */
  const passedNames = expectedNames.filter(function passedOne(name: string,): boolean {
    /**
     Whether this test failed in a guest or the account arm.
     */
    const didFail = failed.has(name,);
    /**
     Whether a cut-off share never ran this test.
     */
    const neverRanIt = neverRan.has(name,);
    return (!didFail)
      && (!neverRanIt)
      && elapsedByName.has(name,);
  },);
  /**
   Every expected test that failed or never produced a PASS row, excluding tests a cut-off share never ran.
   */
  const failedNames = expectedNames.filter(function failedOne(name: string,): boolean {
    return (!passedNames.includes(name,)) && (!neverRanNames.includes(name,));
  },);
  /**
   How many passing tests nextest would count as slow.
   */
  const slowNames = passedNames.filter(function isSlow(name: string,): boolean {
    return (elapsedByName.get(name,) ?? 0) >= SLOW_TEST_SECONDS;
  },);
  /**
   How many passing tests nextest counted as slow.
   */
  const slow = slowNames.length;
  /**
   How many expected tests produced a PASS or FAIL row.
   */
  const runCount = expectedNames.length - neverRanNames.length;
  /**
   The extra summary words when a share was cut off.
   */
  const cutOffWords = (neverRanNames.length > 0)
    ? `, ${CUT_OFF_SUMMARY_WORDS}, ${neverRanNames.length} tests never ran`
    : '';
  /**
   The elapsed seconds formatted for nextest's summary.
   */
  const elapsedText = elapsedSeconds.toFixed(ELAPSED_DECIMAL_PLACES,);
  const narrowedWords = ((wholeTestCount !== undefined) && (wholeTestCount > expectedNames.length))
    ? `, only ${expectedNames.length} of ${wholeTestCount} tests ran`
    : '';
  lines.push(
    SUMMARY_SEPARATOR,
    `     Summary [ ${elapsedText}s] ${runCount} tests run: ${passedNames.length} passed (${slow} slow), ${failedNames.length} failed${cutOffWords}, 0 skipped${narrowedWords}`,
  );
  return {
    text: `${lines.join('\n',)}\n`,
    failedNames,
    passedNames,
    neverRanNames,
  };
}

/**
 Whether a parsed JSON value is a plain record.

 @param value - value from JSON.parse

 @returns whether it is a non-null object
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 Read the full nextest test names of `zfs_add_guest` from a `cargo nextest list --message-format json` answer.

 @param jsonText - the JSON the archive build step wrote

 @returns the full test names, sorted

 @throws Error when the JSON names no test of the add suite

 @example
 ```ts
 addSuiteTestNamesFromListJson('{"rust-suites":{}}');
 ```
 */
export function addSuiteTestNamesFromListJson(jsonText: string,): readonly string[] {
  /**
   The parsed list document, checked before any field is read.
   */
  const parsed: unknown = JSON.parse(jsonText,);
  if (!isRecord(parsed,))
    throw new Error('the add tests list is not a JSON object',);
  /**
   The suites object the list document holds.
   */
  const suites = parsed['rust-suites'];
  if (!isRecord(suites,))
    throw new Error('the add tests list holds no rust-suites object',);
  /**
   Every test name listed under a suite.
   */
  const names: string[] = [];
  for (const suite of Object.values(suites,)) {
    if (!isRecord(suite,))
      continue;
    /**
     The test cases object one suite holds.
     */
    const { testcases } = suite;
    if (!isRecord(testcases,))
      continue;
    for (const testName of Object.keys(testcases,)) {
      if (testName.startsWith(ADD_TEST_PREFIX,))
        names.push(testName,);
    }
  }
  if (names.length === 0)
    throw new Error('the add tests archive listed no zfs_add_guest test',);
  return names.toSorted();
}

//endregion Gathering logs and summary
