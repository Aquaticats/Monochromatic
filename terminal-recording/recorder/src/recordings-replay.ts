/**
 Replaying every committed README recording and comparing each replay with
 its committed `.cast`.

 The check discovers packages without a committed list, builds each package's
 program once from current source, replays each scenario without writing the
 committed cast, and reports a match, a change or a recording that could not
 be replayed. A failure in one recording never stops the others.

 Packages are prepared one after another because a build uses every processor,
 while a package's replays start under one shared concurrency limit as soon as
 its build ends. Results always appear in package and scenario order, whatever
 finishes first, and `--update-issue` runs once after every replay ended.
 */

import {
  resolve,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  pLimit,
} from '@monochromatic-dev/upstream-fork-p-limit/ts';

import {
  isAbortSignalAborted,
} from './abort-signal-state.ts';
import type { BashCommandPartsReader, } from './bash-command-coloring.ts';
import type {
  RecordingEnvironment,
} from './environment.ts';
import type {
  PrivateDataScanOptions,
} from './private-data-scan.ts';
import {
  recordingsOfScenario,
  type ScenarioRecording,
} from './recordings-of-scenario.ts';
import {
  buildPackageProgram,
} from './replay-build.ts';
import {
  defaultReplayConcurrency,
  validateReplayConcurrency,
} from './replay-concurrency.ts';
import {
  discoverRecordingPackages,
  README_SCENARIO_SUFFIX,
} from './replay-discovery.ts';
import {
  unreplayableResult,
  type RecordingReplayResult,
  type ReplayReport,
} from './replay-result.ts';
import {
  manifestOrFailure,
  replayOneScenario,
} from './replay-scenario-check.ts';
import type { ShownTextReader, } from './shown-cast-text.ts';
import {
  stagedCommandFilesOf,
} from './staged-command-files.ts';
import {
  checkVideoScenarioSentences,
} from './video-sentences.ts';

export {
  describeReplayResult,
  replayReportHasProblems,
  type RecordingReplayResult,
  type ReplayReport,
} from './replay-result.ts';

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
  /**
   Most recordings replayed at once; defaults to the processors Node reports.
   */
  readonly concurrency?: number;
  /**
   Abort signal that stops running recordings and cleans up their containers
   and staging folders.
   */
  readonly signal?: AbortSignal;
  /**
   Reads what a terminal shows, replaced by tests.
   */
  readonly readShownText?: ShownTextReader;
  /**
   Names the parts of typed bash commands, replaced by tests.
   */
  readonly readBashCommandParts?: BashCommandPartsReader;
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
 Lists the recordings of a scenario and reports a failure as its text.

 @param repositoryRoot - absolute repository root

 @param scenarioPath - repository-relative scenario path

 @returns recordings, with the failure when the scenario could not be read
 */
async function recordingsOrFailure({
  repositoryRoot,
  scenarioPath,
}: {
  readonly repositoryRoot: string;
  readonly scenarioPath: string;
},): Promise<{
  readonly recordings: readonly ScenarioRecording[];
  readonly failure?: string;
}> {
  try {
    return {
      recordings: await recordingsOfScenario({
        repositoryRoot,
        scenarioPath,
      },),
    };
  }
  catch (error) {
    return {
      recordings: [],
      failure: caughtValueText(error,),
    };
  }
}

/**
 Whether a scenario path names a Windows desktop video scenario.

 @param scenarioPath - repository-relative scenario path

 @returns whether the scenario sits in `asset/readme/videos`
 */
function isVideoScenarioPath(scenarioPath: string,): boolean {
  return scenarioPath.includes('/asset/readme/videos/',);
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
   Maximum number of recordings replayed at once.
   */
  const concurrency = validateReplayConcurrency(
    options.concurrency ?? defaultReplayConcurrency(),
  );
  /**
   Shared FIFO limit every scenario replay runs through.
   */
  const limit = pLimit(concurrency,);
  /**
   Result promises collected in package and scenario order.
   */
  const pendingResults: Promise<RecordingReplayResult>[] = [];
  /**
   Abort signal stopping builds and replays, when supplied.
   */
  const { signal, } = options;
  for (const pkg of packages) {
    if (isAbortSignalAborted(signal,)) {
      for (const scenarioPath of pkg.scenarioPaths) {
        pendingResults.push(Promise.resolve(
          unreplayableResult({
            packagePath: pkg.packagePath,
            scenarioPath,
            castPath: isVideoScenarioPath(scenarioPath,)
              ? `${scenarioPath.slice(
                0,
                -README_SCENARIO_SUFFIX.length,
              )}.mp4`
              : committedCastPathOf(scenarioPath,),
            reason: 'replay was interrupted before this package was checked',
          },),
        ),);
      }
      continue;
    }
    /**
     Recorder scenario paths in this package, excluding video scenarios.
     */
    const recordingPaths = pkg.scenarioPaths
      .filter(function notVideo(scenarioPath,): boolean {
        return !isVideoScenarioPath(scenarioPath,);
      },);
    /**
     Failure text that makes every recorder scenario in this package unreplayable.
     */
    let failureReason = '';
    /**
     Manifest loaded for this package.
     */
    const loaded = recordingPaths.length === 0
      ? undefined
      // oxlint-disable-next-line eslint/no-await-in-loop -- packages are read and built one at a time.
      : await manifestOrFailure(pkg.packageDirectory,);
    if ((loaded !== undefined) && (loaded.manifest === undefined))
      failureReason = loaded.failure ?? 'recordings manifest could not be read';
    /**
     Manifest read for this package.
     */
    const manifest = loaded?.manifest;
    /**
     Container paths of the command files this package stages.
     */
    let stagedCommandFiles: readonly string[] = [];
    if (manifest !== undefined) {
      try {
        // oxlint-disable-next-line eslint/no-await-in-loop -- each package's staged command files are read before its replays.
        stagedCommandFiles = await stagedCommandFilesOf({
          manifest,
          packageDirectory: pkg.packageDirectory,
        },);
        // oxlint-disable-next-line eslint/no-await-in-loop -- package builds run one after another because a build uses every processor.
        await buildPackageProgram({
          manifest,
          repositoryRoot,
          ...signal === undefined ? {} : { signal, },
        },);
      }
      catch (error) {
        failureReason = caughtValueText(error,);
      }
    }
    for (const scenarioPath of pkg.scenarioPaths) {
      if (isVideoScenarioPath(scenarioPath,)) {
        pendingResults.push(checkVideoScenarioSentences({
          repositoryRoot,
          scenarioPath,
        },),);
        continue;
      }
      if ((failureReason !== '') || (manifest === undefined)) {
        pendingResults.push(Promise.resolve(
          unreplayableResult({
            packagePath: pkg.packagePath,
            scenarioPath,
            castPath: committedCastPathOf(scenarioPath,),
            reason: failureReason === ''
              ? 'recordings manifest could not be read'
              : failureReason,
          },),
        ),);
        continue;
      }
      /**
       Recordings of this scenario, one for each shell, or why it could not be read.
       */
      // oxlint-disable-next-line eslint/no-await-in-loop -- loading a scenario is a short read, and results keep their order.
      const listed = await recordingsOrFailure({
        repositoryRoot,
        scenarioPath,
      },);
      if (listed.failure !== undefined) {
        pendingResults.push(Promise.resolve(
          unreplayableResult({
            packagePath: pkg.packagePath,
            scenarioPath,
            castPath: committedCastPathOf(scenarioPath,),
            reason: listed.failure,
          },),
        ),);
        continue;
      }
      for (const {
        castPath,
        shell,
      } of listed.recordings) pendingResults.push(limit({
        fn: replayOneScenario,
        args: [{
          packagePath: pkg.packagePath,
          packageDirectory: pkg.packageDirectory,
          scenarioPath,
          castPath,
          shell,
          manifest,
          repositoryRoot,
          recorderBundlePath: options.recorderBundlePath,
          ...options.stagingRoot === undefined ? {} : { stagingRoot: options.stagingRoot, },
          ...options.environment === undefined ? {} : { environment: options.environment, },
          ...options.scanOptions === undefined ? {} : { scanOptions: options.scanOptions, },
          stagedCommandFiles,
          ...signal === undefined ? {} : { signal, },
          ...options.readShownText === undefined ? {} : { readShownText: options.readShownText, },
          ...options.readBashCommandParts === undefined
            ? {}
            : { readBashCommandParts: options.readBashCommandParts, },
        },],
      },),);
    }
  }
  /**
   Results resolved in the fixed package and scenario order.
   */
  const results = await Promise.all(pendingResults,);
  return { results, };
}
