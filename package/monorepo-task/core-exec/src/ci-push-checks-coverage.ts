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
} from './ci-push-checks-paths.ts';
import type {
  ChangedPaths,
  PushCheck,
} from './ci-push-checks-types.ts';

//region What one check reads

/**
 How many changed paths a reason line names before it says how many more there are.

 A reason line is one line in a run's log, so it names the paths that decided it and counts the rest.
 */
export const REASON_PATH_LIMIT = 3;

/**
 Every path pattern one check reads, with the folders its named folders declare and the shared inputs every check reads.

 The shared inputs are the plan's own rule and not a pattern a check repeats: a change to a workflow,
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
   The check's own patterns that name one package or crate folder, which the graph can close over.
   */
  const named = check.reads
    .map(function folderOf(pattern: string,) {
      return folderOfPattern(pattern,);
    },)
    .filter(function namesFolder(found,) {
      return found.present;
    },);
  /**
   Every folder the check reads: the ones it names and the ones those declare.
   */
  const folders = coveredFoldersOf({
    subjects: named.map(function folderOf(found,) {
      return found.present ? found.value : '';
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
  return [
    ...check.reads,
    ...fromGraph,
    ...(check.sharedInputs ?? SHARED_INPUT_PATTERNS),
  ];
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
 What one check reads out of one range.

 @param check - the check whose patterns are matched

 @param changed - the range to match them against

 @param graph - the dependency graph its coverage closes over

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
}: {
  readonly check: PushCheck;
  readonly changed: ChangedPaths;
  readonly graph: DependencyGraph;
},): CheckCoverage {
  /**
   Every path pattern this check reads.
   */
  const patterns = patternsOfCheck({
    check,
    graph,
  },);
  /**
   Every changed path this check reads, in the order the range listed them.
   */
  const reads = [...changed.paths,].filter(function isRead(path: string,): boolean {
    return check.wholeTree || anyPathMatches({
      path,
      patterns,
    },);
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
