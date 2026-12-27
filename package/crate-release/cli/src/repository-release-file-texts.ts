/**
 The manifests and lockfiles a repository holds, read once so the pin and lock lookups of a release ask one snapshot.

 @module
 */

import type { Dirent } from 'node:fs';
import {
  readdir,
  readFile,
  stat,
} from 'node:fs/promises';
import {
  join,
  posix,
} from 'node:path';

import { caughtValueText } from '@monochromatic-dev/caught-value-core/ts';

import {
  gitProgram,
  lockFileName,
  manifestFileName,
} from './constants.ts';
import { CrateReleaseError } from './error.ts';
import { spawnProgram } from './run-program.ts';

/**
 The repository-relative manifests and lockfiles with their text, keyed by path.

 @example
 ```ts
 const texts = { manifests: new Map(), lockfiles: new Map() };
 ```
 */
export type RepositoryReleaseFileTexts = {
  readonly manifests: ReadonlyMap<string, string>;
  readonly lockfiles: ReadonlyMap<string, string>;
};

/**
 Directory names a fallback walk of a folder without Git metadata skips, because no crate manifest lives there.
 */
const skippedDirectories: ReadonlySet<string> = new Set([
  '.cache',
  '.git',
  'dist',
  'fixtures',
  'node_modules',
  'package-deprecated',
  'package-paused',
  'target',
]);

/**
 Whether an error says nothing is at a path, which a fallback walk of an absent folder reads as no files.

 @param error - caught value

 @returns true for ENOENT and ENOTDIR
 */
function isMissingPath(error: unknown): boolean {
  return error instanceof Error && ('code' in error) && ((error.code === 'ENOENT') || (error.code === 'ENOTDIR'));
}

/**
 Read one tracked file, treating one absent from the working tree as not part of the snapshot.

 @param path - absolute path of the file

 @returns the file's text, or undefined when it is absent

 @throws CrateReleaseError when the file exists but cannot be read
 */
async function readTrackedText(path: string): Promise<string | undefined> {
  try {
    return await readFile(
      path,
      'utf8'
    );
  }
  catch (error) {
    if (isMissingPath(error))
      return undefined;
    throw new CrateReleaseError(
      `Cannot read ${path}: ${caughtValueText(error)}`,
      { cause: error }
    );
  }
}

/**
 List the repository's manifests and lockfiles with Git, for a checkout that has Git metadata.

 @param root - absolute repository root

 @returns repository-relative manifest and lockfile paths, sorted
 */
async function listTrackedFiles(root: string): Promise<{
  readonly manifests: readonly string[];
  readonly lockfiles: readonly string[];
}> {
  /**
   How the Git listing ended.
   */
  const result = await spawnProgram({
    program: gitProgram,
    args: [
      'ls-files',
      '-z',
      '--',
      `:(glob)package/**/${manifestFileName}`,
      `:(glob)**/${lockFileName}`,
      ':(exclude,glob)**/fixtures/**',
      ':(exclude,glob)package-paused/**',
      ':(exclude,glob)package-deprecated/**',
    ],
    cwd: root,
    capture: true,
  });
  if (result.status !== 0)
    throw new CrateReleaseError(
      `git ls-files in ${root} failed with status ${String(result.status)}: ${result.stderr
        .trim()}`,
    );
  /**
   Repository-relative paths Git listed, each once, in sorted order.
   */
  const paths = [...new Set(result.stdout
    .split('\0'))]
    .filter(function isPath(path) {
      return path !== '';
    })
    .toSorted();
  return {
    manifests: paths.filter(function isManifest(path) {
      return path.endsWith(`/${manifestFileName}`) && path.startsWith('package/');
    }),
    lockfiles: paths.filter(function isLockfile(path) {
      return path.endsWith(`/${lockFileName}`);
    }),
  };
}

/**
 List the repository's manifests and lockfiles from the filesystem, for a made-up repository in a test that has no Git
 metadata.

 @param root - absolute repository root

 @returns repository-relative manifest and lockfile paths, sorted
 */
async function listFilesInFolders(root: string): Promise<{
  readonly manifests: readonly string[];
  readonly lockfiles: readonly string[];
}> {
  /**
   Manifests found below `package/`, leaving out the skipped folders.
   */
  const manifests: string[] = [];
  /**
   Lockfiles found anywhere outside the skipped folders.
   */
  const lockfiles: string[] = [];
  /**
   Read one level of directories and then the levels below it.

   @param relativeDirectories - repository-relative directories of one level
   */
  async function visitLevel(relativeDirectories: readonly string[]): Promise<void> {
    /**
     The entries of every directory of this level, read at once.
     */
    const listings = await Promise.all(relativeDirectories.map(async function readFolder(relativeDirectory: string): Promise<{
      readonly relativeDirectory: string;
      readonly entries: readonly Dirent[];
    } | undefined> {
      try {
        return {
          relativeDirectory,
          entries: await readdir(
            join(
              root,
              ...relativeDirectory.split(posix.sep)
            ),
            { withFileTypes: true }
          ),
        };
      }
      catch (error) {
        if (isMissingPath(error))
          return undefined;
        throw new CrateReleaseError(
          `Cannot read the repository folder ${relativeDirectory === '' ? root : relativeDirectory}: ${caughtValueText(error)}`,
          { cause: error }
        );
      }
    }));
    /**
     Directories of the next level.
     */
    const following: string[] = [];
    for (const listing of listings) {
      if (listing === undefined)
        continue;
      for (const entry of listing.entries) {
        /**
         Repository-relative path of this entry.
         */
        const path = listing.relativeDirectory === '' ? entry.name : posix.join(
          listing.relativeDirectory,
          entry.name
        );
        if (entry.isDirectory()) {
          if (!skippedDirectories.has(entry.name))
            following.push(path);
          continue;
        }
        if (!entry.isFile())
          continue;
        if (entry.name === manifestFileName && path.startsWith('package/'))
          manifests.push(path);
        if (entry.name === lockFileName)
          lockfiles.push(path);
      }
    }
    if (following.length > 0)
      await visitLevel(following);
  }
  await visitLevel(['']);
  return {
    manifests: manifests.toSorted(),
    lockfiles: lockfiles.toSorted(),
  };
}

/**
 Read the repository's manifests and lockfiles once.

 @param root - absolute repository root

 @returns their texts by repository-relative path

 @throws CrateReleaseError when Git or the filesystem cannot list the repository, or a file cannot be read

 @example
 ```ts
 const texts = await readRepositoryReleaseFileTexts({ root: '/repo' });
 ```
 */
export async function readRepositoryReleaseFileTexts({
  root,
}: {
  readonly root: string;
}): Promise<RepositoryReleaseFileTexts> {
  /**
   Whether the folder carries Git metadata, which makes Git's index the repository's file list.
   */
  let hasGitMetadata = true;
  try {
    await stat(join(
      root,
      '.git'
    ));
  }
  catch (error) {
    if (isMissingPath(error))
      hasGitMetadata = false;
    else
      throw new CrateReleaseError(
        `Cannot look for Git metadata in ${root}: ${caughtValueText(error)}`,
        { cause: error }
      );
  }
  /**
   Manifest and lockfile paths, from Git when the folder has Git metadata and from its folders otherwise.
   */
  const listed = hasGitMetadata
    ? await listTrackedFiles(root)
    : await listFilesInFolders(root);
  /**
   Text of every manifest and lockfile, read together.
   */
  const [manifestTexts, lockfileTexts] = await Promise.all([
    Promise.all(listed.manifests.map(async function readManifest(path): Promise<readonly [string, string] | undefined> {
      /**
       Text of one manifest, absent when it is missing from the working tree.
       */
      const text = await readTrackedText(join(
        root,
        ...path.split(posix.sep)
      ));
      return text === undefined ? undefined : [
        path,
        text,
      ];
    })),
    Promise.all(listed.lockfiles.map(async function readLockfile(path): Promise<readonly [string, string] | undefined> {
      /**
       Text of one lockfile, absent when it is missing from the working tree.
       */
      const text = await readTrackedText(join(
        root,
        ...path.split(posix.sep)
      ));
      return text === undefined ? undefined : [
        path,
        text,
      ];
    })),
  ]);
  return {
    manifests: new Map(manifestTexts.filter(function isPresent(entry): entry is readonly [string, string] {
      return entry !== undefined;
    })),
    lockfiles: new Map(lockfileTexts.filter(function isPresent(entry): entry is readonly [string, string] {
      return entry !== undefined;
    })),
  };
}
