/**
 What the nightly container tests check brings to the shared per-package decision, counting tasks where the others count
 packages: which changes select a task, and which runs it is for.

 It runs on the schedule, for the tasks that read something changed since their last pass and the ones that were red, and
 in a manual run that names it. A push and a request never start it.

 Imports only `node:` modules and sibling files that do, because the plan runs with the runner's own Node.

 @module
 */

import { addressOf, } from './ci-push-checks-build-targets.ts';
import {
  CONTAINER_TEST_NEEDS,
  TOOLS_EVERY_CONTAINER_TEST_RUNS_WITH,
  TOOLS_OF_CONTAINER_TEST_FOLDER,
  type ContainerTestNeed,
} from './ci-push-checks-container-tests.data.ts';
import type {
  ContainerTestTask,
  TestableContainerTasks,
} from './ci-push-checks-container-tests-targets.ts';
import type { RunKind, } from './ci-push-checks-decision.ts';
import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import type { CommitTextReader, } from './ci-push-checks-package-tests-check.ts';
import {
  PNPM_LOCK_PATH,
  toolRowsOf,
  TOOL_LOCK_PATH,
} from './ci-push-checks-package-tests-shared-inputs.ts';
import { anyPathMatches, } from './ci-push-checks-paths.ts';
import {
  decidePackageCheck,
  type PackageDecision,
} from './ci-push-checks-per-package-decision.ts';
import { lockImpactOf, } from './ci-push-checks-per-package-lock-impact.ts';
import { isPackageFolder, } from './ci-push-checks-per-package-record-state.ts';
import {
  changedFoldersOf,
  isAmongSharedPaths,
  orderedFoldersOf,
  withDependentsOf,
  type PackageSelection,
} from './ci-push-checks-per-package-selection.ts';
import {
  WHOLE_TREE_START,
  type ChangedPaths,
  type RecordState,
} from './ci-push-checks-types.ts';

//region Constants

/**
 The id of the container tests check in the catalogue.
 */
export const CONTAINER_TESTS_CHECK_ID = 'container-tests';

/**
 The mark of a need that is a Pants task.
 */
export const TASK_NEED = 'task:';

/**
 The files whose change selects every container task: the check's own programs and data, the programs the tasks' scripts
 load to build and bound their images, the actions that set the runner up, and the root settings their Cargo runs read.
 The workflow is left out on purpose: it changes many times a day, and a change of how the job runs its tasks bumps the
 check's marker, which selects every task.
 */
export const CONTAINER_TESTS_SHARED_INPUT_PATTERNS: readonly string[] = [
  '.cargo/',
  '.github/actions/pants-setup/',
  '.github/actions/repo-tools-setup/',
  '.github/actions/rust-toolchain-setup/',
  'clippy.toml',
  'package/container-limit/core/',
  'package/monorepo-task/core-exec/src/ci-push-checks-container-tests*',
  'package/test-harness/core-matrix/src/',
  'pants.toml',
  'rustfmt.toml',
];

//endregion Constants

//region Naming a task

/**
 Whether one text is the address of a package's task, as the record names a red one.

 @param text - the text

 @returns whether it is `//package/<category>/<name>:<target>`

 @example
 ```ts
 isContainerTaskAddress('//package/a/core:test.container'); // true
 ```
 */
export function isContainerTaskAddress(text: string,): boolean {
  /**
   Where the folder ends.
   */
  const colonAt = text.indexOf(':',);
  return text.startsWith('//',)
    && (colonAt !== (-1))
    && (text.length > (colonAt + 1))
    && isPackageFolder(text.slice(
      '//'.length,
      colonAt,
    ),);
}

/**
 The package folder of one task.

 @param address - the task's address

 @returns the folder

 @example
 ```ts
 folderOfTask('//package/a/core:test.container'); // 'package/a/core'
 ```
 */
export function folderOfTask(address: string,): string {
  return addressOf({
    from: '',
    address,
  },)
    .folder;
}

//endregion Naming a task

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
 Whether some rows of the tool lock differ between two texts of it. A lock that cannot be read counts as a difference.

 @param before - the lock at the range's start

 @param after - the lock at its head

 @param names - the rows' names

 @returns whether they differ

 @example
 ```ts
 rowsDiffer({ before: '{}', after: '{}', names: ['rust'] }); // true
 ```
 */
function rowsDiffer({
  before,
  after,
  names,
}: {
  readonly before: string;
  readonly after: string;
  readonly names: readonly string[];
},): boolean {
  /**
   The rows at the start.
   */
  const rowsBefore = toolRowsOf({
    text: before,
    names,
  },);
  return (rowsBefore === '') || (rowsBefore !== toolRowsOf({
    text: after,
    names,
  },));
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
    if (rowsDiffer({
      before,
      after,
      names: TOOLS_EVERY_CONTAINER_TEST_RUNS_WITH,
    },)) return {
      everyTaskBecause: 'the tool lock changed a tool every container task runs with',
      folders: [],
    };
    folders.push(...Object.entries(TOOLS_OF_CONTAINER_TEST_FOLDER,)
      .filter(function movedItsOwn([, names,]: readonly [
        string,
        readonly string[]
      ],): boolean {
        return rowsDiffer({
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
  /**
   The changed paths, in the order the range listed them.
   */
  const paths = [...changed.paths,];
  if ((changed.start === WHOLE_TREE_START)
    || paths.some(function isShared(path: string,): boolean {
      return isAmongSharedPaths({
        path,
        patterns: CONTAINER_TESTS_SHARED_INPUT_PATTERNS,
      },);
    },)) {
    return {
      all: true,
      packages: [],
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

//region The plan's decision for this check

/**
 The decision of a run that does not start the check.

 @param reason - why it does not start

 @returns the decision

 @example
 ```ts
 notStartedDecisionOf('it runs at night');
 ```
 */
function notStartedDecisionOf(reason: string,): PackageDecision {
  return {
    id: CONTAINER_TESTS_CHECK_ID,
    run: false,
    start: WHOLE_TREE_START,
    reason,
    record: 'never',
    packages: '',
    fail: false,
  };
}

/**
 The plan's decision for the container tests check on one run.

 The daily run decides by the record the daily runs wrote, as a push decides for the other per-package checks. A manual
 run that names the check runs every task. No other run starts it.

 @param record - what the record store answered for this check

 @param kind - the kind of run

 @param isNamed - whether a manual run names this check

 @param requestChanged - the request's cumulative range, or no range when it has none

 @param changedPathsFrom - reads the range from one commit to this head, at most once per commit

 @param graph - the dependency graph of the commit under test

 @param testable - what the check can run

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns the check's decision, with the tasks it runs

 @example
 ```ts
 await decideContainerTestsCheck({ record, kind: 'schedule', isNamed: false, requestChanged, changedPathsFrom, graph, testable, headCommit, textAt });
 ```
 */
export async function decideContainerTestsCheck({
  record,
  kind,
  isNamed,
  requestChanged,
  changedPathsFrom,
  graph,
  testable,
  headCommit,
  textAt,
}: {
  readonly record: RecordState;
  readonly kind: RunKind;
  readonly isNamed: boolean;
  readonly requestChanged: ChangedPaths;
  readonly changedPathsFrom: (start: string,) => Promise<ChangedPaths>;
  readonly graph: DependencyGraph;
  readonly testable: TestableContainerTasks;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<PackageDecision> {
  if ((kind === 'push-main') || (kind === 'push-other') || (kind === 'request')) {
    return notStartedDecisionOf('it runs at night, and in a manual run that names it',);
  }
  if ((kind === 'dispatch') && (!isNamed)) {
    return notStartedDecisionOf('a manual run starts it only when it names it',);
  }
  return await decidePackageCheck({
    check: {
      id: CONTAINER_TESTS_CHECK_ID,
      words: {
        does: 'runs',
        reads: 'tasks read',
        subjects: 'container tasks',
        counted: 'container task',
      },
      everyPackage: function everyTask(): string {
        return orderedFoldersOf(testable.tested
          .keys(),)
          .join(' ',);
      },
      unreadableStore: 'fails',
      isRecordedFolder: isContainerTaskAddress,
      select: async function selectForNight({
        changed,
        redPackages,
      }: {
        readonly changed: ChangedPaths;
        readonly redPackages: readonly string[];
      },): Promise<PackageSelection> {
        return await selectContainerTests({
          changed,
          redTasks: redPackages,
          graph,
          testable,
          headCommit,
          textAt,
        },);
      },
    },
    record,
    // The daily run decides by its own record, the way a push to main decides the other per-package checks.
    kind: kind === 'schedule' ? 'push-main' : kind,
    requestChanged,
    changedPathsFrom,
  },);
}

//endregion The plan's decision for this check

//region A manual run that names packages or tasks

/**
 What a manual run may name for this check: each task's address, and each folder that holds one.

 @param testable - what the check can run

 @returns every name

 @example
 ```ts
 nameableContainerTestsOf(testable);
 ```
 */
export function nameableContainerTestsOf(testable: TestableContainerTasks,): ReadonlySet<string> {
  return new Set([...testable.tested
    .values(),]
    .flatMap(function namesOfTask(task: ContainerTestTask,): readonly string[] {
      return [
        task.folder,
        task.address,
      ];
    },),);
}

/**
 The decision of a manual run that names packages or tasks: it runs the named tasks and every task of a named package,
 and records nothing.

 @param named - the folders and addresses the run names

 @param testable - what the check can run

 @returns the decision, which does not run the check when nothing named is one of its tasks

 @example
 ```ts
 namedContainerTestsDecisionOf({ named: ['package/a/core'], testable });
 ```
 */
export function namedContainerTestsDecisionOf({
  named,
  testable,
}: {
  readonly named: readonly string[];
  readonly testable: TestableContainerTasks;
},): PackageDecision {
  /**
   The names, asked once for each task.
   */
  const wanted = new Set(named,);
  /**
   The named tasks.
   */
  const addresses = orderedFoldersOf([...testable.tested
    .values(),]
    .filter(function isNamedTask(task: ContainerTestTask,): boolean {
      return wanted.has(task.address,) || wanted.has(task.folder,);
    },)
    .map(function addressOfTask(task: ContainerTestTask,): string {
      return task.address;
    },),);
  return {
    id: CONTAINER_TESTS_CHECK_ID,
    run: addresses.length > 0,
    start: WHOLE_TREE_START,
    reason: addresses.length > 0
      ? `the manual run names ${String(addresses.length,)} container task(s)`
      : 'the manual run names no task of this check',
    record: 'never',
    packages: addresses.join(' ',),
    fail: false,
  };
}

//endregion A manual run that names packages or tasks
