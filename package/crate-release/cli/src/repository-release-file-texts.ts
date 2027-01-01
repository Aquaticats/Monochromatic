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
 A repository-relative path with the text of the file it names.

 @example
 ```ts
 const entry: ReleaseFileTextEntry = ['package/a/Cargo.toml', ''];
 ```
 */
export type ReleaseFileTextEntry = readonly [
  path: string,
  text: string,
];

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
  readonly builds: ReadonlyMap<string, string>;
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
  return Error.isError(error)
    && ('code' in error)
    && ((error.code === 'ENOENT') || (error.code === 'ENOTDIR'));
}

/**
 Whether the folder carries Git metadata, which makes Git's index its file list.

 @param root - absolute repository root

 @returns true when the root holds a `.git` entry

 @throws CrateReleaseError when the entry cannot be looked up for another reason
 */
async function hasGitMetadataIn(root: string): Promise<boolean> {
  try {
    await stat(join(
      root,
      '.git'
    ));
    return true;
  }
  catch (error) {
    if (isMissingPath(error))
      return false;
    throw new CrateReleaseError(
      `Cannot look for Git metadata in ${root}: ${caughtValueText(error)}`,
      { cause: error }
    );
  }
}

/**
 Read the texts of the paths that are present in the working tree.

 @param root - absolute repository root

 @param paths - repository-relative paths to read

 @returns one entry per file present, in the order given

 @throws CrateReleaseError when a file exists but cannot be read
 */
async function readTextEntries({
  root,
  paths,
}: {
  readonly root: string;
  readonly paths: readonly string[];
}): Promise<readonly ReleaseFileTextEntry[]> {
  /**
   One entry or none for each path asked.
   */
  const entries = await Promise.all(paths.map(async function readOne(path): Promise<readonly ReleaseFileTextEntry[]> {
    /**
     Absolute path of the file.
     */
    const absolute = join(
      root,
      ...path.split(posix.sep)
    );
    try {
      /**
       The file's text.
       */
      const text = await readFile(
        absolute,
        'utf8'
      );
      return [
        [
          path,
          text,
        ],
      ];
    }
    catch (error) {
      if (isMissingPath(error))
        return [];
      throw new CrateReleaseError(
        `Cannot read ${absolute}: ${caughtValueText(error)}`,
        { cause: error }
      );
    }
  }));
  return entries.flat();
}

/**
 List the repository's manifests and lockfiles with Git, for a checkout that has Git metadata.

 @param root - absolute repository root

 @returns repository-relative manifest and lockfile paths, sorted
 */
async function listTrackedFiles(root: string): Promise<{
  readonly manifests: readonly string[];
  readonly lockfiles: readonly string[];
  readonly builds: readonly string[];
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
      ':(glob)package/**/BUILD',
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
    builds: paths.filter(function isBuild(path) {
      return path.endsWith('/BUILD') && path.startsWith('package/');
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
  readonly builds: readonly string[];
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
   BUILD files found below `package/`, leaving out the skipped folders.
   */
  const builds: string[] = [];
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
    }> {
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
          return {
            relativeDirectory,
            entries: [],
          };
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
        if ((entry.name === manifestFileName) && path.startsWith('package/'))
          manifests.push(path);
        if (entry.name === lockFileName)
          lockfiles.push(path);
        if ((entry.name === 'BUILD') && path.startsWith('package/'))
          builds.push(path);
      }
    }
    if (following.length > 0)
      await visitLevel(following);
  }
  await visitLevel(['']);
  return {
    manifests: manifests.toSorted(),
    lockfiles: lockfiles.toSorted(),
    builds: builds.toSorted(),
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
  const hasGitMetadata = await hasGitMetadataIn(root);
  /**
   Manifest and lockfile paths, from Git when the folder has Git metadata and from its folders otherwise.
   */
  const listed = hasGitMetadata
    ? await listTrackedFiles(root)
    : await listFilesInFolders(root);
  /**
   The listed manifest paths.
   */
  const {
    manifests,
    lockfiles,
    builds,
  } = listed;
  /**
   Text of every manifest, lockfile and BUILD file, read together.
   */
  const [manifestEntries, lockfileEntries, buildEntries] = await Promise.all([
    readTextEntries({
      root,
      paths: manifests,
    }),
    readTextEntries({
      root,
      paths: lockfiles,
    }),
    readTextEntries({
      root,
      paths: builds,
    }),
  ]);
  return {
    manifests: new Map(manifestEntries),
    lockfiles: new Map(lockfileEntries),
    builds: new Map(buildEntries),
  };
}
