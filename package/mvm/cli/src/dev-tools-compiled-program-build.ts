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
import {
  dirname,
  join,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import nanoSpawn from 'nano-spawn';

import type { BackendKind, } from './backend/types.ts';
import { machineMayStillStandSentence, } from './machine-may-still-stand.ts';
import type { CompiledProgramBuildProvider, } from './dev-tools-compiled-program-build-providers.ts';
import {
  COMPILED_PROGRAM_BUILD_LOG_PATH,
  compiledProgramBuildImageOf,
  remoteBuildScriptOf,
} from './dev-tools-compiled-program-build-script.ts';
import {
  COMPILED_PROGRAM_BUILDER_ENV,
  compiledProgramsRoot,
  type CompiledProgramBuilder,
  type DevToolsCompiledProgramInput,
} from './dev-tools-compiled-program-key.ts';

//region Constants

/**
 Logger root for this module.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Random bytes in a build machine name suffix.
 */
const NAME_RANDOM_BYTES = 4;

/**
 Environment variable overriding the bound on one provider's build attempt, in
 milliseconds, for a test; invalid or non-positive values keep the default.
 */
export const COMPILED_PROGRAM_BUILD_TIMEOUT_ENV = 'MVM_DEV_TOOLS_COMPILED_PROGRAM_BUILD_TIMEOUT_MS';

/**
 Longest one provider's create, build and fetch may take together before the
 build of that program ends, in milliseconds.

 Measured from both daily units' journals: the completed compiled builds took
 145.1 s at most from `building` to `keeping the compiled` and up to 48.8 s
 before it for the machine's create, so 193.9 s for the longest whole attempt;
 15 minutes leaves about four and a half times that.
 */
const COMPILED_PROGRAM_BUILD_TIMEOUT_MS = 900_000;

//endregion Constants

/**
 The bound on one provider's build attempt, from the environment when a test
 names a positive value.

 @returns milliseconds the attempt may take
 */
export function compiledProgramBuildTimeoutMs(): number {
  const configured = Math.trunc(Number(process.env[COMPILED_PROGRAM_BUILD_TIMEOUT_ENV] ?? '',),);
  return ((Number.isFinite(configured,)) && (configured > 0)) ? configured : COMPILED_PROGRAM_BUILD_TIMEOUT_MS;
}

/**
 A compiled program's build attempt on one provider that did not finish within
 its bound.
 */
class CompiledProgramBuildTimeoutError extends Error {
  constructor(message: string,) {
    super(message,);
    this.name = 'CompiledProgramBuildTimeoutError';
  }
}

/**
 Waits for one provider step no longer than the attempt's deadline.

 @param promise - step to wait for

 @param deadlineAt - moment the attempt's bound ends

 @param message - sentence of the timeout error

 @returns what the step answered

 @throws {@link CompiledProgramBuildTimeoutError} when the bound passed first
 */
async function withinBuildBound<Answer>({
  deadlineAt,
  message,
  promise,
}: {
  readonly deadlineAt: number;
  readonly message: string;
  readonly promise: Promise<Answer>;
},): Promise<Answer> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const bound = new Promise<never>(function boundRejects(_resolve, reject,) {
    timer = setTimeout(
      function expire() {
        reject(new CompiledProgramBuildTimeoutError(message,),);
      },
      Math.max(0, deadlineAt - Date.now(),),
    );
  },);
  try {
    return await Promise.race([promise, bound,],);
  }
  finally {
    if (timer !== undefined)
      clearTimeout(timer,);
  }
}

/**
 Sentence naming which program's build passed its bound and where its last
 output lies.

 @param provider - provider whose machine ran the build

 @param program - program being built

 @param timeoutMs - the bound that passed

 @returns the timeout error message
 */
function buildTimeoutMessage({
  program,
  provider,
  timeoutMs,
}: {
  readonly program: DevToolsCompiledProgramInput;
  readonly provider: CompiledProgramBuildProvider;
  readonly timeoutMs: number;
},): string {
  return `the build of ${program.name} ${program.release} on ${provider.name} did not finish within ${String(timeoutMs,)} ms; its last output is in ${COMPILED_PROGRAM_BUILD_LOG_PATH} inside the build container, and its machine is destroyed`;
}

export {
  COMPILED_PROGRAM_BUILD_LOG_PATH,
  compiledProgramArchivePathOf,
  compiledProgramBuildImageOf,
  compiledProgramRecipeScriptOf,
  remoteBuildScriptOf,
} from './dev-tools-compiled-program-build-script.ts';
export type { CompiledProgramBuildProvider, } from './dev-tools-compiled-program-build-providers.ts';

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
  await mkdir(
    baseDir,
    { recursive: true, },
  );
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
  const state: { active?: CompiledProgramBuildProvider; } = {};
  /**
   The one teardown of this build, shared by the guard, the signal handler and
   the normal path.
   */
  const teardown: {
    started?: Promise<void>;
    failure?: unknown;
  } = {};
  /**
   Signal that asked this build to stop, absent until one arrives.
   */
  const stopping: { signal?: NodeJS.Signals; } = {};
  /**
   Removes the build container or machine, saying on standard error when it
   could not be confirmed gone, and never re-throwing. A destroy the provider
   refused once is asked for once more.
   */
  async function cleanup(): Promise<void> {
    if (state.active === undefined)
      return;
    /**
     Provider whose environment this cleanup removes.
     */
    const { active, } = state;
    try {
      try {
        await active.destroy({ name, },);
      }
      catch (first: unknown) {
        rl.debug(`the destroy of ${name} was refused once, asking again: ${caughtValueText(first,)}`,);
        await active.destroy({ name, },);
      }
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

   @param signal - signal name (`SIGINT` or `SIGTERM`)
   */
  function onSignal(signal: NodeJS.Signals,): void {
    if (stopping.signal !== undefined)
      return;
    stopping.signal = signal;
    rl.info(`received ${signal}, cleaning up...`,);
    void (async function cleanUpThenReraise(): Promise<void> {
      await teardownOnce();
      detachSignals(onSignal,);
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
  /**
   Bound of each provider's attempt on this program.
   */
  const timeoutMs = compiledProgramBuildTimeoutMs();
  try {
    for (const provider of providers) {
      /**
       Moment this provider's attempt passes its bound.
       */
      const deadlineAt = Date.now() + timeoutMs;
      state.active = provider;
      try {
        // oxlint-disable-next-line no-await-in-loop -- Beam's container is tried first, then the next provider
        await withinBuildBound({
          deadlineAt,
          message: buildTimeoutMessage({ program, provider, timeoutMs, },),
          promise: provider.create({
            baseImage,
            name,
            program,
          },),
        },);
      }
      catch (error: unknown) {
        /**
         This provider's create failure in words.
         */
        const reason = `${provider.name}: ${caughtValueText(error,)}`;
        rl.debug(reason,);
        failures.push(reason,);
        if ((stopping.signal !== undefined) || (error instanceof CompiledProgramBuildTimeoutError)) {
          // oxlint-disable-next-line no-await-in-loop -- destroy whatever the interrupted create made
          await teardownOnce();
          throw error;
        }
        delete state.active;
        continue;
      }
      try {
        // oxlint-disable-next-line no-await-in-loop -- one provider's build at a time
        await withinBuildBound({
          deadlineAt,
          message: buildTimeoutMessage({ program, provider, timeoutMs, },),
          promise: provider.build({
            baseImage,
            name,
            program,
            script,
            scriptPath,
          },),
        },);
        /**
         Bytes of the finished archive.
         */
        // oxlint-disable-next-line no-await-in-loop -- the same provider's fetch
        const bytes = await withinBuildBound({
          deadlineAt,
          message: buildTimeoutMessage({ program, provider, timeoutMs, },),
          promise: provider.fetch({
            name,
            program,
          },),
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
        if ((stopping.signal !== undefined) || (error instanceof CompiledProgramBuildTimeoutError)) {
          throw error;
        }
        delete state.active;
        delete teardown.started;
        delete teardown.failure;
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
  /**
   Providers this build tries, the environment's stand-ins when the caller injected none.
   */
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
