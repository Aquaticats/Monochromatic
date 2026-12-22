/**
 Replaying every committed README recording and comparing each replay with
 its committed `.cast`.

 The check discovers packages without a committed list, builds each package's
 program once from current source, replays each scenario without writing the
 committed cast, and reports a match, a change or a recording that could not
 be replayed. A failure in one recording never stops the others.
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  resolve,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  compareCasts,
} from './compare.ts';
import type {
  CastDifference,
  DefectLineAbsence,
} from './comparison-difference.ts';
import type {
  RecordingEnvironment,
} from './environment.ts';
import {
  isMissingContainerRequirementError,
  type ContainerRequirementKind,
} from './errors.ts';
import type {
  PrivateDataScanOptions,
} from './private-data-scan.ts';
import {
  buildPackageProgram,
} from './replay-build.ts';
import {
  discoverRecordingPackages,
  README_SCENARIO_SUFFIX,
} from './replay-discovery.ts';
import {
  loadReplayManifest,
  type ReplayManifest,
} from './replay-manifest.ts';
import {
  replayScenarioToCastText,
} from './replay-scenario.ts';
import {
  loadScenarioFile,
} from './record.ts';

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
 Options for {@link replayRecordings}.
 */
export type ReplayRecordingsOptions = {
  readonly repositoryRoot: string;
  readonly packagePaths?: readonly string[];
  readonly recorderBundlePath: string;
  readonly stagingRoot?: string;
  readonly environment?: RecordingEnvironment;
  readonly scanOptions?: PrivateDataScanOptions;
};

/**
 Path of the committed cast beside a scenario file.

 @param scenarioPath - repository-relative scenario path

 @returns repository-relative `.cast` path beside the scenario

 @throws Error when the scenario path lacks the scenario suffix
 */
function committedCastPathOf(scenarioPath: string,): string {
  if (!scenarioPath.endsWith(README_SCENARIO_SUFFIX,)) {
    throw new Error(
      `scenario path ${scenarioPath} does not end in ${README_SCENARIO_SUFFIX}`,
    );
  }
  return `${scenarioPath.slice(
    0,
    -README_SCENARIO_SUFFIX.length,
  )}.cast`;
}

/**
 Builds an unreplayable result for one scenario.

 @param packagePath - package folder that owns the scenario
 
 @param scenarioPath - repository-relative scenario path
 
 @param castPath - repository-relative committed cast path
 
 @param reason - why the replay could not complete

 @returns unreplayable result
 */
function unreplayableResult({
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
 Loads a package manifest and reports its failure for the package's scenarios.

 @param packageDirectory - package folder holding the manifest

 @returns loaded manifest, or the failure text
 */
async function manifestOrFailure(packageDirectory: string,): Promise<{
  readonly manifest?: ReplayManifest;
  readonly failure?: string;
}> {
  try {
    return { manifest: await loadReplayManifest(packageDirectory,), };
  }
  catch (error) {
    return { failure: caughtValueText(error,), };
  }
}

/**
 Replays every committed scenario in the selected packages.

 @param options - repository root, optional package selection, recorder bundle
   and environment seams

 @returns report with one result per scenario

 @throws CliUsageError when no scenarios are found or a package path is invalid

 @example
 ```ts
 const report = await replayRecordings({
   repositoryRoot: '/repo',
   recorderBundlePath: '/repo/package/terminal-recording/recorder/dist/final/node/cli.mjs',
 });
 ```
 */
export async function replayRecordings(
  options: ReplayRecordingsOptions,
): Promise<ReplayReport> {
  /**
   Absolute repository root.
   */
  const repositoryRoot = resolve(options.repositoryRoot,);
  /**
   Packages selected for checking.
   */
  const packages = await discoverRecordingPackages({
    repositoryRoot,
    ...options.packagePaths === undefined ? {} : { packagePaths: options.packagePaths, },
  },);
  /**
   Results collected in package and scenario order.
   */
  const results: RecordingReplayResult[] = [];
  for (const pkg of packages) {
    /**
     Manifest loaded for this package, or its failure text.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- packages are read and checked one at a time.
    const loaded = await manifestOrFailure(pkg.packageDirectory,);
    if (loaded.manifest === undefined) {
      /**
       Manifest failure reason reported for every scenario in the package.
       */
      const reason = loaded.failure ?? 'recordings manifest could not be read';
      for (const scenarioPath of pkg.scenarioPaths) {
        results.push(unreplayableResult({
          packagePath: pkg.packagePath,
          scenarioPath,
          castPath: committedCastPathOf(scenarioPath,),
          reason,
        },),);
      }
      continue;
    }
    /**
     Manifest read for this package.
     */
    const { manifest, } = loaded;
    try {
      // oxlint-disable-next-line eslint/no-await-in-loop -- each package is built before its replays.
      await buildPackageProgram({
        manifest,
        repositoryRoot,
      },);
    }
    catch (error) {
      /**
       Build failure reason reported for every scenario in the package.
       */
      const reason = caughtValueText(error,);
      for (const scenarioPath of pkg.scenarioPaths) {
        results.push(unreplayableResult({
          packagePath: pkg.packagePath,
          scenarioPath,
          castPath: committedCastPathOf(scenarioPath,),
          reason,
        },),);
      }
      continue;
    }
    for (const scenarioPath of pkg.scenarioPaths) {
      /**
       Repository-relative path of the committed cast file.
       */
      const castPath = committedCastPathOf(scenarioPath,);
      /**
       Absolute scenario path.
       */
      const scenarioFilePath = resolve(
        repositoryRoot,
        scenarioPath,
      );
      /**
       Absolute committed cast path.
       */
      const committedCastPath = resolve(
        repositoryRoot,
        castPath,
      );
      try {
        /**
         Validated scenario whose unordered lines guide the comparison.
         */
        // oxlint-disable-next-line eslint/no-await-in-loop -- each scenario is loaded before its replay.
        const scenario = await loadScenarioFile(scenarioFilePath,);
        /**
         Committed cast text that the replay is compared with.
         */
        // oxlint-disable-next-line eslint/no-await-in-loop -- each recording is replayed one at a time.
        const committedText = await readFile(
          committedCastPath,
          'utf8',
        );
        /**
         Replayed cast text.
         */
        // oxlint-disable-next-line eslint/no-await-in-loop -- each recording is replayed one at a time.
        const replayedText = await replayScenarioToCastText({
          scenarioFilePath,
          committedCastPath,
          scenario,
          cliExecutablePath: resolve(
            pkg.packageDirectory,
            manifest.entry,
          ),
          commandName: manifest.command,
          ...manifest.aliases === undefined ? {} : { commandAliases: manifest.aliases, },
          recorderBundlePath: options.recorderBundlePath,
          ...options.stagingRoot === undefined ? {} : { stagingRoot: options.stagingRoot, },
          ...options.environment === undefined ? {} : { environment: options.environment, },
          ...options.scanOptions === undefined ? {} : { scanOptions: options.scanOptions, },
          ...manifest.installInHome === undefined ? {} : { installInHome: manifest.installInHome, },
          ...manifest.packageFiles === undefined ? {} : { packageFiles: manifest.packageFiles, },
        },);
        /**
         Masked comparison between committed and replayed casts.
         */
        const comparison = compareCasts({
          left: committedText,
          right: replayedText,
          leftName: castPath,
          rightName: `replay of ${castPath}`,
          ...scenario.unorderedLines === undefined
            ? {}
            : { unorderedLines: scenario.unorderedLines, },
          ...scenario.knownDefectLines === undefined
            ? {}
            : { knownDefectLines: scenario.knownDefectLines, },
        },);
        /**
         Known-defect lines absent from the replay, reported without making
         the recording outdated.
         */
        const { absentDefectLines, } = comparison;
        if (comparison.equal) {
          results.push({
            kind: 'match',
            packagePath: pkg.packagePath,
            scenarioPath,
            castPath,
            ...absentDefectLines.length === 0
              ? {}
              : { absentDefectLines, },
          },);
          continue;
        }
        /**
         First differing line reported for this recording.
         */
        const [difference,] = comparison.differences;
        if (difference === undefined) {
          throw new Error(
            `comparison of ${castPath} reported a difference without a differing line`,
          );
        }
        results.push({
          kind: 'changed',
          packagePath: pkg.packagePath,
          scenarioPath,
          castPath,
          difference,
          ...absentDefectLines.length === 0
            ? {}
            : { absentDefectLines, },
        },);
      }
      catch (error) {
        if (isMissingContainerRequirementError(error,)) {
          results.push({
            kind: 'missing-requirement',
            packagePath: pkg.packagePath,
            scenarioPath,
            castPath,
            requirementKind: error.requirementKind,
            requirementName: error.requirementName,
            reason: error.requirementDetail,
          },);
          continue;
        }
        results.push(unreplayableResult({
          packagePath: pkg.packagePath,
          scenarioPath,
          castPath,
          reason: caughtValueText(error,),
        },),);
      }
    }
  }
  return { results, };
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
 Formats one replay result for terminal output.

 @param result - one recorded result

 @returns one line naming the cast and its result

 @example
 ```ts
 console.log(describeReplayResult(result));
 ```
 */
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
