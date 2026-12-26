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
 The most guests one run may rent at once for the add suite.
 The owner's bound for a Google run is four guests of eight processors at once.
 */
export const MAX_ADD_SUITE_GUESTS = 2;

/**
 The guest count the suite step uses when the run names none.
 Two balanced guests put the measured 648 s suite near 324 s each; with the dedicated delegated account guest and the one archive machine that is four rents at once.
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
  const short = name.startsWith('zfs_add_guest::',) ? name.slice('zfs_add_guest::'.length,) : name;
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
  if (guestCount < 1 || guestCount > MAX_ADD_SUITE_GUESTS)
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
  const ordered = [...names,].sort(function longestFirst(left: string, right: string,): number {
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
    let lightest = 0;
    for (let guest = 1; guest < guestCount; guest += 1) {
      if ((loads[guest] ?? 0) < (loads[lightest] ?? 0))
        lightest = guest;
    }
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
   The guest's nextest log, or `null` when the guest never returned its share.
   */
  readonly text: string | null;
  /**
   What kept this guest from returning a log, when {@link text} is `null`.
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
 Read the test name out of one nextest PASS or FAIL row.

 @param line - one line of a nextest log

 @returns the full test name, or `null` when the line is not a result row
 */
function resultNameOf(line: string,): string | null {
  if (!(/^\s*(PASS|FAIL)\s+\[/u).test(line,))
    return null;
  /**
   The test name after the binary separator.
   */
  const match = /::native_binary\s+(\S+)/u.exec(line,);
  return match?.[1] ?? null;
}

/**
 Read the duration in seconds out of one nextest PASS row.

 @param line - one line of a nextest log

 @returns the duration, or `null` when the line holds none
 */
function resultSecondsOf(line: string,): number | null {
  /**
   The bracket that carries the duration.
   */
  const match = /^\s*PASS\s+\[\s*([0-9.]+)s\]/u.exec(line,);
  const seconds = match?.[1];
  return (seconds === undefined) ? null : Number.parseFloat(seconds);
}

/**
 Join every guest's log into one log and append one summary line in nextest's own words.

 Missing tests become `FAIL` rows in the combined log so a reader and a caller looking for `FAIL` see every failure.
 The reboot and power-cut arms are named as not run because this command runs on a cloud backend that cannot cycle
 its guest; their own steps on libvirt run them.

 @param parts - each guest's log and assigned tests
 @param expectedNames - every test the ordinary run of the suite contains
 @param splitArmNames - the reboot and power-cut tests named as not run
 @param elapsedSeconds - wall-clock seconds the sudo suite took from the first guest start to the last guest end
 @param accountFailure - why the separate delegated account arm failed, if it did
 @param accountName - the full nextest name of the delegated account test

 @returns the combined log text, failed names and passed names
 */
export function mergeAddSuiteLogs({
  parts,
  expectedNames,
  splitArmNames,
  elapsedSeconds,
  accountFailure,
  accountName,
}: {
  readonly parts: readonly AddSuitePartLog[];
  readonly expectedNames: readonly string[];
  readonly splitArmNames: readonly string[];
  readonly elapsedSeconds: number;
  readonly accountFailure?: string;
  readonly accountName?: string;
}): MergedAddSuiteLog {
  /**
   Every line of the combined log.
   */
  const lines: string[] = [];
  /**
   The highest measured duration seen for each passing test.
   */
  const passedSeconds = new Map<string, number>();
  /**
   Tests a guest or the account arm failed.
   */
  const failed = new Set<string>();
  const neverRan = new Set<string>();
  for (const part of parts) {
    lines.push(`==== guest ${part.label} ====`,);
    if (part.text === null) {
      const reason = part.failureReason ?? 'no log came back';
      for (const name of part.assignedNames) {
        lines.push(`        FAIL [   0.000s] (  1/1) monochromatic-git-policy-cli::native_binary ${name} (guest ${part.label} did not finish: ${reason})`,);
        failed.add(name,);
      }
      continue;
    }
    const seenInPart = new Set<string>();
    for (const line of part.text.split('\n',)) {
      if (/^─+$/u.test(line,) || /^\s*Summary \[/u.test(line,))
        continue;
      lines.push(line,);
      /**
       The test name of this result row, if this is one.
       */
      const name = resultNameOf(line,);
      if (name === null)
        continue;
      seenInPart.add(name,);
      if (line.startsWith('        FAIL',) || line.trimStart().startsWith('FAIL',))
        failed.add(name,);
      else {
        /**
         The longest duration reported for this test.
         */
        const seconds = resultSecondsOf(line,) ?? 0;
        const previous = passedSeconds.get(name,) ?? 0;
        if (seconds > previous)
          passedSeconds.set(name, seconds,);
      }
    }
    if (part.cutOff === true) {
      for (const name of part.assignedNames) {
        if (!seenInPart.has(name,))
          neverRan.add(name,);
      }
    }
  }
  for (const name of splitArmNames) {
    lines.push(`NOT RUN ${name}: the reboot and power-cut arms need libvirt; zfs-add-boot-* and zfs-add-power-* run them there`,);
  }
  if (accountFailure !== undefined && accountName !== undefined) {
    lines.push(`        FAIL [   0.000s] (  1/1) monochromatic-git-policy-cli::native_binary ${accountName} (the delegated account arm failed: ${accountFailure})`,);
    failed.add(accountName,);
  }
  /**
   Every expected test that neither failed nor missed a PASS row.
   */
  const neverRanNames = expectedNames.filter(function neverRanOne(name: string,): boolean {
    return neverRan.has(name,) && !failed.has(name,) && !passedSeconds.has(name,);
  },);
  const passedNames = expectedNames.filter(function passedOne(name: string,): boolean {
    return !failed.has(name,) && !neverRan.has(name,) && passedSeconds.has(name,);
  },);
  /**
   Every expected test that failed or never produced a PASS row, excluding tests a cut-off share never ran.
   */
  const failedNames = expectedNames.filter(function failedOne(name: string,): boolean {
    return !passedNames.includes(name,) && !neverRanNames.includes(name,);
  },);
  /**
   How many passing tests nextest would count as slow.
   */
  const slow = passedNames.filter(function isSlow(name: string,): boolean {
    return (passedSeconds.get(name,) ?? 0) >= SLOW_TEST_SECONDS;
  },).length;
  lines.push('────────────',);
  const runCount = expectedNames.length - neverRanNames.length;
  const cutOffWords = (neverRanNames.length > 0)
    ? `, cut off by the limit, ${neverRanNames.length} tests never ran`
    : '';
  lines.push(
    `     Summary [ ${elapsedSeconds.toFixed(3)}s] ${runCount} tests run: ${passedNames.length} passed (${slow} slow), ${failedNames.length} failed${cutOffWords}, 0 skipped`,
  );
  return {
    text: `${lines.join('\n',)}\n`,
    failedNames,
    passedNames,
    neverRanNames,
  };
}

/**
 Read the full nextest test names of `zfs_add_guest` from a `cargo nextest list --message-format json` answer.

 @param jsonText - the JSON the archive build step wrote

 @returns the full test names, sorted

 @throws Error when the JSON names no test of the add suite
 */
export function addSuiteTestNamesFromListJson(jsonText: string,): readonly string[] {
  /**
   The parsed list document.
   */
  const parsed = JSON.parse(jsonText,) as {
    readonly 'rust-suites'?: Readonly<Record<string, {
      readonly testcases?: Readonly<Record<string, unknown>>;
    }>>;
  };
  /**
   Every test name listed under a native_binary suite.
   */
  const names: string[] = [];
  for (const suite of Object.values(parsed['rust-suites'] ?? {},)) {
    for (const testName of Object.keys(suite.testcases ?? {},)) {
      if (testName.startsWith('zfs_add_guest::',))
        names.push(testName,);
    }
  }
  if (names.length === 0)
    throw new Error('the add tests archive listed no zfs_add_guest test',);
  return names.sort();
}

//endregion Gathering logs and summary
