/**
 Coverage baseline gate and human summary for line-coverage gates (generation B).

 Reads a `NODE_V8_COVERAGE` directory produced by a sidecar driver, projects
 it to per-file covered-line counts through `line-coverage-aggregate.ts`, then
 either freezes a baseline (`write`) or fails on any per-file regression
 against the committed baseline (`check`). The gate compares covered-line
 counts, not percentages, so a target file whose reachable lines shrink fails
 even if another file grows.

 Run as a script by each sidecar's `fuzz:coverage` task:

 ```sh
 node coverage-report.ts <check|write> <coverageDir> <baselinePath>
 ```

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { dirname, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import { aggregateLineCoverage, } from './line-coverage-aggregate.ts';
import type { CoverageMap, } from './line-coverage.ts';

//region Baseline shapes

/**
 Committed baseline: covered code-line count per package-relative target path.
 */
export type Baseline = Readonly<Record<string, number>>;

/**
 One per-file regression: covered lines fell below the baseline.
 */
export type Regression = {
  readonly file: string;
  readonly baseline: number;
  readonly current: number;
  readonly uncovered: readonly number[];
};

/**
 Whole numbers used for the human percentage; `100` is the percentage scale.
 */
const PERCENT_SCALE = 100;

/**
 Right-aligned column width for the percentage in the summary table.
 */
const PERCENT_WIDTH = 3;

/**
 Column width for the covered and total line counts in the summary table.
 */
const COUNT_WIDTH = 4;

/**
 Whether parsed JSON has the baseline shape (an object), narrowing from
 `unknown` without an `as` assertion.

 @param value - Parsed JSON to test before reading as a baseline.

 @returns Whether `value` can be read as a baseline.
 */
function isBaseline(value: unknown,): value is Baseline {
  return ((typeof value) === 'object') && (value !== null);
}

//endregion Baseline shapes

//region Baseline derivation and IO

/**
 Reduce a coverage map to its committed baseline form (covered counts only),
 with keys sorted so the on-disk baseline diffs cleanly.

 @param map - Per-file coverage from the current run.

 @returns Baseline keyed by sorted package-relative path.
 */
function toBaseline({ map, }: { readonly map: Readonly<Record<string, CoverageMap[string]>>; },): Baseline {
  return Object.fromEntries(
    Object.keys(map,)
      .toSorted()
      .map(function entry(file,) {
        return [
          file,
          (map[file] ?? {
            covered: 0,
            total: 0,
            uncovered: [],
          }).covered,
        ] as const;
      },),
  );
}

/**
 Serialize a baseline to stable JSON text (sorted keys, two-space indent,
 trailing newline) so a refreeze produces a minimal diff.

 @param baseline - Baseline record to serialize.

 @returns JSON text for the baseline file.

 @mutates baseline - `JSON.stringify` can invoke getters, proxy traps, `toJSON`, replacer, and coercion hooks.
 */
function serializeBaseline({ baseline, }: { baseline: Record<string, number>; },): string {
  return `${JSON.stringify(
    baseline,
    undefined,
    2,
  )}\n`;
}

/**
 Load a committed baseline from disk; a missing file rejects with its `ENOENT`
 error instead of passing the gate as if the baseline were empty.

 @param baselinePath - Path to the committed baseline JSON.

 @returns Parsed baseline.

 @throws Error when the baseline is missing or is not a JSON object.
 */
async function loadBaseline({ baselinePath, }: { readonly baselinePath: string; },): Promise<Baseline> {
  /**
   Parsed baseline JSON, narrowed by assertion from `unknown`.
   */
  const parsed: unknown = JSON.parse(await readFile(
    baselinePath,
    'utf8',
  ),);
  if (!isBaseline(parsed,)) throw new Error('Malformed baseline JSON: expected an object',);
  return parsed;
}

//endregion Baseline derivation and IO

//region Comparison

/**
 Find every target file whose covered-line count regressed below the baseline,
 including a baseline file the current run no longer covers at all.

 @param map - Per-file coverage from the current run.

 @param baseline - Committed baseline counts.

 @returns Regressions in sorted path order; empty when nothing regressed.
 */
function findRegressions({
  map,
  baseline,
}: {
  readonly map: CoverageMap;
  baseline: Record<string, number>;
},): readonly Regression[] {
  return Object.keys(baseline,)
    .toSorted()
    .flatMap(function check(file,) {
      /**
       Baseline covered count for this file.
       */
      const baselineCovered = baseline[file] ?? 0;
      /**
       Current coverage of this file, or zero when the run no longer reaches it.
       */
      const coverage = map[file] ?? {
        covered: 0,
        total: 0,
        uncovered: [],
      };
      if (coverage.covered >= baselineCovered) return [];
      return [
        {
          file,
          baseline: baselineCovered,
          current: coverage.covered,
          uncovered: coverage.uncovered,
        },
      ];
    },);
}

//endregion Comparison

//region Summary

/**
 Format one target file's coverage line for the human summary.

 @param file - Package-relative target path.

 @param coverage - Coverage counts for the file.

 @param baseline - Committed baseline counts.

 @returns A single aligned summary line.
 */
function formatFileLine({
  file,
  coverage,
  baseline,
}: {
  readonly file: string;
  readonly coverage: CoverageMap[string];
  readonly baseline: Baseline;
},): string {
  /**
   Integer percentage; a file with no code lines reads as fully covered.
   */
  const percent = coverage.total === 0
    ? PERCENT_SCALE
    : Math.round((coverage.covered / coverage.total) * PERCENT_SCALE,);
  /**
   Baseline covered count for the delta annotation, if the file is tracked.
   */
  const baselineCovered = baseline[file];
  /**
   Signed delta against the baseline, or a new-file marker.
   */
  const delta = baselineCovered === undefined
    ? ' (new)'
    : ((coverage.covered === baselineCovered)
      ? ''
      : ` (${coverage.covered > baselineCovered ? '+' : ''}${String(coverage.covered - baselineCovered,)})`);
  return `  ${String(percent,)
    .padStart(PERCENT_WIDTH,)}%  ${String(coverage.covered,)
      .padStart(COUNT_WIDTH,)}/${String(coverage.total,)
        .padEnd(COUNT_WIDTH,)}  ${file}${delta}`;
}

/**
 Build the full human summary: a per-file table plus a totals line.

 @param map - Per-file coverage from the current run.

 @param baseline - Committed baseline counts.

 @param title - Heading naming the sidecar and its measured layer.

 @returns Multi-line summary text for CI logs and local runs.
 */
function formatSummary({
  map,
  baseline,
  title,
}: {
  map: Record<string, CoverageMap[string]>;
  readonly baseline: Baseline;
  readonly title: string;
},): string {
  /**
   Per-file lines in sorted path order.
   */
  const fileLines = Object.keys(map,)
    .toSorted()
    .map(function line(file,) {
      return formatFileLine({
        file,
        coverage: map[file] ?? {
          covered: 0,
          total: 0,
          uncovered: [],
        },
        baseline,
      },);
    },);
  /**
   Summed covered and total code lines across all target files.
   */
  const totals = Object.values(map,)
    .reduce(
    function sum(
      acc: {
        readonly covered: number;
        readonly total: number;
      },
      coverage,
    ) {
      return {
        covered: acc.covered + coverage.covered,
        total: acc.total + coverage.total,
      };
    },
    {
      covered: 0,
      total: 0,
    },
    );
  /**
   Overall integer percentage across target files.
   */
  const overall = totals.total === 0
    ? PERCENT_SCALE
    : Math.round((totals.covered / totals.total) * PERCENT_SCALE,);
  return [
    title,
    ...fileLines,
    `  ----`,
    `  ${String(overall,)
      .padStart(PERCENT_WIDTH,)}%  ${String(totals.covered,)
        .padStart(COUNT_WIDTH,)}/${String(totals.total,)
          .padEnd(COUNT_WIDTH,)}  ${String(Object.keys(map,)
            .length,)} files`,
  ].join('\n',);
}

//endregion Summary

//region CLI

/**
 Command line both guards quote, naming the two accepted modes.
 */
const USAGE = 'usage: coverage-report.ts <check|write> <coverageDir> <baselinePath>';

/**
 Configuration for one sidecar's line-count coverage gate.
 */
export type LineCoverageGateConfig = {
  /**
   `file://` URL of the subject package's `src/index.ts` entry,
   resolved from the sidecar so the package root is the subject's own.
   */
  readonly subjectEntryUrl: string;
  /**
   Heading naming the sidecar and its measured layer in the summary.
   */
  readonly summaryTitle: string;
  /**
   Path fragments excluded from the coverage targets.
   */
  readonly nonTargetFragments: readonly string[];
  /**
   Command-line words after the report script path.
   */
  readonly argv: readonly string[];
};

/**
 Run the line-count coverage gate as a command line.

 `write` freezes the baseline from the current coverage and prints the summary.
 `check` prints the summary and throws when any target file regressed
 or the baseline file is missing,
 so the sidecar task exits non-zero.

 @param subjectEntryUrl - `file://` URL of the subject package's `src/index.ts`.
 
 @param summaryTitle - Heading naming the sidecar and its measured layer.
 
 @param nonTargetFragments - Path fragments excluded from the coverage targets.
 
 @param argv - Command-line words after the report script path.
 
 @throws Error when `mode` is unknown, the coverage projection is empty,
   the baseline is missing or malformed, or `check` finds a regression.

 @example
 ```ts
 await runLineCoverageGate({
   subjectEntryUrl: import.meta.resolve('@monochromatic-dev/logger-core/ts'),
   summaryTitle: 'module-logger fuzz coverage (runtime src files, V8 line coverage):',
   nonTargetFragments: ['.test.'],
   argv: process.argv.slice(2),
 });
 ```
 */
export async function runLineCoverageGate({
  subjectEntryUrl,
  summaryTitle,
  nonTargetFragments,
  argv,
}: LineCoverageGateConfig,): Promise<void> {
  /**
   Positional arguments: mode, coverage directory, baseline path.
   */
  const [mode, coverageDir, baselinePath,] = argv;
  if ((mode === undefined) || (coverageDir === undefined)
    || (baselinePath === undefined)) {
    throw new Error(USAGE,);
  }
  /**
   Reject any other spelling before the coverage is read, so a mistyped `write`
   or `check` reports the usage error instead of running the check gate.
   */
  if ((mode !== 'check') && (mode !== 'write')) {
    throw new Error(`unknown mode ${mode}; ${USAGE}`,);
  }
  /**
   Runtime package root, resolved through the sidecar's `/ts` entry
   (its `src/index.ts`, two levels down) so the gate measures the runtime
   package's `src`, never this sidecar.
   */
  const packageRoot = dirname(
    dirname(
      fileURLToPath(subjectEntryUrl,),
    ),
  );
  /**
   Current per-file coverage from the driver run.
   */
  const map = await aggregateLineCoverage({
    coverageDir,
    packageRoot,
    nonTargetFragments,
  },);
  if (Object.keys(map,)
    .length
    === 0) {
    throw new Error(`No target coverage found under ${coverageDir}; did the driver run with NODE_V8_COVERAGE set?`,);
  }
  if (mode === 'write') {
    await writeFile(
      baselinePath,
      serializeBaseline({ baseline: toBaseline({ map, }), },),
    );
    console.log(formatSummary({
      map,
      baseline: {},
      title: summaryTitle,
    },),);
    console.log(`\nWrote coverage baseline to ${baselinePath}`,);
    return;
  }
  /**
   Committed baseline to gate against.
   */
  const baseline = await loadBaseline({ baselinePath, },);
  console.log(formatSummary({
    map,
    baseline,
    title: summaryTitle,
  },),);
  /**
   Per-file regressions against the baseline.
   */
  const regressions = findRegressions({
    map,
    baseline,
  },);
  if (regressions.length > 0) {
    throw new Error(
      `Coverage regressed in ${String(regressions.length,)} file(s):\n${
        regressions
          .map(function describe(regression,) {
            /**
             Uncovered lines of this regression; empty when absent from this run.
             */
            const { uncovered, } = regression;
            /**
             Uncovered line list appended only when the run measured some,
             so a file absent from this run reports no misleading numbers.
             */
            const uncoveredLines = (uncovered.length === 0)
              ? ''
              : `\n    uncovered lines now: ${uncovered.join(', ',)}`;
            return `  ${regression.file}: ${String(regression.baseline,)} -> ${String(regression.current,)} covered lines${uncoveredLines}`;
          },)
          .join('\n',)
      }\nReach the lost lines again, or, if the drop is intended (for example a node release shifted V8 coverage), refreeze the baseline with pants --no-pantsd run //package/<path>:fuzz.coverage -- --write.`,
    );
  }
}

//endregion CLI
