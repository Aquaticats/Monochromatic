/**
 Checking and keeping the finished archives of the two programs the dev-tools
 recipe compiles (Git and OpenSSH).

 A cache hit verifies the recorded sha256 before use. A miss calls the builder
 (a rented machine by default) and stores the archive and its sha256 under the
 key of its base and source. A failed build leaves the cache, and any standing
 image, untouched.

 @module
 */

import {
  mkdir,
  readFile,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { builderOfEnvironment, } from './dev-tools-compiled-program-build.ts';
import { pruneOlderKeysOf, } from './dev-tools-compiled-program-prune.ts';
import {
  COMPILED_PROGRAMS,
  compiledProgramFolderOf,
  compiledProgramKey,
  compiledProgramsRoot,
  devToolsCompiledBaseOf,
  type CompiledProgramBuilder,
  type CompiledProgramName,
  type CompiledProgramRecipeEntries,
  type CompiledProgramRecipeEntry,
  type DevToolsCompiledFile,
  type DevToolsCompiledProgram,
  type DevToolsCompiledProgramInput,
} from './dev-tools-compiled-program-key.ts';
import type { DevToolsRecipePins, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-pins.ts';
import { compiledProgramBuildLinesOf, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-compiled-program-build-lines.ts';
import { fileDigest, } from './verify-image-download.ts';

export {
  COMPILED_PROGRAM_BUILDER_ENV,
  COMPILED_PROGRAM_BUILD_VERSION,
  COMPILED_PROGRAM_DELIVERY_FILES,
  COMPILED_PROGRAM_GUEST_DIR,
  COMPILED_PROGRAMS,
  compiledBaseOfCachyosFileName,
  compiledBaseOfCachyosImage,
  compiledProgramFolderOf,
  compiledProgramKey,
  compiledProgramsRoot,
  compiledSystemOfBase,
  devToolsCompiledBaseOf,
  type CompiledProgramBuilder,
  type CompiledProgramName,
  type CompiledProgramRecipeEntries,
  type CompiledProgramRecipeEntry,
  type DevToolsCompiledFile,
  type DevToolsCompiledProgram,
  type DevToolsCompiledProgramInput,
} from './dev-tools-compiled-program-key.ts';
export {
  COMPILED_PROGRAM_BUILD_TIMEOUT_ENV,
  COMPILED_PROGRAM_BUILD_LOG_PATH,
  buildOnRentedMachine,
  compiledProgramArchivePathOf,
  compiledProgramBuildTimeoutMs,
  compiledProgramBuildImageOf,
  remoteBuildScriptOf,
  type CompiledProgramBuildProvider,
} from './dev-tools-compiled-program-build.ts';
export {
  COMPILED_PROGRAM_OLDER_KEEP_MS,
  pruneOlderKeysOf,
} from './dev-tools-compiled-program-prune.ts';

//region Constants

/**
 Logger root for this module.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Sentinel saying no standing archive matched its recorded sha256.
 */
const NO_MATCHING_ARCHIVE: unique symbol = Symbol('no standing compiled archive matches its recorded sha256',);

//endregion Constants

//region Checking and keeping one archive

/**
 Reads a standing archive when its bytes match the recorded sha256.

 @param archivePath - absolute archive path

 @param checksumPath - path holding the recorded sha256

 @returns the matching sha256, or {@link NO_MATCHING_ARCHIVE} when absent, unreadable or different

 @example
 ```ts
 const sha256 = await matchingArchiveDigest({ archivePath, checksumPath });
 ```
 */
async function matchingArchiveDigest({
  archivePath,
  checksumPath,
}: {
  readonly archivePath: string;
  readonly checksumPath: string;
},): Promise<string | typeof NO_MATCHING_ARCHIVE> {
  try {
    /**
     Recorded checksum, trimmed.
     */
    const recorded = (await readFile(
      checksumPath,
      'utf8',
    )).trim();
    /**
     Actual checksum of the cached bytes.
     */
    const actual = await fileDigest({
      algorithm: 'sha256',
      path: archivePath,
    },);
    if ((recorded !== '') && (recorded === actual))
      return actual;
    return NO_MATCHING_ARCHIVE;
  }
  catch (error: unknown) {
    // A cache entry that is absent or unreadable is a miss, not a failure.
    tagged({
      tag: matchingArchiveDigest.name,
      l,
    },)
      .debug(`no readable compiled archive stands at ${archivePath}: ${caughtValueText(error,)}`,);
    return NO_MATCHING_ARCHIVE;
  }
}

/**
 Builds one archive at a temporary path, checks its digest and publishes it
 with its sha256 file.

 @param builder - archive builder

 @param archivePath - final archive path

 @param checksumPath - final checksum path

 @param key - cache key

 @param program - source the archive is made from

 @returns sha256 of the published archive

 @throws Error when the builder fails or the finished archive cannot be read

 @example
 ```ts
 await publishBuiltArchive({ builder, archivePath, checksumPath, key, program });
 ```
 */
async function publishBuiltArchive({
  archivePath,
  builder,
  checksumPath,
  key,
  program,
}: {
  readonly archivePath: string;
  readonly builder: CompiledProgramBuilder;
  readonly checksumPath: string;
  readonly key: string;
  readonly program: DevToolsCompiledProgramInput;
},): Promise<string> {
  /**
   Temporary path the builder writes the finished archive to.
   */
  const temporaryPath = `${archivePath}.build-${String(process.pid,)}`;
  try {
    await builder({
      destinationPath: temporaryPath,
      key,
      program,
    },);
    /**
     Sha256 of the finished archive.
     */
    const sha256 = await fileDigest({
      algorithm: 'sha256',
      path: temporaryPath,
    },);
    await rename(
      temporaryPath,
      archivePath,
    );
    await writeFile(
      checksumPath,
      `${sha256}\n`,
    );
    return sha256;
  }
  catch (error: unknown) {
    await rm(
      temporaryPath,
      { force: true, },
    );
    throw error;
  }
}

/**
 Ensures one compiled program's finished archive stands in the cache, verified
 against its recorded sha256, building it on a rented machine only when absent.

 @param builder - archive builder, the environment stand-in or a rented machine when absent

 @param cacheDir - root folder archives live under

 @param program - source and base the archive is made from

 @returns the cached archive and its checksum

 @throws Error when the archive cannot be built

 @example
 ```ts
 const git = await ensureCompiledProgram({ program: { base: 'ubuntu-26.04', name: 'git', release, sha256, url } });
 ```
 */
export async function ensureCompiledProgram({
  builder = builderOfEnvironment(),
  cacheDir = compiledProgramsRoot(),
  program,
}: {
  readonly builder?: CompiledProgramBuilder;
  readonly cacheDir?: string;
  readonly program: DevToolsCompiledProgramInput;
},): Promise<DevToolsCompiledProgram> {
  /**
   Logger scoped to this cache step.
   */
  const rl = tagged({
    tag: ensureCompiledProgram.name,
    l,
  },);
  /**
   Cache key of this program source and base.
   */
  const key = compiledProgramKey(program,);
  /**
   Folder holding this key's archive and checksum.
   */
  const folder = compiledProgramFolderOf({
    baseDir: cacheDir,
    key,
  },);
  /**
   Absolute path of the finished archive.
   */
  const archivePath = join(
    folder,
    'archive.tar.gz',
  );
  /**
   Path recording the archive's sha256.
   */
  const checksumPath = join(
    folder,
    'archive.sha256',
  );
  /**
   Guest path the recipe reads the archive from.
   */
  const programPaths = COMPILED_PROGRAMS[program.name];
  /**
   Guest path the recipe reads the archive from.
   */
  const guestPath = programPaths.archivePath;
  /**
   Digest of a valid standing archive, if one is there.
   */
  const existing = await matchingArchiveDigest({
    archivePath,
    checksumPath,
  },);
  if ((typeof existing) !== 'symbol') {
    rl.debug(`using cached compiled ${program.name} ${program.release} under ${key}`,);
    return {
      archivePath,
      base: program.base,
      guestPath,
      key,
      name: program.name,
      release: program.release,
      sha256: existing,
    };
  }
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   Sha256 of the archive this call published.
   */
  const sha256 = await publishBuiltArchive({
    archivePath,
    builder,
    checksumPath,
    key,
    program,
  },);
  rl.info(`kept the compiled ${program.name} ${program.release} under ${key}`,);
  return {
    archivePath,
    base: program.base,
    guestPath,
    key,
    name: program.name,
    release: program.release,
    sha256,
  };
}

/**
 Ensures every compiled program the recipe needs stands in the cache, in the
 order the recipe installs them, and drops older keys of the same program and
 base once their newer key stands.

 @param programs - sources and bases of the programs

 @param builder - archive builder, the default when absent

 @param cacheDir - root folder archives live under

 @returns each program's finished archive

 @throws Error when any archive cannot be built

 @example
 ```ts
 const compiled = await ensureDevToolsCompiledPrograms({ programs });
 ```
 */
export async function ensureDevToolsCompiledPrograms({
  builder,
  cacheDir,
  programs,
}: {
  readonly builder?: CompiledProgramBuilder;
  readonly cacheDir?: string;
  readonly programs: readonly DevToolsCompiledProgramInput[];
},): Promise<ReadonlyMap<CompiledProgramName, DevToolsCompiledProgram>> {
  /**
   Folder holding every compiled key.
   */
  const root = join(
    cacheDir ?? compiledProgramsRoot(),
    'compiled-programs',
  );
  /**
   Archives collected so far.
   */
  const ensured = new Map<CompiledProgramName, DevToolsCompiledProgram>();
  /**
   Programs whose build failed, each with what it threw.
   */
  const failures: unknown[] = [];
  for (const program of programs) {
    /**
     Archive of one program.
     */
    try {
      // oxlint-disable-next-line no-await-in-loop -- one archive at a time keeps the build order and cache writes simple
      const kept = await ensureCompiledProgram({
        ...(builder === undefined ? {} : { builder, }),
        ...(cacheDir === undefined ? {} : { cacheDir, }),
        program,
      },);
      ensured.set(
        program.name,
        kept,
      );
      // oxlint-disable-next-line no-await-in-loop -- one program's older keys are pruned as it is ensured
      await pruneOlderKeysOf({
        base: program.base,
        name: program.name,
        newestKey: kept.key,
        root,
      },);
    }
    catch (error: unknown) {
      // Another program does not need this one, so it still gets its turn.
      failures.push(error,);
    }
  }
  if (failures.length > 0) {
    throw new Error(
      failures.map(function reason(error,) {
        return caughtValueText(error,);
      },).join('; ',),
      { cause: new AggregateError(failures, 'compiled programs that could not be built',), },
    );
  }
  return ensured;
}


//endregion Checking and keeping one archive

//region Program sources and recipe entries

/**
 The two programs the recipe compiles, with their pinned sources and target
 base.

 @param pins - recipe pins

 @param system - dev-tools system whose base the archives are for

 @returns Git and OpenSSH sources

 @example
 ```ts
 devToolsCompiledProgramInputsOf(pins, 'ubuntu');
 ```
 */
export function devToolsCompiledProgramInputsOf({
  base,
  pins,
  system = 'ubuntu',
}: {
  readonly base?: string;
  readonly pins: DevToolsRecipePins;
  readonly system?: 'cachyos' | 'ubuntu';
},): readonly DevToolsCompiledProgramInput[] {
  /**
   Base bound into both keys.
   */
  const chosenBase = base ?? devToolsCompiledBaseOf({ system, },);
  /**
   Pinned Git and OpenSSH sources.
   */
  const {
    git,
    openssh,
  } = pins;
  return [
    {
      base: chosenBase,
      buildLines: compiledProgramBuildLinesOf({
        pins,
        program: 'git',
        system,
      },),
      name: 'git',
      release: git.release,
      sha256: git.sha256,
      url: git.url,
    },
    {
      base: chosenBase,
      buildLines: compiledProgramBuildLinesOf({
        pins,
        program: 'openssh',
        system,
      },),
      name: 'openssh',
      release: openssh.release,
      sha256: openssh.sha256,
      url: openssh.url,
    },
  ];
}

/**
 Recipe entries for the compiled archives.

 @param ensured - finished archives

 @returns checksums keyed by program for the recipe

 @example
 ```ts
 compiledProgramRecipeEntriesOf(ensured);
 ```
 */
export function compiledProgramRecipeEntriesOf(
  ensured: ReadonlyMap<CompiledProgramName, DevToolsCompiledProgram>,
): CompiledProgramRecipeEntries {
  /**
   Git entry when its archive was ensured.
   */
  const gitProgram = ensured.get('git',);
  /**
   OpenSSH entry when its archive was ensured.
   */
  const opensshProgram = ensured.get('openssh',);
  return {
    ...((gitProgram === undefined) ? {} : { git: { sha256: gitProgram.sha256, }, }),
    ...((opensshProgram === undefined) ? {} : { openssh: { sha256: opensshProgram.sha256, }, }),
  };
}

//endregion Program sources and recipe entries
