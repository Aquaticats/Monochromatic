/* oxlint-disable no-restricted-syntax/no-regex -- why-regex: fixed literal format or wording checked against known strings; input-bound: one line or a short completed output; backtracking-safety: linear patterns with no nested quantifiers. */

/**
 The VALUE_3 value used by this script.
 */
const VALUE_3 = 3;
// The tally of a stress run of the IDE's native tests (bin/stress-native.ts), as pure functions of nextest's output.
// What: reads the status lines of `cargo nextest run --status-level pass --failure-output immediate` logs and counts,
// per test, the passes, the passes after a retry (FLAKY), and the failures, keeping the first failure's output.
// Why: a flake rate is a count of runs, so the report must say how many runs stand behind each number and show the
// first panic message, which is the evidence of the cause. The functions are linear passes over the log lines.

/**
 What a caller reads: the per-test counts and the text to print.
 */
export type Tally = {
  readonly failures: number;
  readonly report: string
};

/**
 Counts of one test over all copies and iterations.
 */
type Counts = {
  pass: number;
  flaky: number;
  fail: number;
  failedAttempts: number;
  first?: string
};
/**
 Counts of one test over all copies and iterations, as a read-only record.
 */
type ReadonlyCounts = {
  readonly pass: number;
  readonly flaky: number;
  readonly fail: number;
  readonly failedAttempts: number;
  readonly first?: string
};

/**
 A nextest status line: the status word, the time, an optional iteration counter, the test counter and the name.
 Retry attempts (`TRY 1 FAIL`) match too, so they are counted apart from final results.
 */
const statusLine = /^\s*(?<status>PASS|FAIL|FLAKY \d+\/\d+|TRY \d+ (?:PASS|FAIL)|TIMEOUT|ABORT|SIG[A-Z]+|LEAK|LEAK-FAIL|SLOW|EXECFAIL)\s+\[[^\]]*\]\s+(?:\[[^\]]*\]\s+)?\((?<counter>[^)]*)\)\s+\S+\s+(?<name>\S+)\s*$/u;

/**
 A run of more tests than this lists only the tests that failed an attempt; fewer list every test.
 */
const listedCleanTests = 12;

/**
 Lines of the first failure's output that the report keeps.
 */
const keptLines = 30;

/**
 Final status words that are a failure of the test.
 */
const failureWords = new Set([
  'FAIL',
  'TIMEOUT',
  'ABORT',
  'LEAK-FAIL',
  'EXECFAIL'
]);

/**
 Count the final results of every test in some nextest logs.
 
 
 @returns The number of failing final results and the report text, one block per test, ordered by name.
 
 @param logs - the text of each copy's nextest output.
 
 @internal
 */
export function summarize(logs: readonly string[]): Tally {
  /**
   The counts value.
   */
  const counts = new Map<string, Counts>();
  /**
   The entry function.
  
   @param test - The test argument.
  
   @returns The entry result.
   */
  function entry(test: string): Counts {
    /**
     The found value.
     */
    let found = counts.get(test);
    if (found === undefined) {
      found = {
        pass: 0,
        flaky: 0,
        fail: 0,
        failedAttempts: 0
      };
      counts.set(
        test,
        found
      );
    }
    return found;
  }
  for (const log of logs) {
    /**
     The lines value.
     */
    const lines = log.split('\n');
    for (let index = 0; index < lines.length; index += 1) {
      /**
       The match value.
       */
      const match = statusLine.exec(lines[index] ?? '');
      if (match === null) {
        continue;
      }
      /**
       The words value.
       */
      const words = (match.groups
        ?.status
        ?? '').split(' ');
      /**
       The word value.
       */
      const word = words[0] === 'TRY' ? (words[2] ?? '') : (words[0] ?? '');
      /**
       The attempt value.
       */
      const attempt = words[0] === 'TRY' ? Number(words[1]) : 1;
/**
       An attempt that a retry follows carries no test counter (`───`); the last attempt of a run does.
       */
      const final = /^\d+\/\d+$/u.test((match.groups
        ?.counter
        ?? '').trim());
      /**
       The counted value.
       */
      const counted = entry(match.groups
        ?.name
        ?? '');
      /**
       The failed value.
       */
      const failed = failureWords.has(word) || word.startsWith('SIG');
      if (failed) {
        counted.failedAttempts += 1;
        if (counted.first === undefined) {
/**
           The failure output follows the status line, up to the next status line or the stress marker.
           The first failing attempt is kept even when a retry then passes: it is the evidence of the flake.
           */
          const block: string[] = [lines[index] ?? ''];
          for (let next = index + 1; (next < lines.length) && (block.length < keptLines); next += 1) {
            /**
             The line value.
             */
            const line = lines[next] ?? '';
            if (statusLine.test(line) || line.startsWith(' Stress test')
              || line.startsWith('────')) {
              break;
            }
            block.push(line);
          }
          counted.first = block.join('\n');
        }
      }
      if (!final) {
        continue;
      }
      if (failed) {
        counted.fail += 1;
      } else if ((word === 'FLAKY') || ((word === 'PASS') && (attempt > 1))) {
        counted.flaky += 1;
      } else if (word === 'PASS') {
        counted.pass += 1;
      }
    }
  }
  /**
   The blocks value.
   */
  const blocks: string[] = [];
  /**
   The clean value.
   */
  const clean: string[] = [];
  /**
   The tests value.
   */
  const tests = [...counts.keys()].toSorted();
  for (const test of tests) {
    /**
     The counted value.
     */
    const counted = counts.get(test);
    if (counted === undefined) throw new Error(`No counts were recorded for ${  test}`);
    /**
     The runs value.
     */
    const runs = counted.pass + counted.flaky
      + counted.fail;
    /**
     The head value.
     */
    const head = `${test}: ${counted.fail} failed, ${counted.flaky} passed after a retry (FLAKY), ${counted.pass} passed, of ${runs} runs (${counted.failedAttempts} failed attempts including retries)`;
    if ((counted.failedAttempts === 0) && (tests.length > listedCleanTests)) {
      clean.push(test);
    } else {
      blocks.push(counted.first === undefined ? head : `${head}\nfirst failure:\n${counted.first}`);
    }
  }
  if (clean.length > 0) {
    blocks.push(`${clean.length} other tests had no failed attempt in any run.`);
  }
  /**
   The no results value.
   */
  const noResults = blocks.length === 0;
  if (noResults) {
    blocks.push('No test result was found in the logs: the filter selected no test, or nextest did not run.');
  }
  /**
   The failures value.
   */
  const failures = [...counts.values()].reduce(
    function addFailures(
      total: number,
      counted: ReadonlyCounts
    ): number {
      return total + counted.fail;
    },
    0
  ) + (noResults ? 1 : 0);
  return {
    failures,
    report: blocks.join('\n\n')
  };
}
/* oxlint-enable no-restricted-syntax/no-regex */
