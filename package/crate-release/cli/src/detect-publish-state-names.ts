/**
 Names the publish-state workflow and program share, and the crates.io sparse index path.

 @module
 */

import type {
  CrateEntry,
  CrateRegistry,
} from './crate-registry.ts';
import {
  detectionOutputFields,
  manifestFileName,
  maximumShaLength,
  outputNameCrateNameReplacement,
  outputNameSeparator,
  publishStateFields,
} from './constants.ts';

/**
 The revision GitHub reports as the pre-push head of a first push. No commit carries it, so the version a push started
 from is unknown and a crate whose manifest the push changed counts as bumped, which is how a first push publishes.
 */
const noPrePushHead = '0'.repeat(maximumShaLength);

//region Names the workflow and the program share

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
 The name of one output of the detect job.

 A crate name holds hyphens, and a workflow expression reads `a-b` as a subtraction, so a crate's hyphens are written
 as underscores in an output name; two crate names that would collide are refused, so every name belongs to one crate.

 @param crate - crate name as crates.io spells it

 @param field - the fact the output carries

 @returns the output name

 @example
 ```ts
 outputName({ crate: 'forbidden-strings', field: publishStateFields.version });
 ```
 */
export function outputName({
  crate,
  field,
}: {
  readonly crate: string;
  readonly field: string;
}): string {
  return `${crate.split('-')
    .join(outputNameCrateNameReplacement)}${outputNameSeparator}${field}`;
}

/**
 Every output name the detect job declares: one per fact of every crate, then the two that report a crate whose state
 could not be computed.

 The workflow's `outputs:` map, the names its jobs read and the program's output file are all built from this list, and
 a unit test compares the three.

 @param registry - the registry the detect program reads

 @returns the output names, in the order the outputs are declared

 @example
 ```ts
 declaredOutputNames(registry);
 ```
 */
export function declaredOutputNames(registry: CrateRegistry): readonly string[] {
  return [
    ...[...registry.keys()].flatMap(function outputsOf(crate) {
      return fieldsOfCrate(crate);
    }),
    detectionOutputFields.failed,
    detectionOutputFields.errors,
  ];
}

/**
 The output names of one crate.

 @param crate - crate name as crates.io spells it

 @returns the output names of that crate, in declared order

 @example
 ```ts
 fieldsOfCrate('monochromatic-lint');
 ```
 */
function fieldsOfCrate(crate: string): readonly string[] {
  return [
    publishStateFields.shouldPublish,
    publishStateFields.version,
    publishStateFields.goesToCratesIo,
    publishStateFields.detected,
  ].map(function named(field) {
    return outputName({
      crate,
      field,
    });
  });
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

//endregion Names the workflow and the program share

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
