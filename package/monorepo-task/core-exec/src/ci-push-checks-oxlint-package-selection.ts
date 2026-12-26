/**
 The package selection the Oxlint package check runs each push: the shared per-package selection of
 `ci-push-checks-per-package-selection.ts`, with what only the linter reads.

 @module
 */

import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import type { CommitTextReader, } from './ci-push-checks-package-tests-check.ts';
import type { LockImpact, } from './ci-push-checks-per-package-lock-impact.ts';
import {
  OXLINT_ALL_PACKAGES,
  OXLINT_PACKAGES_CHECK_ID,
  OXLINT_SHARED_INPUT_PATTERNS,
} from './ci-push-checks-oxlint-record-state.ts';
import {
  oxlintLockImpactOfRange,
  oxlintToolLockChanged,
  PNPM_LOCK_PATH,
  TOOL_LOCK_PATH,
} from './ci-push-checks-oxlint-shared-inputs.ts';
import {
  jobFilesOfRange,
  sharedPatternsWithJobFiles,
  type JobFilesReader,
} from './ci-push-checks-job-files-as-shared-inputs.ts';
import {
  packageListChangesAmongShared,
  type PackageListChanges,
} from './ci-push-checks-package-list-changes.ts';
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
  pathsForWorkflowJobOf,
  workflowJobChangeOfRange,
} from './ci-push-checks-what-a-workflow-change-reaches.ts';
import {
  versionOnlyPackageManifestPathsOfRange,
} from './ci-push-checks-package-manifests-version-only.ts';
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

 @param workflowJobChanged - whether the workflow's part for this check's job changed, left out when it was not read,
   which leaves that file a shared input

 @param lockImpact - what the range's change of the workspace lock reaches, or nothing when it was not read, which
   selects every package

 @param toolLockChanged - whether the tool lock changed a tool that runs the lint, or nothing when it was not read, which
   selects every package

 @param listChanges - the changed list modules read by their entries, when they were read

 @param versionOnlyManifestPaths - the changed `package.json` paths whose two texts differ only in `version`, or nothing
   when they were not read by content, which keeps every changed manifest a change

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
  workflowJobChanged,
  lockImpact,
  toolLockChanged,
  listChanges,
  versionOnlyManifestPaths,
}: {
  readonly changed: ChangedPaths;
  readonly graph: DependencyGraph;
  readonly redPackages: readonly string[];
  readonly lintable?: LintableFolders;
  readonly rootBuild?: RootBuildImpact;
  readonly jobFiles?: readonly string[];
  readonly workflowJobChanged?: boolean;
  readonly lockImpact?: LockImpact;
  readonly toolLockChanged?: boolean;
  readonly listChanges?: PackageListChanges;
  readonly versionOnlyManifestPaths?: ReadonlySet<string>;
},): OxlintSelection {
  /**
   The changed paths the Oxlint check can have changed, in the order the range listed them, leaving out a manifest whose
   only change is its version when the range read it by content.
   */
  const paths = [...changed.paths,].filter(function isNotVersionOnly(path: string,): boolean {
    return !(versionOnlyManifestPaths
      ?.has(path,)
      ?? false);
  },);
  /**
   The inputs that select every package.
   */
  const shared = sharedPatternsWithJobFiles({
    patterns: OXLINT_SHARED_INPUT_PATTERNS,
    ...(jobFiles === undefined ? {} : { jobFiles, }),
  },);
  if ((changed.start === WHOLE_TREE_START)
    || pathsForWorkflowJobOf({
      paths: pathsForSharedInputsOf({
        paths,
        rootBuildWasRead: rootBuild !== undefined,
      },),
      ...(workflowJobChanged === undefined ? {} : { workflowJobChanged, }),
    },)
      .some(function isShared(path: string,): boolean {
        if (listChanges !== undefined) {
          /**
           The list files read by their entries.
           */
          const readByEntries = listChanges.readPaths;
          if (readByEntries.has(path,)) return false;
        }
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
   What the range's change of the workspace lock reaches, selecting every package when the lock cannot be read or its
   root dependencies changed.
   */
  const lock = paths.includes(PNPM_LOCK_PATH,)
    ? lockImpact ?? {
      all: true,
      reason: 'the workspace lock changed, so it lints every package',
    }
    : {
      all: false,
      folders: [],
    } as const;
  if (lock.all) return {
    all: true,
    packages: [],
    reason: `${lock.reason}, so it lints every package`,
  };
  /**
   Whether the tool lock changed a tool that runs the lint, selecting every package when the lock cannot be read.
   */
  const toolsChanged = paths.includes(TOOL_LOCK_PATH,) ? toolLockChanged ?? true : false;
  if (toolsChanged) return {
    all: true,
    packages: [],
    reason: 'the tool lock changed a tool that runs the lint, so it lints every package',
  };
  /**
   The changed packages, those whose lint reaches a changed target of the root, the packages whose resolved dependencies
   changed, and every package that depends on one of them.
   */
  const reached = withDependentsOf({
    folders: [
      ...changedFoldersOf(paths,),
      ...lock.folders,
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
        ...(listChanges?.listed ?? []),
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

 @param headCommit - the commit under test, for reading the lock files' and manifests' changes

 @param textAt - reads one file at one commit, for reading the lock files' and manifests' changes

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
  headCommit,
  textAt,
}: {
  readonly record: RecordState;
  readonly kind: 'push-main' | 'push-other' | 'request' | 'schedule' | 'dispatch';
  readonly requestChanged: ChangedPaths;
  readonly changedPathsFrom: (start: string,) => Promise<ChangedPaths>;
  readonly graph: DependencyGraph;
  readonly lintable?: LintableFolders;
  readonly rootImpactFrom?: RootBuildImpactReader;
  readonly jobFilesFrom?: JobFilesReader;
  readonly headCommit?: string;
  readonly textAt?: CommitTextReader;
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
        /**
         What the workspace lock's change reaches, read only when the range has both ends.
         */
        const lockImpact = (headCommit === undefined) || (textAt === undefined)
          ? undefined
          : await oxlintLockImpactOfRange({
            changed,
            headCommit,
            textAt,
          },);
        /**
         Whether the tool lock changed a tool that runs the lint, read only when the range has both ends.
         */
        const toolLockChanged = (headCommit === undefined) || (textAt === undefined)
          ? undefined
          : await oxlintToolLockChanged({
            changed,
            headCommit,
            textAt,
          },);
        /**
         The files the job runs, when it could read them.
         */
        const jobFiles = await jobFilesOfRange({
          changed,
          ...(jobFilesFrom === undefined ? {} : { jobFilesFrom, }),
        },);
        /**
         What the changed list modules reach, read from their two versions.
         */
        const listChanges = ((headCommit === undefined) || (textAt === undefined))
          ? undefined
          : await packageListChangesAmongShared({
            paths: [...changed.paths,],
            sharedPatterns: sharedPatternsWithJobFiles({
              patterns: OXLINT_SHARED_INPUT_PATTERNS,
              ...jobFiles,
            },),
            start: changed.start,
            headCommit,
            textAt,
          },);
        /**
         The workflow's part, read only when the range has both ends.
         */
        const workflowJob = ((headCommit === undefined) || (textAt === undefined))
          ? {}
          : await workflowJobChangeOfRange({
            changed,
            checkId: OXLINT_PACKAGES_CHECK_ID,
            headCommit,
            textAt,
          },);
        /**
         The changed manifests whose two texts differ only in `version`, read only when the range has both ends.
         */
        const versionOnlyManifestPaths = (headCommit === undefined) || (textAt === undefined)
          ? undefined
          : await versionOnlyPackageManifestPathsOfRange({
            changed,
            headCommit,
            textAt,
          },);
        return selectOxlintPackages({
          changed,
          graph,
          redPackages,
          ...(lintable === undefined ? {} : { lintable, }),
          ...(await rootBuildOfRange({
            changed,
            ...(rootImpactFrom === undefined ? {} : { impactFrom: rootImpactFrom, }),
          },)),
          ...jobFiles,
          ...(listChanges === undefined ? {} : { listChanges, }),
          ...workflowJob,
          ...(lockImpact === undefined ? {} : { lockImpact, }),
          ...(toolLockChanged === undefined ? {} : { toolLockChanged, }),
          ...(versionOnlyManifestPaths === undefined ? {} : { versionOnlyManifestPaths, }),
        },);
      },
    },
    record,
    kind,
    requestChanged,
    changedPathsFrom,
  },);
}
