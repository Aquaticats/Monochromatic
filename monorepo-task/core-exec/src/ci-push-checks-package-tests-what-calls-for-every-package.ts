/**
 What in a range calls for the tests of every package: an input every package reads, a list whose entries could not be
 followed, and a tool that runs the tests.

 Imports only `node:` builtins and sibling modules that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { isReadList, } from './ci-push-checks-package-list-changes.ts';
import { testToolLockChangesOfRange, } from './ci-push-checks-package-tests-lock-changes.ts';
import { TOOL_LOCK_PATH, } from './ci-push-checks-package-tests-shared-inputs.ts';
import { sharedPathsAmong, } from './ci-push-checks-per-package-selection.ts';
import {
  namedListOf,
  sharedInputsChangedOf,
} from './ci-push-checks-reason-lists.ts';
import { toolLockChangeMovesRows, } from './ci-push-checks-tool-lock-rows.ts';
import type {
  ChangedPaths,
  CommitTextReader,
} from './ci-push-checks-types.ts';
import { CHECK_CATALOGUE_DATA_PATH, } from './ci-push-checks-what-a-catalogue-change-reaches.ts';
import {
  pathsForSharedInputsOf,
  type RootBuildImpact,
} from './ci-push-checks-what-a-root-build-change-reaches.ts';

/**
 Why a range calls for every package before its own changes are followed, or an empty string.

 @param changed - the check's range

 @param catalogueWasRead - whether a change of the check catalogue was read by content

 @param changedJobFiles - the changed files among the files the job runs, ordered

 @param followedLists - the changed lists whose entries were followed

 @param shared - the inputs that select every package's tests

 @param rootBuild - what the range's change of the root `BUILD` reaches, when it was read by content

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @param everyPackageAction - what the check does when every package is selected

 @returns the reason line, or an empty string

 @example
 ```ts
 await reasonForEveryPackageOf({ changed, catalogueWasRead: true, changedJobFiles: [], followedLists, shared: ['pants.toml'], headCommit, textAt, everyPackageAction: 'tests every package' });
 ```
 */
export async function reasonForEveryPackageOf({
  changed,
  catalogueWasRead,
  changedJobFiles,
  followedLists,
  shared,
  rootBuild,
  headCommit,
  textAt,
  everyPackageAction,
}: {
  readonly changed: ChangedPaths;
  readonly catalogueWasRead: boolean;
  readonly changedJobFiles: readonly string[];
  readonly followedLists: ReadonlySet<string>;
  readonly shared: readonly string[];
  readonly rootBuild?: RootBuildImpact;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly everyPackageAction: string;
},): Promise<string> {
  /**
   The changed paths, in the order the range listed them.
   */
  const paths = [...changed.paths,];
  if (paths.includes(CHECK_CATALOGUE_DATA_PATH,) && (!catalogueWasRead)) {
    return `${CHECK_CATALOGUE_DATA_PATH} could not be read, so it ${everyPackageAction}`;
  }
  /**
   A changed list the job loads whose entries could not be followed.
   */
  const unreadJobList = changedJobFiles.find(function isUnread(path: string,): boolean {
    return isReadList(path,) && (!followedLists.has(path,));
  },);
  if (unreadJobList !== undefined) {
    return `${unreadJobList} could not be read by its entries, so it ${everyPackageAction}`;
  }
  /**
   The changed paths that matched the shared inputs of every package's tests, without the lists read by their entries.
   */
  const sharedChanged = sharedPathsAmong({
    paths: pathsForSharedInputsOf({
      paths,
      rootBuildWasRead: rootBuild !== undefined,
    },),
    patterns: shared,
  },)
    .filter(function isStillShared(path: string,): boolean {
      return !followedLists.has(path,);
    },);
  if (sharedChanged.length > 0) {
    return `${sharedInputsChangedOf(sharedChanged,)}, so it ${everyPackageAction}`;
  }
  if (rootBuild?.all === true) {
    return `${rootBuild.reason}, so it ${everyPackageAction}`;
  }
  if (paths.includes(TOOL_LOCK_PATH,)) {
    /**
     What the range's change of the tool lock did to the tools that run the tests.
     */
    const toolChange = await testToolLockChangesOfRange({
      start: changed.start,
      headCommit,
      textAt,
    },);
    if (toolLockChangeMovesRows(toolChange,)) {
      return toolChange.readable
        ? `${TOOL_LOCK_PATH} changed the row(s) ${namedListOf(toolChange.rows,)} that run the tests, so it ${everyPackageAction}`
        : `${TOOL_LOCK_PATH} could not be read as a tool lock, so it ${everyPackageAction}`;
    }
  }
  return '';
}
