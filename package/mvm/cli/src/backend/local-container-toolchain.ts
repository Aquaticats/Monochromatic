/**
 Checking whether this workstation can run a container: Linux, and the `podman`
 command found on `PATH` or named by `MVM_PODMAN_COMMAND`.

 @module
 */

import {
  access,
  constants as fsConstants,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import { podmanCommand, } from './podman/config.ts';

//region Types

/**
 What the local container toolchain check answered.
 */
export type LocalContainerToolchainCheck = {
  /**
   Whether this workstation can run a container route now.
   */
  readonly usable: boolean;
  /**
   Platform the check ran for.
   */
  readonly platform: NodeJS.Platform;
  /**
   Whether Podman was found.
   */
  readonly podman: boolean;
  /**
   Sentence naming what is missing, empty when usable.
   */
  readonly reason: string;
};

/**
 Sources the local container toolchain check reads, injectable for tests.
 */
export type LocalContainerToolchainSources = {
  readonly platform?: NodeJS.Platform;
  readonly executableExists: (executable: string,) => Promise<boolean>;
};

//endregion Types

//region Helpers

/**
 Whether `path` is an executable file this user may run.

 @param path - candidate path

 @returns whether it exists and is executable

 @example
 ```ts
 await isExecutableFile('/usr/bin/podman');
 ```
 */
async function isExecutableFile(path: string,): Promise<boolean> {
  try {
    await access(
      path,
      fsConstants.X_OK,
    );
    return true;
  }
  catch (error: unknown) {
    if (!(Error.isError(error,)))
      throw error;
    return false;
  }
}

/**
 Whether an executable word resolves to a program this host can run.

 @param executable - executable word or absolute path

 @returns whether it exists

 @example
 ```ts
 await executableExists('podman');
 ```
 */
async function executableExists(executable: string,): Promise<boolean> {
  if (executable.includes('/',))
    return await isExecutableFile(executable,);
  /**
   Directories of `PATH`.
   */
  const directories = (process.env
    .PATH
    ?? '')
    .split(delimiter,)
    .filter(function isNamed(directory,) {
      return directory !== '';
    },);
  /**
   One lookup per directory.
   */
  const found = await Promise.all(directories.map(function hasTool(directory,) {
    return isExecutableFile(join(
      directory,
      executable,
    ),);
  },),);
  return found.includes(true,);
}

//endregion Helpers

//region Check

/**
 Checks whether this workstation can run a container through Podman.

 @param sources - sources to read, defaulting to this host's own

 @returns the check, naming what is missing when unusable

 @example
 ```ts
 const check = await checkLocalContainerToolchain();
 if (!check.usable) console.error(check.reason);
 ```
 */
export async function checkLocalContainerToolchain(
  sources: LocalContainerToolchainSources = {
    executableExists,
    platform: process.platform,
  },
): Promise<LocalContainerToolchainCheck> {
  /**
   Platform the check runs for.
   */
  const platform = sources.platform ?? process.platform;
  /**
   Executable word Podman is driven by.
   */
  const [executable,] = podmanCommand();
  /**
   Whether Podman exists.
   */
  const podman = await sources.executableExists(executable,);
  /**
   Missing pieces, in words.
   */
  const missing: string[] = [];
  if (platform !== 'linux')
    missing.push(`the platform is ${platform} and Podman runs only on Linux`);
  if (!podman)
    missing.push(`${executable} is not found`);
  return {
    platform,
    podman,
    reason: (missing.length === 0) ? '' : missing.join('; ',),
    usable: missing.length === 0,
  };
}

//endregion Check
