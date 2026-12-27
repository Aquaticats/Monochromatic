// Reads a cargo nextest run's summary as the guard case loop needs it.
import {
  countInCommaTokens,
  NO_CATEGORY_COUNT,
  NO_INTEGER,
  trailingInteger,
  withoutTerminalColors
} from './run-guard-cases.summary.ts';
import type {
  GuardTestMatch,
  GuardTestObservation
} from './run-guard-cases.types.ts';

/**
 The sentinel for a nextest summary line that its output does not carry.
 */
const NO_SUMMARY_LINE: unique symbol = Symbol('nextest output states no summary line');

/**
 Finds the last nextest summary line.
 
 @returns the line, or its absence sentinel
 
 @param lines - captured output lines
 
 @internal
 */
function findNextestSummaryLine(lines: readonly string[]): string | typeof NO_SUMMARY_LINE {
  for (let index = lines.length - 1; index >= 0; index--) {
    /**
     The line read at this index.
     */
    const line = lines[index] ?? '';
    if (line.includes('Summary [') && (line.includes(' test run:') || line.includes(' tests run:'))) {
      return line;
    }
  }
  return NO_SUMMARY_LINE;
}

/**
 Reads a nextest run's summary and matched-test state.
 
 @returns the status, output, matched-test count, and pass flag
 
 @param input - run status, captured output, and test name
 
 @internal
 */
export function nextestObservation(input: {
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process spawnSync returns, where status/code and signal are number | null and error is Error | undefined.
  readonly status: number | null;
  readonly output: string;
  readonly test: string;
}): GuardTestObservation {
  /**
   The output without terminal colour escapes.
   */
  const plain = withoutTerminalColors(input.output);
  /**
   The output split into lines.
   */
  const lines = plain.split('\n');
  /**
   The nextest summary line.
   */
  const summaryLine = findNextestSummaryLine(lines);
  if (summaryLine === NO_SUMMARY_LINE) return {
    status: input.status,
    output: input.output,
    match: 'unread',
    passed: false
  };
  /**
   Where the singular run marker starts.
   */
  const singular = summaryLine.indexOf(' test run:');
  /**
   Where the plural run marker starts.
   */
  const plural = summaryLine.indexOf(' tests run:');
  /**
   The run marker this line carries.
   */
  const marker = singular !== (-1) ? ' test run:' : ' tests run:';
  /**
   Where that marker starts.
   */
  const markerAt = singular !== (-1) ? singular : plural;
  /**
   How many tests the run reported.
   */
  const runCount = trailingInteger(summaryLine.slice(
    0,
    markerAt
  ));
  if (runCount === NO_INTEGER) return {
    status: input.status,
    output: input.output,
    match: 'unread',
    passed: false
  };
  /**
   The summary after the run count.
   */
  const afterRun = summaryLine.slice(markerAt + marker.length);
  /**
   The comma-separated categories after the run count.
   */
  const tokens = afterRun.split(',');
  /**
   The reported passing count, or its absence sentinel.
   */
  const passedCount = countInCommaTokens({
    tokens,
    word: 'passed'
  });
  /**
   The reported failing count, or its absence sentinel.
   */
  const failedCount = countInCommaTokens({
    tokens,
    word: 'failed'
  });
  /**
   How many tests matched the filter.
   */
  const match: GuardTestMatch = runCount === 0
    ? 'none'
    : runCount > 1
      ? 'several'
      : plain.includes(input.test)
        ? 'one'
        : 'none';
  if (match !== 'one') return {
    status: input.status,
    output: input.output,
    match,
    passed: false
  };
  /**
   Whether the matched test passed.
   */
  const passed = (input.status === 0)
    && (passedCount === 1)
    && ((failedCount === NO_CATEGORY_COUNT) || (failedCount === 0));
  return {
    status: input.status,
    output: input.output,
    match,
    passed
  };
}
