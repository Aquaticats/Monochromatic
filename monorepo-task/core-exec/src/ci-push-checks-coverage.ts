/**
 What one check reads out of a range: the paths its own patterns name, with the folders its dependencies live in added to
 them.

 The two halves of a check's coverage are joined here. The catalogue says which folders a check builds or tests, and the
 dependency graph says which other folders those folders' manifests declare, so a change to a dependency selects the
 check that consumes it.

 @module
 */

import {
  coveredFoldersOf,
  type DependencyGraph,
} from './ci-push-checks-manifests.ts';
import { SHARED_INPUT_PATTERNS, } from './ci-push-checks-catalogue.data.ts';
import {
  anyPathMatches,
  folderOfPattern,
  PATH_SEPARATOR,
} from './ci-push-checks-paths.ts';
import {
  ignoredPathsOfCheck,
  type IgnoredRangeChanges,
} from './ci-push-checks-ignored-range-changes.ts';
import { REASON_ITEM_LIMIT, } from './ci-push-checks-reason-lists.ts';
import { pathsForWorkflowJobOf, } from './ci-push-checks-what-a-workflow-change-reaches.ts';
import type {
  ChangedPaths,
  PushCheck,
} from './ci-push-checks-types.ts';

//region What one check reads

/**
 How many changed paths a reason line names before it says how many more there are.

 A reason line is one line in a run's log, so it names the paths that decided it and counts the rest.
 */
export const REASON_PATH_LIMIT: number = REASON_ITEM_LIMIT;

/**
 The ignored paths of a check that ignores none: a whole-tree or always-running check, or a range whose ignored
 changes were not read.
 */
const NO_IGNORED_PATHS: ReadonlySet<string> = new Set<string>();

/**
 The package and crate folders one pattern names, whose dependencies the graph can follow.

 A pattern that is one package or crate folder names it. A pattern that is a folder of packages, such as
 `package/fs-id/`, names every package in it that declares a dependency; a package in it that declares none adds nothing
 the pattern does not read already.

 @param pattern - one pattern a check reads

 @param graph - the dependency graph the coverage closes over

 @returns each named folder, or none for a pattern that names no folder of packages

 @example
 ```ts
 foldersNamedBy({ pattern: 'package/fs-id/', graph }); // ['package/fs-id/core-rust', 'package/fs-id/cli']
 ```
 */
function foldersNamedBy({
  pattern,
  graph,
}: {
  readonly pattern: string;
  readonly graph: DependencyGraph;
},): readonly string[] {
  /**
   The one folder the pattern names, when it names exactly one.
   */
  const folder = folderOfPattern(pattern,);
  if (folder.present) return [folder.value,];
  if (!pattern.endsWith(PATH_SEPARATOR,)) return [];
  /**
   Every folder that declares a dependency.
   */
  const declaringFolders = [...graph.declares
    .keys(),];
  return declaringFolders.filter(function sitsUnder(declaring: string,): boolean {
    return `${declaring}${PATH_SEPARATOR}`.startsWith(pattern,);
  },);
}

/**
 Every path pattern one check reads, with the folders its named folders declare and the shared inputs every check reads.

 The shared inputs are the check chooser's own rule and not a pattern a check repeats: a change to a workflow,
 a composite action,
 the task orchestration package or a root configuration file reaches every job,
 so it selects every check
 (`SHARED_INPUT_PATTERNS`).
 A check that reads the whole tree already reads them,
 and adding them here changes nothing for it.

 A check no longer names the workflow file that used to run it either: the shared inputs cover that file, and the file a
 check names is the one that exists today. A check that carries `sharedInputs` reads those in place of the shared inputs.

 @param check - the check whose patterns are read

 @param graph - the dependency graph its coverage closes over

 @returns the check's own patterns, then one folder pattern per dependency folder its named folders declare, then the
   shared inputs

 @example
 ```ts
 patternsOfCheck({ check, graph, }); // ['package/logger/core.fuzz/', 'package/logger/core/', ..., '.github/workflows/']
 ```
 */
export function patternsOfCheck({
  check,
  graph,
}: {
  readonly check: PushCheck;
  readonly graph: DependencyGraph;
},): readonly string[] {
  /**
   What the check itself reads and what the shared inputs select.
   */
  const parts = patternPartsOfCheck({
    check,
    graph,
  },);
  return [
    ...parts.own,
    ...parts.shared,
  ];
}

/**
 The check's own patterns and the shared inputs, kept apart so the workflow can be judged per job.

 @param check - the check whose patterns are read

 @param graph - the dependency graph its coverage closes over

 @returns its own patterns and the shared inputs

 @example
 ```ts
 patternPartsOfCheck({ check, graph });
 ```
 */
export function patternPartsOfCheck({
  check,
  graph,
}: {
  readonly check: PushCheck;
  readonly graph: DependencyGraph;
},): {
  readonly own: readonly string[];
  readonly shared: readonly string[];
  readonly folders: readonly string[];
} {
  /**
   Every folder the check reads: the ones its patterns name and the ones those declare.
   */
  const folders = coveredFoldersOf({
    subjects: check.reads
      .flatMap(function foldersOf(pattern: string,): readonly string[] {
        return foldersNamedBy({
          pattern,
          graph,
        },);
      },),
    graph,
  },);
  /**
   The patterns the dependency folders add, which a check's own text never repeats by hand.
   */
  const fromGraph = folders
    .filter(function isDependency(folder: string,): boolean {
      return !check.reads
        .includes(`${folder}/`,);
    },)
    .map(function asPattern(folder: string,): string {
      return `${folder}/`;
    },);
  return {
    own: [
      ...check.reads,
      ...fromGraph,
    ],
    shared: check.sharedInputs ?? SHARED_INPUT_PATTERNS,
    folders,
  };
}

/**
 What one check reads out of one range.

 `matched` holds at most {@link REASON_PATH_LIMIT} paths, and `changeCount` holds how many changed paths the check reads
 in all, so a reason line can name the paths that decided it and count the rest.
 */
export type CheckCoverage = {
  /**
   The commit the range starts at, or {@link WHOLE_TREE_START}.
   */
  readonly start: string;
  /**
   The first few changed paths the check reads, in the order the range listed them.
   */
  readonly matched: readonly string[];
  /**
   How many changed paths the check reads in all.
   */
  readonly changeCount: number;
};

/**
 Every changed path one check reads out of a range, in the order the range listed them.

 @param check - the check whose patterns are matched

 @param changed - the range to match them against

 @param graph - the dependency graph its coverage closes over

 @param workflowJobChanged - whether the workflow's part for this check's job changed, left out when it was not read

 @param ignoredRangeChanges - the version-only manifests and changelogs of the range, left out when it was not read

 @returns each read path

 @example
 ```ts
 readPathsOfCheck({ check, changed, graph });
 ```
 */
export function readPathsOfCheck({
  check,
  changed,
  graph,
  workflowJobChanged,
  ignoredRangeChanges,
}: {
  readonly check: PushCheck;
  readonly changed: ChangedPaths;
  readonly graph: DependencyGraph;
  readonly workflowJobChanged?: boolean;
  readonly ignoredRangeChanges?: IgnoredRangeChanges;
},): readonly string[] {
  /**
   Every path pattern this check reads, its own and the shared ones kept apart.
   */
  const parts = patternPartsOfCheck({
    check,
    graph,
  },);
  /**
   The changed paths this check ignores, none for a whole-tree or always-running check.
   */
  const ignored = (ignoredRangeChanges === undefined) || check.wholeTree
    || check.alwaysRun
    ? NO_IGNORED_PATHS
    : ignoredPathsOfCheck({
      checkId: check.id,
      changes: ignoredRangeChanges,
    },);
  /**
   The changed paths the shared inputs still judge.
   */
  const sharedPaths = new Set(pathsForWorkflowJobOf({
    paths: [...changed.paths,],
    ...(workflowJobChanged === undefined ? {} : { workflowJobChanged, }),
  },),);
  return [...changed.paths,].filter(function isRead(path: string,): boolean {
    if (check.wholeTree) return true;
    if (ignored.has(path,)) return false;
    if (anyPathMatches({
      path,
      patterns: parts.own,
    },)) return true;
    return sharedPaths.has(path,) && anyPathMatches({
      path,
      patterns: parts.shared,
    },);
  },);
}

/**
 What one check reads out of one range.

 @param check - the check whose patterns are matched

 @param changed - the range to match them against

 @param graph - the dependency graph its coverage closes over

 @param workflowJobChanged - whether the workflow's part for this check's job changed, left out when it was not read

 @param ignoredRangeChanges - the version-only manifests and changelogs of the range, left out when it was not read

 @returns the range's start, the first few paths that select the check, and how many do

 @example
 ```ts
 coverageOf({ check, changed, graph, });
 ```
 */
export function coverageOf({
  check,
  changed,
  graph,
  workflowJobChanged,
  ignoredRangeChanges,
}: {
  readonly check: PushCheck;
  readonly changed: ChangedPaths;
  readonly graph: DependencyGraph;
  readonly workflowJobChanged?: boolean;
  readonly ignoredRangeChanges?: IgnoredRangeChanges;
},): CheckCoverage {
  /**
   Every changed path this check reads, in the order the range listed them.
   */
  const reads = readPathsOfCheck({
    check,
    changed,
    graph,
    ...(workflowJobChanged === undefined ? {} : { workflowJobChanged, }),
    ...(ignoredRangeChanges === undefined ? {} : { ignoredRangeChanges, }),
  },);
  return {
    start: changed.start,
    matched: reads.slice(
      0,
      REASON_PATH_LIMIT,
    ),
    changeCount: reads.length,
  };
}

//endregion What one check reads
