/**
 Which workspace packages a change of `pnpm-lock.yaml` can have changed: the ones whose own lock entry differs, and the ones
 whose resolved dependencies, direct or through other packages, differ.

 A lock changes many times a day here, mostly by one package's dependencies or a new package, so selecting every package
 for each change would run everything on most pushes. Anything this module cannot read, and anything that reaches every
 package, answers `all`, which is the answer that skips nothing.

 @module
 */

import {
  lockFileOf,
  type LockedDependency,
  type LockEntry,
  type LockFile,
} from './ci-push-checks-per-package-lock-layout.ts';
import { orderedFoldersOf, } from './ci-push-checks-per-package-selection.ts';
import { namedListOf, } from './ci-push-checks-reason-lists.ts';

//region Constants

/**
 The top-level sections whose change reaches a package only through `importers`, `snapshots` and `packages`, which are
 compared themselves: a catalog or an override changes a resolved version, and a patch changes a snapshot's own key.
 */
const SECTIONS_SEEN_THROUGH_RESOLUTIONS: ReadonlySet<string> = new Set([
  'catalogs',
  'importers',
  'overrides',
  'packages',
  'patchedDependencies',
  'snapshots',
],);

/**
 The importer pnpm names the repository root by.
 */
const ROOT_IMPORTER = '.';

//endregion Constants

//region What a change reaches

/**
 What one change of the lock reaches.
 */
export type LockImpact =
  | {
    /**
     Whether every package can have changed.
     */
    readonly all: true;
    /**
     Why, in words a reader of the run's log acts on.
     */
    readonly reason: string;
  }
    | {
    /**
     Whether every package can have changed.
     */
      readonly all: false;
    /**
     The package folders whose dependencies changed, ordered.
     */
      readonly folders: readonly string[];
    };

//endregion What a change reaches

//region Comparing two lock files

/**
 The `name@version` a snapshot key names, which is the key without the peers pnpm appends.

 @param key - a snapshot key

 @returns the key up to its first parenthesis

 @example
 ```ts
 withoutPeers('a@1.0.0(zod@4.6.7)'); // 'a@1.0.0'
 ```
 */
function withoutPeers(key: string,): string {
  /**
   Where the peers begin.
   */
  const openAt = key.indexOf('(',);
  return openAt === (-1) ? key : key.slice(
    0,
    openAt,
  );
}

/**
 The snapshot one dependency resolves to, when it resolves to one: a workspace link resolves to a folder and to none.

 @param dependency - a declared dependency

 @param snapshots - the lock's resolved graph

 @returns the snapshot key, or an empty string

 @example
 ```ts
 snapshotKeyOf({ dependency: { name: 'tslib', value: '2.9.1' }, snapshots }); // 'tslib@2.9.1'
 ```
 */
function snapshotKeyOf({
  dependency,
  snapshots,
}: {
  readonly dependency: LockedDependency;
  readonly snapshots: ReadonlyMap<string, LockEntry>;
},): string {
  /**
   The key of a dependency declared under its own name.
   */
  const own = `${dependency.name}@${dependency.value}`;
  if (snapshots.has(own,)) return own;
  // An alias writes the whole key as its value.
  return snapshots.has(dependency.value,) ? dependency.value : '';
}

/**
 The keys of one section whose block differs between two lock files, those only one of them holds included.

 @param before - the earlier entries

 @param after - the later entries

 @returns the differing keys

 @example
 ```ts
 changedKeysOf({ before, after });
 ```
 */
function changedKeysOf({
  before,
  after,
}: {
  readonly before: ReadonlyMap<string, LockEntry>;
  readonly after: ReadonlyMap<string, LockEntry>;
},): ReadonlySet<string> {
  /**
   The keys that differ.
   */
  const changed = new Set<string>();
  for (const [key, entry,] of after) {
    if (before.get(key,)
      ?.text
      !== entry.text) changed.add(key,);
  }
  for (const key of before.keys()) {
    if (!after.has(key,)) changed.add(key,);
  }
  return changed;
}

/**
 Every snapshot whose own resolution changed or that reaches one that did, through any number of dependencies.

 @param lock - the later lock file

 @param changed - the snapshot keys that differ

 @returns the affected snapshot keys

 @example
 ```ts
 reachingSnapshots({ lock, changed });
 ```
 */
function reachingSnapshots({
  lock,
  changed,
}: {
  readonly lock: LockFile;
  readonly changed: ReadonlySet<string>;
},): ReadonlySet<string> {
  /**
   The snapshots that declare each snapshot.
   */
  const declaredBy = new Map<string, string[]>();
  for (const [key, entry,] of lock.snapshots) {
    for (const dependency of entry.dependencies) {
      /**
       The snapshot this dependency resolves to.
       */
      const target = snapshotKeyOf({
        dependency,
        snapshots: lock.snapshots,
      },);
      if (target === '') continue;
      /**
       The snapshots already known to declare the target.
       */
      const list = declaredBy.get(target,);
      if (list === undefined) declaredBy.set(
        target,
        [key,],
      );
      else list.push(key,);
    }
  }
  /**
   The affected snapshots seen so far.
   */
  const affected = new Set<string>(changed,);
  /**
   The affected snapshots whose own dependents are still to be followed.
   */
  const stack = [...affected,];
  while (stack.length > 0) {
    /**
     The snapshot at the top of the stack.
     */
    const current = stack.pop() ?? '';
    for (const dependent of declaredBy.get(current,) ?? []) {
      if (affected.has(dependent,)) continue;
      affected.add(dependent,);
      stack.push(dependent,);
    }
  }
  return affected;
}

/**
 The root importer's registry dependencies as one text, which every package can reach by looking up the folders above it.

 @param lock - one lock file

 @returns each dependency that is no workspace link, ordered

 @example
 ```ts
 rootRegistryDependenciesOf(lock); // 'typescript@5.9.0'
 ```
 */
function rootRegistryDependenciesOf(lock: LockFile,): readonly string[] {
  return (lock.importers
    .get(ROOT_IMPORTER,)
    ?.dependencies
    ?? [])
    .filter(function isRegistry(dependency,): boolean {
      return !dependency.value
        .startsWith('link:',);
    },)
    .map(function spell(dependency,): string {
      return `${dependency.name}@${dependency.value}`;
    },)
    .toSorted(function byText(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },);
}

/**
 One lock's root importer registry dependencies by name.

 @param lock - one lock file

 @returns each dependency's resolved value by its name

 @example
 ```ts
 rootRegistryDependencyValuesOf(lock); // a map of 'rolldown' to '1.0.0'
 ```
 */
function rootRegistryDependencyValuesOf(lock: LockFile,): ReadonlyMap<string, string> {
  return new Map((lock.importers
    .get(ROOT_IMPORTER,)
    ?.dependencies
    ?? [])
    .filter(function isRegistry(dependency,): boolean {
      return !dependency.value
        .startsWith('link:',);
    },)
    .map(function entryOf(dependency,): readonly [
      string,
      string,
    ] {
      return [
        dependency.name,
        dependency.value,
      ] as const;
    },),);
}

/**
 The names of the root importer's registry dependencies whose resolved value differs between two lock files.

 @param earlier - the earlier lock file

 @param later - the later lock file

 @returns each changed dependency's name

 @example
 ```ts
 changedRootDependencyNamesOf({ earlier, later }); // ['rolldown']
 ```
 */
function changedRootDependencyNamesOf({
  earlier,
  later,
}: {
  readonly earlier: LockFile;
  readonly later: LockFile;
},): readonly string[] {
  /**
   The root's registry dependencies at the start of the range.
   */
  const before = rootRegistryDependencyValuesOf(earlier,);
  /**
   The root's registry dependencies at the head of the range.
   */
  const after = rootRegistryDependencyValuesOf(later,);
  return [...new Set([
    ...before.keys(),
    ...after.keys(),
  ],),].filter(function differs(name: string,): boolean {
    return before.get(name,) !== after.get(name,);
  },);
}

/**
 The package folders a change of the lock can have changed.

 @param before - the lock's text where the range starts

 @param after - the lock's text at this head

 @returns the folders whose own entry or resolved dependencies changed, or `all` when every package can have changed

 @example
 ```ts
 lockImpactOf({ before, after }); // { all: false, folders: ['package/a/core'] }
 ```
 */
export function lockImpactOf({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},): LockImpact {
  /**
   The earlier lock file.
   */
  const earlier = lockFileOf(before,);
  /**
   The later lock file.
   */
  const later = lockFileOf(after,);
  if ((earlier.importers
    .size
    === 0) || (later.importers
      .size
      === 0)) {
    return {
      all: true,
      reason: 'pnpm-lock.yaml could not be read: it names no importers',
    };
  }
  for (const name of new Set([
    ...earlier.sections
      .keys(),
    ...later.sections
      .keys(),
  ],)) {
    if (SECTIONS_SEEN_THROUGH_RESOLUTIONS.has(name,)) continue;
    if (earlier.sections
      .get(name,)
      !== later.sections
        .get(name,)) {
      return {
        all: true,
        reason: `pnpm-lock.yaml changed its ${name} section, which reaches every package`,
      };
    }
  }
  /**
   The registry dependencies of the root at each end.
   */
  const rootDependencies = [
    rootRegistryDependenciesOf(earlier,)
      .join(' ',),
    rootRegistryDependenciesOf(later,)
      .join(' ',),
  ];
  if (rootDependencies[0] !== rootDependencies[1]) {
    /**
     The root dependency names whose resolved value differs.
     */
    const names = namedListOf(changedRootDependencyNamesOf({
      earlier,
      later,
    },),);
    return {
      all: true,
      reason: names === ''
        ? 'pnpm-lock.yaml changed the dependencies of the repository root, which every package can reach'
        : `pnpm-lock.yaml changed the root importer's dependency row(s) ${names}, which every package can reach`,
    };
  }
  /**
   The `name@version` of every registry package whose own facts changed.
   */
  const changedPackages = changedKeysOf({
    before: earlier.packages,
    after: later.packages,
  },);
  /**
   The snapshots that differ in themselves or whose package does.
   */
  const changedSnapshots = new Set(changedKeysOf({
    before: earlier.snapshots,
    after: later.snapshots,
  },),);
  for (const key of later.snapshots
    .keys()) {
    if (changedPackages.has(withoutPeers(key,),)) changedSnapshots.add(key,);
  }
  /**
   Every snapshot that reaches one of those.
   */
  const affected = reachingSnapshots({
    lock: later,
    changed: changedSnapshots,
  },);
  /**
   The folders whose own entry differs or declares an affected snapshot.
   */
  const folders: string[] = [];
  for (const [folder, entry,] of later.importers) {
    if (folder === ROOT_IMPORTER) continue;
    /**
     Whether one dependency of this folder reaches an affected snapshot.
     */
    const reaches = entry.dependencies
      .some(function isAffected(dependency,): boolean {
        return affected.has(snapshotKeyOf({
          dependency,
          snapshots: later.snapshots,
        },),);
      },);
    if (reaches || (earlier.importers
      .get(folder,)
      ?.text
      !== entry.text)) folders.push(folder,);
  }
  return {
    all: false,
    folders: orderedFoldersOf(folders,),
  };
}

//endregion Comparing two lock files
