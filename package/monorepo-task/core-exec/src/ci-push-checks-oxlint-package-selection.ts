/**
 The package selection the Oxlint package check runs each push: the shared per-package selection of
 `ci-push-checks-per-package-selection.ts`, with what only the linter reads.

 @module
 */

import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import {
  OXLINT_ALL_PACKAGES,
  OXLINT_PACKAGES_CHECK_ID,
  OXLINT_SHARED_READ_PATTERNS,
} from './ci-push-checks-oxlint-record-state.ts';
import {
  jobFilesOfRange,
  sharedPatternsWithJobFiles,
  type JobFilesReader,
} from './ci-push-checks-job-files-as-shared-inputs.ts';
import {
  decidePackageCheck,
  type PackageDecision,
} from './ci-push-checks-per-package-decision.ts';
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
import {
  pathsForSharedInputsOf,
  rootBuildOfRange,
  type RootBuildImpact,
  type RootBuildImpactReader,
} from './ci-push-checks-what-a-root-build-change-reaches.ts';

export { dependentFoldersOf, } from './ci-push-checks-per-package-selection.ts';

/**
 The result of selecting the packages one run lints.
 */
export type OxlintSelection = PackageSelection;

/**
 Which folders the Oxlint check can lint and which the commit holds.
 */
export type LintableFolders = {
  /**
   The folders whose `BUILD` file declares an Oxlint task.
   */
  readonly linted: ReadonlySet<string>;
  /**
   The folders the commit holds a package in.
   */
  readonly present: ReadonlySet<string>;
};

/**
 The red packages that stay selected: every one the commit still holds, whether or not it still declares the task, so a
 lost task cannot turn a red package green. One that left the tree is let go.

 @param redPackages - packages the last record said were red

 @param lintable - what can be linted, or nothing to keep every red package

 @returns the red packages to keep

 @example
 ```ts
 keptRedPackagesOf({ redPackages: ['package/a/core'] });
 ```
 */
function keptRedPackagesOf({
  redPackages,
  lintable,
}: {
  readonly redPackages: readonly string[];
  readonly lintable?: LintableFolders;
},): readonly string[] {
  if (lintable === undefined) return redPackages;
  return redPackages.filter(function isHeld(folder: string,): boolean {
    return lintable.present
      .has(folder,);
  },);
}

/**
 The packages one push lints: the changed packages, every package whose lint reads a changed package or a shared lint
 input, and every package that was red at the last run that looked at it. Of the changed ones and their dependents only
 those that declare an Oxlint task are kept, so a list that resolves to no task is never a normal answer.

 @param changed - the check's range, or `start: whole-tree` for every package

 @param graph - the dependency graph of the commit under test

 @param redPackages - packages the last record said were red

 @param lintable - what can be linted, or nothing to keep every folder

 @param rootBuild - what the range's change of the root `BUILD` reaches, or nothing when it was not read by content, which
   leaves that file a shared input

 @param jobFiles - the files the check's job runs, or nothing when they were not read, which leaves all of the task folder
   a shared input

 @returns all packages, or the selected package folders ordered

 @example
 ```ts
 selectOxlintPackages({ changed, graph, redPackages: [], });
 ```
 */
export function selectOxlintPackages({
  changed,
  graph,
  redPackages,
  lintable,
  rootBuild,
  jobFiles,
}: {
  readonly changed: ChangedPaths;
  readonly graph: DependencyGraph;
  readonly redPackages: readonly string[];
  readonly lintable?: LintableFolders;
  readonly rootBuild?: RootBuildImpact;
  readonly jobFiles?: readonly string[];
},): OxlintSelection {
  /**
   The changed paths, in the order the range listed them.
   */
  const paths = [...changed.paths,];
  /**
   The inputs that select every package.
   */
  const shared = sharedPatternsWithJobFiles({
    patterns: OXLINT_SHARED_READ_PATTERNS,
    ...(jobFiles === undefined ? {} : { jobFiles, }),
  },);
  if ((changed.start === WHOLE_TREE_START)
    || pathsForSharedInputsOf({
      paths,
      rootBuildWasRead: rootBuild !== undefined,
    },)
      .some(function isShared(path: string,): boolean {
        return isAmongSharedPaths({
          path,
          patterns: shared,
        },);
      },)) {
    return {
      all: true,
      packages: [],
    };
  }
  if (rootBuild?.all === true) return {
    all: true,
    packages: [],
    reason: `${rootBuild.reason}, so it lints every package`,
  };
  /**
   The changed packages, those whose lint reaches a changed target of the root, and every package that depends on one of
   them.
   */
  const reached = withDependentsOf({
    folders: [
      ...changedFoldersOf(paths,),
      ...(rootBuild?.reached ?? []),
    ],
    graph,
  },);
  return {
    all: false,
    packages: orderedFoldersOf([
      ...keptRedPackagesOf({
        redPackages,
        ...(lintable === undefined ? {} : { lintable, }),
      },),
      ...[
        ...reached,
        ...(rootBuild?.listed ?? []),
      ].filter(function canBeLinted(folder: string,): boolean {
        return lintable?.linted
          .has(folder,)
          ?? true;
      },),
    ],),
  };
}

/**
 The package list that names every package. It is the mark the linter's own step finds them by, from the tracked TypeScript
 files, unless a red package no longer declares the task: the step would pass over it, so the packages are then listed.

 @param redPackages - packages the last record said were red

 @param lintable - what can be linted, or nothing

 @returns the mark for every package, or every lintable folder and the kept red ones

 @example
 ```ts
 everyLintedPackage({ redPackages: [] }); // '*'
 ```
 */
function everyLintedPackage({
  redPackages,
  lintable,
}: {
  readonly redPackages: readonly string[];
  readonly lintable?: LintableFolders;
},): string {
  if (lintable === undefined) return OXLINT_ALL_PACKAGES;
  /**
   Whether a red package the commit holds declares no task.
   */
  const lostTask = keptRedPackagesOf({
    redPackages,
    lintable,
  },)
    .some(function lacksTask(folder: string,): boolean {
      return !lintable.linted
        .has(folder,);
    },);
  return lostTask
    ? orderedFoldersOf([
      ...lintable.linted,
      ...keptRedPackagesOf({
        redPackages,
        lintable,
      },),
    ],)
      .join(' ',)
    : OXLINT_ALL_PACKAGES;
}

/**
 The plan's decision for the Oxlint package check on one run.

 The linter reads every package when its record cannot be read, because a commit that was not linted would otherwise
 stay unlinted until it changes again.

 @param record - what the record store answered for this check

 @param kind - the kind of run being decided

 @param requestChanged - the request's cumulative range, or no range when it has none

 @param changedPathsFrom - reads the range from one commit to this head, at most once per commit

 @param graph - the dependency graph of the commit under test

 @param lintable - what can be linted, or nothing to select by folders alone

 @param rootImpactFrom - reads what the root `BUILD`'s change reaches from one commit, or nothing to keep that file a
   shared input

 @param jobFilesFrom - reads the files the job runs, or nothing to keep all of the task folder a shared input

 @returns the check's decision, with its package list when it runs

 @example
 ```ts
 await decideOxlintCheck({ record, kind: 'push-main', requestChanged, changedPathsFrom, graph });
 ```
 */
export async function decideOxlintCheck({
  record,
  kind,
  requestChanged,
  changedPathsFrom,
  graph,
  lintable,
  rootImpactFrom,
  jobFilesFrom,
}: {
  readonly record: RecordState;
  readonly kind: 'push-main' | 'push-other' | 'request' | 'schedule' | 'dispatch';
  readonly requestChanged: ChangedPaths;
  readonly changedPathsFrom: (start: string,) => Promise<ChangedPaths>;
  readonly graph: DependencyGraph;
  readonly lintable?: LintableFolders;
  readonly rootImpactFrom?: RootBuildImpactReader;
  readonly jobFilesFrom?: JobFilesReader;
},): Promise<PackageDecision> {
  return await decidePackageCheck({
    check: {
      id: OXLINT_PACKAGES_CHECK_ID,
      words: {
        does: 'lints',
        reads: 'lint reads',
      },
      everyPackage: function everyPackageOfLint(redPackages: readonly string[],): string {
        return everyLintedPackage({
          redPackages,
          ...(lintable === undefined ? {} : { lintable, }),
        },);
      },
      unreadableStore: 'runs-every-package',
      select: async function selectForLint({
        changed,
        redPackages,
      }: {
        readonly changed: ChangedPaths;
        readonly redPackages: readonly string[];
      },): Promise<OxlintSelection> {
        return selectOxlintPackages({
          changed,
          graph,
          redPackages,
          ...(lintable === undefined ? {} : { lintable, }),
          ...(await rootBuildOfRange({
            changed,
            ...(rootImpactFrom === undefined ? {} : { impactFrom: rootImpactFrom, }),
          },)),
          ...(await jobFilesOfRange({
            changed,
            ...(jobFilesFrom === undefined ? {} : { jobFilesFrom, }),
          },)),
        },);
      },
    },
    record,
    kind,
    requestChanged,
    changedPathsFrom,
  },);
}
