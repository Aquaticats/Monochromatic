/**
 The identity, cache key, folder and delivery names of the programs the
 dev-tools recipe compiles (Git and OpenSSH).

 The key binds the target image base (`base`), the program name, its release,
 the source archive address and digest and the build recipe version, so a change
 to any of them asks for another archive and an archive built for one base is
 never delivered to another.

 @module
 */

import { createHash, } from 'node:crypto';
import { join, } from 'node:path';

import type { CachyosLevel, } from '@monochromatic-dev/cachyos-image-core/ts';

import { CACHE_DIR, } from './config.ts';
import type { DevToolsSystem, } from './dev-tools-recipe-systems.ts';

//region Constants

/**
 Environment variable naming a JSON array command that builds one compiled
 program, for tests. Its words are followed by the program name, key, release,
 source address, source sha256 and destination path.
 */
export const COMPILED_PROGRAM_BUILDER_ENV = 'MVM_DEV_TOOLS_COMPILED_BUILDER';

/**
 Version of the remote build recipe, part of each cache key so a changed build
 recipe makes a fresh archive.
 */
export const COMPILED_PROGRAM_BUILD_VERSION = 1;

/**
 Folder names and guest paths of each program the recipe compiles.
 */
export const COMPILED_PROGRAMS = {
  git: {
    archivePath: '/root/mvm-compiled-git.tar.gz',
  },
  openssh: {
    archivePath: '/root/mvm-compiled-openssh.tar.gz',
  },
} as const;

/**
 Folder inside a baked image where the recipe reads the finished archives.
 */
export const COMPILED_PROGRAM_GUEST_DIR = '/root/mvm-dev-tools-compiled';

/**
 Names of the finished archive and its checksum for one program, on this host,
 inside a Podman build context, and inside a cloud-init seed ISO.
 */
export const COMPILED_PROGRAM_DELIVERY_FILES = [
  {
    archiveName: 'git.tar.gz',
    checksumName: 'git.tar.gz.sha256',
    isoArchiveName: 'mvm_git_tar_gz',
    isoChecksumName: 'mvm_git_sha256',
    program: 'git',
  },
  {
    archiveName: 'openssh.tar.gz',
    checksumName: 'openssh.tar.gz.sha256',
    isoArchiveName: 'mvm_openssh_tar_gz',
    isoChecksumName: 'mvm_openssh_sha256',
    program: 'openssh',
  },
] as const;

//endregion Constants

//region Shapes

/**
 One program the recipe compiles, with the source its archive is made from.
 */
export type CompiledProgramName = keyof typeof COMPILED_PROGRAMS;

/**
 What one compiled program is built from and on which base it is built.
 */
export type DevToolsCompiledProgramInput = {
  /**
   Program name.
   */
  readonly name: CompiledProgramName;
  /**
   Base the target image and the rented build both use (`ubuntu-24.04` or
   `cachyos`), bound into the key so an archive of one base is never delivered
   to another.
   */
  readonly base: string;
  /**
   Release word the recipe pins.
   */
  readonly release: string;
  /**
   Address of the source archive.
   */
  readonly url: string;
  /**
   Sha256 of the source archive.
   */
  readonly sha256: string;
  /**
   Shell lines that install the system packages and build and install the
   program inside a container of the target base, hashed into the cache key.
   */
  readonly buildLines: readonly string[];
};

/**
 One finished compiled program kept in the cache.
 */
export type DevToolsCompiledProgram = {
  /**
   Program name.
   */
  readonly name: CompiledProgramName;
  /**
   Base the archive was built on.
   */
  readonly base: string;
  /**
   Cache key the archive is kept under.
   */
  readonly key: string;
  /**
   Release word the recipe pins.
   */
  readonly release: string;
  /**
   Absolute path of the finished archive on this computer.
   */
  readonly archivePath: string;
  /**
   Sha256 of the finished archive.
   */
  readonly sha256: string;
  /**
   Guest path the recipe reads the archive from.
   */
  readonly guestPath: string;
};

/**
 Builds one program's archive at `destinationPath`, from a rented machine or a
 stand-in in tests.
 */
export type CompiledProgramBuilder = (input: {
  readonly destinationPath: string;
  readonly key: string;
  readonly program: DevToolsCompiledProgramInput;
},) => Promise<void>;

/**
 What the recipe needs to install one program from a finished archive.
 */
export type CompiledProgramRecipeEntry = {
  /**
   Sha256 of the finished archive.
   */
  readonly sha256: string;
};

/**
 Recipe entries for the compiled archives, one optional per program.
 */
export type CompiledProgramRecipeEntries = {
  readonly git?: CompiledProgramRecipeEntry;
  readonly openssh?: CompiledProgramRecipeEntry;
};

/**
 One finished archive or checksum file a seed ISO carries into the guest.
 */
export type DevToolsCompiledFile = {
  /**
   Bytes of the file.
   */
  readonly bytes: Uint8Array;
  /**
   Path name inside the guest's compiled delivery folder.
   */
  readonly guestName: string;
  /**
   Name of the file on the seed ISO.
   */
  readonly isoName: string;
};

//endregion Shapes

//region Keys and cache paths

/**
 Key one compiled program's archive is kept under, made from the target base,
 program name, release, source archive address and digest and the remote build
 version.

 @param program - source the archive is made from

 @returns cache key

 @example
 ```ts
 compiledProgramKey({ base: 'ubuntu-24.04', name: 'git', release: '2.56.1', url: 'https://example/git.tar.xz', sha256: 'aa' });
 ```
 */
export function compiledProgramKey(program: DevToolsCompiledProgramInput,): string {
  /**
   Digest of every input the archive is made from, including the exact build
   steps so a changed recipe asks for another archive.
   */
  const sourceDigest = createHash('sha256',)
    .update(JSON.stringify({
      base: program.base,
      buildLines: program.buildLines,
      buildVersion: COMPILED_PROGRAM_BUILD_VERSION,
      name: program.name,
      release: program.release,
      sha256: program.sha256,
      url: program.url,
    },),)
    .digest('hex',);
  return `${program.name}-${program.base}-${program.release}-${sourceDigest}`;
}

/**
 Overrides the cache folder for tests without taking the module's constants.

 @returns root folder compiled archives live under

 @example
 ```ts
 compiledProgramsRoot();
 ```
 */
export function compiledProgramsRoot(): string {
  /**
   Folder named by the environment, empty when unset.
   */
  /**
   Process environment holding the override.
   */
  const environment = process.env;
  /**
   Folder named by the environment, empty when unset.
   */
  const override = environment.MVM_DEV_TOOLS_COMPILED_PROGRAMS_DIR ?? '';
  if (override === '')
    return CACHE_DIR;
  return override;
}

/**
 Folder holding one compiled program's archive and its recorded sha256.

 @param key - cache key

 @param baseDir - root folder all compiled archives live under

 @returns absolute folder path

 @example
 ```ts
 compiledProgramFolderOf({ baseDir: '/cache', key: 'git-ubuntu-24.04-2.56.1-abc' });
 ```
 */
export function compiledProgramFolderOf({
  baseDir = compiledProgramsRoot(),
  key,
}: {
  readonly baseDir?: string;
  readonly key: string;
},): string {
  return join(
    baseDir,
    'compiled-programs',
    key,
  );
}

/**
 The base word a local image system builds against. For CachyOS the x86-64
 processor level the target image runs at is part of the base, so an archive
 built on one level is never delivered to an image whose processor level may
 not run it.

 @param system - dev-tools system the recipe prepares

 @param level - CachyOS x86-64 level the target image uses, plain when absent

 @returns the base name bound into cache keys

 @example
 ```ts
 devToolsCompiledBaseOf({ system: 'ubuntu' }); // 'ubuntu-24.04'
 devToolsCompiledBaseOf({ level: 'v4', system: 'cachyos' }); // 'cachyos-v4'
 ```
 */
export function devToolsCompiledBaseOf({
  level = 'plain',
  system,
}: {
  readonly level?: CachyosLevel;
  readonly system: DevToolsSystem;
},): string {
  return system === 'cachyos' ? `cachyos-${level}` : 'ubuntu-24.04';
}

/**
 The dev-tools system a compiled program's base belongs to.

 @param base - base word bound into a cache key

 @returns the system whose recipe builds on that base

 @example
 ```ts
 compiledSystemOfBase('cachyos-v4'); // 'cachyos'
 ```
 */
export function compiledSystemOfBase(base: string,): DevToolsSystem {
  return base.startsWith('cachyos',) ? 'cachyos' : 'ubuntu';
}

/**
 The base word for a CachyOS image file name, keeping its x86-64 processor level
 so an archive built for one level never reaches another.

 @param fileName - CachyOS Server Edition image file name

 @returns the base name bound into cache keys

 @example
 ```ts
 compiledBaseOfCachyosFileName('cachyos-server-x86-64-v4.qcow2'); // 'cachyos-v4'
 ```
 */
export function compiledBaseOfCachyosFileName(fileName: string,): string {
  if (fileName.includes('x86-64-v4',)) return 'cachyos-v4';
  if (fileName.includes('x86-64-v3',)) return 'cachyos-v3';
  return 'cachyos-plain';
}

/**
 The base word for a CachyOS container image reference, keeping its x86-64
 processor level.

 @param image - full container image reference

 @returns the base name bound into cache keys

 @example
 ```ts
 compiledBaseOfCachyosImage('docker.io/cachyos/cachyos-v4:latest'); // 'cachyos-v4'
 ```
 */
export function compiledBaseOfCachyosImage(image: string,): string {
  if (image.includes('cachyos-v4',)) return 'cachyos-v4';
  if (image.includes('cachyos-v3',)) return 'cachyos-v3';
  return 'cachyos-plain';
}

//endregion Keys and cache paths
