/**
 The container tests check's judge of one red run and the job's closing summary.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import {
  failingLinesOf,
} from './ci-push-checks-package-tests-judge.ts';
import { crateFailingLinesOf, } from './ci-push-checks-rust-tests-task.ts';

//region What became of one task

/**
 What became of one task.
 */
export type ContainerTaskOutcome = {
  /**
   The task's Pants address.
   */
  readonly address: string;
  /**
   Whether it passed, failed or was not started.
   */
  readonly verdict: 'passed' | 'failed' | 'not-looked-at';
  /**
   Why it is red, or an empty string.
   */
  readonly reason: string;
  /**
   The lines of its output that say what failed.
   */
  readonly failingLines: readonly string[];
  /**
   How long it and what it alone needed took.
   */
  readonly milliseconds: number;
};

//endregion What became of one task

//region Judging a red run

/**
 Reads the lines of one red run that say what failed.
 */
export type FailingLinesReader = (request: { readonly output: string; },) => readonly string[];

/**
 The lines of one red run that say what failed: what Cargo and nextest say first, and what any test says when they are
 silent.

 @param output - everything the run printed

 @param tiers - the words that mark such a line, the surest first

 @returns the lines

 @example
 ```ts
 containerFailingLinesOf({ output: 'Error: no such image' }); // ['Error: no such image']
 ```
 */
export function containerFailingLinesOf({
  output,
  tiers,
}: {
  readonly output: string;
  readonly tiers?: readonly (readonly string[])[];
},): readonly string[] {
  /**
   What Cargo and nextest say.
   */
  const rust = crateFailingLinesOf({ output, },);
  return rust.length > 0 ? rust : failingLinesOf({
    output,
    ...(tiers === undefined ? {} : { tiers, }),
  },);
}

/**
 The job's last lines: how many tasks passed, and each red one with why and the lines that say what failed.

 @param outcomes - what became of each task

 @param subject - what the summary calls one task, as `container task`

 @returns the lines

 @example
 ```ts
 containerSummaryLinesOf({ outcomes: [] }); // ['0 container task(s) passed, 0 red']
 ```
 */
export function containerSummaryLinesOf({
  outcomes,
  subject = 'container task',
}: {
  readonly outcomes: readonly ContainerTaskOutcome[];
  readonly subject?: string;
},): readonly string[] {
  /**
   The tasks that are red.
   */
  const red = outcomes.filter(function isRed(outcome: ContainerTaskOutcome,): boolean {
    return outcome.verdict !== 'passed';
  },);
  return [
    `${String(outcomes.length - red.length,)} ${subject}(s) passed, ${String(red.length,)} red`,
    ...red.flatMap(function linesOf(outcome: ContainerTaskOutcome,): readonly string[] {
      return [
        `red ${outcome.address}: ${outcome.reason}`,
        ...outcome.failingLines
          .map(function indented(line: string,): string {
            return `    ${line}`;
          },),
      ];
    },),
  ];
}

//endregion Judging a red run
