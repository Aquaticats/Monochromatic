/**
 The package selection the Oxlint package check runs each push: the shared per-package selection of
 `ci-push-checks-per-package-selection.ts`, with what only the linter reads.

 @module
 */

import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import {
  isOxlintSharedReadPath,
  OXLINT_ALL_PACKAGES,
  OXLINT_PACKAGES_CHECK_ID,
} from './ci-push-checks-oxlint-record-state.ts';
import {
  decidePackageCheck,
  type PackageDecision,
} from './ci-push-checks-per-package-decision.ts';
import {
  changedFoldersOf,
  orderedFoldersOf,
  withDependentsOf,
  type PackageSelection,
} from './ci-push-checks-per-package-selection.ts';
import {
  WHOLE_TREE_START,
  type ChangedPaths,
  type RecordState,
} from './ci-push-checks-types.ts';

export { dependentFoldersOf, } from './ci-push-checks-per-package-selection.ts';

/**
 The result of selecting the packages one run lints.
 */
export type OxlintSelection = PackageSelection;

/**
 The packages one push lints: the changed packages, every package whose lint reads a changed package or a shared lint
 input, and every package that was red at the last run that looked at it.

 @param changed - the check's range, or `start: whole-tree` for every package

 @param graph - the dependency graph of the commit under test

 @param redPackages - packages the last record said were red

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
}: {
  readonly changed: ChangedPaths;
  readonly graph: DependencyGraph;
  readonly redPackages: readonly string[];
},): OxlintSelection {
  /**
   The changed paths, in the order the range listed them.
   */
  const paths = [...changed.paths,];
  if ((changed.start === WHOLE_TREE_START)
    || paths.some(function isShared(path: string,): boolean {
      return isOxlintSharedReadPath(path,);
    },)) {
    return {
      all: true,
      packages: [],
    };
  }
  return {
    all: false,
    packages: orderedFoldersOf([
      ...redPackages,
      ...withDependentsOf({
        folders: changedFoldersOf(paths,),
        graph,
      },),
    ],),
  };
}

/**
 The package list that names every package: the linter's own step finds them from the tracked TypeScript files.

 @returns the mark for every package

 @example
 ```ts
 everyLintedPackage(); // '*'
 ```
 */
function everyLintedPackage(): string {
  return OXLINT_ALL_PACKAGES;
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
}: {
  readonly record: RecordState;
  readonly kind: 'push-main' | 'push-other' | 'request' | 'schedule' | 'dispatch';
  readonly requestChanged: ChangedPaths;
  readonly changedPathsFrom: (start: string,) => Promise<ChangedPaths>;
  readonly graph: DependencyGraph;
},): Promise<PackageDecision> {
  return await decidePackageCheck({
    check: {
      id: OXLINT_PACKAGES_CHECK_ID,
      words: {
        does: 'lints',
        reads: 'lint reads',
        subject: 'TypeScript packages',
      },
      everyPackage: everyLintedPackage,
      unreadableStore: 'runs-every-package',
      select: function selectForLint({
        changed,
        redPackages,
      }: {
        readonly changed: ChangedPaths;
        readonly redPackages: readonly string[];
      },): OxlintSelection {
        return selectOxlintPackages({
          changed,
          graph,
          redPackages,
        },);
      },
    },
    record,
    kind,
    requestChanged,
    changedPathsFrom,
  },);
}
