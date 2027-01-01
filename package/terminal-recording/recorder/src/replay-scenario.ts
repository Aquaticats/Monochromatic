/**
 Replaying one committed scenario into cast text without touching the
 committed `.cast` file.

 The replay uses the same recording environment, scenario validation and
 private-data scan as a recording, but keeps the cast in its staging folder and
 returns its text for comparison.
 */

import {
  readFile,
  rm,
} from 'node:fs/promises';
import {
  basename,
  resolve,
} from 'node:path';

import {
  isAbortSignalAborted,
} from './abort-signal-state.ts';
import type { BashCommandPartsReader, } from './bash-command-coloring.ts';
import {
  createBashCommandPartsReader,
} from './bash-command-parts-program.ts';
import {
  createPodmanRecordingEnvironment,
  type RecordingEnvironment,
} from './environment.ts';
import {
  RecordingInterruptedError,
} from './errors.ts';
import { finishedCastText, } from './finished-cast-text.ts';
import {
  assertNoPrivateData,
  type PrivateDataScanOptions,
} from './private-data-scan.ts';
import {
  createRecordingStagingFolder,
  defaultPrivateDataScanOptions,
  loadScenarioFile,
} from './record.ts';
import type {
  Scenario,
} from './scenario.ts';

/**
 What one scenario replay needs.
 */
export type ReplayScenarioRequest = {
  readonly scenarioFilePath: string;
  readonly committedCastPath: string;
  readonly cliExecutablePath: string;
  readonly commandName: string;
  readonly commandAliases?: readonly string[];
  readonly recorderBundlePath: string;
  readonly scenario?: Scenario;
  readonly stagingRoot?: string;
  readonly environment?: RecordingEnvironment;
  readonly scanOptions?: PrivateDataScanOptions;
  readonly installInHome?: boolean;
  readonly stagePackageSource?: boolean;
  readonly signal?: AbortSignal;
  readonly readBashCommandParts?: BashCommandPartsReader;
};

/**
 Replays one scenario in a throwaway environment and returns its scanned cast
 text without writing the committed cast.

 @param request - scenario, built CLI and environment options

 @returns cast text produced by the replay

 @throws ScenarioError when the scenario cannot be loaded or is invalid

 @throws RecordingEnvironmentError when the replay container fails

 @throws PrivateDataError when the replay cast holds private data

 @example
 ```ts
 const text = await replayScenarioToCastText({
   scenarioFilePath: 'package/demo/asset/readme/demo.scenario.ts',
   committedCastPath: 'package/demo/asset/readme/demo.cast',
   cliExecutablePath: 'package/demo/dist/final/node/cli.mjs',
   commandName: 'demo',
   recorderBundlePath: 'package/terminal-recording/recorder/dist/final/node/cli.mjs',
 });
 ```
 */
export async function replayScenarioToCastText(
  request: ReplayScenarioRequest,
): Promise<string> {
  /**
   Absolute path of the committed scenario file.
   */
  const scenarioFilePath = resolve(request.scenarioFilePath,);
  /**
   Absolute path of the built CLI staged as the recorded command.
   */
  const cliExecutablePath = resolve(request.cliExecutablePath,);
  /**
   Name of the staged cast file.
   */
  const castFileName = basename(request.committedCastPath,);
  if (isAbortSignalAborted(request.signal,)) {
    throw new RecordingInterruptedError(
      `replay of ${castFileName} was interrupted before it started`,
    );
  }
  /**
   Validated scenario loaded from the committed module, or supplied by replay.
   */
  const scenario = request.scenario ?? await loadScenarioFile(scenarioFilePath,);
  /**
   Temporary host folder holding staged inputs and the replay cast.
   */
  const stagingDirectory = await createRecordingStagingFolder(request.stagingRoot,);
  /**
   Environment that records the scenario into the staging folder.
   */
  const environment = request.environment
    ?? createPodmanRecordingEnvironment();
  try {
    if (isAbortSignalAborted(request.signal,)) {
      throw new RecordingInterruptedError(
        `replay of ${castFileName} was interrupted before its container started`,
      );
    }
    /**
     Environment result naming the staged cast file.
     */
    const result = await environment.recordScenario({
      scenario,
      scenarioFilePath,
      cliExecutablePath,
      commandName: request.commandName,
      ...request.commandAliases === undefined ? {} : { commandAliases: request.commandAliases, },
      castFileName,
      stagingDirectory,
      recorderBundlePath: resolve(request.recorderBundlePath,),
      ...request.installInHome === undefined ? {} : { installInHome: request.installInHome, },
      ...request.stagePackageSource === undefined ? {} : { stagePackageSource: request.stagePackageSource, },
      ...request.signal === undefined ? {} : { signal: request.signal, },
    },);
    if (isAbortSignalAborted(request.signal,)) {
      throw new RecordingInterruptedError(
        `replay of ${castFileName} was interrupted after its container ended`,
      );
    }
    /**
     Cast text of the replay, finished as a kept recording is.
     */
    const castText = await finishedCastText({
      castText: await readFile(
        result.castPath,
        'utf8',
      ),
      scenario,
      readBashCommandParts: request.readBashCommandParts
        ?? createBashCommandPartsReader({ checkoutFilePath: resolve(request.recorderBundlePath,), },),
    },);
    /**
     Scan options applied to the replay cast.
     */
    const scanOptions = request.scanOptions
      ?? await defaultPrivateDataScanOptions();
    assertNoPrivateData({
      text: castText,
      options: scanOptions,
      sourceName: castFileName,
    },);
    await rm(
      stagingDirectory,
      {
        recursive: true,
        force: true,
      },
    );
    return castText;
  }
  catch (error) {
    await rm(
      stagingDirectory,
      {
        recursive: true,
        force: true,
      },
    );
    throw error;
  }
}
