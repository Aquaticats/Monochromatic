/**
 The run's last lines of the package tests check: how many packages passed, and each red package or part with why and the
 lines that say what failed.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import type { PackageTestOutcome, } from './ci-push-checks-package-tests-one-package.ts';

//region The run's last lines

/**
 The run's last lines: how many packages passed, and each red one with why and the lines that say what failed.

 @param outcomes - what became of each package

 @returns the lines

 @example
 ```ts
 summaryLinesOf({ outcomes: [] }); // ['0 package(s) passed, 0 red']
 ```
 */
export function summaryLinesOf({ outcomes, }: { readonly outcomes: readonly PackageTestOutcome[]; },): readonly string[] {
  /**
   Each package with what became of it: a package passes only when none of its parts is red.
   */
  const packages = new Map<string, { red: PackageTestOutcome[]; }>();
  for (const outcome of outcomes) {
    /**
     What this folder holds so far.
     */
    const held = packages.get(outcome.folder,)
      ?? { red: [] as PackageTestOutcome[], };
    if (outcome.verdict !== 'passed') held.red.push(outcome,);
    packages.set(
      outcome.folder,
      held,
    );
  }
  /**
   The packages with a red part.
   */
  const red = [...packages,].filter(function hasRed([, held,]: readonly [string, { readonly red: readonly PackageTestOutcome[]; }],): boolean {
    return held.red.length > 0;
  },);
  return [
    `${String(packages.size - red.length,)} package(s) passed, ${String(red.length,)} red`,
    ...red.flatMap(function linesOf([, held,]: readonly [string, { readonly red: readonly PackageTestOutcome[]; }],): readonly string[] {
      return held.red.flatMap(function linesOfPart(outcome: PackageTestOutcome,): readonly string[] {
        /**
         The part's label in lines, empty for a whole package.
         */
        const partLabel = (outcome.partCount ?? 1) > 1
          ? ` part ${String(outcome.partIndex ?? 1,)}/${String(outcome.partCount ?? 1,)}`
          : '';
        return [
          `red ${outcome.folder}${partLabel}: ${outcome.reason}`,
          ...((outcome.files?.length ?? 0) > 0 && partLabel !== ''
            ? [`    files: ${outcome.files?.join(' ',) ?? ''}`,]
            : []),
          ...outcome.failingLines
            .map(function indented(line: string,): string {
              return `    ${line}`;
            },),
        ];
      },);
    },),
  ];
}

//endregion The run's last lines
