/**
 The package selection the Oxlint package check runs each push: the shared per-package selection of
 `ci-push-checks-per-package-selection.ts`, with what only the linter reads.

 @module
 */

import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import type { LockImpact, } from './ci-push-checks-per-package-lock-impact.ts';
import { OXLINT_SHARED_INPUT_PATTERNS, } from './ci-push-checks-oxlint-record-state.ts';
import {
  isRootLintFilePath,
  OXLINT_ROOT_FOLDER,
} from './ci-push-checks-oxlint-root-files.ts';
import {
  PNPM_LOCK_PATH,
  TOOL_LOCK_PATH,
} from './ci-push-checks-oxlint-shared-inputs.ts';
import { sharedPatternsWithJobFiles, } from './ci-push-checks-job-files-as-shared-inputs.ts';
import {
  keptRedPackagesOf,
  type LintableFolders,
} from './ci-push-checks-oxlint-lintable-packages.ts';
import {
  changedFoldersOf,
  orderedFoldersOf,
  sharedPathsAmong,
  withDependentsOf,
  type PackageSelection,
} from './ci-push-checks-per-package-selection.ts';
import {
  namedListOf,
  sharedInputsChangedOf,
} from './ci-push-checks-reason-lists.ts';
import {
  CORE_EXEC_PACKAGE_FOLDER,
  selectionWithSampleOf,
} from './ci-push-checks-package-tests-sample.ts';
import { toolLockChangeMovesRows, } from './ci-push-checks-tool-lock-rows.ts';
import {
  WHOLE_TREE_START,
  type ChangedPaths,
} from './ci-push-checks-types.ts';
import { pathsForWorkflowJobOf, } from './ci-push-checks-what-a-workflow-change-reaches.ts';
import { isChangelogPath, } from './ci-push-checks-ignored-range-changes.ts';
import {
  pathsForSharedInputsOf,
  type RootBuildImpact,
} from './ci-push-checks-what-a-root-build-change-reaches.ts';

export { dependentFoldersOf, } from './ci-push-checks-per-package-selection.ts';
export type { LintableFolders, } from './ci-push-checks-oxlint-lintable-packages.ts';

/**
 The result of selecting the packages one run lints.
 */
export type OxlintSelection = PackageSelection;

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

 @param toolLockChange - what the tool lock change did to the rows that run the lint, or nothing when it was not read,
   which selects every package

 @param toolLockChanged - whether the tool lock changed a tool that runs the lint, for a caller that gives no row detail;
   left out when the lock was not read, which selects every package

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
  toolLockChange,
  toolLockChanged,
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
  readonly toolLockChange?: {
    readonly readable: boolean;
    readonly rows: readonly string[];
  };
  readonly toolLockChanged?: boolean;
  readonly versionOnlyManifestPaths?: ReadonlySet<string>;
},): OxlintSelection {
  /**
   The changed paths the Oxlint check can have changed, in the order the range listed them, leaving out a changelog and a
   manifest whose only change is its version when the range read it by content.
   */
  const paths = [...changed.paths,].filter(function isRead(path: string,): boolean {
    if (isChangelogPath(path,)) return false;
    return !(versionOnlyManifestPaths
      ?.has(path,)
      ?? false);
  },);
  /**
   The changed files among the files the job runs, ordered.
   */
  const changedJobFiles = jobFiles === undefined
    ? []
    : orderedFoldersOf(jobFiles.filter(function isChanged(path: string,): boolean {
      return paths.includes(path,);
    },),);
  /**
   The inputs that select every package.
   */
  const shared = sharedPatternsWithJobFiles({
    patterns: OXLINT_SHARED_INPUT_PATTERNS,
    ...(jobFiles === undefined ? {} : { jobFiles, }),
    includeJobFiles: false,
  },);
  if (changed.start === WHOLE_TREE_START) {
    return {
      all: true,
      packages: [],
    };
  }
  /**
   The changed paths that matched the shared inputs of every package's lint.
   */
  const sharedChanged = sharedPathsAmong({
    paths: pathsForWorkflowJobOf({
      paths: pathsForSharedInputsOf({
        paths,
        rootBuildWasRead: rootBuild !== undefined,
      },),
      ...(workflowJobChanged === undefined ? {} : { workflowJobChanged, }),
    },),
    patterns: shared,
  },);
  if (sharedChanged.length > 0) {
    return {
      all: true,
      packages: [],
      reason: `${sharedInputsChangedOf(sharedChanged)}, so it lints every package`,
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
      reason: 'pnpm-lock.yaml changed and its impact was not read',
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
   What the tool lock change did to the rows that run the lint, when the caller gave row detail.
   */
  const toolChange = paths.includes(TOOL_LOCK_PATH,) ? toolLockChange : undefined;
  if ((toolChange !== undefined) && toolLockChangeMovesRows(toolChange,)) return {
    all: true,
    packages: [],
    reason: toolChange.readable
      ? `${TOOL_LOCK_PATH} changed the row(s) ${namedListOf(toolChange.rows)} that run the lint, so it lints every package`
      : `${TOOL_LOCK_PATH} changed and its rows could not be read, so it lints every package`,
  };
  if ((toolChange === undefined)
    && paths.includes(TOOL_LOCK_PATH,)
    && (toolLockChanged ?? true)) {
    return {
      all: true,
      packages: [],
      reason: `${TOOL_LOCK_PATH} changed the row(s) that run the lint, so it lints every package`,
    };
  }
  /**
   The changed packages, those whose lint reaches a changed target of the root, the packages whose resolved dependencies
   changed, and every package that depends on one of them.
   */
  const reached = withDependentsOf({
    folders: [
      ...changedFoldersOf(paths,),
      ...(paths.some(function isRootFile(path: string,): boolean {
        return isRootLintFilePath(path,);
      },) ? [OXLINT_ROOT_FOLDER,] : []),
      ...lock.folders,
      ...(rootBuild?.reached ?? []),
    ],
    graph,
  },);
  /**
   The packages the push reaches and keeps red, before the sample.
   */
  const reachedPackages = orderedFoldersOf([
    ...keptRedPackagesOf({
      redPackages,
      ...(lintable === undefined ? {} : { lintable, }),
    },),
    ...[
      ...reached,
      ...(rootBuild?.listed ?? []),
    ].filter(function canBeLinted(folder: string,): boolean {
      return (folder === OXLINT_ROOT_FOLDER)
        || (lintable?.linted
          .has(folder,)
          ?? true);
    },),
  ],);
  return selectionWithSampleOf({
    reachedPackages,
    changedJobFiles,
    ...(lintable?.sample === undefined ? {} : { profile: lintable.sample, }),
    candidates: lintable?.linted ?? new Set([
      ...reachedPackages,
      CORE_EXEC_PACKAGE_FOLDER,
    ],),
    runs: 'lint',
  },);
}
