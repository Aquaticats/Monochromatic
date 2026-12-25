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
 Script file with the recipe's lines and the archive step, run by {@link remoteBuildScriptOf}
 as a process of its own with `set -eu` in force.

 @param program - source and recipe build lines of the program

 @param archivePath - guest path of the finished archive

 @param devToolsRoot - root folder the recipe installs the program under

 @param home - home folder of the build process

 @returns a POSIX shell script

 @example
 ```ts
 compiledProgramRecipeScriptOf({ program });
 ```
 */
export function compiledProgramRecipeScriptOf({
  archivePath,
  devToolsRoot,
  home,
  program,
}: {
  readonly archivePath?: string;
  readonly devToolsRoot?: string;
  readonly home?: string;
  readonly program: DevToolsCompiledProgramInput;
},): string {
  /**
   Guest path of the finished archive.
   */
  const chosenArchivePath = archivePath ?? compiledProgramArchivePathOf(program.name,);
  /**
   Folder the recipe installs the program under.
   */
  const chosenDevToolsRoot = devToolsRoot ?? DEV_TOOLS_ROOT;
  /**
   Home folder of the build process.
   */
  const chosenHome = home ?? '/root';
  /**
   Folder the recipe installs the program under.
   */
  const folder = program.name;
  return [
    'set -eu',
    `export HOME=${chosenHome}`,
    `mkdir --parents ${chosenDevToolsRoot}`,
    ...program.buildLines,
    `mkdir --parents ${dirname(chosenArchivePath,)}`,
    `tar --create --gzip --file ${chosenArchivePath} --directory ${chosenDevToolsRoot} ${folder}`,
    '',
  ].join('\n',);
}

/**
 Shell script that writes the recipe's lines into a script file of their own
 and runs that file as a process of its own with `set -eu` in force, keeping
 its output in a log file and tailing that log when it fails.

 @param program - source and recipe build lines of the program

 @param archivePath - guest path of the finished archive

 @param devToolsRoot - root folder the recipe installs the program under

 @param home - home folder of the build process

 @returns a POSIX shell script

 @example
 ```ts
 remoteBuildScriptOf({ program });
 ```
 */
export function remoteBuildScriptOf({
  archivePath,
  devToolsRoot,
  home,
  program,
}: {
  readonly archivePath?: string;
  readonly devToolsRoot?: string;
  readonly home?: string;
  readonly program: DevToolsCompiledProgramInput;
},): string {
  /**
   Home folder of the build process.
   */
  const chosenHome = home ?? '/root';
  /**
   Path of the recipe's own script file inside the build environment.
   */
  const recipePath = join(
    chosenHome,
    'mvm-compiled-recipe.sh',
  );
  /**
   Path of the build output log inside the build environment.
   */
  const logPath = join(
    chosenHome,
    'mvm-compiled-build.log',
  );
  /**
   The recipe script encoded so no line of it is read by the outer shell.
   */
  const encoded = Buffer.from(
    compiledProgramRecipeScriptOf({
      ...((archivePath === undefined) ? {} : { archivePath, }),
      ...((devToolsRoot === undefined) ? {} : { devToolsRoot, }),
      ...((home === undefined) ? {} : { home, }),
      program,
    },),
    'utf8',
  ).toString('base64',);
  return [
    'set -eu',
    `printf '%s' '${encoded}' | base64 --decode > ${recipePath}`,
    `build_log=${logPath}`,
    `sh ${recipePath} > "$build_log" 2>&1 || { tail --lines=200 "$build_log" >&2; exit 1; }`,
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
    started: Promise<void> | undefined;
    failure: unknown;
  } = {
    failure: undefined,
    started: undefined,
  };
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
  /**
   Failures each provider gave, in the order tried.
   */
  const failures: string[] = [];
  try {
    for (const provider of providers) {
      try {
        // oxlint-disable-next-line no-await-in-loop -- Beam's container is tried first, then the next provider
        await provider.create({
          baseImage,
          name,
          program,
        },);
      }
      catch (error: unknown) {
        /**
         This provider's create failure in words.
         */
        const reason = `${provider.name}: ${caughtValueText(error,)}`;
        rl.debug(reason,);
        failures.push(reason,);
        continue;
      }
      active = provider;
      try {
        // oxlint-disable-next-line no-await-in-loop -- one provider's build at a time
        await provider.build({
          baseImage,
          name,
          program,
          script,
          scriptPath,
        },);
        /**
         Bytes of the finished archive.
         */
        // oxlint-disable-next-line no-await-in-loop -- the same provider's fetch
        const bytes = await provider.fetch({
          name,
          program,
        },);
        // oxlint-disable-next-line no-await-in-loop -- write the archive before tearing down
        await writeFile(
          destinationPath,
          bytes,
        );
        // oxlint-disable-next-line no-await-in-loop -- destroy the provider that succeeded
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
        /**
         This provider's build or fetch failure in words.
         */
        const reason = `${provider.name}: ${caughtValueText(error,)}`;
        rl.debug(reason,);
        failures.push(reason,);
        // oxlint-disable-next-line no-await-in-loop -- destroy the failed provider's environment before the next
        await teardownOnce();
        if (teardown.failure !== undefined) {
          failures.push(`${provider.name} cleanup: ${caughtValueText(teardown.failure,)}`,);
        }
        active = undefined;
        teardown.started = undefined;
        teardown.failure = undefined;
      }
    }
    throw new Error(
      `no provider built ${program.name} ${program.release} (${key}), so the renewal waits for the next night and the image from before stays in use; ${failures.join('; ',)}`,
    );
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
  providers,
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
  const chosenProviders = providers ?? (await import('./dev-tools-compiled-program-build-providers.ts')).compiledProgramBuildProviders();
  await buildWithProviders({
    baseDir,
    destinationPath,
    key,
    program,
    providers: chosenProviders,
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
