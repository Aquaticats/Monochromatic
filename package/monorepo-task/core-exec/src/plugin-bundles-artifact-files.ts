/**
 Reading the extracted artifact folder: its files, refused paths and named artifact root.

 Imports only `node:` modules and sibling files that do, because the command may run on a runner's own Node.

 @module
 */

import {
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { PLUGIN_BUNDLES_ARTIFACT_NAME, } from './plugin-bundles-built-artifact.ts';

//region Reading the downloaded artifact

/**
 One folder still to read while walking an extracted artifact.
 */
type PendingArtifactFolder = {
  /**
   Absolute path of the folder.
   */
  readonly absolute: string;
  /**
   Its path relative to the artifact root, with forward slashes.
   */
  readonly prefix: string;
};

/**
 Collects every regular file under one folder as a repository-relative path.

 Symbolic links and entries that are neither files nor folders are reported as unsafe paths instead of followed.

 @param root - extracted artifact root

 @returns the relative paths and any non-file paths that were refused

 @example
 ```ts
 await artifactFilesOf({ root: '/artifact' });
 ```
 */
export async function artifactFilesOf({ root, }: { readonly root: string; },): Promise<{
  readonly files: readonly string[];
  readonly refused: readonly string[];
}> {
  /**
   The files found.
   */
  const files: string[] = [];
  /**
   The paths that were neither a regular file nor a folder.
   */
  const refused: string[] = [];
  /**
   Folders still to read.
   */
  const pending: PendingArtifactFolder[] = [
    {
      absolute: root,
      prefix: '',
    },
  ];
  while (pending.length > 0) {
    /**
     The folders read in this round.
     */
    const round = pending.splice(0,);
    /**
     Their listings.
     */
    // Each round's listings are awaited before the next round's folders are known.
    // oxlint-disable-next-line eslint/no-await-in-loop -- the folder walk reads one level before queueing the next.
    const listings = await Promise.all(round.map(async function readOne(
      item: PendingArtifactFolder,
    ): Promise<{
      readonly item: PendingArtifactFolder;
      readonly entries: readonly {
        readonly name: string;
        readonly isDirectory: () => boolean;
        readonly isFile: () => boolean;
      }[];
    }> {
      return {
        item,
        entries: await readdir(
          item.absolute,
          { withFileTypes: true, },
        ),
      };
    },),);
    /**
     Folders found in this round.
     */
    const next: PendingArtifactFolder[] = [];
    for (const listing of listings) {
      /**
       The folder this listing read.
       */
      const listingItem = listing.item;
      /**
       The folder prefix of this listing.
       */
      const listingPrefix = listingItem.prefix;
      /**
       The absolute folder of this listing.
       */
      const listingAbsolute = listingItem.absolute;
      for (const entry of listing.entries) {
        /**
         The path relative to the artifact root.
         */
        const relative = listingPrefix === ''
          ? entry.name
          : `${listingPrefix}/${entry.name}`;
        if (entry.isDirectory()) {
          next.push({
            absolute: join(
              listingAbsolute,
              entry.name,
            ),
            prefix: relative,
          },);
          continue;
        }
        if (entry.isFile()) {
          files.push(relative,);
          continue;
        }
        refused.push(relative,);
      }
    }
    pending.push(...next,);
  }
  return {
    files: files.toSorted(function byPath(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },),
    refused,
  };
}

/**
 The artifact's own root, handling `gh run download` both with and without an artifact-name folder.

 @param downloadFolder - folder `gh run download` extracted into

 @returns the folder that holds the repository-relative paths

 @example
 ```ts
 await artifactRootOf({ downloadFolder });
 ```
 */
export async function artifactRootOf({ downloadFolder, }: { readonly downloadFolder: string; },): Promise<string> {
  /**
   Top-level entries of the download folder.
   */
  const entries = await readdir(
    downloadFolder,
    { withFileTypes: true, },
  );
  /**
   The one entry when it is the artifact's own name folder.
   */
  const named = entries.length === 1 ? entries[0] : undefined;
  if (named === undefined) return downloadFolder;
  if (!named.isDirectory()) return downloadFolder;
  if (named.name !== PLUGIN_BUNDLES_ARTIFACT_NAME) return downloadFolder;
  return join(
    downloadFolder,
    named.name,
  );
}

//endregion Reading the downloaded artifact
