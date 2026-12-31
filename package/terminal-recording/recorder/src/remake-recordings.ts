/**
 Recording a package's scenarios again, each in every shell it is recorded in.

 A failed recording is reported and leaves its committed cast untouched, and
 the others go on.
 */

import { resolve, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  pLimit,
} from '@monochromatic-dev/upstream-fork-p-limit/ts';

import type {
  RecordingEnvironment,
} from './environment.ts';
import {
  recordScenarioToReadme,
} from './record.ts';
import type { RecordedShellName, } from './recorded-shell.ts';
import {
  buildPackageProgram,
} from './replay-build.ts';
import {
  defaultReplayConcurrency,
  validateReplayConcurrency,
} from './replay-concurrency.ts';
import {
  discoverRecordingPackages,
} from './replay-discovery.ts';
import {
  loadReplayManifest,
  type ReplayManifest,
} from './replay-manifest.ts';
import {
  recordingsOfScenario,
} from './recordings-of-scenario.ts';

/**
 What became of one recording: its cast, and why it failed when it did.
 */
export type RemadeRecording = {
  readonly castPath: string;
  readonly failure?: string;
};

/**
 Options of {@link remakeRecordings}.
 */
export type RemakeRecordingsOptions = {
  readonly repositoryRoot: string;
  readonly packagePaths: readonly string[];
  readonly recorderBundlePath: string;
  /**
   Only shell to record in; every shell of a scenario when absent.
   */
  readonly shell?: RecordedShellName;
  readonly concurrency?: number;
  readonly environment?: RecordingEnvironment;
};

/**
 One recording to make.
 */
type RecordingTask = {
  readonly scenarioPath: string;
  readonly castPath: string;
  readonly shell: RecordedShellName;
  readonly packageDirectory: string;
  readonly manifest: ReplayManifest;
  readonly options: RemakeRecordingsOptions;
};

/**
 Makes one recording and turns a failure into its result.

 @param task - scenario, shell and package to record

 @returns cast path, with the failure when there was one
 */
async function remakeOne(task: RecordingTask,): Promise<RemadeRecording> {
  /**
   Build and naming of the recorded program.
   */
  const {
    manifest,
    options,
  } = task;
  try {
    await recordScenarioToReadme({
      scenarioFilePath: resolve(
        options.repositoryRoot,
        task.scenarioPath,
      ),
      cliExecutablePath: resolve(
        task.packageDirectory,
        manifest.entry,
      ),
      commandName: manifest.command,
      ...manifest.aliases === undefined ? {} : { commandAliases: manifest.aliases, },
      outputPath: resolve(
        options.repositoryRoot,
        task.castPath,
      ),
      recorderBundlePath: options.recorderBundlePath,
      shell: task.shell,
      ...options.environment === undefined ? {} : { environment: options.environment, },
      ...manifest.installInHome === undefined ? {} : { installInHome: manifest.installInHome, },
      ...manifest.stagePackageSource === undefined ? {} : { stagePackageSource: manifest.stagePackageSource, },
    },);
    return { castPath: task.castPath, };
  }
  catch (error) {
    return {
      castPath: task.castPath,
      failure: caughtValueText(error,),
    };
  }
}

/**
 Reads a package's manifest and builds its program.

 @param packageDirectory - absolute package folder

 @param repositoryRoot - absolute repository root

 @returns the manifest, or the failure as text
 */
async function builtManifest({
  packageDirectory,
  repositoryRoot,
}: {
  readonly packageDirectory: string;
  readonly repositoryRoot: string;
},): Promise<{
  readonly manifest?: ReplayManifest;
  readonly failure?: string;
}> {
  try {
    /**
     Manifest that says how the program is built.
     */
    const manifest = await loadReplayManifest(packageDirectory,);
    await buildPackageProgram({
      manifest,
      repositoryRoot,
    },);
    return { manifest, };
  }
  catch (error) {
    return { failure: caughtValueText(error,), };
  }
}

/**
 Builds the program of each named package and records its scenarios again. A
 package whose program cannot be built is reported, and the others go on.

 @param options - packages, shell choice and recorder bundle

 @returns one result for each recording, in package, scenario and shell order

 @throws CliUsageError when a package path is invalid or holds no scenario

 @example
 ```ts
 const results = await remakeRecordings({ repositoryRoot, packagePaths: ['package/demo/cli'], recorderBundlePath });
 ```
 */
export async function remakeRecordings(
  options: RemakeRecordingsOptions,
): Promise<readonly RemadeRecording[]> {
  /**
   Packages to record.
   */
  const packages = await discoverRecordingPackages({
    repositoryRoot: options.repositoryRoot,
    packagePaths: options.packagePaths,
  },);
  /**
   Limit every recording runs under.
   */
  const limit = pLimit(validateReplayConcurrency(options.concurrency ?? defaultReplayConcurrency(),),);
  /**
   Running recordings in order.
   */
  const pending: Promise<RemadeRecording>[] = [];
  for (const {
    packageDirectory,
    packagePath,
    scenarioPaths,
  } of packages) {
    /**
     Manifest of the package once its program is built, or why it could not be.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- packages are built one after another because a build uses every processor.
    const built = await builtManifest({
      packageDirectory,
      repositoryRoot: options.repositoryRoot,
    },);
    if (built.manifest === undefined) {
      pending.push(Promise.resolve({
        castPath: packagePath,
        failure: built.failure ?? 'its program could not be built',
      },),);
      continue;
    }
    /**
     Build and naming of the recorded program.
     */
    const { manifest, } = built;
    for (const scenarioPath of scenarioPaths) {
      if (scenarioPath.includes('/asset/readme/videos/',))
        continue;
      /**
       Recordings of this scenario, one for each shell.
       */
      // oxlint-disable-next-line eslint/no-await-in-loop -- loading a scenario is a short read, and the order of the results stays fixed.
      const recordings = await recordingsOfScenario({
        repositoryRoot: options.repositoryRoot,
        scenarioPath,
      },);
      for (const {
        castPath,
        shell,
      } of recordings) {
        if ((options.shell !== undefined) && (options.shell !== shell))
          continue;
        pending.push(limit({
          fn: remakeOne,
          args: [{
            scenarioPath,
            castPath,
            shell,
            packageDirectory,
            manifest,
            options,
          },],
        },),);
      }
    }
  }
  return await Promise.all(pending,);
}
