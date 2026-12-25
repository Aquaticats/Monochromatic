/**
 Building one compiled dev-tools program inside a container whose base is the
 target image's own base: Beam's container sandbox first, and a Google Cloud
 machine running Podman when Beam refuses.

 The build steps are the recipe's own package install and Git or OpenSSH build
 lines, then an archive of the installed prefix. The machine or container is
 removed on success, on failure and on SIGINT or SIGTERM.

 @module
 */

import { randomBytes, } from 'node:crypto';
import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { dirname, join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import nanoSpawn from 'nano-spawn';

import { beamBaseImageId, } from './backend/beam-container/cachyos-plain-image.ts';
import { beamContainerCreateFromImageId, } from './backend/beam-container/create.ts';
import {
  beamContainerExec,
  beamContainerPull,
} from './backend/beam-container/exec.ts';
import { beamContainerDestroy, } from './backend/beam-container/lifecycle.ts';
import { gcloudCreate, } from './backend/gcloud/create.ts';
import { gcloudDestroy, } from './backend/gcloud/destroy-and-list.ts';
import { gcloudPull, gcloudPush, } from './backend/gcloud/scp.ts';
import { gcloudExec, } from './backend/gcloud/ssh.ts';
import type { BackendKind, } from './backend/types.ts';
import { machineMayStillStandSentence, } from './machine-may-still-stand.ts';
import {
  COMPILED_PROGRAM_BUILDER_ENV,
  COMPILED_PROGRAMS,
  compiledProgramsRoot,
  type CompiledProgramBuilder,
  type DevToolsCompiledProgramInput,
} from './dev-tools-compiled-program-key.ts';
import {
  DEV_TOOLS_ROOT,
} from './dev-tools-recipe-paths.ts';

//region Constants

/**
 Logger root for this module.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Virtual CPUs each build container or machine gets, so a whole Git or OpenSSH
 build finishes in the least price times time.
 */
const BUILD_VCPUS = 8;

/**
 Memory in gibibytes each build container or machine gets.
 */
const BUILD_MEMORY_GIB = 8;

/**
 Random bytes in a build machine name suffix.
 */
const NAME_RANDOM_BYTES = 4;

//endregion Constants

//region Build steps

/**
 The archive path inside the build container for one program.

 @param program - program being built

 @returns absolute guest path of the finished archive

 @example
 ```ts
 compiledProgramArchivePathOf('git'); // '/root/mvm-compiled-git.tar.gz'
 ```
 */
export function compiledProgramArchivePathOf(
  program: DevToolsCompiledProgramInput['name'],
): string {
  return COMPILED_PROGRAMS[program].archivePath;
}

/**
 The container image reference of the base one compiled program's archive must
 fit: the target image's own base, including the CachyOS x86-64 processor
 level when the target is CachyOS.

 @param base - base word bound into the cache key

 @returns full container image reference

 @example
 ```ts
 compiledProgramBuildImageOf('cachyos-v4'); // 'docker.io/cachyos/cachyos-v4:latest'
 ```
 */
export function compiledProgramBuildImageOf(base: string,): string {
  if (base.startsWith('cachyos-v4',)) return 'docker.io/cachyos/cachyos-v4:latest';
  if (base.startsWith('cachyos-v3',)) return 'docker.io/cachyos/cachyos-v3:latest';
  if (base.startsWith('cachyos',)) return 'docker.io/cachyos/cachyos:latest';
  return 'docker.io/library/ubuntu:24.04';
}

/**
 Shell script that runs one program's recipe build steps inside a container of
 the target base and archives the installed prefix.

 @param program - source and recipe build lines of the program

 @returns a POSIX shell script

 @example
 ```ts
 remoteBuildScriptOf({ program });
 ```
 */
export function remoteBuildScriptOf({ program }: {
  readonly program: DevToolsCompiledProgramInput;
},): string {
  /**
   Guest path of the finished archive.
   */
  const archivePath = compiledProgramArchivePathOf(program.name,);
  /**
   Folder the recipe installs the program under.
   */
  const folder = program.name;
  return [
    'set -eu',
    'export HOME=/root',
    `mkdir --parents ${DEV_TOOLS_ROOT}`,
    ...program.buildLines,
    `mkdir --parents ${dirname(archivePath,)}`,
    `tar --create --gzip --file ${archivePath} --directory ${DEV_TOOLS_ROOT} ${folder}`,
    '',
  ].join('\n',);
}

//endregion Build steps

//region Providers

/**
 One provider that makes a build container or machine, runs the build script,
 fetches the finished archive and destroys it.
 */
export type CompiledProgramBuildProvider = {
  /**
   Backend kind named in a machine-may-still-stand sentence.
   */
  readonly kind: BackendKind;
  /**
   Provider word for failure messages.
   */
  readonly name: string;
  /**
   Makes a fresh container or machine of the exact base image.
   */
  readonly create: (input: {
    readonly baseImage: string;
    readonly name: string;
    readonly program: DevToolsCompiledProgramInput;
  },) => Promise<void>;
  /**
   Runs the build script inside the base container and leaves the archive at
   the program's archive path.
   */
  readonly build: (input: {
    readonly baseImage: string;
    readonly name: string;
    readonly program: DevToolsCompiledProgramInput;
    readonly script: string;
    readonly scriptPath: string;
  },) => Promise<void>;
  /**
   Fetches the finished archive bytes.
   */
  readonly fetch: (input: {
    readonly name: string;
    readonly program: DevToolsCompiledProgramInput;
  },) => Promise<Buffer>;
  /**
   Destroys the container or machine and answers only when it is gone.
   */
  readonly destroy: (input: { readonly name: string; },) => Promise<void>;
};

/**
 Fails when a command run in a build container or machine ended nonzero.

 @param answer - exit code and both streams of the command

 @param program - program being built

 @param provider - provider whose command ran

 @throws Error naming the failed program and the command's error output
 */
function assertBuildCommandSucceeded({
  answer,
  program,
  provider,
}: {
  readonly answer: {
    readonly exitCode: number;
    readonly stderr: string;
    readonly stdout: string;
  };
  readonly program: DevToolsCompiledProgramInput;
  readonly provider: string;
},): void {
  if (answer.exitCode === 0)
    return;
  /**
   The command's own error output, trimmed.
   */
  const said = `${answer.stderr}${answer.stdout}`.trim();
  throw new Error(
    `${provider} could not build ${program.name} ${program.release}: the build command exited ${String(answer.exitCode,)}${(said === '') ? '' : `: ${said}`}`,
  );
}

/**
 The Beam container provider: builds the action's base image at Beam, makes a
 sandbox from it, runs the script, pulls the archive with `beam container cp`,
 and stops the sandbox.
 */
const beamContainerBuildProvider: CompiledProgramBuildProvider = {
  kind: 'beam-container',
  name: 'beam-container',
  async create({
    baseImage,
    name,
    program,
  },) {
    /**
     Beam's ID of an image of the exact base image reference.
     */
    const imageId = await beamBaseImageId({ baseImage, },);
    await beamContainerCreateFromImageId({
      forOneCommand: true,
      imageId,
      memoryGiB: BUILD_MEMORY_GIB,
      name,
      vcpus: BUILD_VCPUS,
    },);
    tagged({
      tag: 'beamContainerBuildProvider.create',
      l,
    },)
      .info(`building ${program.name} ${program.release} in a Beam container of ${baseImage}`,);
  },
  async build({
    name,
    program,
    script,
  },) {
    /**
     Script encoded so the command line names no compiler word.
     */
    const encoded = Buffer.from(
      script,
      'utf8',
    ).toString('base64',);
    /**
     What the sandbox's build command answered.
     */
    const answer = await beamContainerExec({
      name,
      words: [
        'sh',
        '-c',
        `printf '%s' '${encoded}' | base64 --decode | sh -`,
      ],
    },);
    assertBuildCommandSucceeded({
      answer,
      program,
      provider: beamContainerBuildProvider.name,
    },);
  },
  async fetch({
    name,
    program,
  },) {
    return await beamContainerPull({
      guestPath: compiledProgramArchivePathOf(program.name,),
      name,
    },);
  },
  async destroy({ name, },) {
    await beamContainerDestroy({ word: name, },);
  },
};

/**
 Script a Google Cloud machine runs before its build container to install
 Podman when it is missing.
 */
const INSTALL_PODMAN_SCRIPT = [
  'set -eu',
  'if ! command -v podman >/dev/null 2>&1; then',
  '  sudo --non-interactive -- apt-get --option Acquire::Retries=2 update -qq',
  '  sudo --non-interactive -- env DEBIAN_FRONTEND=noninteractive apt-get --option Acquire::Retries=2 --yes --no-install-recommends install podman >/dev/null',
  'fi',
].join('\n',);

/**
 The Google Cloud machine with Podman fallback provider: makes a Google Cloud
 machine, pushes the build script, runs it in a Podman container of the exact
 base image, copies the archive out with `podman cp`, pulls it with
 `gcloudPull`, and destroys the machine.
 */
const gcloudPodmanBuildProvider: CompiledProgramBuildProvider = {
  kind: 'gcloud',
  name: 'gcloud machine with podman',
  async create({
    name,
    program,
  },) {
    await gcloudCreate({
      forOneCommand: true,
      memoryGiB: BUILD_MEMORY_GIB,
      name,
      vcpus: BUILD_VCPUS,
    },);
    /**
     What installing Podman answered.
     */
    const installed = await gcloudExec({
      name,
      words: [
        'sh',
        '-c',
        INSTALL_PODMAN_SCRIPT,
      ],
    },);
    assertBuildCommandSucceeded({
      answer: installed,
      program,
      provider: gcloudPodmanBuildProvider.name,
    },);
    tagged({
      tag: 'gcloudPodmanBuildProvider.create',
      l,
    },)
      .info(`building ${program.name} ${program.release} in a Podman container on a Google Cloud machine`,);
  },
  async build({
    baseImage,
    name,
    program,
    scriptPath,
  },) {
    await gcloudPush({
      guestPath: '/home/ubuntu/mvm-compiled-build.sh',
      hostPath: scriptPath,
      name,
    },);
    /**
     Name of the Podman container the build runs in, kept so its archive can be
     copied out before the machine ends.
     */
    const containerName = 'mvm-compiled-build';
    /**
     What running the build container answered.
     */
    const ran = await gcloudExec({
      name,
      words: [
        'sudo',
        '--non-interactive',
        '--',
        'podman',
        'run',
        '--name',
        containerName,
        '--volume',
        '/home/ubuntu/mvm-compiled-build.sh:/mvm-compiled-build.sh:ro',
        baseImage,
        'sh',
        '/mvm-compiled-build.sh',
      ],
    },);
    assertBuildCommandSucceeded({
      answer: ran,
      program,
      provider: gcloudPodmanBuildProvider.name,
    },);
    /**
     Copies the archive from the container into the login account's home.
     */
    const copyScript = [
      'set -eu',
      'mkdir --parents /home/ubuntu/mvm-compiled-out',
      `podman cp ${containerName}:${compiledProgramArchivePathOf(program.name,)} /home/ubuntu/mvm-compiled-out/archive.tar.gz`,
      'chmod --recursive a+rX /home/ubuntu/mvm-compiled-out',
    ].join('\n',);
    /**
     What copying the archive out answered.
     */
    const copied = await gcloudExec({
      name,
      words: [
        'sudo',
        '--non-interactive',
        '--',
        'sh',
        '-c',
        copyScript,
      ],
    },);
    assertBuildCommandSucceeded({
      answer: copied,
      program,
      provider: gcloudPodmanBuildProvider.name,
    },);
  },
  async fetch({ name, },) {
    return await gcloudPull({
      guestPath: '/home/ubuntu/mvm-compiled-out/archive.tar.gz',
      name,
    },);
  },
  async destroy({ name, },) {
    await gcloudDestroy({ word: name, },);
  },
};

//endregion Providers

//region Rented machine

/**
 Builds one program in a container or machine, trying each provider in order
 until one creates a build environment, and removing it however the build ends.

 @param baseDir - folder temporary build files live under

 @param destinationPath - path the finished archive is written to

 @param key - cache key of the program

 @param program - source and build steps the archive is made from

 @param providers - providers to try, Beam's container first by default

 @returns bytes of the finished archive

 @throws Error when no provider creates a build environment, the build fails or the archive cannot be fetched

 @example
 ```ts
 await buildWithProviders({ baseDir: '/cache', destinationPath: '/cache/git.tar.gz', key, program, providers });
 ```
 */
async function buildWithProviders({
  baseDir,
  destinationPath,
  key,
  program,
  providers,
}: {
  readonly baseDir: string;
  readonly destinationPath: string;
  readonly key: string;
  readonly program: DevToolsCompiledProgramInput;
  readonly providers: readonly CompiledProgramBuildProvider[];
},): Promise<Buffer> {
  /**
   Logger scoped to this build.
   */
  const rl = tagged({
    tag: buildWithProviders.name,
    l,
  },);
  /**
   Base image reference the build container starts from.
   */
  const baseImage = compiledProgramBuildImageOf(program.base,);
  /**
   Random suffix keeping concurrent build names apart.
   */
  const suffix = randomBytes(NAME_RANDOM_BYTES,)
    .toString('hex',);
  /**
   Name the container or machine carries.
   */
  const name = `compiled-${program.name}-${suffix}`;
  await mkdir(baseDir, { recursive: true, },);
  /**
   Temporary folder holding the pushed build script.
   */
  const workDir = await mkdtemp(join(
    baseDir,
    'compiled-program-build-',
  ),);
  /**
   Removes the temporary build folder when this scope ends.
   */
  await using _workCleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        workDir,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
  /**
   Path of the build script pushed to a fallback machine.
   */
  const scriptPath = join(
    workDir,
    'build.sh',
  );
  await writeFile(
    scriptPath,
    remoteBuildScriptOf({ program, },),
  );
  /**
   Script text run inside the base container.
   */
  const script = await readFile(
    scriptPath,
    'utf8',
  );
  /**
   Provider that created the environment, when one did.
   */
  let active: CompiledProgramBuildProvider | undefined;
  /**
   The one teardown of this build, shared by the guard, the signal handler and
   the normal path.
   */
  const teardown: {
    started?: Promise<void>;
    failure?: unknown;
  } = {};
  /**
   Removes the build container or machine, saying on standard error when it
   could not be confirmed gone, and never re-throwing.
   */
  async function cleanup(): Promise<void> {
    if (active === undefined)
      return;
    try {
      await active.destroy({ name, },);
    }
    catch (error: unknown) {
      rl.info(`cleanup failed for ${name}: ${caughtValueText(error,)}`,);
      // Exact terminal output: a machine that may still stand is what a person has to act on.
      process.stderr
        .write(`${machineMayStillStandSentence({
          kind: active.kind,
          name,
        },)}\n`,);
      teardown.failure = error;
    }
  }
  /**
   Starts this build's one teardown, or answers the one already running.
   */
  function teardownOnce(): Promise<void> {
    teardown.started ??= cleanup();
    return teardown.started;
  }
  /**
   Signal handler that removes the build environment and ends the process.
   *
   @param signal - signal name (`SIGINT` or `SIGTERM`)
   */
  function onSignal(signal: NodeJS.Signals,): void {
    rl.info(`received ${signal}, cleaning up...`,);
    detachSignals(onSignal,);
    void (async function cleanUpThenReraise(): Promise<void> {
      await teardownOnce();
      process.kill(
        process.pid,
        signal,
      );
    })();
  }
  process.on(
    'SIGINT',
    onSignal,
  );
  process.on(
    'SIGTERM',
    onSignal,
  );
  /**
   Disposable guard that detaches the signal handlers and removes the build
   environment on scope exit.
   */
  await using _guard = {
    async [Symbol.asyncDispose](): Promise<void> {
      detachSignals(onSignal,);
      await teardownOnce();
    },
  };
  try {
    /**
     Failures the providers gave while creating an environment, in the order tried.
     */
    const failures: string[] = [];
    for (const provider of providers) {
      try {
        // oxlint-disable-next-line no-await-in-loop -- Beam's container is tried first, then the next provider
        await provider.create({
          baseImage,
          name,
          program,
        },);
        active = provider;
        break;
      }
      catch (error: unknown) {
        /**
         This provider's create failure in words.
         */
        const reason = `${provider.name}: ${caughtValueText(error,)}`;
        rl.debug(reason,);
        failures.push(reason,);
      }
    }
    if (active === undefined) {
      throw new Error(
        `no provider built ${program.name} ${program.release} (${key}), so the renewal waits for the next night and the image from before stays in use; ${failures.join('; ',)}`,
      );
    }
    await active.build({
      baseImage,
      name,
      program,
      script,
      scriptPath,
    },);
    /**
     Bytes of the finished archive.
     */
    const bytes = await active.fetch({
      name,
      program,
    },);
    await writeFile(
      destinationPath,
      bytes,
    );
    await teardownOnce();
    if (teardown.failure !== undefined) {
      throw new Error(
        `the build of ${program.name} ${program.release} finished but its environment could not be destroyed: ${caughtValueText(teardown.failure,)}`,
        { cause: teardown.failure, },
      );
    }
    return bytes;
  }
  catch (error: unknown) {
    await teardownOnce();
    throw error;
  }
}

/**
 Removes the listeners an ephemeral build registered for the two signals an
 interruption arrives as.

 @param listener - handler one build registered for both signals
 */
function detachSignals(listener: (signal: NodeJS.Signals,) => void,): void {
  process.removeListener(
    'SIGINT',
    listener,
  );
  process.removeListener(
    'SIGTERM',
    listener,
  );
}

/**
 The providers a build tries, in order: Beam's container sandbox, then a Google
 Cloud machine with Podman.

 @returns build providers in the order tried

 @example
 ```ts
 const providers = compiledProgramBuildProviders();
 ```
 */
export function compiledProgramBuildProviders(): readonly CompiledProgramBuildProvider[] {
  return [
    beamContainerBuildProvider,
    gcloudPodmanBuildProvider,
  ];
}

/**
 Builds one program in a container of the target base: Beam's container
 sandbox first, a Google Cloud machine with Podman when Beam refuses, writing
 the finished archive to `destinationPath`.

 @param baseDir - folder temporary build files live under

 @param destinationPath - path the finished archive is written to

 @param key - cache key of the program

 @param program - source and build steps the archive is made from

 @param providers - providers to try, Beam's container first by default

 @throws Error when both providers refuse or the archive cannot be fetched

 @example
 ```ts
 await buildOnRentedMachine({ destinationPath: '/cache/git.tar.gz', key, program });
 ```
 */
export async function buildOnRentedMachine({
  baseDir = compiledProgramsRoot(),
  destinationPath,
  key,
  program,
  providers = compiledProgramBuildProviders(),
}: {
  readonly baseDir?: string;
  readonly destinationPath: string;
  readonly key: string;
  readonly program: DevToolsCompiledProgramInput;
  readonly providers?: readonly CompiledProgramBuildProvider[];
},): Promise<void> {
  await mkdir(
    dirname(destinationPath,),
    { recursive: true, },
  );
  await buildWithProviders({
    baseDir,
    destinationPath,
    key,
    program,
    providers,
  },);
}

/**
 Builds one archive through the test stand-in named in the environment, when
 one stands, or in a rented container otherwise.

 @returns builder function for the cache check

 @example
 ```ts
 const builder = builderOfEnvironment();
 ```
 */
export function builderOfEnvironment(): CompiledProgramBuilder {
  /**
   Stand-in command words from the environment, empty when unset.
   */
  const configured = process.env[COMPILED_PROGRAM_BUILDER_ENV] ?? '';
  if (configured !== '') {
    /**
     Parsed command words, checked to be a non-empty string array.
     */
    const parsed: unknown = JSON.parse(configured,);
    if ((!Array.isArray(parsed,)) || (parsed.length === 0)
      || (!parsed.every(function isText(word,) {
        return (typeof word) === 'string';
      },))) {
      throw new Error(`${COMPILED_PROGRAM_BUILDER_ENV} must name a JSON array of non-empty command strings`,);
    }
    /**
     Checked command words.
     */
    const words: readonly string[] = parsed;
    return async function runStandIn({
      destinationPath,
      key,
      program,
    },): Promise<void> {
      await nanoSpawn(
        words[0] ?? '',
        [
          ...words.slice(1,),
          program.name,
          key,
          program.release,
          program.url,
          program.sha256,
          destinationPath,
        ],
      );
    };
  }
  return async function runRemote({
    destinationPath,
    key,
    program,
  },): Promise<void> {
    await buildOnRentedMachine({
      destinationPath,
      key,
      program,
    },);
  };
}

//endregion Rented machine
