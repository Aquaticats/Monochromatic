/**
 What a change of a list module with one entry for each package or task reaches, read from its two versions' entries.

 A changed entry chooses the packages its identity names. A changed `reason` chooses nobody. A change the entries
 cannot explain, like one to a constant outside the entries, or two texts whose entries cannot be read, chooses every
 package as before by leaving the file among the shared inputs.

 Imports only `node:` modules and sibling files that do, because the plan runs with the runner's own Node.

 @module
 */

import {
  PACKAGE_FOLDER_PART_COUNT,
  parsePackageListText,
  type PackageListEntry,
} from './ci-push-checks-package-list-entries.ts';
import { isAmongSharedPaths, } from './ci-push-checks-per-package-selection.ts';
import {
  NOTHING_FOUND,
  present,
  WHOLE_TREE_START,
  type Absence,
  type CommitTextReader,
} from './ci-push-checks-types.ts';

//region Constants and shapes

/**
 The list modules the four package-by-package jobs load whose entries name packages or tasks.
 */
export const PACKAGE_LIST_DATA_PATHS: readonly string[] = [
  'package/monorepo-task/core-exec/src/ci-push-checks-container-tests.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-fuzz.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-exemptions.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-test-tasks-no-job-runs.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-tested-package-exemptions.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-tested-package-runner-needs.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-tested-package-times.data.json',
  'package/monorepo-task/core-exec/src/ci-push-checks-browser-tests-times.data.json',
];

/**
 The same paths as a set.
 */
const PACKAGE_LIST_DATA_PATH_SET = new Set(PACKAGE_LIST_DATA_PATHS,);

/**
 The characters that make a package folder a pattern rather than one folder.
 */
const GLOB_CHARACTERS = '*?{}';

/**
 What the list modules of one range chose.
 */
export type PackageListChanges = {
  /**
   The changed list files read by their entries, which no longer select every package.
   */
  readonly readPaths: ReadonlySet<string>;
  /**
   The package folders the changed entries name.
   */
  readonly listed: readonly string[];
};

//endregion Constants and shapes

//region Reading one list's names

/**
 Whether one changed path is a list module this reader understands.

 @param path - repository-relative path

 @returns whether it is one of them

 @example
 ```ts
 isPackageListDataPath('package/monorepo-task/core-exec/src/ci-push-checks-fuzz.data.ts'); // true
 ```
 */
export function isPackageListDataPath(path: string,): boolean {
  return PACKAGE_LIST_DATA_PATH_SET.has(path,);
}

/**
 Whether one package folder part is a glob.

 @param part - one part of a path

 @returns whether it holds a glob character

 @example
 ```ts
 hasGlob('*'); // true
 ```
 */
function hasGlob(part: string,): boolean {
  for (const character of part) {
    if (GLOB_CHARACTERS.includes(character,)) return true;
  }
  return false;
}

/**
 The path part of one Pants address, which is the address without its leading slashes and target part.

 @param address - a Pants address

 @returns the path the address names before its colon

 @example
 ```ts
 pathOfAddress('//package/a/core:test:unit'); // 'package/a/core'
 ```
 */
function pathOfAddress(address: string,): string {
  /**
   Where the address's target part begins, or -1 when it names none.
   */
  const colon = address.indexOf(
    ':',
    2,
  );
  if (colon === (-1)) return address.slice(2,);
  return address.slice(
    2,
    colon,
  );
}

/**
 The package folders one identity names, or `all` when it names a pattern of packages.

 @param identity - a package folder or task address

 @returns the folders, empty for an address outside `package/`, or `all` for a glob

 @example
 ```ts
 foldersOfIdentity('//package/a/core:test:unit'); // ['package/a/core']
 ```
 */
function foldersOfIdentity(identity: string,): readonly string[] | 'all' {
  /**
   The path part of a Pants address, or the identity itself for a folder.
   */
  const path = identity.startsWith('//',)
    ? pathOfAddress(identity,)
    : identity;
  if ((!path.startsWith('package/',)) && (!identity.startsWith('//',))) return [];
  /**
   The path's parts.
   */
  const parts = path.split('/',);
  if ((parts[0] !== 'package') || (parts.length < PACKAGE_FOLDER_PART_COUNT)) return [];
  /**
   The leading parts that name one package folder.
   */
  const folderParts = parts.slice(
    0,
    PACKAGE_FOLDER_PART_COUNT,
  );
  if (folderParts.some(hasGlob,)) return 'all';
  return [folderParts.join('/',),];
}

/**
 One list's entries by their identity.

 @param entries - the parsed entries

 @returns each entry by its key

 @example
 ```ts
 entriesByKey(parsed.value.entries);
 ```
 */
function entriesByKey(
  entries: readonly PackageListEntry[],
): ReadonlyMap<string, PackageListEntry> {
  /**
   The entries read so far.
   */
  const byKey = new Map<string, PackageListEntry>();
  for (const entry of entries) byKey.set(
    entry.key,
    entry,
  );
  return byKey;
}

/**
 The package folders two versions of a list module choose.

 @param before - the module at the start of the range

 @param after - the module at the commit under test

 @returns the folders named by entries that differ, or nothing when the entries or the rest of the module cannot be
   read

 @example
 ```ts
 changedFoldersOfListTexts({ before: '', after: '' }); // { present: false }
 ```
 */
export function changedFoldersOfListTexts({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},): Absence<readonly string[]> {
  /**
   The module at the start of the range.
   */
  const earlier = parsePackageListText(before,);
  /**
   The module at the commit under test.
   */
  const later = parsePackageListText(after,);
  if (!earlier.present) return NOTHING_FOUND;
  if (!later.present) return NOTHING_FOUND;
  /**
   The module read at the start of the range.
   */
  const earlierModule = earlier.value;
  /**
   The module read under test.
   */
  const laterModule = later.value;
  /**
   The text outside the entries at the start of the range.
   */
  const earlierSkeleton = earlierModule.skeleton;
  /**
   The text outside the entries under test.
   */
  const laterSkeleton = laterModule.skeleton;
  if (earlierSkeleton !== laterSkeleton) return NOTHING_FOUND;
  /**
   Each list's entries by their identity.
   */
  const earlierEntries = entriesByKey(earlierModule.entries,);
  /**
   The later entries by their identity.
   */
  const laterEntries = entriesByKey(laterModule.entries,);
  /**
   Every identity either version holds.
   */
  const keys = new Set([
    ...earlierEntries.keys(),
    ...laterEntries.keys(),
  ],);
  /**
   The values that name packages or tasks of an entry that changed.
   */
  const identities = new Set<string>();
  for (const key of keys) {
    /**
     The entry before the range.
     */
    const old = earlierEntries.get(key,);
    /**
     The entry under test.
     */
    const current = laterEntries.get(key,);
    if (old === undefined) {
      for (const identity of current?.identities ?? []) identities.add(identity,);
      continue;
    }
    if (current === undefined) {
      for (const identity of old.identities) identities.add(identity,);
      continue;
    }
    if (old.body === current.body) continue;
    for (const identity of old.identities) identities.add(identity,);
    for (const identity of current.identities) identities.add(identity,);
  }
  /**
   The folders the changed entries name.
   */
  const folders = new Set<string>();
  for (const identity of identities) {
    /**
     The folders this identity names.
     */
    const named = foldersOfIdentity(identity,);
    if (named === 'all') return NOTHING_FOUND;
    for (const folder of named) folders.add(folder,);
  }
  return present([...folders,],);
}

/**
 Whether one value is a JSON object.

 @param value - the parsed value

 @returns whether it is a non-null object that is not an array

 @example
 ```ts
 isJsonObject({}); // true
 ```
 */
function isJsonObject(value: unknown,): value is Readonly<Record<string, unknown>> {
  if ((typeof value) !== 'object') return false;
  if (value === null) return false;
  return !Array.isArray(value,);
}

/**
 One JSON text parsed as an object, or nothing for text that is no JSON object.

 @param text - the JSON text

 @returns the object, or nothing

 @example
 ```ts
 jsonObjectOf('{}'); // { present: true, value: {} }
 ```
 */
function jsonObjectOf(text: string,): Absence<Readonly<Record<string, unknown>>> {
  try {
    /**
     The parsed value.
     */
    const parsed: unknown = JSON.parse(text,);
    if (!isJsonObject(parsed,)) return NOTHING_FOUND;
    return present(parsed,);
  }
  catch (error) {
    // JSON the reader cannot parse is a file the entries cannot explain, which keeps it a shared input.
    void String(error,);
    return NOTHING_FOUND;
  }
}

/**
 The package folders two versions of a JSON record keyed by package folder choose.

 @param before - the record at the start of the range

 @param after - the record at the commit under test

 @returns the folders named by keys that changed, or nothing when a record cannot be read or a changed key names no
   package folder

 @example
 ```ts
 changedFoldersOfJsonListTexts({ before: '{"package/a/core": 1}', after: '{"package/a/core": 2}' });
 ```
 */
export function changedFoldersOfJsonListTexts({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},): Absence<readonly string[]> {
  /**
   The record at the start of the range.
   */
  const earlier = jsonObjectOf(before,);
  /**
   The record at the commit under test.
   */
  const later = jsonObjectOf(after,);
  if (!earlier.present) return NOTHING_FOUND;
  if (!later.present) return NOTHING_FOUND;
  /**
   The record read at the start of the range.
   */
  const earlierRecord = earlier.value;
  /**
   The record read under test.
   */
  const laterRecord = later.value;
  /**
   Every key either version holds.
   */
  const keys = new Set([
    ...Object.keys(earlierRecord,),
    ...Object.keys(laterRecord,),
  ],);
  /**
   The folders whose entry changed.
   */
  const folders = new Set<string>();
  for (const key of keys) {
    /**
     The entry's text at each end.
     */
    const oldText = JSON.stringify(earlierRecord[key],);
    /**
     The entry's text under test.
     */
    const newText = JSON.stringify(laterRecord[key],);
    if (oldText === newText) continue;
    /**
     The folders this key names.
     */
    const named = foldersOfIdentity(key,);
    if (named === 'all') return NOTHING_FOUND;
    if (named.length === 0) return NOTHING_FOUND;
    for (const folder of named) folders.add(folder,);
  }
  return present([...folders,],);
}

//endregion Reading one list's names

//region Reading one range's list changes

/**
 What the changed list modules of one range reach.

 @param paths - the changed paths that this check's shared inputs match

 @param start - the commit the range starts at

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns the list files read by their entries and the folders they name

 @example
 ```ts
 await packageListChangesOfRange({ paths, start, headCommit, textAt });
 ```
 */
export async function packageListChangesOfRange({
  paths,
  start,
  headCommit,
  textAt,
}: {
  readonly paths: readonly string[];
  readonly start: string;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<PackageListChanges> {
  /**
   The list files read by their entries.
   */
  const readPaths = new Set<string>();
  /**
   The folders their changed entries name.
   */
  const listed = new Set<string>();
  if (start === WHOLE_TREE_START) return {
    readPaths,
    listed: [],
  };
  /**
   The list files this check loaded that changed.
   */
  const considered = paths.filter(isPackageListDataPath,);
  /**
   Each file's text at the range's two commits.
   */
  const readings = await Promise.all(considered.map(async function readEnds(path: string,): Promise<{
    readonly path: string;
    readonly before: string;
    readonly after: string;
  }> {
    /**
     The two ends' texts.
     */
    const ends = await Promise.all([
      start,
      headCommit,
    ].map(async function textOfEnd(commit: string,): Promise<string> {
      return await textAt({
        commit,
        path,
      },);
    },),);
    return {
      path,
      before: ends[0] ?? '',
      after: ends[1] ?? '',
    };
  },),);
  for (const reading of readings) {
    if ((reading.before === '') || (reading.after === '')) continue;
    /**
     The path of the file read.
     */
    const listPath = reading.path;
    /**
     Whether the file is a JSON record.
     */
    const isJson = listPath.endsWith('.json',);
    /**
     The folders the entries that changed name.
     */
    const folders = isJson
      ? changedFoldersOfJsonListTexts({
        before: reading.before,
        after: reading.after,
      },)
      : changedFoldersOfListTexts({
        before: reading.before,
        after: reading.after,
      },);
    if (!folders.present) continue;
    readPaths.add(reading.path,);
    for (const folder of folders.value) listed.add(folder,);
  }
  return {
    readPaths,
    listed: [...listed,],
  };
}

/**
 The changed list modules this check loaded, read by their entries.

 @param paths - the changed paths of the range

 @param sharedPatterns - the check's shared input patterns

 @param jobFiles - the files the check's job runs, without which no list is read

 @param start - the commit the range starts at

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns the list files read by their entries and the folders they name

 @example
 ```ts
 await packageListChangesAmongShared({ paths, sharedPatterns, start, headCommit, textAt });
 ```
 */
export async function packageListChangesAmongShared({
  paths,
  sharedPatterns,
  jobFiles,
  start,
  headCommit,
  textAt,
}: {
  readonly paths: readonly string[];
  readonly sharedPatterns: readonly string[];
  readonly jobFiles?: readonly string[];
  readonly start: string;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<PackageListChanges> {
  /**
   The list files this check's job runs, named by its job files or as exact shared paths.
   */
  const ranLists = new Set([
    ...(jobFiles ?? []).filter(isPackageListDataPath,),
    ...sharedPatterns.filter(isPackageListDataPath,),
  ],);
  return await packageListChangesOfRange({
    paths: paths.filter(function isSharedList(path: string,): boolean {
      return ranLists.has(path,) && isAmongSharedPaths({
        path,
        patterns: sharedPatterns,
      },);
    },),
    start,
    headCommit,
    textAt,
  },);
}

//endregion Reading one range's list changes
