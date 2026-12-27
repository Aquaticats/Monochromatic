// Reads a cargo test run's summary as the guard case loop needs it.
import {
  countBeforeWord,
  NO_CATEGORY_COUNT,
  withoutTerminalColors
} from './run-guard-cases.summary.ts';
import type {
  GuardTestMatch,
  GuardTestObservation
} from './run-guard-cases.types.ts';

/**
 The sentinel for a cargo test result line that its output does not carry.
 */
const NO_RESULT_LINE: unique symbol = Symbol('cargo output states no test result line');

/**
 The sentinel for a cargo test run count its output does not carry.
 */
const NO_RUNNING_COUNT: unique symbol = Symbol('cargo output states no running test count');

/**
 Finds the last cargo test result line.
 
 @returns the line, or its absence sentinel
 
 @param lines - captured output lines
 
 @internal
 */
function findCargoResultLine(lines: readonly string[]): string | typeof NO_RESULT_LINE {
  for (let index = lines.length - 1; index >= 0; index--) {
    /**
     The line read at this index.
     */
    const line = lines[index] ?? '';
    if (line.includes('test result:')) return line;
  }
  return NO_RESULT_LINE;
}

/**
 Counts the tests a cargo test run reported.
 
 @returns the total run count, or its absence sentinel
 
 @param lines - captured output lines
 
 @internal
 */
function cargoRunningCount(lines: readonly string[]): number | typeof NO_RUNNING_COUNT {
  /**
   The counts each `running N tests` line reported.
   */
  const counts: number[] = [];
  for (const line of lines) {
    /**
     The line without its indentation.
     */
    const trimmed = line.trim();
    if (!trimmed.startsWith('running ')) continue;
    /**
     The words after `running`.
     */
    const parts = trimmed.slice('running '.length)
      .split(' ');
    if ((parts[1] !== 'test') && (parts[1] !== 'tests')) continue;
    /**
     The count this line reported.
     */
    const count = Number(parts[0] ?? '');
    if (!Number.isNaN(count)) counts.push(count);
  }
  if (counts.length === 0) return NO_RUNNING_COUNT;
  return counts.reduce(
    function sum(
      total,
      value
    ) {
      return total + value;
    },
    0
  );
}

/**
 Reads a cargo test run's summary and matched-test state.
 
 @returns the status, output, matched-test count, and pass flag
 
 @param input - run status, captured output, test name, and optional shorter name as printed
 
 @internal
 */
export function cargoTestObservation(input: {
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process spawnSync returns, where status/code and signal are number | null and error is Error | undefined.
  readonly status: number | null;
  readonly output: string;
  readonly test: string;
  readonly nameInOutput?: string;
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
   How many tests the run reported.
   */
  const runningCount = cargoRunningCount(lines);
  if (runningCount === NO_RUNNING_COUNT) return {
    status: input.status,
    output: input.output,
    match: 'unread',
    passed: false
  };
  /**
   The name expected in the test output.
   */
  const nameInOutput = input.nameInOutput ?? input.test;
  /**
   How many tests matched the filter.
   */
  const match: GuardTestMatch = runningCount === 0
    ? 'none'
    : runningCount > 1
      ? 'several'
      : plain.includes(nameInOutput)
        ? 'one'
        : 'none';
  if (match !== 'one') return {
    status: input.status,
    output: input.output,
    match,
    passed: false
  };
  /**
   The cargo test result summary line.
   */
  const resultLine = findCargoResultLine(lines);
  if (resultLine === NO_RESULT_LINE) return {
    status: input.status,
    output: input.output,
    match,
    passed: false
  };
  /**
   The reported passing count, or its absence sentinel.
   */
  const passedCount = countBeforeWord({
    line: resultLine,
    word: 'passed'
  });
  /**
   The reported failing count, or its absence sentinel.
   */
  const failedCount = countBeforeWord({
    line: resultLine,
    word: 'failed'
  });
  /**
   Whether the matched test passed.
   */
  const passed = (input.status === 0)
    && resultLine.includes('test result: ok.')
    && (passedCount === 1)
    && ((failedCount === NO_CATEGORY_COUNT) || (failedCount === 0));
  return {
    status: input.status,
    output: input.output,
    match,
    passed
  };
}
