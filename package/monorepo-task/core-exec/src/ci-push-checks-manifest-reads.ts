/**
 The reads of one commit's own package files: its manifests, which the dependency graph is read from, and any other file
 under `package/` a plan needs.

 The paths come from the commit's own tree, and the texts from the commit's own blobs whenever the checkout differs from
 it, so a manifest someone edited on disk decides nothing.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  checkoutDiffersUnder,
  fileTextsOf,
  treePathsOf,
} from './ci-push-checks-git.ts';
import type {
  ManifestFile,
} from './ci-push-checks-manifests.ts';
import type { ProgramRunner, } from './ci-push-checks-types.ts';

//region The folder every manifest sits under

/**
 The folder every tracked manifest sits under, which the graph is read from and nowhere else.
 */
const MANIFEST_FOLDER = 'package/';
/**
 The file name that makes a manifest a workspace package's.
 */
const PACKAGE_MANIFEST_NAME = 'package.json';
/**
 The file name that makes a manifest a crate's.
 */
const CARGO_MANIFEST_NAME = 'Cargo.toml';

//endregion The folder every manifest sits under

/**
 Every file the tree of one commit holds under `package/` that a caller wants, with its text, read in parallel.

 The paths come from the commit's own tree rather than from a folder walk, so a generated file that no commit tracked is
 never read. A clean checkout at that commit reads each file from its own disk; a checkout that differs reads every file
 from the commit's blobs through one `git cat-file --batch` process, so what a disk holds can never decide the plan.

 @param commit - the commit whose own tree is read

 @param runner - the program every read goes through

 @param isWanted - whether one path under `package/` is read

 @param cwd - the checkout folder whose clean disk is read instead of the commit's blobs

 @returns each wanted file, with its text

 @example
 ```ts
 await packageFilesOf({ commit: head, runner, isWanted: (path) => path.endsWith('/BUILD') });
 ```
 */
export async function packageFilesOf({
  commit,
  runner,
  isWanted,
  cwd = process.cwd(),
}: {
  readonly commit: string;
  readonly runner: ProgramRunner;
  readonly isWanted: (path: string,) => boolean;
  readonly cwd?: string;
},): Promise<readonly ManifestFile[]> {
  /**
   Every wanted path the commit's tree holds under `package/`.
   */
  const paths = (await treePathsOf({
    runner,
    commit,
  },)).filter(function isWantedPackagePath(path: string,): boolean {
    return path.startsWith(MANIFEST_FOLDER,) && isWanted(path,);
  },);
  /**
   Whether the checkout's own folders differ from this commit, which decides where a file's text is read from.
   */
  const fromTheCommit = await checkoutDiffersUnder({
    runner,
    commit,
    folder: MANIFEST_FOLDER,
  },);
  /**
   Each file's text: one batch read of the commit's own blobs, or one disk read per file when the disk holds the
   commit.
   */
  const texts = fromTheCommit
    ? await fileTextsOf({
      runner,
      commit,
      paths,
    },)
    : await textsFromCheckout({
      paths,
      cwd,
    },);
  /**
   The files, paired with the paths the tree listed.
   */
  const files: ManifestFile[] = [];
  for (const path of paths) {
    /**
     The text of this file, when the commit still holds it.
     */
    const text = texts.get(path,);
    if (text === undefined) continue;
    files.push({
      path,
      text,
    },);
  }
  return files;
}

/**
 Whether one tracked path is a workspace package's or a crate's manifest.

 @param path - repository-relative path

 @returns whether it names a manifest

 @example
 ```ts
 isManifestPath('package/logger/core/package.json'); // true
 ```
 */
function isManifestPath(path: string,): boolean {
  return path.endsWith(`/${PACKAGE_MANIFEST_NAME}`,) || path.endsWith(`/${CARGO_MANIFEST_NAME}`,);
}

/**
 Every manifest the tree of one commit holds, with its text.

 @param commit - the commit whose own tree is read

 @param runner - the program every read goes through

 @param cwd - the checkout folder whose clean disk is read instead of the commit's blobs

 @returns each workspace and crate manifest, with its text

 @example
 ```ts
 await manifestsOf({ commit: head, runner });
 ```
 */
export async function manifestsOf({
  commit,
  runner,
  cwd,
}: {
  readonly commit: string;
  readonly runner: ProgramRunner;
  readonly cwd?: string;
},): Promise<readonly ManifestFile[]> {
  return await packageFilesOf({
    commit,
    runner,
    isWanted: isManifestPath,
    ...(cwd === undefined ? {} : { cwd, }),
  },);
}

/**
 Every folder that holds a crate, from the manifests a commit's tree holds.

 @param manifests - the manifests of the commit

 @returns each folder with a `Cargo.toml`

 @example
 ```ts
 cargoFoldersOf([{ path: 'package/a/b/Cargo.toml', text: '' }]); // Set { 'package/a/b' }
 ```
 */
export function cargoFoldersOf(manifests: readonly ManifestFile[],): ReadonlySet<string> {
  return new Set(manifests
    .filter(function isCargoManifest(manifest: ManifestFile,): boolean {
      return manifest.path
        .endsWith(`/${CARGO_MANIFEST_NAME}`,);
    },)
    .map(function folderOf(manifest: ManifestFile,): string {
      return manifest.path
        .slice(
        0,
        -(CARGO_MANIFEST_NAME.length + 1),
        );
    },),);
}

/**
 Each file's text, read from the checkout's own disk, which holds the commit when the working tree is clean there.

 @param paths - every path the commit's tree lists

 @param cwd - the checkout folder that holds the files

 @returns each file's text by its path, and no entry for a file the disk no longer holds

 @example
 ```ts
 await textsFromCheckout(['package/logger/core/package.json']);
 ```
 */
async function textsFromCheckout({
  paths,
  cwd,
}: {
  readonly paths: readonly string[];
  readonly cwd: string;
},): Promise<ReadonlyMap<string, string>> {
  /**
   Each file's text, by the path it was read from.
   */
  const texts = new Map<string, string>();
  /* oxlint-disable eslint/no-await-in-loop -- a file the disk no longer holds is skipped and its neighbours still read, so collecting the reads at once would need the same rejection list. */
  for (const path of paths) {
    try {
      texts.set(
        path,
        await readFile(
          join(
            cwd,
            path,
          ),
          'utf8',
        ),
      );
    }
    catch (error) {
      if (Error.isError(error,)) continue;
      continue;
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return texts;
}

//endregion The manifests one commit holds
