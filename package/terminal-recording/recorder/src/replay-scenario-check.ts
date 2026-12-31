/**
 Replaying one scenario and turning every failure into its own reported result.

 A failure in one recording is reported as that recording's result and never
 stops the other replays scheduled beside it.
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  resolve,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  isAbortSignalAborted,
} from './abort-signal-state.ts';
import type { BashCommandPartsReader, } from './bash-command-coloring.ts';
import {
  compareCasts,
} from './compare.ts';
import type {
  RecordingEnvironment,
} from './environment.ts';
import {
  isMissingContainerRequirementError,
} from './errors.ts';
import type {
  PrivateDataScanOptions,
} from './private-data-scan.ts';
import type { RecordedShellName, } from './recorded-shell.ts';
import { defaultRecordingImage, } from './recording-image.ts';
import {
  loadReplayManifest,
  type ReplayManifest,
} from './replay-manifest.ts';
import {
  unreplayableResult,
  type RecordingReplayResult,
} from './replay-result.ts';
import {
  replayScenarioToCastText,
} from './replay-scenario.ts';
import {
  loadScenarioFile,
} from './record.ts';
import {
  scenarioInShell,
} from './scenario-in-shell.ts';
import {
  castOfShownText,
  createShownTextReader,
  type ShownTextReader,
} from './shown-cast-text.ts';

/**
 Inputs one scenario replay task needs.
 */
export type ScenarioReplayTask = {
  readonly packagePath: string;
  readonly packageDirectory: string;
  readonly scenarioPath: string;
  readonly castPath: string;
  readonly shell: RecordedShellName;
  readonly manifest: ReplayManifest;
  readonly repositoryRoot: string;
  readonly recorderBundlePath: string;
  readonly stagingRoot?: string;
  readonly environment?: RecordingEnvironment;
  readonly scanOptions?: PrivateDataScanOptions;
  readonly stagedCommandFiles: readonly string[];
  readonly signal?: AbortSignal;
  /**
   Reads what a terminal shows; defaults to asciinema in the recording image.
   */
  readonly readShownText?: ShownTextReader;
  /**
   Names the parts of typed bash commands; defaults to this repository's program.
   */
  readonly readBashCommandParts?: BashCommandPartsReader;
};

/**
 Loads a package manifest and reports its failure text.

 @param packageDirectory - package folder holding the manifest

 @returns loaded manifest, or the failure text

 @example
 ```ts
 const loaded = await manifestOrFailure('/repo/package/demo/cli');
 ```
 */
export async function manifestOrFailure(packageDirectory: string,): Promise<{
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
 Replays one scenario a single time and turns every failure into its own
 reported result.

 @param task - package, scenario, manifest and replay options

 @returns match, changed, missing-requirement or unreplayable result
 */
async function replayScenarioOnce(
  task: ScenarioReplayTask,
): Promise<RecordingReplayResult> {
  /**
   Repository-relative path of the committed cast file.
   */
  const { castPath, } = task;
  if (isAbortSignalAborted(task.signal,)) {
    return unreplayableResult({
      packagePath: task.packagePath,
      scenarioPath: task.scenarioPath,
      castPath,
      reason: 'replay was interrupted before this recording started',
    },);
  }
  /**
   Absolute scenario path.
   */
  const scenarioFilePath = resolve(
    task.repositoryRoot,
    task.scenarioPath,
  );
  /**
   Absolute committed cast path.
   */
  const committedCastPath = resolve(
    task.repositoryRoot,
    castPath,
  );
  try {
    /**
     Scenario in this shell, whose unordered lines guide the comparison.
     */
    const scenario = scenarioInShell({
      scenario: await loadScenarioFile(scenarioFilePath,),
      shell: task.shell,
    },);
    /**
     Committed cast text that the replay is compared with.
     */
    const committedText = await readFile(
      committedCastPath,
      'utf8',
    );
    /**
     Package manifest naming the built program and its recorded command.
     */
    const { manifest, } = task;
    /**
     Replayed cast text.
     */
    const replayedText = await replayScenarioToCastText({
      scenarioFilePath,
      committedCastPath,
      scenario,
      cliExecutablePath: resolve(
        task.packageDirectory,
        manifest.entry,
      ),
      commandName: manifest.command,
      ...manifest.aliases === undefined
        ? {}
        : { commandAliases: manifest.aliases, },
      recorderBundlePath: task.recorderBundlePath,
      ...task.stagingRoot === undefined
        ? {}
        : { stagingRoot: task.stagingRoot, },
      ...task.environment === undefined
        ? {}
        : { environment: task.environment, },
      ...task.scanOptions === undefined
        ? {}
        : { scanOptions: task.scanOptions, },
      ...manifest.installInHome === undefined
        ? {}
        : { installInHome: manifest.installInHome, },
      ...manifest.stagePackageSource === undefined
        ? {}
        : { stagePackageSource: manifest.stagePackageSource, },
      ...task.signal === undefined ? {} : { signal: task.signal, },
      ...task.readBashCommandParts === undefined
        ? {}
        : { readBashCommandParts: task.readBashCommandParts, },
    },);
    /**
     Reads what the terminal shows in both casts.
     */
    const readShownText = task.readShownText
      ?? createShownTextReader({ image: await defaultRecordingImage(), },);
    /**
     Masked comparison between what the committed and the replayed cast show.
     */
    const comparison = compareCasts({
      left: castOfShownText({
        castText: committedText,
        shownText: await readShownText(committedText,),
      },),
      right: castOfShownText({
        castText: replayedText,
        shownText: await readShownText(replayedText,),
      },),
      stagedCommandFiles: task.stagedCommandFiles,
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
      return {
        kind: 'match',
        packagePath: task.packagePath,
        scenarioPath: task.scenarioPath,
        castPath,
        ...absentDefectLines.length === 0 ? {} : { absentDefectLines, },
      };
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
    return {
      kind: 'changed',
      packagePath: task.packagePath,
      scenarioPath: task.scenarioPath,
      castPath,
      difference,
      ...absentDefectLines.length === 0 ? {} : { absentDefectLines, },
    };
  }
  catch (error) {
    if (isMissingContainerRequirementError(error,)) {
      return {
        kind: 'missing-requirement',
        packagePath: task.packagePath,
        scenarioPath: task.scenarioPath,
        castPath,
        requirementKind: error.requirementKind,
        requirementName: error.requirementName,
        reason: error.requirementDetail,
      };
    }
    return unreplayableResult({
      packagePath: task.packagePath,
      scenarioPath: task.scenarioPath,
      castPath,
      reason: caughtValueText(error,),
    },);
  }
}

/**
 Replays one scenario, and a second time when the first replay did not match.
 Programs in a terminal race with each other, so that one replay can go wrong;
 PowerShell, for one, sometimes drops the prompt program on Ctrl+C. What really
 changed differs in the second replay too.

 @param task - package, scenario, manifest and replay options

 @returns match, changed, missing-requirement or unreplayable result

 @example
 ```ts
 const result = await replayOneScenario(task);
 ```
 */
export async function replayOneScenario(
  task: ScenarioReplayTask,
): Promise<RecordingReplayResult> {
  /**
   Result of the first replay.
   */
  const first = await replayScenarioOnce(task,);
  if (((first.kind !== 'changed') && (first.kind !== 'unreplayable')) || isAbortSignalAborted(task.signal,))
    return first;
  return await replayScenarioOnce(task,);
}
