/**
 What a change of the root `BUILD` reaches, read from the targets that changed.

 The file is generated and changes many times a day, mostly in lists that name one package's files. A change selects what
 the changed targets reach: every package when the job itself runs one of them, the packages whose run reaches one, the
 package a changed list of files is for, and otherwise nothing. A file that cannot be read as targets selects every
 package.

 Imports only `node:` modules and sibling files that do, because the plan runs with the runner's own Node.

 @module
 */

import {
  buildDeclarationsOf,
  folderAddressesIn,
  type BuildDeclaration,
} from './ci-push-checks-build-file-declarations.ts';
import { addressOf, } from './ci-push-checks-build-targets.ts';
import {
  NOTHING_FOUND,
  present,
  WHOLE_TREE_START,
  type Absence,
  type ChangedPaths,
} from './ci-push-checks-types.ts';

//region Constants

/**
 The root `BUILD` file.
 */
export const ROOT_BUILD_PATH = 'BUILD';

/**
 The list of the root files every test is given, whose change reaches every run of Pants.
 */
const EVERY_TEST_INPUTS_TARGET = 'sandbox_root_inputs';

/**
 What the name of a list of one package's files starts with; the rest of the name is the package folder with `_` for `/`.
 */
const PACKAGE_LIST_PREFIXES: readonly string[] = [
  'workspace_sources_',
  'external_inputs_',
];

//endregion Constants

//region What a job runs and what a change reaches

/**
 What one check's job runs, as far as the root `BUILD` can change it.
 */
export type RootBuildJob = {
  /**
   The texts that name what the job itself runs: its own lines, its composite actions, the programs those start and the
   settings Pants reads. None for a job that runs no Pants.
   */
  readonly ownTexts: readonly string[];
  /**
   The addresses of the targets the job runs for one package folder.
   */
  readonly startsOf: (folder: string,) => readonly string[];
};

/**
 What one change of the root `BUILD` reaches.
 */
export type RootBuildImpact = {
  /**
   Whether it reaches every package.
   */
  readonly all: boolean;
  /**
   Why it reaches every package, or an empty string.
   */
  readonly reason: string;
  /**
   The folders whose run reaches a changed target, so that what depends on them is reached too.
   */
  readonly reached: readonly string[];
  /**
   The folders a changed list of files is for, from which nothing spreads.
   */
  readonly listed: readonly string[];
};

//endregion What a job runs and what a change reaches

//region Comparing the two files

/**
 A root `BUILD` as the comparison reads it.
 */
type ReadRoot = {
  /**
   Each named declaration, by its name.
   */
  readonly byName: ReadonlyMap<string, BuildDeclaration>;
  /**
   Every declaration with no name, as one text.
   */
  readonly unnamed: string;
};

/**
 One root `BUILD` read.

 @param text - the file's text

 @returns its declarations, or nothing for a file that cannot be followed, names no target or names one twice

 @example
 ```ts
 readRootOf('files(name="a", sources=["b"])\n');
 ```
 */
function readRootOf(text: string,): Absence<ReadRoot> {
  /**
   Every declaration of the file.
   */
  const read = buildDeclarationsOf(text,);
  if (!read.present) return NOTHING_FOUND;
  /**
   The named ones.
   */
  const byName = new Map<string, BuildDeclaration>();
  /**
   The texts of the others.
   */
  const unnamed: string[] = [];
  for (const declaration of read.value) {
    if (declaration.name === '') {
      unnamed.push(declaration.text,);
      continue;
    }
    if (byName.has(declaration.name,)) return NOTHING_FOUND;
    byName.set(
      declaration.name,
      declaration,
    );
  }
  if (byName.size === 0) return NOTHING_FOUND;
  return present({
    byName,
    unnamed: unnamed.join('\n',),
  },);
}

/**
 The names of the targets that differ between two root `BUILD` files: changed, added or removed.

 @param before - the file at the start of the range

 @param after - the file at the commit under test

 @returns each name once

 @example
 ```ts
 changedNamesOf({ before, after });
 ```
 */
function changedNamesOf({
  before,
  after,
}: {
  readonly before: ReadRoot;
  readonly after: ReadRoot;
},): readonly string[] {
  return [
    ...new Set([
      ...before.byName
        .keys(),
      ...after.byName
        .keys(),
    ],),
  ].filter(function differs(name: string,): boolean {
    return before.byName
      .get(name,)
      ?.text
      !== after.byName
        .get(name,)
        ?.text;
  },);
}

//endregion Comparing the two files

//region Following what a run reaches

/**
 What following some targets found.
 */
type Followed = {
  /**
   The names of the root targets named along the way, declared or not.
   */
  readonly rootNames: ReadonlySet<string>;
  /**
   Whether every `BUILD` file on the way could be read.
   */
  readonly readable: boolean;
};

/**
 The root targets some targets name, directly or through what they name.

 @param starts - the addresses to start from, as `//folder:name`

 @param rootByName - the root's declarations

 @param declarationsOf - reads the declarations of one package folder's `BUILD` file by name, or nothing for a file that
   cannot be followed

 @returns the root names reached

 @example
 ```ts
 followed({ starts: ['//package/a/b:test.unit'], rootByName, declarationsOf });
 ```
 */
function followed({
  starts,
  rootByName,
  declarationsOf,
}: {
  readonly starts: readonly string[];
  readonly rootByName: ReadonlyMap<string, BuildDeclaration>;
  readonly declarationsOf: (folder: string,) => Absence<ReadonlyMap<string, BuildDeclaration>>;
},): Followed {
  /**
   The root names found.
   */
  const rootNames = new Set<string>();
  /**
   The addresses followed, each as folder and name.
   */
  const seen = new Set<string>();
  /**
   Whether a file could not be read.
   */
  const lost = { file: false, };
  /**
   The addresses still to follow, each with the folder of the file that names it.
   */
  const pending = starts.map(function fromRoot(address: string,) {
    return {
      from: '',
      address,
    };
  },);
  while (pending.length > 0) {
    /**
     The next one.
     */
    const next = pending.pop();
    if (next === undefined) break;
    /**
     The folder and name it means.
     */
    const {
      folder,
      name,
    } = addressOf(next,);
    /**
     How it is remembered.
     */
    const key = `${folder}:${name}`;
    if (seen.has(key,)) continue;
    seen.add(key,);
    if (folder === '') rootNames.add(name,);
    /**
     The declarations of the file it stands in.
     */
    const declarations = folder === '' ? present(rootByName,) : declarationsOf(folder,);
    if (!declarations.present) {
      lost.file = true;
      continue;
    }
    for (const reference of declarations.value
      .get(name,)
      ?.references
      ?? []) pending.push({
        from: folder,
        address: reference,
      },);
  }
  return {
    rootNames,
    readable: !lost.file,
  };
}

/**
 Some declarations by their names.

 @param declarations - the declarations

 @returns each by its name

 @example
 ```ts
 byNameOf([]); // an empty map
 ```
 */
function byNameOf(declarations: readonly BuildDeclaration[],): ReadonlyMap<string, BuildDeclaration> {
  return new Map(declarations.map(function entryOf(declaration: BuildDeclaration,) {
    return [
      declaration.name,
      declaration,
    ] as const;
  },),);
}

/**
 Reads the declarations of package `BUILD` files by name, each file once.

 @param buildTextOf - the text of one folder's `BUILD` file, empty for none

 @returns the reader

 @example
 ```ts
 declarationReaderOf(() => '')('package/a/b');
 ```
 */
function declarationReaderOf(
  buildTextOf: (folder: string,) => string,
): (folder: string,) => Absence<ReadonlyMap<string, BuildDeclaration>> {
  /**
   What each folder read gave.
   */
  const held = new Map<string, Absence<ReadonlyMap<string, BuildDeclaration>>>();
  return function declarationsOf(folder: string,): Absence<ReadonlyMap<string, BuildDeclaration>> {
    /**
     The answer an earlier read gave.
     */
    const earlier = held.get(folder,);
    if (earlier !== undefined) return earlier;
    /**
     The folder's declarations.
     */
    const read = buildDeclarationsOf(buildTextOf(folder,),);
    /**
     Them by name.
     */
    const answer: Absence<ReadonlyMap<string, BuildDeclaration>> = read.present
      ? present(byNameOf(read.value,),)
      : NOTHING_FOUND;
    held.set(
      folder,
      answer,
    );
    return answer;
  };
}

//endregion Following what a run reaches

//region What one change reaches

/**
 Whether a changed target of the root is a list of one package's files.

 @param name - the root target

 @returns whether its name says so

 @example
 ```ts
 isPackageList('workspace_sources_package_a_b'); // true
 ```
 */
function isPackageList(name: string,): boolean {
  return PACKAGE_LIST_PREFIXES.some(function starts(prefix: string,): boolean {
    return name.startsWith(prefix,);
  },);
}

/**
 An answer that reaches every package.

 @param reason - why

 @returns the answer

 @example
 ```ts
 everything('the root BUILD cannot be read as targets');
 ```
 */
function everything(reason: string,): RootBuildImpact {
  return {
    all: true,
    reason,
    reached: [],
    listed: [],
  };
}

/**
 What a change of the root `BUILD` reaches for one check's job.

 @param before - the file at the start of the range, empty when that commit holds none

 @param after - the file at the commit under test

 @param job - what the check's job runs

 @param folders - every package folder

 @param buildTextOf - the text of one folder's `BUILD` file at the commit under test, empty for none

 @returns what the change reaches

 @example
 ```ts
 rootBuildImpactOf({ before, after, job, folders: ['package/a/b'], buildTextOf });
 ```
 */
export function rootBuildImpactOf({
  before,
  after,
  job,
  folders,
  buildTextOf,
}: {
  readonly before: string;
  readonly after: string;
  readonly job: RootBuildJob;
  readonly folders: readonly string[];
  readonly buildTextOf: (folder: string,) => string;
},): RootBuildImpact {
  /**
   The file at the start of the range.
   */
  const earlier = readRootOf(before,);
  /**
   The file under test.
   */
  const later = readRootOf(after,);
  if ((!earlier.present) || (!later.present)) return everything('the root BUILD cannot be read as targets',);
  if (earlier.value
    .unnamed
    !== later.value
      .unnamed) return everything('the root BUILD changed a declaration with no name',);
  /**
   The targets that differ.
   */
  const changed = changedNamesOf({
    before: earlier.value,
    after: later.value,
  },);
  if (changed.length === 0) return {
    all: false,
    reason: '',
    reached: [],
    listed: [],
  };
  /**
   Reads each package's declarations once.
   */
  const declarationsOf = declarationReaderOf(buildTextOf,);
  /**
   The root targets the job itself runs.
   */
  const own = followed({
    starts: job.ownTexts
      .length
      === 0
      ? []
      : [
        `//:${EVERY_TEST_INPUTS_TARGET}`,
        ...job.ownTexts
          .flatMap(function addressesOfText(text: string,): readonly string[] {
            return folderAddressesIn(text,);
          },)
          .filter(function isOfRoot(address: string,): boolean {
            return address.startsWith('//:',);
          },),
      ],
    rootByName: later.value
      .byName,
    declarationsOf,
  },);
  /**
   A changed target the job itself runs.
   */
  const run = changed.find(function isRun(name: string,): boolean {
    return own.rootNames
      .has(name,);
  },);
  if (run !== undefined) return everything(`the root BUILD changed ${run}, which the job itself runs`,);
  /**
   What each package's run reaches.
   */
  const reaches = new Map(folders.map(function reachOf(folder: string,) {
    return [
      folder,
      followed({
        starts: job.startsOf(folder,),
        rootByName: later.value
          .byName,
        declarationsOf,
      },),
    ] as const;
  },),);
  /**
   The folders whose run reaches one target, a folder whose files cannot be followed among them.

   @param name - the root target

   @returns those folders

   @example
   ```ts
   reachersOf('cargo');
   ```
   */
  function reachersOf(name: string,): readonly string[] {
    return folders.filter(function reaches_(folder: string,): boolean {
      /**
       What the folder's run reaches.
       */
      const reach = reaches.get(folder,);
      return (reach === undefined)
        || (!reach.readable)
        || reach.rootNames
          .has(name,);
    },);
  }
  /**
   The folders reached through what they run.
   */
  const reached = changed.filter(function isTool(name: string,): boolean {
    return !isPackageList(name,);
  },)
    .flatMap(reachersOf,);
  /**
   The folders a changed list is for, or whose run names it.
   */
  const listed = changed.filter(isPackageList,)
    .flatMap(function foldersOfList(name: string,): readonly string[] {
      return [
        ...reachersOf(name,),
        ...folders.filter(function isFor(folder: string,): boolean {
          return PACKAGE_LIST_PREFIXES.some(function names(prefix: string,): boolean {
            return name === `${prefix}${folder.replaceAll(
              '/',
              '_',
            )}`;
          },);
        },),
      ];
    },);
  return {
    all: false,
    reason: '',
    reached: [...new Set(reached,),],
    listed: [...new Set(listed,),],
  };
}

//endregion What one change reaches

//region Reading it for one range

/**
 Reads what the root `BUILD` change of the range from one commit reaches.
 */
export type RootBuildImpactReader = (start: string,) => Promise<RootBuildImpact>;

/**
 The root `BUILD`'s part in one range: nothing for a range that did not change it, for a whole-tree range, or for a plan
 given no reader, which leaves the file a shared input that selects everything.

 @param changed - the range

 @param impactFrom - reads what the change reaches

 @returns an object holding the impact, or holding nothing

 @example
 ```ts
 await rootBuildOfRange({ changed, impactFrom });
 ```
 */
export async function rootBuildOfRange({
  changed,
  impactFrom,
}: {
  readonly changed: ChangedPaths;
  readonly impactFrom?: RootBuildImpactReader;
},): Promise<{ readonly rootBuild?: RootBuildImpact; }> {
  if ((impactFrom === undefined) || (changed.start === WHOLE_TREE_START)
    || (!changed.paths
      .has(ROOT_BUILD_PATH,))) return {};
  return { rootBuild: await impactFrom(changed.start,), };
}

/**
 The changed paths a check's shared inputs still judge: all of them but the root `BUILD` when its change was read by
 content.

 @param paths - the changed paths

 @param rootBuildWasRead - whether the root `BUILD`'s change was read by content

 @returns those paths

 @example
 ```ts
 pathsForSharedInputsOf({ paths: ['BUILD', 'pants.toml'], rootBuildWasRead: true }); // ['pants.toml']
 ```
 */
export function pathsForSharedInputsOf({
  paths,
  rootBuildWasRead,
}: {
  readonly paths: readonly string[];
  readonly rootBuildWasRead: boolean;
},): readonly string[] {
  if (!rootBuildWasRead) return paths;
  return paths.filter(function isAnother(path: string,): boolean {
    return path !== ROOT_BUILD_PATH;
  },);
}

//endregion Reading it for one range
