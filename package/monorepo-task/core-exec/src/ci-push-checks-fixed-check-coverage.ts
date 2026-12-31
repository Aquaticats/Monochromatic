/**
 What one fixed check reads out of a range, with a changed package list counting only for the packages the check runs,
 the root `BUILD` only for a target it runs, and a linter configuration block only for its own packages, and a workflow, an action or a program of the task folder only for
 a check whose job uses it.

 A list or file that cannot be compared stays in the check's coverage whole, as it did before.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import {
  patternPartsOfCheck,
  readPathsOfCheck,
  REASON_PATH_LIMIT,
  type CheckCoverage,
} from './ci-push-checks-coverage.ts';
import { MONOREPO_TASK_FOLDER, } from './ci-push-checks-catalogue.data.ts';
import type { IgnoredRangeChanges, } from './ci-push-checks-ignored-range-changes.ts';
import {
  jobFilesOfRange,
  type JobFilesReader,
} from './ci-push-checks-job-files-as-shared-inputs.ts';
import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import {
  packageListChangesAmongShared,
  type PackageListChanges,
} from './ci-push-checks-package-list-changes.ts';
import { anyPathMatches, } from './ci-push-checks-paths.ts';
import { CHECK_CATALOGUE_DATA_PATH, } from './ci-push-checks-what-a-catalogue-change-reaches.ts';
import { PUSH_CHECKS_WORKFLOW_PATH, } from './ci-push-checks-what-a-workflow-change-reaches.ts';
import {
  WHOLE_TREE_START,
  type ChangedPaths,
  type CommitTextReader,
  type PushCheck,
} from './ci-push-checks-types.ts';
import {
  ROOT_BUILD_PATH,
  type RootBuildImpact,
  type RootBuildImpactReader,
} from './ci-push-checks-what-a-root-build-change-reaches.ts';

//region The folders a check runs

/**
 Whether one own pattern names a file of one package folder.

 @param pattern - one pattern the check reads

 @param folder - one package folder

 @returns whether the pattern covers that package

 @example
 ```ts
 patternNamesFolder({ pattern: 'package/a/core/', folder: 'package/a/core' }); // true
 ```
 */
function patternNamesFolder({
  pattern,
  folder,
}: {
  readonly pattern: string;
  readonly folder: string;
},): boolean {
  if (pattern.endsWith('/',)) return (pattern === `${folder}/`) || folder.startsWith(pattern,);
  return (pattern === folder) || pattern.startsWith(`${folder}/`,);
}

/**
 Whether one fixed check runs one package folder: its `reads` patterns name that folder or a dependency of it.

 @param check - the check

 @param graph - the dependency graph

 @param folder - one package folder

 @returns whether the check reads that package

 @example
 ```ts
 checkRunsFolder({ check, graph, folder: 'package/a/core' });
 ```
 */
function checkRunsFolder({
  check,
  graph,
  folder,
}: {
  readonly check: PushCheck;
  readonly graph: DependencyGraph;
  readonly folder: string;
},): boolean {
  /**
   The check's own patterns and the folders its dependencies add.
   */
  const parts = patternPartsOfCheck({
    check,
    graph,
  },);
  if (parts.folders
    .includes(folder,)) return true;
  return parts.own
    .some(function covers(pattern: string,): boolean {
      return patternNamesFolder({
        pattern,
        folder,
      },);
    },);
}

/**
 The changed lists of one range, or an empty answer when a list cannot be read or compared.

 @param paths - the changed paths of the range

 @param sharedPatterns - the shared input patterns of the check

 @param jobFiles - the files the check's job runs

 @param start - the commit the range starts at

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns the compared lists and the folders their changed entries name

 @example
 ```ts
 await listChangesOfRange({ paths, sharedPatterns: paths, jobFiles: paths, start, headCommit, textAt });
 ```
 */
async function listChangesOfRange({
  paths,
  sharedPatterns,
  jobFiles,
  start,
  headCommit,
  textAt,
}: {
  readonly paths: readonly string[];
  readonly sharedPatterns: readonly string[];
  readonly jobFiles: readonly string[];
  readonly start: string;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<PackageListChanges> {
  try {
    return await packageListChangesAmongShared({
      paths,
      sharedPatterns,
      jobFiles,
      start,
      headCommit,
      textAt,
    },);
  }
  catch (error) {
    // A list that cannot be read or compared stays in the check's coverage whole.
    void String(error,);
    return {
      readPaths: new Set<string>(),
      listed: [],
      foldersByPath: new Map(),
    };
  }
}

/**
 Whether the changed root `BUILD` reaches a target one fixed check runs.

 @param check - the fixed check

 @param graph - the dependency graph

 @param start - the commit the range starts at

 @param rootBuildImpactFrom - reads what the root `BUILD`'s change reaches

 @returns whether the root `BUILD` counts for the check

 @example
 ```ts
 await rootBuildCountsFor({ check, graph, start, rootBuildImpactFrom });
 ```
 */
async function rootBuildCountsFor({
  check,
  graph,
  start,
  rootBuildImpactFrom,
}: {
  readonly check: PushCheck;
  readonly graph: DependencyGraph;
  readonly start: string;
  readonly rootBuildImpactFrom: RootBuildImpactReader;
},): Promise<boolean> {
  try {
    /**
     What the root `BUILD` change reaches.
     */
    const impact: RootBuildImpact = await rootBuildImpactFrom(start,);
    if (impact.all) return true;
    return impact.reached
      .some(function isRun(folder: string,): boolean {
        return checkRunsFolder({
          check,
          graph,
          folder,
        },);
      },);
  }
  catch (error) {
    // A root `BUILD` that cannot be read counts whole, as it did before.
    void String(error,);
    return true;
  }
}

//endregion The folders a check runs

//region The shared files a check's job uses

/**
 The folder of every workflow, action and setting GitHub reads.
 */
const GITHUB_FOLDER = '.github/';

/**
 The file every composite action is written in, below the action's own folder.
 */
const ACTION_FILE = 'action.yml';

/**
 The read paths without the shared files the check's job does not use: another workflow, an action no step names, and a
 program of the task folder nothing of the job or its task loads.

 The check catalogue is left out as for the other checks: it changes what is selected and not what a job does.

 @param check - the fixed check

 @param graph - the dependency graph

 @param changed - the check's range

 @param readPaths - the changed paths the check reads

 @param jobFilesFrom - reads the files the check's job uses, left out when every shared input counts

 @returns the paths that still count, all of them when the job's files could not be read

 @example
 ```ts
 await withoutFilesOfOtherJobs({ check, graph, changed, readPaths, jobFilesFrom });
 ```
 */
async function withoutFilesOfOtherJobs({
  check,
  graph,
  changed,
  readPaths,
  jobFilesFrom,
}: {
  readonly check: PushCheck;
  readonly graph: DependencyGraph;
  readonly changed: ChangedPaths;
  readonly readPaths: readonly string[];
  readonly jobFilesFrom?: JobFilesReader;
},): Promise<readonly string[]> {
  /**
   The files the job uses, read only for a range that changed one they can narrow.
   */
  const { jobFiles = [], } = await jobFilesOfRange({
    changed,
    ...(jobFilesFrom === undefined ? {} : { jobFilesFrom, }),
  },);
  if (jobFiles.length === 0) return readPaths;
  /**
   The patterns the check names itself, whose files always count.
   */
  const { own, } = patternPartsOfCheck({
    check,
    graph,
  },);
  /**
   What counts of the shared folders: the workflow, which is judged by the job's own lines, the job's files, and every
   file beside an action the job uses.
   */
  const used = [
    PUSH_CHECKS_WORKFLOW_PATH,
    ...jobFiles.filter(function isNoCatalogue(path: string,): boolean {
      return path !== CHECK_CATALOGUE_DATA_PATH;
    },),
    ...jobFiles.filter(function isAction(path: string,): boolean {
      return path.startsWith(GITHUB_FOLDER,) && path.endsWith(`/${ACTION_FILE}`,);
    },)
      .map(function folderOfAction(path: string,): string {
        return path.slice(
          0,
          -ACTION_FILE.length,
        );
      },),
  ];
  return readPaths.filter(function counts(path: string,): boolean {
    if ((!path.startsWith(GITHUB_FOLDER,)) && (!path.startsWith(MONOREPO_TASK_FOLDER,))) return true;
    return anyPathMatches({
      path,
      patterns: own,
    },) || anyPathMatches({
      path,
      patterns: used,
    },);
  },);
}

//endregion The shared files a check's job uses

//region The coverage of one fixed check

/**
 What one fixed check reads out of one range.

 @param check - the fixed check being decided

 @param changed - the check's range

 @param graph - the dependency graph of the commit under test

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @param workflowJobChanged - whether the workflow's part for this check's job changed, left out when it was not read

 @param ignoredRangeChanges - the version-only manifests and changelogs of the range, left out when it was not read

 @param rootBuildImpactFrom - reads what the root `BUILD`'s change reaches, left out when it was not read

 @param jobFilesFrom - reads the shared files the check's job uses, left out when every shared input counts

 @returns the range's start, the first few paths that select the check, and how many do

 @example
 ```ts
 await fixedCheckCoverageOf({ check, changed, graph, headCommit, textAt });
 ```
 */
export async function fixedCheckCoverageOf({
  check,
  changed,
  graph,
  headCommit,
  textAt,
  workflowJobChanged,
  ignoredRangeChanges,
  rootBuildImpactFrom,
  jobFilesFrom,
}: {
  readonly check: PushCheck;
  readonly changed: ChangedPaths;
  readonly graph: DependencyGraph;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly workflowJobChanged?: boolean;
  readonly ignoredRangeChanges?: IgnoredRangeChanges;
  readonly rootBuildImpactFrom?: RootBuildImpactReader;
  readonly jobFilesFrom?: JobFilesReader;
},): Promise<CheckCoverage> {
  /**
   Every changed path this check reads, in the order the range listed them.
   */
  const readPaths = await withoutFilesOfOtherJobs({
    check,
    graph,
    changed,
    readPaths: readPathsOfCheck({
      check,
      changed,
      graph,
      ...(workflowJobChanged === undefined ? {} : { workflowJobChanged, }),
      ...(ignoredRangeChanges === undefined ? {} : { ignoredRangeChanges, }),
    },),
    ...(jobFilesFrom === undefined ? {} : { jobFilesFrom, }),
  },);
  if ((changed.start === WHOLE_TREE_START) || (readPaths.length === 0)) return {
    start: changed.start,
    matched: readPaths.slice(
      0,
      REASON_PATH_LIMIT,
    ),
    changeCount: readPaths.length,
  };
  /**
   The changed lists that could be compared, and the folders their changed entries name.
   */
  const listChanges = await listChangesOfRange({
    paths: readPaths,
    sharedPatterns: readPaths,
    jobFiles: readPaths,
    start: changed.start,
    headCommit,
    textAt,
  },);
  /**
   Whether the changed root `BUILD` reaches a target the check runs.
   */
  const rootBuildCounts = (readPaths.includes(ROOT_BUILD_PATH,))
    && (rootBuildImpactFrom !== undefined)
    ? await rootBuildCountsFor({
      check,
      graph,
      start: changed.start,
      rootBuildImpactFrom,
    },)
    : true;
  /**
   The read paths that still select this check.
   */
  const kept = readPaths.filter(function selects(path: string,): boolean {
    if (path === ROOT_BUILD_PATH) return rootBuildCounts;
    if (!listChanges.readPaths
      .has(path,)) return true;
    /**
     The packages the changed entry of this list names.
     */
    const folders = listChanges.foldersByPath
      .get(path,)
      ?? [];
    return folders
      .some(function isRun(folder: string,): boolean {
        return checkRunsFolder({
          check,
          graph,
          folder,
        },);
      },);
  },);
  return {
    start: changed.start,
    matched: kept.slice(
      0,
      REASON_PATH_LIMIT,
    ),
    changeCount: kept.length,
  };
}

//endregion The coverage of one fixed check
