/**
 Entry points that build one compiled dev-tools program on a rented machine or
 through the test stand-in named in the environment.

 @module
 */

import { mkdir, } from 'node:fs/promises';
import { dirname, } from 'node:path';

import nanoSpawn from 'nano-spawn';

import type { CompiledProgramBuildProvider, } from './dev-tools-compiled-program-build-providers.ts';
import { buildWithProviders, } from './dev-tools-compiled-program-build.ts';
import {
  COMPILED_PROGRAM_BUILDER_ENV,
  compiledProgramsRoot,
  type CompiledProgramBuilder,
  type DevToolsCompiledProgramInput,
} from './dev-tools-compiled-program-key.ts';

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
