/**
 The dependency graph's own reads: every manifest one commit's tree holds, with its text.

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
 Every manifest the tree of one commit holds, with its text, read in parallel.

 The paths come from the commit's own tree rather than from a folder walk, so a generated file that no commit tracked can
 never add an edge to the graph. A clean checkout at that commit reads each manifest from its own disk; a checkout that
 differs reads every manifest from the commit's blobs through one `git cat-file --batch` process, so what a disk holds
 can never decide the plan.

 @param commit - the commit whose own tree is read

 @param runner - the program every read goes through

 @returns each workspace and crate manifest, with its text

 @example
 ```ts
 await manifestsOf({ commit: head, runner });
 ```
 */
export async function manifestsOf({
  commit,
  runner,
}: {
  readonly commit: string;
  readonly runner: ProgramRunner;
},): Promise<readonly ManifestFile[]> {
  /**
   Every path the commit's tree holds under `package/` that is a manifest.
   */
  const paths = (await treePathsOf({
    runner,
    commit,
  },)).filter(function isManifest(path: string,): boolean {
    if (!path.startsWith(MANIFEST_FOLDER,)) return false;
    return path.endsWith(`/${PACKAGE_MANIFEST_NAME}`,) || path.endsWith(`/${CARGO_MANIFEST_NAME}`,);
  },);
  /**
   Whether the checkout's own folders differ from this commit, which decides where a manifest's text is read from.
   */
  const fromTheCommit = await checkoutDiffersUnder({
    runner,
    commit,
    folder: MANIFEST_FOLDER,
  },);
  /**
   Each manifest's text: one batch read of the commit's own blobs, or one disk read per file when the disk holds the
   commit.
   */
  const texts = fromTheCommit
    ? await fileTextsOf({
      runner,
      commit,
      paths,
    },)
    : await textsFromCheckout(paths,);
  /**
   The manifests, paired with the paths the tree listed.
   */
  const manifests: ManifestFile[] = [];
  for (const path of paths) {
    /**
     The text of this manifest, when the commit still holds it.
     */
    const text = texts.get(path,);
    if (text === undefined) continue;
    manifests.push({
      path,
      text,
    },);
  }
  return manifests;
}

/**
 Each manifest's text, read from the checkout's own disk, which holds the commit when the working tree is clean there.

 @param paths - every manifest path the commit's tree lists

 @returns each file's text by its path, and no entry for a file the disk no longer holds

 @example
 ```ts
 await textsFromCheckout(['package/logger/core/package.json']);
 ```
 */
async function textsFromCheckout(paths: readonly string[],): Promise<ReadonlyMap<string, string>> {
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
            process.cwd(),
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
