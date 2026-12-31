/**
 What a change of an input keyed by package, one entry each, reaches: `sandbox-deps.json` and
 `unit_test_exempt_packages.json`.

 Anything the check cannot read answers `all`, so a malformed input tests every package rather than nothing.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { isPackageFolder, } from './ci-push-checks-per-package-record-state.ts';
import { namedListOf, } from './ci-push-checks-reason-lists.ts';
import {
  ROOT_IMPORTER,
  type EntryImpact,
} from './ci-push-checks-package-tests-entry-impact.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region Reading JSON inputs

/**
 Whether a value is a non-null, non-array object.

 @param value - the value to narrow

 @returns whether the value is a record

 @example
 ```ts
 isRecordOf({}); // true
 ```
 */
function isRecordOf(value: unknown,): value is Readonly<Record<string, unknown>> {
  if ((typeof value) !== 'object') return false;
  if (value === null) return false;
  return !Array.isArray(value,);
}

/**
 One text parsed as a JSON object, or nothing when it is not one.

 @param text - the text

 @returns the object, or nothing for text that is no JSON object

 @example
 ```ts
 parsedObjectOf('{}'); // {}
 ```
 */
function parsedObjectOf(text: string,): Absence<Readonly<Record<string, unknown>>> {
  try {
    /**
     The parsed value.
     */
    const parsed: unknown = JSON.parse(text,);
    if (!isRecordOf(parsed,)) return NOTHING_FOUND;
    return present(parsed,);
  }
  catch (error) {
    // A file that is not JSON answers `all`, which the caller reads as every package.
    void String(error,);
    return NOTHING_FOUND;
  }
}

/**
 One property of a parsed object as an object, or nothing when it is not one.

 @param value - the property's value

 @returns the object, or nothing

 @example
 ```ts
 recordOf({}); // {}
 ```
 */
function recordOf(value: unknown,): Absence<Readonly<Record<string, unknown>>> {
  if (!isRecordOf(value,)) return NOTHING_FOUND;
  return present(value,);
}

/**
 The keys whose entry differs between two objects, those only one holds included.

 @param before - the earlier object

 @param after - the later object

 @returns each differing key

 @example
 ```ts
 changedKeysOf({ before: { a: 1 }, after: { a: 2 } }); // ['a']
 ```
 */
function changedKeysOf({
  before,
  after,
}: {
  readonly before: Readonly<Record<string, unknown>>;
  readonly after: Readonly<Record<string, unknown>>;
},): readonly string[] {
  return [...new Set([
    ...Object.keys(before,),
    ...Object.keys(after,),
  ],),].filter(function differs(key: string,): boolean {
    return JSON.stringify(before[key],) !== JSON.stringify(after[key],);
  },);
}

/**
 What a change of `sandbox-deps.json`'s entries reaches.

 @param before - the manifest at the start of the range

 @param after - the manifest at the commit under test

 @returns the packages whose entries changed, or every package when the root entry moved or the manifest cannot be read

 @example
 ```ts
 sandboxDepsImpactOf({ before: '{"packages":{}}', after: '{"packages":{}}' }); // { all: false, folders: [] }
 ```
 */
export function sandboxDepsImpactOf({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},): EntryImpact {
  /**
   The manifest at each end.
   */
  const [readEarlier, readLater,] = [
    parsedObjectOf(before,),
    parsedObjectOf(after,),
  ];
  if ((!readEarlier.present) || (!readLater.present)) return {
    all: true,
    reason: 'sandbox-deps.json could not be read as its packages',
  };
  /**
   Each package's entry at each end.
   */
  const [readEarlierPackages, readLaterPackages,] = [
    recordOf(readEarlier.value
      .packages,),
    recordOf(readLater.value
      .packages,),
  ];
  if ((!readEarlierPackages.present) || (!readLaterPackages.present)) return {
    all: true,
    reason: 'sandbox-deps.json could not be read as its packages',
  };
  /**
   The manifest's package entries at each end.
   */
  const earlierPackages = readEarlierPackages.value;
  /**
   The manifest's package entries at the commit under test.
   */
  const laterPackages = readLaterPackages.value;
  /**
   The package folders whose entries changed.
   */
  const folders: string[] = [];
  for (const key of changedKeysOf({
    before: earlierPackages,
    after: laterPackages,
  },)) {
    if (key === ROOT_IMPORTER) {
      /**
       The root entry at each end, as an object when both are readable.
       */
      const [earlierRoot, laterRoot,] = [
        recordOf(earlierPackages[ROOT_IMPORTER],),
        recordOf(laterPackages[ROOT_IMPORTER],),
      ];
      /**
       The dependency names whose root entry differs, when both entries could be read.
       */
      const changed = (earlierRoot.present && laterRoot.present)
        ? namedListOf(changedKeysOf({
          before: earlierRoot.value,
          after: laterRoot.value,
        },),)
        : '';
      return {
        all: true,
        reason: changed === ''
          ? 'sandbox-deps.json changed the root entry, whose dependencies every package can reach'
          : `sandbox-deps.json changed the root entry's dependencies ${changed}, which every package can reach`,
      };
    }
    if (!isPackageFolder(key,)) return {
      all: true,
      reason: `sandbox-deps.json changed ${key}, which is no package folder`,
    };
    folders.push(key,);
  }
  return {
    all: false,
    folders: folders.toSorted(),
  };
}

/**
 What a change of `unit_test_exempt_packages.json`'s entries reaches.

 @param before - the list at the start of the range

 @param after - the list at the commit under test

 @returns the packages whose entries changed, or every package when the list cannot be read

 @example
 ```ts
 unitTestExemptImpactOf({ before: '{}', after: '{}' }); // { all: false, folders: [] }
 ```
 */
export function unitTestExemptImpactOf({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},): EntryImpact {
  /**
   The list at each end.
   */
  const [readEarlier, readLater,] = [
    parsedObjectOf(before,),
    parsedObjectOf(after,),
  ];
  if ((!readEarlier.present) || (!readLater.present)) return {
    all: true,
    reason: 'unit_test_exempt_packages.json could not be read as JSON, so every package\'s test run fails',
  };
  /**
   The list's entries at each end.
   */
  const earlier = readEarlier.value;
  /**
   The list's entries at the commit under test.
   */
  const later = readLater.value;
  return {
    all: false,
    folders: changedKeysOf({
      before: earlier,
      after: later,
    },)
      .filter(function isPackageFolderEntry(folder: string,): boolean {
        return isPackageFolder(folder,);
      },)
      .toSorted(),
  };
}

//endregion Reading JSON inputs
