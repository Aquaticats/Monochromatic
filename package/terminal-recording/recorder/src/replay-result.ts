/**
 Results of the weekly recording replay and their terminal formatting.
 */

import type {
  CastDifference,
  DefectLineAbsence,
} from './comparison-difference.ts';
import type {
  ContainerRequirementKind,
} from './errors.ts';

/**
 Result of checking one committed recording.
 */
export type RecordingReplayResult =
  | {
    readonly kind: 'match';
    readonly packagePath: string;
    readonly scenarioPath: string;
    readonly castPath: string;
    readonly absentDefectLines?: readonly DefectLineAbsence[];
  }
    | {
      readonly kind: 'changed';
      readonly packagePath: string;
      readonly scenarioPath: string;
      readonly castPath: string;
      readonly difference: CastDifference;
      readonly absentDefectLines?: readonly DefectLineAbsence[];
    }
    | {
      readonly kind: 'missing-requirement';
      readonly packagePath: string;
      readonly scenarioPath: string;
      readonly castPath: string;
      readonly requirementKind: ContainerRequirementKind;
      readonly requirementName: string;
      readonly reason: string;
    }
    | {
      readonly kind: 'unreplayable';
      readonly packagePath: string;
      readonly scenarioPath: string;
      readonly castPath: string;
      readonly reason: string;
    };

/**
 Report of one weekly recording check.
 */
export type ReplayReport = {
  readonly results: readonly RecordingReplayResult[];
};

/**
 Builds an unreplayable result for one scenario.

 @param packagePath - package folder that owns the scenario
 
 @param scenarioPath - repository-relative scenario path
 
 @param castPath - repository-relative committed cast path
 
 @param reason - why the replay could not complete

 @returns unreplayable result

 @example
 ```ts
 const result = unreplayableResult({
   packagePath: 'package/demo/cli',
   scenarioPath: 'package/demo/cli/asset/readme/demo.scenario.ts',
   castPath: 'package/demo/cli/asset/readme/demo.cast',
   reason: 'build failed',
 });
 ```
 */
export function unreplayableResult({
  packagePath,
  scenarioPath,
  castPath,
  reason,
}: {
  readonly packagePath: string;
  readonly scenarioPath: string;
  readonly castPath: string;
  readonly reason: string;
},): RecordingReplayResult {
  return {
    kind: 'unreplayable',
    packagePath,
    scenarioPath,
    castPath,
    reason,
  };
}

/**
 Whether a report has any outdated or unreplayable recording.

 @param report - weekly check report

 @returns whether anything did not match

 @example
 ```ts
 const problems = replayReportHasProblems(report);
 ```
 */
export function replayReportHasProblems(report: ReplayReport,): boolean {
  return report.results
    .some(function notMatched(result,): boolean {
      return result.kind !== 'match';
    },);
}

/**
 Formats known-defect lines absent from a replay for terminal output.

 @param absentDefectLines - declared defect lines seen fewer times on replay

 @returns note appended to the result line, or empty text when none are absent
 */
function absentDefectLinesNote(
  absentDefectLines: readonly DefectLineAbsence[],
): string {
  if (absentDefectLines.length === 0)
    return '';
  /**
   Rendered absence details joined into one note.
   */
  const details = absentDefectLines
    .map(function defectAbsenceDetail(absence,): string {
      return `issue #${String(absence.issue)}, saw ${String(absence.presentInRight)} of at most ${String(absence.maxOccurrences)}: ${absence.text}`;
    },)
    .join('; ',);
  return ` (known-defect line absent: ${details})`;
}

/**
 Formats one replay result for terminal output.

 @param result - one recorded result

 @returns one line naming the cast and its result

 @example
 ```ts
 console.log(describeReplayResult(result));
 ```
 */
export function describeReplayResult(result: RecordingReplayResult,): string {
  if (result.kind === 'match') {
    return `match: ${result.castPath}${absentDefectLinesNote(result.absentDefectLines ?? [],)}`;
  }
  if (result.kind === 'changed') {
    return `outdated: ${result.castPath} (package ${result.packagePath}; ${result.difference
      .region} line ${String(result.difference
        .line,)})${absentDefectLinesNote(result.absentDefectLines ?? [],)}`;
  }
  if (result.kind === 'missing-requirement') {
    return `missing-requirement: ${result.castPath} (package ${result.packagePath}): ${result.requirementKind} ${result.requirementName} is missing: ${result.reason}`;
  }
  return `unreplayable: ${result.castPath} (package ${result.packagePath}): ${result.reason}`;
}
