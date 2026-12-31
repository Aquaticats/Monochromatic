/**
 Printing the quick-checks report: one line per check with its result and seconds, and the lines that say why under each
 red one.

 @module
 */

import type { QuickCheckResult, } from './quick-checks-types.ts';

//region Line layout

/**
 The width the result word is padded to, so the names line up.
 */
const LABEL_WIDTH = 12;

/**
 The width the seconds column is padded to, so the names line up.
 */
const SECONDS_WIDTH = 6;

/**
 How many decimals a check's seconds are printed with.
 */
const SECONDS_DECIMALS = 1;

//endregion Line layout

//region Printing one result

/**
 The words a result line starts with.

 @param result - one check's result

 @returns the result word

 @example
 ```ts
 resultWordOf(result);
 ```
 */
function resultWordOf(result: QuickCheckResult,): string {
  if (result.status === 'passed') return 'passed';
  if (result.status === 'failed') return 'FAILED';
  if (result.status === 'cannot-start') return 'cannot start';
  return 'not needed';
}

/**
 Print one line per check with its result and seconds, and the lines that say why under each red one.

 @param results - one result per check in table order

 @example
 ```ts
 printResults(results);
 ```
 */
export function printResults(results: readonly QuickCheckResult[],): void {
  for (const result of results) {
    /**
     The result word, padded so the names line up.
     */
    const statusWord = resultWordOf(result,);
    /**
     The result word at the layout width.
     */
    const label = statusWord.padEnd(
      LABEL_WIDTH,
    );
    /**
     The check's seconds.
     */
    const { seconds, } = result;
    /**
     The seconds column's text, or a dash when the check did not run.
     */
    const secondsText = result.status === 'not-needed'
      ? '-'
      : `${seconds.toFixed(
        SECONDS_DECIMALS,
      )}s`;
    /**
     The seconds column at the layout width.
     */
    const paddedSeconds = secondsText.padStart(
      SECONDS_WIDTH,
    );
    console.log(`${label} ${paddedSeconds}  ${result.name}`,);
    for (const reason of result.reasons) {
      console.log(`  ${reason}`,);
    }
  }
}

//endregion Printing one result
