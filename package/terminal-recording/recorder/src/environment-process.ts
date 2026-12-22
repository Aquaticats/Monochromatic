/**
 Starting Podman commands and staging the recording inputs.

 The system temporary directory is banned by repository lint rule
 `no-restricted-syntax/no-system-tmpdir`, so staging lives under the cache
 directory under `XDG_CACHE_HOME` or `~/.cache`, on the home mount that a
 rootless Podman service sees.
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
  homedir,
} from 'node:os';
import {
  join,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  environmentWithoutGithubToken,
} from './child-environment.ts';
import {
  stageCliDependencies,
} from './cli-dependencies.ts';
import {
  INVENTED_PROMPT,
  INVENTED_RUNTIME_DIRECTORY,
  STAGED_COMMAND_MODE,
  type EnvironmentRecordingRequest,
} from './environment-arguments.ts';
import {
  RecordingEnvironmentError,
} from './errors.ts';
import {
  stageInstalledHomePackage,
} from './installed-home-package.ts';
import {
  resolveScenarioSampleFiles,
  writeSampleFilesManifest,
} from './sample-files.ts';
import {
  stagedCommandNames,
} from './staged-command-names.ts';
import {
  stageSystemPaths,
} from './system-paths.ts';

/**
 Hexadecimal digits in a SHA-256 image digest.
 */
const SHA256_HEX_LENGTH = 64;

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
}: {
  readonly args: readonly string[];
  readonly podmanProgram?: string;
},): Promise<ProcessResult> {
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
  child.once(
    'error',
    function onError(error: unknown,): void {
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
      signal,
    ): void {
      if ((code === null) && (signal === null)) {
        outcome.reject(
          new RecordingEnvironmentError(`${podmanProgram} ended without a status`,),
        );
        return;
      }
      outcome.resolve({
        code: code ?? (-1),
        signal: signal ?? '',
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
 Resolves the image's digest-qualified reference for the cast header.

 @param image - image name or reference

 @returns `<image>@sha256:<digest>`

 @throws RecordingEnvironmentError when the image is missing or not inspectable

 @example
 ```ts
 const reference = await resolveImageReference(DEFAULT_RECORDING_IMAGE);
 ```
 */
export async function resolveImageReference(image: string,): Promise<string> {
  /**
   Result of inspecting the image.
   */
  const result = await runPodman({
    args: [
      'image',
      'inspect',
      '--format',
      '{{.Id}}',
      image,
    ],
  },);
  if (result.code !== 0) {
    /**
     Diagnostic text from the failed image inspection.
     */
    const detail = result.stderr
      .trim()
      || result.stdout
        .trim();
    throw new RecordingEnvironmentError(
      `cannot inspect recording image ${image}: ${detail}. Build it with pants --no-pantsd export-codegen //package/terminal-recording/recorder:image.build`,
    );
  }
  /**
   Raw image id reported by Podman, with or without the sha256 prefix.
   */
  const rawDigest = result.stdout
    .trim();
  /**
   Hexadecimal digest portion of the image id.
   */
  const hexDigest = rawDigest.startsWith('sha256:',)
    ? rawDigest.slice('sha256:'.length,)
    : rawDigest;
  /**
   Whether the digest is exactly one lowercase hexadecimal SHA-256 value.
   */
  const isHexDigest = (hexDigest.length === SHA256_HEX_LENGTH)
    && hexDigest.split('',)
      .every(function isHex(character,): boolean {
        return ((character >= '0') && (character <= '9'))
          || ((character >= 'a') && (character <= 'f'));
      },);
  if (!isHexDigest) {
    throw new RecordingEnvironmentError(
      `recording image ${image} reported an unexpected image id: ${rawDigest}`,
    );
  }
  return `${image}@sha256:${hexDigest}`;
}

/**
 Cache base the recorder stages files under.

 The cache directory under `XDG_CACHE_HOME` or `~/.cache` is on the home
 mount that a rootless Podman service sees, unlike a private worktree mount.

 @returns cache base folder path
 */
function recordingCacheBase(): string {
  /**
   Configured cache home, when set to a non-empty value.
   */
  const xdgCache = process.env
    .XDG_CACHE_HOME;
  if ((xdgCache !== undefined) && (xdgCache.length > 0))
    return xdgCache;
  return join(
    homedir(),
    '.cache',
  );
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
  const base = join(
    recordingCacheBase(),
    'monochromatic-dev',
    'terminal-recording',
  );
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
  await writeFile(
    join(
      inputDirectory,
      'recording-bashrc',
    ),
    `# Invented shell start-up for the recording: sets the invented prompt,\n# prepares the invented runtime folder, keeps shell history out of the\n# throwaway home, and sources a scenario's own ~/.bashrc when it has one.\nPS1='${INVENTED_PROMPT}'\nHISTFILE=\nif [[ -n "$XDG_RUNTIME_DIR" && ! -d "$XDG_RUNTIME_DIR" ]]; then\n  mkdir --parents -- "$XDG_RUNTIME_DIR"\n  chmod 700 -- "$XDG_RUNTIME_DIR"\nfi\nif [[ -f "$HOME/.bashrc" ]]; then\n  source "$HOME/.bashrc"\nfi\n`,
    'utf8',
  );
  if (request.installInHome === true) {
    await stageInstalledHomePackage({
      cliExecutablePath: request.cliExecutablePath,
      inputDirectory,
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
  /**
   System paths the scenario declared, when any.
   */
  const { systemPaths: declaredSystemPaths, } = request.scenario;
  await stageSystemPaths({
    inputDirectory,
    entries: declaredSystemPaths ?? [],
  },);
  return {
    inputDirectory,
    outputDirectory,
  };
}
