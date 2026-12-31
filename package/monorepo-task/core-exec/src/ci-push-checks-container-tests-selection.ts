/**
 Which container tasks one range of changes selects: the ones of a changed package or of a package that depends on one
 through its manifests, its tasks or its needs, those that declare they read a changed path, those a moved lock reaches,
 and the red ones.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import {
  CONTAINER_TEST_NEEDS,
  TASK_NEED,
  TOOLS_EVERY_CONTAINER_TEST_RUNS_WITH,
  TOOLS_OF_CONTAINER_TEST_FOLDER,
  type ContainerTestNeed,
} from './ci-push-checks-container-tests.data.ts';
import {
  folderOfTask,
  type ContainerTestTask,
  type TestableContainerTasks,
} from './ci-push-checks-container-tests-targets.ts';
import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import type { CommitTextReader, } from './ci-push-checks-package-tests-check.ts';
import {
  PNPM_LOCK_PATH,
  toolLockChangesOf,
  TOOL_LOCK_PATH,
} from './ci-push-checks-package-tests-shared-inputs.ts';
import {
  toolLockChangeMovesRows,
  toolLockRowsDiffer,
} from './ci-push-checks-tool-lock-rows.ts';
import { anyPathMatches, } from './ci-push-checks-paths.ts';
import { lockImpactOf, } from './ci-push-checks-per-package-lock-impact.ts';
import {
  changedFoldersOf,
  orderedFoldersOf,
  sharedPathsAmong,
  withDependentsOf,
  type PackageSelection,
} from './ci-push-checks-per-package-selection.ts';
import { ignoredPathsOfRange, } from './ci-push-checks-ignored-range-changes.ts';
import {
  namedListOf,
  sharedInputsChangedOf,
} from './ci-push-checks-reason-lists.ts';
import {
  WHOLE_TREE_START,
  type ChangedPaths,
} from './ci-push-checks-types.ts';

//region Constants

/**
 The files whose change selects every container task: what of the check's own code decides which tasks there are and how
 one runs, the programs the tasks' scripts load to build and bound their images, and the root settings their Cargo runs
 read. The harness and limit files are named one by one because their folders change almost daily for reasons no
 container task loads. The workflow and the setup actions are left out on purpose: they change many times a day, the tools
 they install are read from the tool lock below, and a change of how the job runs its tasks bumps the check's marker,
 which selects every task.
 */
export const CONTAINER_TESTS_SHARED_INPUT_PATTERNS: readonly string[] = [
  '.cargo/',
  'browserslist-data.lock.json',
  'clippy.toml',
  'package/cachyos-image/core/src/',
  'package/container-limit/core/src/disk-weight*',
  'package/container-limit/core/src/index.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-container-tests-changed.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-container-tests-needs.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-container-tests-run.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-container-tests-summary.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-container-tests-targets.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-container-tests.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-container-tests-extra-tasks.data.ts',
  'package/test-harness/core-matrix/src/bin/',
  'package/test-harness/core-matrix/src/cachyos-image-cli.ts',
  'package/test-harness/core-matrix/src/container-image-rebuild-on-changed-inputs.ts',
  'package/test-harness/core-matrix/src/locked-*',
  'package/test-harness/core-matrix/src/pnpm-store-mount.ts',
  'package/test-harness/core-matrix/src/reading-the-lock-file.ts',
  'pants.toml',
  'rustfmt.toml',
];

//endregion Constants

//region What a change reaches

/**
 The package folders one task's needs run tasks of, its package's needs and its own.

 @param task - the task

 @param needs - the needs data

 @returns each other folder

 @example
 ```ts
 neededFoldersOf({ task, needs: CONTAINER_TEST_NEEDS });
 ```
 */
function neededFoldersOf({
  task,
  needs,
}: {
  readonly task: ContainerTestTask;
  readonly needs: readonly ContainerTestNeed[];
},): readonly string[] {
  return needs
    .filter(function isForTask(need: ContainerTestNeed,): boolean {
      return (need.of === task.folder) || (need.of === task.address);
    },)
    .flatMap(function wordsOf(need: ContainerTestNeed,): readonly string[] {
      return need.needs;
    },)
    .filter(function isTaskNeed(word: string,): boolean {
      return word.startsWith(TASK_NEED,);
    },)
    .map(function folderOfNeed(word: string,): string {
      return folderOfTask(word.slice(TASK_NEED.length,),);
    },)
    .filter(function isOther(folder: string,): boolean {
      return folder !== task.folder;
    },);
}

/**
 The dependency graph with the edges the tasks add: a package whose task runs after another package's task, or needs it
 first, reads that package.

 @param graph - the manifests' own graph

 @param tasks - the tasks the check runs

 @param needs - the needs data

 @returns the graph with those edges

 @example
 ```ts
 graphWithContainerTaskEdges({ graph, tasks: [], needs: [] });
 ```
 */
function graphWithContainerTaskEdges({
  graph,
  tasks,
  needs,
}: {
  readonly graph: DependencyGraph;
  readonly tasks: readonly ContainerTestTask[];
  readonly needs: readonly ContainerTestNeed[];
},): DependencyGraph {
  /**
   Each folder's declarations, the tasks' included.
   */
  const declares = new Map(graph.declares,);
  for (const task of tasks) {
    /**
     The packages this task reads that its manifest need not declare.
     */
    const added = [
      ...task.taskDependencyFolders,
      ...neededFoldersOf({
        task,
        needs,
      },),
    ];
    if (added.length === 0) continue;
    declares.set(
      task.folder,
      orderedFoldersOf([
        ...(declares.get(task.folder,) ?? []),
        ...added,
      ],),
    );
  }
  return {
    folderOfName: graph.folderOfName,
    declares,
  };
}

/**
 The package folders a range's changes of the two lock files reach: every task, or the folders whose own tool rows or
 resolved dependencies moved.

 @param start - the commit the range starts at

 @param paths - the changed paths

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns why every task is selected, or an empty text with the folders reached

 @example
 ```ts
 await lockReachOf({ start, paths: [], headCommit, textAt });
 ```
 */
async function lockReachOf({
  start,
  paths,
  headCommit,
  textAt,
}: {
  readonly start: string;
  readonly paths: readonly string[];
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<{
  readonly everyTaskBecause: string;
  readonly folders: readonly string[];
}> {
  /**
   The folders reached so far.
   */
  const folders: string[] = [];
  if (paths.includes(TOOL_LOCK_PATH,)) {
    /**
     The tool lock at each end of the range.
     */
    const [before, after,] = await Promise.all([
      textAt({
        commit: start,
        path: TOOL_LOCK_PATH,
      },),
      textAt({
        commit: headCommit,
        path: TOOL_LOCK_PATH,
      },),
    ],);
    /**
     What the lock change did to the rows every container task runs with.
     */
    const everyTaskRows = toolLockChangesOf({
      before,
      after,
      names: TOOLS_EVERY_CONTAINER_TEST_RUNS_WITH,
    },);
    if (toolLockChangeMovesRows(everyTaskRows,)) return {
      everyTaskBecause: everyTaskRows.readable
        ? `${TOOL_LOCK_PATH} changed the row(s) ${namedListOf(everyTaskRows.rows)} every container task runs with`
        : `${TOOL_LOCK_PATH} could not be read as a tool lock`,
      folders: [],
    };
    folders.push(...Object.entries(TOOLS_OF_CONTAINER_TEST_FOLDER,)
      .filter(function movedItsOwn([, names,]: readonly [
        string,
        readonly string[]
      ],): boolean {
        return toolLockRowsDiffer({
          before,
          after,
          names,
        },);
      },)
      .map(function folderOfEntry([folder,]: readonly [
        string,
        readonly string[]
      ],): string {
        return folder;
      },),);
  }
  if (paths.includes(PNPM_LOCK_PATH,)) {
    /**
     The workspace lock at each end of the range.
     */
    const [before, after,] = await Promise.all([
      textAt({
        commit: start,
        path: PNPM_LOCK_PATH,
      },),
      textAt({
        commit: headCommit,
        path: PNPM_LOCK_PATH,
      },),
    ],);
    /**
     What the lock's change reaches.
     */
    const impact = lockImpactOf({
      before,
      after,
    },);
    if (impact.all) return {
      everyTaskBecause: impact.reason,
      folders: [],
    };
    folders.push(...impact.folders,);
  }
  return {
    everyTaskBecause: '',
    folders,
  };
}

//endregion What a change reaches

//region Selecting the tasks one range runs

/**
 The red tasks a selection keeps: each one the check still runs. A task a `BUILD` file no longer declares, or one that
 an exemption now names, is let go.

 @param redTasks - the tasks the last record said were red

 @param testable - what the check can run

 @returns the red tasks to run again

 @example
 ```ts
 keptRedTasksOf({ redTasks: ['//package/a/core:test.container'], testable });
 ```
 */
export function keptRedTasksOf({
  redTasks,
  testable,
}: {
  readonly redTasks: readonly string[];
  readonly testable: TestableContainerTasks;
},): readonly string[] {
  return redTasks.filter(function isStillRun(address: string,): boolean {
    return testable.tested
      .has(address,);
  },);
}

/**
 The tasks one range runs: those of a changed package, of a package that depends on one through its manifests, its tasks
 or its needs, those that declare they read a changed path, those a moved lock row or resolved dependency reaches, and
 the red ones.

 @param changed - the range since the last pass, or `start: whole-tree` for every task

 @param redTasks - the tasks the last record said were red

 @param graph - the dependency graph of the commit under test

 @param testable - what the check can run

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @param needs - the needs data

 @returns every task, or the selected tasks' addresses ordered

 @example
 ```ts
 await selectContainerTests({ changed, redTasks: [], graph, testable, headCommit, textAt });
 ```
 */
export async function selectContainerTests({
  changed,
  redTasks,
  graph,
  testable,
  headCommit,
  textAt,
  needs = CONTAINER_TEST_NEEDS,
}: {
  readonly changed: ChangedPaths;
  readonly redTasks: readonly string[];
  readonly graph: DependencyGraph;
  readonly testable: TestableContainerTasks;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly needs?: readonly ContainerTestNeed[];
},): Promise<PackageSelection> {
  if (changed.start === WHOLE_TREE_START) {
    return {
      all: true,
      packages: [],
    };
  }
  /**
   The changed paths this check ignores, version-only manifests and changelogs.
   */
  const ignored = await ignoredPathsOfRange({
    changed,
    headCommit,
    textAt,
  },);
  /**
   The changed paths, in the order the range listed them.
   */
  const paths = [...changed.paths,].filter(function isRead(path: string,): boolean {
    return !ignored.has(path,);
  },);
  /**
   The changed paths that matched the shared inputs of every container task.
   */
  const sharedChanged = sharedPathsAmong({
    paths,
    patterns: CONTAINER_TESTS_SHARED_INPUT_PATTERNS,
  },);
  if (sharedChanged.length > 0) {
    return {
      all: true,
      packages: [],
      reason: `${sharedInputsChangedOf(sharedChanged)}, so it runs every task`,
    };
  }
  /**
   What a change of the lock files reaches.
   */
  const locks = await lockReachOf({
    start: changed.start,
    paths,
    headCommit,
    textAt,
  },);
  if (locks.everyTaskBecause !== '') return {
    all: true,
    packages: [],
    reason: `${locks.everyTaskBecause}, so it runs every task`,
  };
  /**
   Every task the check runs.
   */
  const tasks = [...testable.tested
    .values(),];
  /**
   Every folder a change reaches through the dependency graph.
   */
  const reached = withDependentsOf({
    folders: [
      ...changedFoldersOf(paths,),
      ...locks.folders,
    ],
    graph: graphWithContainerTaskEdges({
      graph,
      tasks,
      needs,
    },),
  },);
  return {
    all: false,
    packages: orderedFoldersOf([
      ...tasks.filter(function readsAChange(task: ContainerTestTask,): boolean {
        return reached.has(task.folder,) || paths.some(function isRead(path: string,): boolean {
          return anyPathMatches({
            path,
            patterns: task.outsideReads,
          },);
        },);
      },)
        .map(function addressOfTask(task: ContainerTestTask,): string {
          return task.address;
        },),
      ...keptRedTasksOf({
        redTasks,
        testable,
      },),
    ],),
  };
}

//endregion Selecting the tasks one range runs
