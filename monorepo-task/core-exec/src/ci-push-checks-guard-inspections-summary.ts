/**
 The guard inspection exit lines: what a red script said, what became of its cases and the leg's closing summary.

 Imports only sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { guardResultOf, } from './ci-push-checks-guard-inspections-load.ts';
import type { PackageTestRun, } from './ci-push-checks-package-tests-task.ts';

/**
 How many lines of one red script's output the leg's summary repeats.
 */
const FAILING_LINE_LIMIT = 8;

/**
 What became of one guard case in a leg.
 */
export type GuardCaseOutcome = {
  /**
   The case's token, as `task#name`.
   */
  readonly token: string;
  /**
   Whether the case held.
   */
  readonly verdict: 'passed' | 'failed';
  /**
   Why a red case did not hold.
   */
  readonly reason: string;
  /**
   What the script said about it.
   */
  readonly failingLines: readonly string[];
  /**
   How long its script invocation took.
   */
  readonly milliseconds: number;
};

/**
 The lines of one red script's output that say what went wrong.

 @param output - everything the script printed

 @returns the saying lines, up to eight, or the last nonempty lines when none carries a mark

 @example
 ```ts
 guardFailingLinesOf({ output: 'Error: Unexpected removed result for a; inspect /tmp/x' });
 ```
 */
export function guardFailingLinesOf({ output, }: { readonly output: string; },): readonly string[] {
  /**
   The lines that carry a mark of the script's own error.
   */
  const marked = output.split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .filter(function saysFailure(line: string,): boolean {
      return line.includes('Unexpected',)
        || line.includes('Mutation',)
        || line.includes('Error:',)
        || line.includes('Cannot build',)
        || line.includes('::error::',);
    },);
  /**
   The output's nonempty lines as fallback.
   */
  const lines = marked.length > 0
    ? marked
    : output.split('\n',)
      .map(function trimmed(line: string,): string {
        return line.trim();
      },)
      .filter(function hasText(line: string,): boolean {
        return line !== '';
      },);
  return lines.slice(-FAILING_LINE_LIMIT,);
}

/**
 What a guard script said about one of its cases.
 */
type GuardVerdict = {
  /**
   Whether the case held.
   */
  readonly passed: boolean;
  /**
   Why it did not, in the script's words.
   */
  readonly reason: string;
};

/**
 What a guard script said about each case it judged, read from the verdict lines it prints after its last run.

 @param output - everything the script printed

 @returns each verdict, by case name

 @example
 ```ts
 guardVerdictsIn('{"guardCase":"theme-repaint","verdict":"passed","reason":""}'); // holds 'theme-repaint'
 ```
 */
export function guardVerdictsIn(output: string,): ReadonlyMap<string, GuardVerdict> {
  /**
   The verdicts found.
   */
  const verdicts = new Map<string, GuardVerdict>();
  for (const line of output.split('\n',)) {
    /**
     The line without its indentation.
     */
    const trimmed = line.trim();
    if (!trimmed.startsWith('{',)) continue;
    /**
     The line parsed as one of the script's records, or nothing when it is none.
     */
    const parsed = guardResultOf(trimmed,);
    if (!parsed.present) continue;
    /**
     The record's fields that make it a verdict.
     */
    const {
      guardCase,
      verdict,
      reason,
    } = parsed.value;
    if (((typeof guardCase) !== 'string') || ((typeof verdict) !== 'string')) continue;
    verdicts.set(
      guardCase,
      {
        passed: verdict === 'passed',
        reason: (typeof reason) === 'string' ? reason : '',
      },
    );
  }
  return verdicts;
}

/**
 What became of the cases one guard script was started for.

 A case the script gave no verdict is red, so a script that judged nothing is never green. When the script ended red
 without a red verdict, something outside its cases failed, and none of its verdicts counts.

 @param task - the script's Pants task

 @param names - the cases it was started for

 @param run - its exit status and everything it printed

 @param milliseconds - how long it took

 @returns what became of each case, in the given order

 @example
 ```ts
 guardCaseOutcomesOf({ task, names: ['theme-repaint'], run: { status: 0, output }, milliseconds: 1 });
 ```
 */
export function guardCaseOutcomesOf({
  task,
  names,
  run,
  milliseconds,
}: {
  readonly task: string;
  readonly names: readonly string[];
  readonly run: PackageTestRun;
  readonly milliseconds: number;
},): readonly GuardCaseOutcome[] {
  /**
   What the script said about each case.
   */
  const verdicts = guardVerdictsIn(run.output,);
  /**
   Whether the script's exit status is explained by its verdicts.
   */
  const explained = (run.status === 0) || [...verdicts.values(),].some(function isRed(verdict: GuardVerdict,): boolean {
    return !verdict.passed;
  },);
  /**
   What the script said when it ended without judging a case.
   */
  const failingLines = guardFailingLinesOf({ output: run.output, },);
  return names.map(function outcomeOf(name: string,): GuardCaseOutcome {
    /**
     The case's token.
     */
    const token = `${task}#${name}`;
    /**
     What the script said about this case, or nothing when it did not judge it.
     */
    const verdict = verdicts.get(name,);
    if ((verdict === undefined) || (!explained)) {
      return {
        token,
        verdict: 'failed',
        reason: `its script ended with exit status ${String(run.status,)} and ${
          verdict === undefined ? 'no verdict on this case' : 'no red verdict that explains it'
        }`,
        failingLines,
        milliseconds,
      };
    }
    return {
      token,
      verdict: verdict.passed ? 'passed' : 'failed',
      reason: verdict.reason,
      failingLines: [],
      milliseconds,
    };
  },);
}

/**
 The leg's last lines: how many cases passed, and each red one with why and what the script said.

 @param outcomes - what became of each case

 @returns the lines

 @example
 ```ts
 guardInspectionsSummaryLinesOf({ outcomes: [] }); // ['0 guard case(s) passed, 0 red']
 ```
 */
export function guardInspectionsSummaryLinesOf({
  outcomes,
}: {
  readonly outcomes: readonly GuardCaseOutcome[];
},): readonly string[] {
  /**
   The red cases.
   */
  const red = outcomes.filter(function isRed(outcome: GuardCaseOutcome,): boolean {
    return outcome.verdict !== 'passed';
  },);
  return [
    `${String(outcomes.length - red.length,)} guard case(s) passed, ${String(red.length,)} red`,
    ...red.flatMap(function linesOf(outcome: GuardCaseOutcome,): readonly string[] {
      return [
        `red ${outcome.token}: ${outcome.reason}`,
        ...outcome.failingLines
          .map(function indented(line: string,): string {
            return `    ${line}`;
          },),
      ];
    },),
  ];
}
