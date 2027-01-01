/**
 What the nightly fuzz check brings to the shared per-package decision, counting tasks where the others count packages:
 which runs it is for, and what a manual run may name.

 It runs on the schedule, for the tasks that read something changed since their last pass and the ones that were red, and
 in a manual run that names it. A push and a request never start it.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import {
  isFuzzTaskAddress,
  type FuzzTask,
  type TestableFuzzTasks,
} from './ci-push-checks-fuzz-targets.ts';
import {
  selectFuzzTasks,
} from './ci-push-checks-fuzz-selection.ts';
import { FUZZ_TASK_NEEDS, } from './ci-push-checks-fuzz.data.ts';
import type { RunKind, } from './ci-push-checks-decision.ts';
import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import type { CommitTextReader, } from './ci-push-checks-package-tests-check.ts';
import {
  decidePackageCheck,
  type PackageDecision,
} from './ci-push-checks-per-package-decision.ts';
import {
  orderedFoldersOf,
  type PackageSelection,
} from './ci-push-checks-per-package-selection.ts';
import {
  WHOLE_TREE_START,
  type ChangedPaths,
  type RecordState,
} from './ci-push-checks-types.ts';

//region Constants

/**
 The id of the fuzz check in the catalogue.
 */
export const FUZZ_CHECK_ID = 'fuzz';

//endregion Constants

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
    id: FUZZ_CHECK_ID,
    run: false,
    start: WHOLE_TREE_START,
    reason,
    record: 'never',
    packages: '',
    fail: false,
  };
}

/**
 The plan's decision for the fuzz check on one run.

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
 await decideFuzzCheck({ record, kind: 'schedule', isNamed: false, requestChanged, changedPathsFrom, graph, testable, headCommit, textAt });
 ```
 */
export async function decideFuzzCheck({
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
  readonly testable: TestableFuzzTasks;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<PackageDecision> {
  if ((kind === 'push-main')
    || (kind === 'push-other')
    || (kind === 'request')) {
    return notStartedDecisionOf('it runs at night, and in a manual run that names it',);
  }
  if ((kind === 'dispatch') && (!isNamed)) {
    return notStartedDecisionOf('a manual run starts it only when it names it',);
  }
  return await decidePackageCheck({
    check: {
      id: FUZZ_CHECK_ID,
      words: {
        does: 'runs',
        reads: 'tasks read',
        subjects: 'fuzz tasks',
        counted: 'fuzz task',
      },
      everyPackage: function everyTask(): string {
        return orderedFoldersOf(testable.tested
          .keys(),)
          .join(' ',);
      },
      unreadableStore: 'fails',
      isRecordedFolder: isFuzzTaskAddress,
      select: async function selectForNight({
        changed,
        redPackages,
      }: {
        readonly changed: ChangedPaths;
        readonly redPackages: readonly string[];
      },): Promise<PackageSelection> {
        return await selectFuzzTasks({
          changed,
          redTasks: redPackages,
          graph,
          testable,
          headCommit,
          textAt,
          needs: FUZZ_TASK_NEEDS,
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
 nameableFuzzTasksOf(testable);
 ```
 */
export function nameableFuzzTasksOf(testable: TestableFuzzTasks,): ReadonlySet<string> {
  return new Set([...testable.tested
    .values(),]
    .flatMap(function namesOfTask(task: FuzzTask,): readonly string[] {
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
 namedFuzzTasksDecisionOf({ named: ['package/a/core.fuzz'], testable });
 ```
 */
export function namedFuzzTasksDecisionOf({
  named,
  testable,
}: {
  readonly named: readonly string[];
  readonly testable: TestableFuzzTasks;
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
    .filter(function isNamedTask(task: FuzzTask,): boolean {
      return wanted.has(task.address,) || wanted.has(task.folder,);
    },)
    .map(function addressOfTask(task: FuzzTask,): string {
      return task.address;
    },),);
  return {
    id: FUZZ_CHECK_ID,
    run: addresses.length > 0,
    start: WHOLE_TREE_START,
    reason: addresses.length > 0
      ? `the manual run names ${String(addresses.length,)} fuzz task(s)`
      : 'the manual run names no task of this check',
    record: 'never',
    packages: addresses.join(' ',),
    fail: false,
  };
}

//endregion A manual run that names packages or tasks
