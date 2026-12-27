/**
 The guard inspection exit lines: what a red script said, what became of its cases and the leg's closing summary.

 Imports only sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { guardResultOf, } from './ci-push-checks-guard-inspections-load.ts';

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
 How many of a script invocation's selected cases completed, read from the JSON result lines it printed.

 A case is complete after its restored run passed, which every script prints as one JSON line with `accepted: true`
 and either phase `restored` or a name ending `-restored`.

 @param output - everything the script printed

 @returns how many cases completed before the script stopped

 @example
 ```ts
 completedGuardCasesIn('{"name":"a","phase":"restored","accepted":true}'); // 1
 ```
 */
export function completedGuardCasesIn(output: string,): number {
  /**
   The completed cases counted.
   */
  let completed = 0;
  for (const line of output.split('\n',)) {
    /**
     The line without its indentation.
     */
    const trimmed = line.trim();
    if (!trimmed.startsWith('{',)) continue;
    /**
     The line parsed as the script's JSON result, or nothing when it is no such line.
     */
    const parsed = guardResultOf(trimmed,);
    if (!parsed.present) continue;
    /**
     The result's accepted field.
     */
    const {accepted} = parsed.value;
    if (accepted !== true) continue;
    /**
     The result's phase field.
     */
    const {phase} = parsed.value;
    /**
     The result's name field.
     */
    const {name} = parsed.value;
    if ((phase === 'restored') || (((typeof name) === 'string') && name.endsWith('-restored',))) completed += 1;
  }
  return completed;
}

/**
 Whether a red script invocation's message names a case failure rather than a build or setup failure.

 @param output - everything the script printed

 @returns whether it reached a case and rejected its result

 @example
 ```ts
 isCaseFailure('Error: Unexpected removed result for a; inspect /tmp/x'); // true
 ```
 */
export function isCaseFailure(output: string,): boolean {
  return output.includes('Unexpected',)
    || output.includes('Mutation',)
    || output.includes('names no native, library, or integration test',);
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
