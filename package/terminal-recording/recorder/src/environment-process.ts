/**
 Starting Podman commands and staging the recording inputs.

 The system temporary directory is banned by repository lint rule
 `no-restricted-syntax/no-system-tmpdir`, so staging lives under the user cache
 folder `toolFolders` gives for the tool, on the home mount that a rootless
 Podman service sees.
 */

import {
  spawn,
} from 'node:child_process';
import {
  chmod,
  copyFile,
  mkdir,
  mkdtemp,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { toolFolders, } from '@monochromatic-dev/fs-path-tool-folders/ts';

import {
  isAbortSignalAborted,
} from './abort-signal-state.ts';
import {
  builtProgramInCheckout,
  type RepositoryProgram,
} from './built-program-in-checkout.ts';
import {
  environmentWithoutGithubToken,
} from './child-environment.ts';
import {
  stageCliDependencies,
} from './cli-dependencies.ts';
import {
  INVENTED_RUNTIME_DIRECTORY,
  STAGED_COMMAND_MODE,
  type EnvironmentRecordingRequest,
} from './environment-arguments.ts';
import {
  RecordingEnvironmentError,
  RecordingInterruptedError,
} from './errors.ts';
import {
  watchChildForInterruption,
} from './interruptible-child-process.ts';
import {
  stageInstalledHomePackage,
} from './installed-home-package.ts';
import {
  recordedShellOf,
} from './recorded-shell.ts';
import {
  resolveScenarioSampleFiles,
  writeSampleFilesManifest,
} from './sample-files.ts';
import {
  stagedCommandNames,
} from './staged-command-names.ts';

/**
 Time a podman child gets to exit after SIGTERM before SIGKILL follows.

 The interruption test on 2026-12-22 saw the podman client exit on SIGTERM
 before its container removal ran; this grace bounds a client that hangs.
 */
const PODMAN_STOP_GRACE_MS = 5_000;

/**
 Process result of one Podman command.
 */
export type ProcessResult = {
  readonly code: number;
  readonly signal: string;
  readonly stdout: string;
  readonly stderr: string;
};

/**
 Runs one Podman command and collects its streams.

 @param args - arguments after the `podman` program name
 
 @param podmanProgram - program name to run

 @returns exit status, signal and both output streams

 @throws RecordingEnvironmentError when the program cannot start

 @example
 ```ts
 const result = await runPodman({ args: ['image', 'inspect', image] });
 ```
 */
export async function runPodman({
  args,
  podmanProgram = 'podman',
  signal,
}: {
  readonly args: readonly string[];
  readonly podmanProgram?: string;
  readonly signal?: AbortSignal;
},): Promise<ProcessResult> {
  if (isAbortSignalAborted(signal,)) {
    throw new RecordingInterruptedError(
      `${podmanProgram} was not started because the recording was interrupted`,
    );
  }
  /**
   Output chunks collected from both streams.
   */
  const chunks = {
    stdout: [] as string[],
    stderr: [] as string[],
  };
  /**
   Deferred outcome of the spawned command.
   */
  const outcome = Promise.withResolvers<{
    readonly code: number;
    readonly signal: string;
  }>();
  /**
   Spawned podman child process.
   */
  const child = spawn(
    podmanProgram,
    [...args,],
    {
      env: environmentWithoutGithubToken(process.env,),
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  child.stdout
    .setEncoding('utf8',);
  child.stderr
    .setEncoding('utf8',);
  child.stdout
    .on(
    'data',
    function onStdout(chunk: string,): void {
      chunks.stdout
        .push(chunk,);
    },
    );
  child.stderr
    .on(
    'data',
    function onStderr(chunk: string,): void {
      chunks.stderr
        .push(chunk,);
    },
    );
  /**
   Interruption watch stopping this podman child when its abort signal fires.
   */
  const interruption = watchChildForInterruption({
    child,
    graceMs: PODMAN_STOP_GRACE_MS,
    ...signal === undefined ? {} : { signal, },
  },);
  child.once(
    'error',
    function onError(error: unknown,): void {
      interruption.dispose();
      outcome.reject(
        new RecordingEnvironmentError(
          `cannot start ${podmanProgram}: ${caughtValueText(error,)}`,
        ),
      );
    },
  );
  child.once(
    'close',
    function onClose(
      code,
      signalName,
    ): void {
      interruption.dispose();
      if (interruption.interrupted()) {
        outcome.reject(
          new RecordingInterruptedError(
            `${podmanProgram} was stopped because the recording was interrupted`,
          ),
        );
        return;
      }
      if ((code === null) && (signalName === null)) {
        outcome.reject(
          new RecordingEnvironmentError(`${podmanProgram} ended without a status`,),
        );
        return;
      }
      outcome.resolve({
        code: code ?? (-1),
        signal: signalName ?? '',
      },);
    },
  );
  /**
   Exit status and signal of the podman child.
   */
  const finished = await outcome.promise;
  return {
    ...finished,
    stdout: chunks.stdout
      .join('',),
    stderr: chunks.stderr
      .join('',),
  };
}

/**
 Cache base the recorder stages files under.

 The cache folder `toolFolders` gives for the tool is on the home mount that a
 rootless Podman service sees, unlike a private worktree mount.

 @returns cache base folder path

 @example
 ```ts
 recordingCacheBase(); // '/home/owner/.cache/monochromatic-dev/terminal-recording'
 ```
 */
export function recordingCacheBase(): string {
  /**
   Folders of the terminal recording tool.
   */
  const folders = toolFolders({ tool: 'terminal-recording', },);
  return folders.cache;
}

/**
 Creates the per-recording staging folder.

 @returns absolute path of a fresh folder under the recording cache base

 @example
 ```ts
 const staging = await createStagingDirectory();
 ```
 */
export async function createStagingDirectory(): Promise<string> {
  /**
   Parent folder holding the terminal recording cache.
   */
  const base = recordingCacheBase();
  await mkdir(
    base,
    { recursive: true, },
  );
  return mkdtemp(join(
    base,
    'staging-',
  ),);
}

/**
 Name the start files of every shell call the prompt by.
 */
const PROMPT_COMMAND_NAME = 'async-prompt';

/**
 The prompt every recorded shell shows.
 */
const PROMPT_PROGRAM: RepositoryProgram = {
  path: 'package/async-prompt/cli/target/release/async-prompt',
  buildCommand: 'pants --no-pantsd export-codegen //package/async-prompt/cli:build',
};

/**
 Stages the scenario, recorder bundle and built CLI for one recording.

 @param request - recording request with host paths and the staging folder

 @returns input and output directory paths

 @example
 ```ts
 const dirs = await stageInputs(request);
 ```
 */
export async function stageInputs(request: EnvironmentRecordingRequest,): Promise<{
  readonly inputDirectory: string;
  readonly outputDirectory: string;
}> {
  /**
   Names the built CLI is staged under, validated before any folder is made.
   */
  const stagedNames = stagedCommandNames({
    commandName: request.commandName,
    ...request.commandAliases === undefined ? {} : { commandAliases: request.commandAliases, },
    ...request.installInHome === undefined ? {} : { installInHome: request.installInHome, },
  },);
  /**
   Host input folder mounted read-only inside the container.
   */
  const inputDirectory = join(
    request.stagingDirectory,
    'input',
  );
  /**
   Host output folder mounted writable inside the container.
   */
  const outputDirectory = join(
    request.stagingDirectory,
    'output',
  );
  /**
   Input folder holding the staged command binary.
   */
  const binDirectory = join(
    inputDirectory,
    'bin',
  );
  await mkdir(
    binDirectory,
    { recursive: true, },
  );
  await mkdir(
    outputDirectory,
    { recursive: true, },
  );
  await copyFile(
    request.scenarioFilePath,
    join(
      inputDirectory,
      'scenario.ts',
    ),
  );
  await copyFile(
    request.recorderBundlePath,
    join(
      inputDirectory,
      'recorder.mjs',
    ),
  );
  /**
   Shell entry chosen by the scenario, bash when the field is absent.
   */
  const { shell: scenarioShell, } = request.scenario;
  /**
   Shell entry chosen by the scenario, bash when the field is absent.
   */
  const recordedShell = recordedShellOf(scenarioShell,);
  for (const startupFile of recordedShell.startupFiles) {
    /**
     Destination of one staged shell start file inside the input folder.
     */
    const startupPath = join(
      inputDirectory,
      startupFile.relativePath,
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- each start file is staged in declaration order.
    await mkdir(
      dirname(startupPath,),
      { recursive: true, },
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- writes the start file whose folder was just created.
    await writeFile(
      startupPath,
      startupFile.content,
      'utf8',
    );
  }
  if (request.installInHome === true) {
    await stageInstalledHomePackage({
      cliExecutablePath: request.cliExecutablePath,
      inputDirectory,
      ...request.stagePackageSource === undefined ? {} : { stagePackageSource: request.stagePackageSource, },
    },);
  }
  else {
    /**
     Staged CLI files made executable for the recorded command name and each alias.
     */
    for (const stagedName of stagedNames) {
      /**
       Staged path for one command name.
       */
      const stagedCli = join(
        binDirectory,
        stagedName,
      );
      // oxlint-disable-next-line eslint/no-await-in-loop -- each staged name is a copy of the same built CLI.
      await copyFile(
        request.cliExecutablePath,
        stagedCli,
      );
      // oxlint-disable-next-line eslint/no-await-in-loop -- each staged name is chmodded after its copy.
      await chmod(
        stagedCli,
        STAGED_COMMAND_MODE,
      );
    }
    await stageCliDependencies({
      cliExecutablePath: request.cliExecutablePath,
      binDirectory,
    },);
  }
  if (!stagedNames.includes(PROMPT_COMMAND_NAME,)) {
    /**
     Staged path of the prompt every recorded shell loads.
     */
    const stagedPrompt = join(
      binDirectory,
      PROMPT_COMMAND_NAME,
    );
    await copyFile(
      request.promptProgramPath ?? await builtProgramInCheckout({
        checkoutFilePath: request.recorderBundlePath,
        program: PROMPT_PROGRAM,
      },),
      stagedPrompt,
    );
    await chmod(
      stagedPrompt,
      STAGED_COMMAND_MODE,
    );
  }
  /**
   Sample files resolved on the host and staged for the in-container run.
   */
  const sampleFiles = await resolveScenarioSampleFiles({
    scenario: request.scenario,
    scenarioFilePath: request.scenarioFilePath,
  },);
  await writeSampleFilesManifest({
    inputDirectory,
    files: sampleFiles,
  },);
  return {
    inputDirectory,
    outputDirectory,
  };
}
