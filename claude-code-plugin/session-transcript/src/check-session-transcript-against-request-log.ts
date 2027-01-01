/**
 Formatting and exit status of the session-transcript request-log check, kept
 separate from process argument parsing so the verdict is testable from the
 built library.
 
 @module
 */

import {
  REQUEST_SELECTORS,
  type RequestSelector,
} from './api-request-log-reading.ts';
import type { RequestLogComparisonReport, } from './request-log-comparison-types.ts';
import { UnknownRequestSelectorError, } from './unknown-request-selector-error.ts';

/**
 Process exit status when the layer agrees with the request log.
 */
const EXIT_AGREEMENT = 0;

/**
 Process exit status when the layer disagrees with the request log.
 */
const EXIT_DISAGREEMENT = 1;

/**
 Process exit status when no request can be compared or arguments are wrong.
 */
const EXIT_NOT_COMPARABLE = 2;

/**
 Reports whether a string names one accepted request selector.

 @param value - selector text to test

 @returns whether the text is one of the accepted selectors
 */
function isRequestSelector(value: string,): value is RequestSelector {
  /**
   The same list, typed so that any text can be looked up in it.
   */
  const known: readonly string[] = REQUEST_SELECTORS;
  return known.includes(value,);
}

/**
 Parses one request selector, accepting the documented names.

 @param value - selector text from the command line

 @returns canonical selector

 @throws UnknownRequestSelectorError when the text names no supported selector

 @example
 ```ts
 parseRequestSelector({ value: 'latest' }); // 'latest'
 ```
 */
function parseRequestSelector({ value, }: {
  readonly value: string;
},): RequestSelector {
  if (value === 'first-after-compaction') return 'first-after-latest-compaction';
  if (isRequestSelector(value,)) return value;
  throw new UnknownRequestSelectorError({ selector: value, },);
}

/**
 Converts one comparison report to its process exit status.

 @param report - report produced by the comparison

 @returns 0 for agreement, 1 for disagreement, 2 when nothing was compared

 @example
 ```ts
 exitStatusOfReport({ report }); // 0 for an agreeing report
 ```
 */
function exitStatusOfReport({ report, }: {
  readonly report: RequestLogComparisonReport;
},): number {
  if (report.status === 'agreement') return EXIT_AGREEMENT;
  if (report.status === 'disagreement') return EXIT_DISAGREEMENT;
  return EXIT_NOT_COMPARABLE;
}

/**
 Serializes one comparison report as the command's JSON output.

 The report holds counts, kinds, booleans and fixed messages only, never session text.
 
 @param report - report produced by the comparison

 @returns pretty-printed JSON with a trailing newline

 @example
 ```ts
 process.stdout.write(reportTextOf({ report }));
 ```
 */
function reportTextOf({ report, }: {
  readonly report: RequestLogComparisonReport;
},): string {
  return `${JSON.stringify(
    report,
    null,
    2,
  )}\n`;
}

export {
  EXIT_AGREEMENT,
  EXIT_DISAGREEMENT,
  EXIT_NOT_COMPARABLE,
  exitStatusOfReport,
  parseRequestSelector,
  reportTextOf,
};
