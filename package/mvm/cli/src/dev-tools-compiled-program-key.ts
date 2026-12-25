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

import { CACHE_DIR, } from './config.ts';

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
   Digest of every input the archive is made from.
   */
  const sourceDigest = createHash('sha256',)
    .update(JSON.stringify({
      base: program.base,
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
  const override = process.env.MVM_DEV_TOOLS_COMPILED_PROGRAMS_DIR ?? '';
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
 The base word a local image system builds against.

 @param system - dev-tools system the recipe prepares

 @returns the base name bound into cache keys

 @example
 ```ts
 devToolsCompiledBaseOf('ubuntu'); // 'ubuntu-24.04'
 ```
 */
export function devToolsCompiledBaseOf(system: 'cachyos' | 'ubuntu',): string {
  return system === 'cachyos' ? 'cachyos' : 'ubuntu-24.04';
}

//endregion Keys and cache paths
