/**
 Where a crate's manifest is, whether a push has a pre-push head, and the crates.io sparse index path.

 @module
 */

import type { CrateEntry, } from './crate-registry.ts';
import {
  manifestFileName,
  maximumShaLength,
} from './constants.ts';

/**
 The revision GitHub reports as the pre-push head of a first push. No commit carries it, so the version a push started
 from is unknown and a crate whose manifest the push changed counts as bumped, which is how a first push publishes.
 */
const noPrePushHead = '0'.repeat(maximumShaLength);

//region Facts of a crate and of a push

/**
 The repository-relative path of a crate's manifest.

 @param entry - the crate's registry entry

 @returns the manifest path, which is the crate directory and then `Cargo.toml`

 @example
 ```ts
 manifestOf(entry);
 ```
 */
export function manifestOf(entry: CrateEntry): string {
  return `${entry.crateDirectory}/${manifestFileName}`;
}

/**
 Whether the version a push started from is known, so the push arm can compare it with the working tree.

 @param beforeSha - commit the push started from, as the event reports it

 @returns false when there is no pre-push head, which reads as every crate the push touched being bumped

 @example
 ```ts
 hasPrePushHead('');
 ```
 */
export function hasPrePushHead(beforeSha: string): boolean {
  return (beforeSha !== '') && (beforeSha !== noPrePushHead);
}

//endregion Facts of a crate and of a push

//region The crates.io index

/**
 The sparse index groups longer names by two successive pairs of leading characters.
 */
const indexFolderWidth = 2;

/**
 Three-letter names occupy a separate index tree split by initial.
 */
const shortIndexNameLength = 3;

/**
 The path of a crate inside the crates.io sparse index.

 A crate of four characters or more is filed under its first two characters and then the next two, so
 `forbidden-strings` sits at `fo/rb/forbidden-strings`; a name of three characters gets a folder named by its first
 character, and a shorter name a folder named by its length.

 @param crate - crate name, which the index records in lower case

 @returns the path below the index root

 @example
 ```ts
 indexPathOf('forbidden-strings');
 ```
 */
export function indexPathOf(crate: string): string {
  /**
   The name as the index files it.
   */
  const name = crate.toLowerCase();
  if ((name.length > 0) && (name.length < shortIndexNameLength))
    return `${String(name.length)}/${name}`;
  if (name.length === shortIndexNameLength)
    return `${String(shortIndexNameLength)}/${name.slice(
      0,
      1,
    )}/${name}`;
  return `${name.slice(
    0,
    indexFolderWidth,
  )}/${name.slice(
    indexFolderWidth,
    indexFolderWidth + indexFolderWidth,
  )}/${name}`;
}

//endregion The crates.io index
