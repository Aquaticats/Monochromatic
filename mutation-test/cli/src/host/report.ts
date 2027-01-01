/**
 Final run report: native JSON schema plus terminal findings.
 
 No mutation score anywhere by design; the report carries raw totals,
 per-mutant records with provenance, and infra errors.
 
 @example
 ```ts
 const report = buildRunReport({ outcome, packagePath: 'package/fs-path/core' });
 ```
 */

import type {
  IgnoredMutant,
} from '../engine/enumerate.ts';
import type { RunOutcome, } from './orchestrate.ts';
import type { FinalMutantStatus, } from './orchestrate-types.ts';

//region Report shape

/**
 Current run-report schema version.
 */
export const RUN_REPORT_SCHEMA_VERSION = 2;

/**
 Raw totals per final status plus suppressions.
 */
export type RunTotals = {
  readonly killed: number;
  readonly survived: number;
  readonly untested: number;
  readonly timeout: number;
  readonly compileError: number;
  readonly runtimeError: number;
  readonly ignored: number;
};

/**
 One mutant record in the final report.
 */
export type RunMutantRecord = {
  readonly id: string;
  readonly file: string;
  readonly line: number;
  readonly column: number;
  readonly operator: string;
  readonly original: string;
  readonly replacement: string;
  readonly description: string;
  readonly status: FinalMutantStatus;
  readonly position: number;
  readonly rerunCount: number;
  readonly confirmed: boolean;
  readonly detail: string;
};

/**
 Reports whether one mutant record needs a person's attention.

 A survivor, an untested mutant, and a timeout are all actionable: the test
 suite either did not catch the mutation, no selected test reached it, or it
 did not finish, and none is a passing outcome.

 @param record - Final mutant record under test.

 @returns true for `survived`, `untested`, and `timeout` only.

 @example
 ```ts
 isActionableMutation({ ...record, status: 'survived', }); // true
 ```
 */
export function isActionableMutation(record: RunMutantRecord,): boolean {
  return (record.status === 'survived') || (record.status === 'untested')
    || (record.status === 'timeout');
}

/**
 Complete native run report.
 */
export type RunReport = {
  readonly schemaVersion: typeof RUN_REPORT_SCHEMA_VERSION;
  readonly packagePath: string;
  readonly totals: RunTotals;
  readonly mutants: readonly RunMutantRecord[];
  readonly ignored: readonly IgnoredMutant[];
  readonly infraErrors: readonly string[];
  readonly shardCount: number;
};

//endregion Report shape

//region Report building

/**
 Builds the native JSON run report from an orchestration outcome.
 
 @param options - Outcome and package identity.
 
 @returns Serialisable run report.
 
 @example
 ```ts
 const report = buildRunReport({ outcome, packagePath });
 ```
 */
export function buildRunReport(options: {
  readonly outcome: RunOutcome;
  readonly packagePath: string;
},): RunReport {
  /**
   Totals accumulated across final results.
   */
  const totals = options.outcome
    .results
    .reduce(
    function addResult(
      accumulated,
      result,
    ): RunTotals {
      return {
        killed: accumulated.killed + (result.status === 'killed' ? 1 : 0),
        survived: accumulated.survived + (result.status === 'survived' ? 1 : 0),
        untested: accumulated.untested + (result.status === 'untested' ? 1 : 0),
        timeout: accumulated.timeout + (result.status === 'timeout' ? 1 : 0),
        compileError: accumulated.compileError
          + (result.status === 'compileError' ? 1 : 0),
        runtimeError: accumulated.runtimeError
          + (result.status === 'runtimeError' ? 1 : 0),
        ignored: accumulated.ignored,
      };
    },
    {
      killed: 0,
      survived: 0,
      untested: 0,
      timeout: 0,
      compileError: 0,
      runtimeError: 0,
      ignored: options.outcome
        .ignored
        .length,
    },
    );

  return {
    schemaVersion: RUN_REPORT_SCHEMA_VERSION,
    packagePath: options.packagePath,
    totals,
    mutants: options.outcome
      .results
      .map(function toRecord(result,): RunMutantRecord {
        return {
          id: result.mutant
            .id,
          file: result.mutant
            .file,
          line: result.mutant
            .line,
          column: result.mutant
            .column,
          operator: result.mutant
            .operator,
          original: result.mutant
            .original,
          replacement: result.mutant
            .replacement,
          description: result.mutant
            .description,
          status: result.status,
          position: result.position,
          rerunCount: result.rerunCount,
          confirmed: result.confirmed,
          detail: result.detail,
        };
      },),
    ignored: options.outcome
      .ignored,
    infraErrors: options.outcome
      .infraErrors,
    shardCount: options.outcome
      .shardCount,
  };
}

//endregion Report building

//region Terminal summary

/**
 Formats terminal output: totals plus survivor, timeout, and untested-file findings.
 
 @param report - Completed run report.
 
 @returns Human-readable multi-line summary.
 
 @example
 ```ts
 console.log(formatTerminalSummary(report));
 ```
 */
export function formatTerminalSummary(report: RunReport,): string {
  /**
   Actionable findings: survivors and timeouts.
   */
  const findings = report.mutants
    .filter(isActionableMutation,)
    .map(function toLine(record,): string {
      return `${record.status === 'survived'
        ? 'Survived'
        : record.status === 'untested'
          ? 'Untested'
          : 'Timeout'}: ${record.file}:${String(record.line,)}:${
        String(record.column,)} ${record.operator} ${record.description}${
        record.confirmed ? '' : ' (unconfirmed)'
      }`;
    },);
  /**
   Infra error lines, when any.
   */
  const infra = report.infraErrors
    .map(function toLine(message,): string {
      return `Infra: ${message}`;
    },);
  /**
   Mutants no selected test could reach.
   */
  const untested = report.mutants
    .filter(function isUntested(record,): boolean {
      return record.status === 'untested';
    },);
  /**
   Mutant count per file whose mutants were never tested.
   */
  const untestedByFile = new Map<string, number>();

  for (const record of untested) {
    untestedByFile.set(
      record.file,
      (untestedByFile.get(record.file,) ?? 0) + 1,
    );
  }
  /**
   One line per file whose mutants were never tested.
   */
  const untestedFiles: string[] = [];

  for (const [file, count,] of untestedByFile) {
    untestedFiles.push(`No test selected: ${file} (${String(count,)} mutants)`);
  }

  return [
    ...findings,
    ...untestedFiles,
    ...infra,
    `Killed: ${String(report.totals
      .killed,)}`,
    `Survived: ${String(report.totals
      .survived,)}`,
    `Untested: ${String(report.totals
      .untested,)}`,
    `Timeout: ${String(report.totals
      .timeout,)}`,
    `CompileError: ${String(report.totals
      .compileError,)}`,
    `RuntimeError: ${String(report.totals
      .runtimeError,)}`,
    `Ignored: ${String(report.totals
      .ignored,)}`,
    `Shards: ${String(report.shardCount,)}`,
  ]
    .join('\n',);
}

//endregion Terminal summary
