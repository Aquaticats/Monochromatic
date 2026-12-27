/**
 The last lines of the desktop end-to-end release step: the red checks with their reasons, or a setup that did not
 come up, or the suite summary, read from the suite command's own output.

 @module
 */

/**
 One line of the suite output per red check, as its command prints them.

 @param output - The suite's combined output

 @returns The `FAILED` lines, in the order printed

 @example
 ```ts
 const lines = failedCheckLines('FAILED seek/x: no\n',); // ['FAILED seek/x: no']
 ```
 */
export function failedCheckLines(output: string,): readonly string[] {
  return output.split('\n',)
    .filter(function isFailure(line: string,): boolean {
      return line.startsWith('FAILED ',);
    },)
    .map(function trimmed(line: string,): string {
      return line.trimEnd();
    },);
}

/**
 The suite's closing summary line, when it printed one.

 @param output - The suite's combined output

 @returns The summary line such as `152 passed, 0 failed, 1 not injectable; 298.0 s`, or the empty string

 @example
 ```ts
 const line = summaryLineOf('152 passed, 0 failed, 1 not injectable; 298.0 s\n',);
 ```
 */
/**
 Whether a line opens with one run of ASCII digits and the passed marker.

 @param line - One line of the suite's output

 @returns True when the line starts with a count and the passed marker

 @example
 ```ts
 opensWithPassedCount('152 passed, 0 failed, 1 not injectable; 298.0 s',); // true
 ```
 */
function opensWithPassedCount(line: string,): boolean {
  /**
   Where the first space sits, separating the count from the words.
   */
  const space = line.indexOf(' ',);
  if (space <= 0)
    return false;
  /**
   The count before the first space.
   */
  const digits = line.slice(
    0,
    space,
  );
  for (const character of digits) {
    if ((character < '0') || (character > '9'))
      return false;
  }
  return line.slice(space,)
    .startsWith(' passed, ',);
}

/**
 The suite's closing summary line, when it printed one.

 @param output - The suite's combined output

 @returns The summary line such as `152 passed, 0 failed, 1 not injectable; 298.0 s`, or the empty string

 @example
 ```ts
 const line = summaryLineOf('152 passed, 0 failed, 1 not injectable; 298.0 s\n',);
 ```
 */
export function summaryLineOf(output: string,): string {
  /**
   The summary line the suite's report prints.
   */
  const line = output.split('\n',)
    .find(function isSummary(candidate: string,): boolean {
      return opensWithPassedCount(candidate,)
        && candidate.includes(' failed, ',)
        && candidate.includes(' not injectable; ',);
    },);
  return line?.trim() ?? '';
}

/**
 What the last lines of a suite run say: whether it passed, which checks are red, or that it never came up.
 */
export type RunVerdict = {
  /**
   Whether the run came up and every check passed.
   */
  readonly ok: boolean;
  /**
   Whether the run never recorded a summary, so what failed is the setup and not a named check.
   */
  readonly setupFailed: boolean;
  /**
   The lines this step prints last: the red checks, or the setup failure, or the summary.
   */
  readonly lines: readonly string[];
};

/**
 How many last non-empty lines a setup failure quotes.
 */
const TAIL_LINE_COUNT = 3;

/**
 Most characters of the setup failure's tail that are shown.
 */
const TAIL_PREVIEW_CHARACTERS = 500;

/**
 The tail of a suite output that never recorded a summary, cut to what one line holds.

 @param output - The suite's combined output

 @param status - Exit status the suite ended with

 @returns One line naming the tail

 @example
 ```ts
 const line = setupTailOf({ output: 'boom\n', status: 1, },);
 ```
 */
function setupTailOf(
  {
    output,
    status,
  }: {
    readonly output: string;
    readonly status: number;
  },
): string {
  /**
   The last non-empty lines, in order.
   */
  const tail = output.split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .filter(function notEmpty(line: string,): boolean {
      return line !== '';
    },)
    .slice(-TAIL_LINE_COUNT,)
    .join(' | ');
  /**
   The tail, cut so one line stays readable.
   */
  const shown = tail.length > TAIL_PREVIEW_CHARACTERS ? `${tail.slice(
    0,
    TAIL_PREVIEW_CHARACTERS,
  )}...` : tail;
  return `SETUP FAILED: the desktop-e2e run did not come up (exit ${String(status,)}): ${shown === '' ? 'it printed nothing' : shown}`;
}

/**
 Reads one suite run into its verdict.

 A run with red checks is told by their own `FAILED` lines. A run with no summary never recorded a check, so it is
 told as a setup that did not come up, never as a pass or as a skipped suite.

 @param status - Exit status the suite ended with

 @param output - The suite's combined output

 @returns Whether it passed, whether its setup failed, and the lines to print last

 @example
 ```ts
 const verdict = verdictOf({ status: 1, output: 'FAILED a/b: no\n', },);
 ```
 */
export function verdictOf(
  {
    status,
    output,
  }: {
    readonly output: string;
    readonly status: number;
  },
): RunVerdict {
  /**
   The red checks the run named.
   */
  const failed = failedCheckLines(output,);
  /**
   The summary the run recorded, empty when it never came up.
   */
  const summary = summaryLineOf(output,);
  if ((status === 0) && (failed.length === 0)
    && (summary !== ''))
    return {
      ok: true,
      setupFailed: false,
      lines: [summary,],
    };
  if (failed.length > 0)
    return {
      ok: false,
      setupFailed: false,
      lines: failed,
    };
  return {
    ok: false,
    setupFailed: true,
    lines: [setupTailOf({
      output,
      status,
    },),],
  };
}
