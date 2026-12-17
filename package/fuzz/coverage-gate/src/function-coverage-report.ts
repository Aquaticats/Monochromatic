/**
 Function-count coverage baseline gate and report command line (generation A).

 Reads a `NODE_V8_COVERAGE` directory produced by a sidecar driver,
 projects it to covered-function counts per package source file,
 then either freezes the baseline (`write`)
 or fails on any per-file regression (`check`).

 ```sh
 node coverage-report.ts <check|write> <coverageDir> <baselinePath>
 ```

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';

import {
  type CoverageCounts,
  type CountEntry,
  type FunctionTargetRules,
  aggregateFunctionCoverage,
  sourceMarkerFor,
} from './function-coverage.ts';

//region Baseline gate

/**
 Command line both guards quote,
 naming the two accepted modes.
 */
const USAGE = 'usage: node coverage-report.ts <check|write> <coverageDir> <baselinePath>';

/**
 Throws when any baseline file's covered-function count regressed.

 @param baseline - Committed baseline counts.

 @param current - Counts from this run.

 @throws Error listing every regressed file.

 @example
 ```ts
 checkBaseline({ baseline: new Map([['a.ts', 1]]), current: new Map([['a.ts', 1]]) });
 ```
 */
function checkBaseline({
  baseline,
  current,
}: {
  readonly baseline: ReadonlyMap<string, number>;
  readonly current: ReadonlyMap<string, number>;
},): void {
  /**
   Human-readable regression lines.
   */
  const regressions = [...baseline.entries(),]
    .flatMap(function compare([file, expected,]: CountEntry,): readonly string[] {
    /**
     Covered functions for this file in the current run.
     */
      const got = current.get(file,) ?? 0;
      return (got < expected)
        ? [`${file}: ${String(got,)} < baseline ${String(expected,)}`,]
        : [];
    },);
  if (regressions.length > 0)
    throw new Error(`coverage regressed:\n  ${regressions.join('\n  ',)}`,);
  console.log(`coverage gate passed: ${String(baseline.size,)} files at or above baseline`,);
}

//endregion Baseline gate

//region Entry

/**
 Configuration for one sidecar's function-count coverage gate.
 */
export type FunctionCoverageGateConfig = {
  /**
   Repository-relative subject package path, such as `package/css/core-edit`.
   */
  readonly subjectPackagePath: string;
  /**
   Package-relative source paths this sidecar excludes from the gate.
   */
  readonly excludedSourcePaths: readonly string[];
  /**
   Command-line words after the report script path.
   */
  readonly argv: readonly string[];
};

/**
 Run the function-count coverage gate as a command line.

 `write` freezes the baseline from the current coverage.
 `check` compares against the committed baseline,
 throwing when any baseline file regressed
 or the baseline file is missing.

 @param subjectPackagePath - Repository-relative subject package path.
 
 @param excludedSourcePaths - Package-relative source paths this sidecar excludes.
 
 @param argv - Command-line words after the report script path.
 
 @throws Error when arguments are missing or unknown, the projection matches no
   package source file, or a gate check finds a regression or missing baseline.

 @example
 ```ts
 await runFunctionCoverageGate({
   subjectPackagePath: 'package/css/core-edit',
   excludedSourcePaths: [],
   argv: process.argv.slice(2),
 });
 ```
 */
export async function runFunctionCoverageGate({
  subjectPackagePath,
  excludedSourcePaths,
  argv,
}: FunctionCoverageGateConfig,): Promise<void> {
  /**
   Run mode, coverage directory, and baseline path from the command line.
   */
  const [mode, coverageDir, baselinePath,] = argv;
  if ((mode === undefined) || (coverageDir === undefined)
    || (baselinePath === undefined))
    throw new Error(USAGE,);
  /**
   Reject any other spelling before the coverage is read,
   so a mistyped `write` or `check` reports the usage error instead of running the check gate.
   */
  if ((mode !== 'check') && (mode !== 'write'))
    throw new Error(`unknown mode ${mode}; ${USAGE}`,);

  /**
   Target rules for the subject package.
   */
  const rules: FunctionTargetRules = {
    sourceMarker: sourceMarkerFor(subjectPackagePath,),
    excludedSourcePaths,
  };
  /**
   Covered-function counts from this run.
   */
  const current = await aggregateFunctionCoverage({
    coverageDir,
    rules,
  },);
  /**
   Number of package source files the projection matched. A stale marker makes every
   projection miss; catching it here keeps write mode from freezing an empty baseline
   (the repo-wide packages/ to package/ rename broke the jsonc-edit gate exactly this way).
   */
  const matchedFiles = Object.keys(current,)
    .length;
  if (matchedFiles === 0)
    throw new Error('coverage projection matched no package source files; SOURCE_MARKER is likely stale',);

  if (mode === 'write') {
    await writeFile(
      baselinePath,
      `${JSON.stringify(
        current,
        null,
        2,
      )}\n`,
    );
    console.log(`coverage baseline written: ${String(Object.keys(current,)
      .length,)} files`,);
    return;
  }
  /**
   Raw committed baseline contents.
   */
  const baselineText = await readFile(
    baselinePath,
    'utf8',
  );
  /* oxlint-disable typescript/no-unsafe-type-assertion -- the committed baseline is a path-to-count record */
  /**
   Committed baseline counts.
   */
  const baseline = JSON.parse(baselineText,) as CoverageCounts;
  /* oxlint-enable typescript/no-unsafe-type-assertion */
  checkBaseline({
    baseline: new Map(Object.entries(baseline,),),
    current: new Map(Object.entries(current,),),
  },);
}

//endregion Entry
