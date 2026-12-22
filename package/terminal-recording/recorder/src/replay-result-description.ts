/**
 Formatting one recording replay result for terminal output.
 */

import type {
  DefectLineAbsence,
} from './comparison-difference.ts';
import type {
  RecordingReplayResult,
} from './recordings-replay.ts';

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
