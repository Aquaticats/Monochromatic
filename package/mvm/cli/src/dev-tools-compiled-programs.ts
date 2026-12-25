/**
 Checking and keeping the finished archives of the two programs the dev-tools
 recipe compiles (Git and OpenSSH).

 A cache hit verifies the recorded sha256 before use. A miss calls the builder
 (a rented machine by default) and stores the archive and its sha256 under the
 key of its base and source. A failed build leaves the cache, and any standing
 image, untouched.

 @module
 */

import type { Dirent, } from 'node:fs';
import {
  mkdir,
  readdir,
  readFile,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { builderOfEnvironment, } from './dev-tools-compiled-program-build.ts';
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
import { fileDigest, } from './verify-image-download.ts';

export {
  COMPILED_PROGRAM_BUILDER_ENV,
  COMPILED_PROGRAM_BUILD_VERSION,
  COMPILED_PROGRAM_DELIVERY_FILES,
  COMPILED_PROGRAM_GUEST_DIR,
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
export {
  buildOnRentedMachine,
  remoteBuildScriptOf,
} from './dev-tools-compiled-program-build.ts';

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
 const git = await ensureCompiledProgram({ program: { base: 'ubuntu-24.04', name: 'git', release, sha256, url } });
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
  namedBy,
  programs,
}: {
  readonly builder?: CompiledProgramBuilder;
  readonly cacheDir?: string;
  readonly namedBy?: string;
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
  for (const program of programs) {
    /**
     Archive of one program.
     */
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
    if (namedBy !== undefined) {
      // oxlint-disable-next-line no-await-in-loop -- one marker beside each archive
      await writeFile(
        join(
          compiledProgramFolderOf({
            baseDir: cacheDir ?? compiledProgramsRoot(),
            key: kept.key,
          },),
          `used-by-${namedBy}`,
        ),
        '',
      );
    }
    // oxlint-disable-next-line no-await-in-loop -- one program's older keys are pruned as it is ensured
    await pruneOlderKeysOf({
      base: program.base,
      name: program.name,
      newestKey: kept.key,
      root,
    },);
  }
  return ensured;
}

/**
 Removes older cache keys of one program and base that no image recipe names.

 @param base - target base of the program

 @param name - program name

 @param newestKey - key that just stood

 @param root - folder holding every compiled key

 @returns nothing

 @example
 ```ts
 await pruneOlderKeysOf({ base: 'ubuntu-24.04', name: 'git', newestKey, root });
 ```
 */
async function pruneOlderKeysOf({
  base,
  name,
  newestKey,
  root,
}: {
  readonly base: string;
  readonly name: CompiledProgramName;
  readonly newestKey: string;
  readonly root: string;
},): Promise<void> {
  /**
   Prefix every key of this program and base carries.
   */
  const prefix = `${name}-${base}-`;
  /**
   Cache folders that may belong to this program and base.
   */
  const entries = await (async function readEntries(): Promise<readonly Dirent[]> {
    try {
      return await readdir(
        root,
        { withFileTypes: true, },
      );
    }
    catch (error: unknown) {
      // A cache folder that does not exist yet has no older key to prune.
      tagged({
        tag: pruneOlderKeysOf.name,
        l,
      },)
        .debug(`could not list ${root}: ${caughtValueText(error,)}`,);
      return [];
    }
  },)();
  for (const entry of entries) {
    if (!entry.isDirectory())
      continue;
    if (entry.name === newestKey)
      continue;
    if (!entry.name.startsWith(prefix,))
      continue;
    /**
     Folder of one older key.
     */
    const folder = join(
      root,
      entry.name,
    );
    /**
     Markers naming image recipes that used this key, if any.
     */
    // oxlint-disable-next-line no-await-in-loop -- one older key folder is checked at a time
    const markers = (await readdir(folder,)).filter(function isMarker(file,) {
      return file.startsWith('used-by-',);
    },);
    if (markers.length > 0)
      continue;
    // oxlint-disable-next-line no-await-in-loop -- one older key folder is removed at a time
    await rm(
      folder,
      {
        force: true,
        recursive: true,
      },
    );
  }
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
  pins,
  system = 'ubuntu',
}: {
  readonly pins: {
    readonly git: {
      readonly release: string;
      readonly sha256: string;
      readonly url: string;
    };
    readonly openssh: {
      readonly release: string;
      readonly sha256: string;
      readonly url: string;
    };
  };
  readonly system?: 'cachyos' | 'ubuntu';
},): readonly DevToolsCompiledProgramInput[] {
  /**
   Base bound into both keys.
   */
  const base = devToolsCompiledBaseOf(system,);
  /**
   Git pin fields.
   */
  const git = pins.git;
  /**
   OpenSSH pin fields.
   */
  const openssh = pins.openssh;
  return [
    {
      base,
      name: 'git',
      release: git.release,
      sha256: git.sha256,
      url: git.url,
    },
    {
      base,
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
