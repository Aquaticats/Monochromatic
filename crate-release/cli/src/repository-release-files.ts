/**
 The files a release of a crate must raise with it, found from the checked-out repository instead of kept in
 `releasable-crates.json`: the manifests that pin the crate exactly and the directories whose lockfile reaches the crate
 as a path dependency.

 One scan reads the repository for all crates of a run, so each reader asks the same snapshot.

 @module
 */

import { posix } from 'node:path';

import { manifestFileName } from './constants.ts';
import { CrateReleaseError } from './error.ts';
import { replaceDependencyPin } from './manifest-edit.ts';
import { readPackageVersion } from './package-version.ts';
import {
  type ReleaseFileTextEntry,
  readRepositoryReleaseFileTexts,
} from './repository-release-file-texts.ts';
import { splitManifest } from './toml-line.ts';

/**
 The files a release of one crate raises and commits beside the crate's own manifest.

 @example
 ```ts
 const files = { pinFiles: ['package/a/Cargo.toml'], lockDirectories: ['package/b'] };
 ```
 */
export type CrateReleaseFiles = {
  /**
   Repository-relative manifests, sorted, that pin the crate exactly at its current version.
   */
  readonly pinFiles: readonly string[];
  /**
   Repository-relative directories, sorted, whose lockfile reaches the crate as a path dependency, without the crate's
   own directory.
   */
  readonly lockDirectories: readonly string[];
};

/**
 The repository's manifests and lockfiles, read once, able to answer for each crate of a run.

 @example
 ```ts
 const repositoryFiles = await readRepositoryReleaseFiles({ root });
 const files = repositoryFiles.filesOf({ crateName: 'monochromatic-jsonc-edit', crateDirectory: 'package/jsonc-edit/core-rust' });
 ```
 */
export type RepositoryReleaseFiles = {
  /**
   Find the manifests that pin a crate and the lock directories that reach it.

   @param crateName - package name of the crate

   @param crateDirectory - repository-relative directory holding the crate's own manifest

   @returns the sorted pin files and lock directories; empty pin files when the crate's own manifest is absent from the
   snapshot

   @throws CrateReleaseError naming the manifest when it pins the crate at another version than the crate holds
   */
  readonly filesOf: (input: {
    readonly crateName: string;
    readonly crateDirectory: string;
  }) => CrateReleaseFiles;
  /**
   Find the speed tasks the `BUILD` files of the crate and of its `.bench` sidecar declare.

   @param crateDirectory - repository-relative directory holding the crate's own manifest

   @returns a promise of the speed task references, empty when the crate has no speed task
   */
  readonly speedTasksOf?: (input: {
    readonly crateDirectory: string;
  }) => Promise<readonly string[]>;
};

/**
 Version a pin probe moves to, which differs from any crate version of this repository, so a manifest changes exactly
 when it pins the crate at the version the probe starts from.
 */
const pinProbeVersion = '99.99.99';

/**
 Whether a manifest line names a crate as a dependency: an inline table, `<name> = { ... }`, or the header of a table
 of its own, `[dependencies.<name>]` (also `dev-` and `build-`).

 @param line - one line of a manifest

 @param name - crate the line may name

 @returns true for the two dependency forms the pin edit supports, so the scan asks the edit only about those lines

 @example
 ```ts
 namesDependency({ line: 'a = { path = "../a", version = "=1.0.0" }', name: 'a' });
 ```
 */
function namesDependency({
  line,
  name,
}: {
  readonly line: string;
  readonly name: string;
}): boolean {
  /**
   The line without surrounding blanks, which makes a header match whatever its indentation.
   */
  const header = line.trim();
  if ([
    'dependencies',
    'dev-dependencies',
    'build-dependencies',
  ].some(function isHeaderOf(kind) {
    return header.startsWith(`[${kind}.${name}]`);
  }))
    return true;
  if (!line.startsWith(name))
    return false;
  /**
   Text after the crate name, where an inline table must begin.
   */
  const afterName = line.slice(name.length)
    .trimStart();
  if (!afterName.startsWith('='))
    return false;
  return afterName
    .slice('='.length)
    .trimStart()
    .startsWith('{');
}

/**
 Whether a lockfile reaches the crate as one of the workspace's own folders: a `[[package]]` block naming it with no
 `source` line, which is how Cargo writes a path dependency and never a copy from a registry or a repository.

 @param text - lockfile text

 @param name - package name of the crate

 @returns true when such a block exists

 @example
 ```ts
 lockNamesCrateAsPath({ text: '[[package]]\nname = "a"\n', name: 'a' });
 ```
 */
function lockNamesCrateAsPath({
  text,
  name,
}: {
  readonly text: string;
  readonly name: string;
}): boolean {
  /**
   Lockfile line bodies, with table headers as their own entries.
   */
  const { bodies } = splitManifest(text);
  for (const [header, body] of bodies.entries()) {
    if (body.trim() !== '[[package]]')
      continue;
    // Inspect disjoint package blocks. A source anywhere in a block excludes it,
    // even when Cargo puts that field after the matching name.
    /**
     Whether the block names the crate.
     */
    let namesTheCrate = false;
    /**
     Whether the block records a source, which excludes a copy from a registry or a repository.
     */
    let hasSource = false;
    for (let index = header + 1; index < bodies.length; index++) {
      /**
       One line of the package block.
       */
      const field = bodies[index];
      if ((field === undefined) || field.startsWith('['))
        break;
      if (field.startsWith('source = ')) {
        hasSource = true;
        break;
      }
      if (field === `name = "${name}"`)
        namesTheCrate = true;
    }
    if (namesTheCrate && (!hasSource))
      return true;
  }
  return false;
}

/**
 Read the repository's manifests and lockfiles once and answer a crate's release files from that snapshot.

 @param root - absolute repository root

 @returns the snapshot every reader of one run asks

 @throws CrateReleaseError when Git or the filesystem cannot list the repository, a file cannot be read, or a manifest
 pins the crate at another version than the crate holds

 @example
 ```ts
 const repositoryFiles = await readRepositoryReleaseFiles({ root: '/repo' });
 ```
 */
export async function readRepositoryReleaseFiles({
  root,
}: {
  readonly root: string;
}): Promise<RepositoryReleaseFiles> {
  /**
   The repository's manifests and lockfiles, each read once for every crate of a run.
   */
  const {
    manifests,
    lockfiles,
    builds,
  } = await readRepositoryReleaseFileTexts({ root });
  return {
    speedTasksOf: async function speedTasksOf({ crateDirectory, }): Promise<readonly string[]> {
      /**
       The speed task readers, loaded only when a command asks for speed tasks.
       */
      const {
        speedSidecarOf,
        speedTasksIn,
      } = await import(
        '@monochromatic-dev/monorepo-task-core-exec/ts/crate-publish-speed-tasks.ts'
      );
      return [
        crateDirectory,
        speedSidecarOf(crateDirectory,),
      ].flatMap(function tasksIn(folder) {
        return speedTasksIn({
          folder,
          buildText: builds.get(`${folder}/BUILD`) ?? '',
        },);
      },)
        .map(function taskOf({ task, }) {
          return task;
        },);
    },
    filesOf: function filesOf({
      crateName,
      crateDirectory,
    }): CrateReleaseFiles {
      /**
       Repository-relative path of the crate's own manifest.
       */
      const crateManifest = posix.join(
        crateDirectory,
        manifestFileName
      );
      /**
       Text of the crate's own manifest, absent when the repository holds no such file.
       */
      const crateText = manifests.get(crateManifest);
      /**
       Lock directories whose lockfile reaches the crate as a path dependency, without the crate's own directory.
       */
      const lockDirectories = [...lockfiles.entries()]
        .filter(function isOtherDirectory(entry: ReleaseFileTextEntry) {
          return (posix.dirname(entry[0]) !== crateDirectory)
            && lockNamesCrateAsPath({
              text: entry[1],
              name: crateName
            });
        })
        .map(function directoryOf(entry: ReleaseFileTextEntry) {
          return posix.dirname(entry[0]);
        })
        .toSorted();
      if (crateText === undefined)
        return {
          pinFiles: [],
          lockDirectories
        };
      /**
       Version the crate holds now, which each pin must match.
       */
      const version = readPackageVersion(crateText);
      if (!version.found)
        throw new CrateReleaseError(`${crateManifest}: ${version.reason}`);
      /**
       Manifests that pin the crate exactly at the version it holds now.
       */
      const pinFiles = [...manifests.entries()]
        .filter(function namesTheCrate(entry: ReleaseFileTextEntry) {
          return entry[1]
            .split('\n')
            .some(function isDependencyLine(line) {
              return namesDependency({
                line,
                name: crateName
              });
            });
        })
        .flatMap(function pinOf(entry: ReleaseFileTextEntry): readonly string[] {
          try {
            /**
             The edit of the pin probe on this manifest.
             */
            const edit = replaceDependencyPin({
              text: entry[1],
              crateName,
              from: version.value,
              to: pinProbeVersion
            });
            return edit.changed ? [entry[0]] : [];
          }
          catch (error) {
            if (error instanceof CrateReleaseError)
              throw new CrateReleaseError(
                `${entry[0]}: ${error.message}`,
                { cause: error }
              );
            throw error;
          }
        })
        .toSorted();
      return {
        pinFiles,
        lockDirectories
      };
    },
  };
}
