/**
 The ignored changes of a plan's ranges, read once per range and shared by every check.

 The check chooser asks for the same range from every check that shares a record commit. The version-only manifest
 comparison reads both ends of every changed manifest, so it is kept per range and not repeated for each check. The
 package-by-package checks take ranges without the paths they ignore, while fixed checks judge the ignored changes per
 check in `coverageOf`.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import {
  changedPathsWithoutIgnored,
  ignoredPathsOfAnyCheck,
  ignoredRangeChangesOfRange,
  type IgnoredRangeChanges,
} from './ci-push-checks-ignored-range-changes.ts';
import type {
  CommitTextReader,
  CommitTextsReader,
} from './ci-push-checks-package-tests-check.ts';
import type { ChangedPaths, } from './ci-push-checks-types.ts';

//region The plan's ignored changes

/**
 What the check chooser shares about ignored changes across its checks.
 */
export type PlanIgnoredChanges = {
  /**
   Reads the ignored changes of one range, at most once per start commit.
   */
  readonly changesAt: (range: ChangedPaths,) => Promise<IgnoredRangeChanges>;
  /**
   Reads every path one range's package-by-package checks ignore.
   */
  readonly pathsAt: (range: ChangedPaths,) => Promise<ReadonlySet<string>>;
  /**
   Wraps an anchor's range reader so package-by-package checks read the range without its ignored paths.
   */
  readonly readableRangeAt: (rangeAt: (start: string,) => Promise<ChangedPaths>,) => (start: string,) => Promise<ChangedPaths>;
};

/**
 The plan's cache of ignored changes.

 @param headCommit - the commit under test

 @param textAt - reads one file's text at one commit

 @param textsAt - reads many files' texts at one commit, when the check chooser supplies one

 @returns the cached readers of ignored changes

 @example
 ```ts
 const ignored = ignoredChangesOfPlan({ headCommit, textAt });
 ```
 */
export function ignoredChangesOfPlan({
  headCommit,
  textAt,
  textsAt,
}: {
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly textsAt?: CommitTextsReader;
},): PlanIgnoredChanges {
  /**
   Each anchor's ignored changes, kept so they are read once per start commit.
   */
  const changesByStart = new Map<string, Promise<IgnoredRangeChanges>>();
  /**
   The ignored changes of one range, read at most once per start commit.

   @param range - the check's range

   @returns the version-only manifests and changelogs of the range

   @example
   ```ts
   await changesAt(range);
   ```
   */
  function changesAt(range: ChangedPaths,): Promise<IgnoredRangeChanges> {
    /**
     The read an earlier check already asked for, which a second check reuses.
     */
    const held = changesByStart.get(range.start,);
    if (held !== undefined) return held;
    /**
     This range's ignored changes, kept before they settle so a later check shares them.
     */
    const read = ignoredRangeChangesOfRange({
      changed: range,
      headCommit,
      textAt,
      ...(textsAt === undefined ? {} : { textsAt, }),
    },);
    changesByStart.set(
      range.start,
      read,
    );
    return read;
  }
  /**
   The ignored paths of one range, for the checks that decide package by package.

   @param range - the check's range

   @returns every version-only manifest and changelog path

   @example
   ```ts
   await pathsAt(range);
   ```
   */
  async function pathsAt(range: ChangedPaths,): Promise<ReadonlySet<string>> {
    return ignoredPathsOfAnyCheck({
      changes: await changesAt(range,),
    },);
  }
  return {
    changesAt,
    pathsAt,
    readableRangeAt: function readableRangeAtFor(rangeAt,) {
      return async function readableRangeAt(start: string,): Promise<ChangedPaths> {
        /**
         The range before its ignored changes are left out.
         */
        const range = await rangeAt(start,);
        return changedPathsWithoutIgnored({
          changed: range,
          ignoredPaths: await pathsAt(range,),
        },);
      };
    },
  };
}

//endregion The plan's ignored changes
