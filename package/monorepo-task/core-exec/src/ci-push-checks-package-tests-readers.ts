/**
 Which package folders a range must keep red, and which tests declare they read a changed path.

 Imports only `node:` builtins and sibling modules that do, because the plan runs with the runner's own Node.

 @module
 */

import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import type { PackageTestTarget, } from './ci-push-checks-package-tests-targets.ts';
import { anyPathMatches, } from './ci-push-checks-paths.ts';

/**
 The red packages a selection must keep: one that no longer declares a unit test target stays red until its tests run
 again, so a lost target cannot turn a red package green. A package that another check now runs, that an exemption names,
 or that the tree no longer holds is let go.

 @param redPackages - packages the last record said were red

 @param testable - what can be tested

 @param graph - the dependency graph, whose folders hold a manifest

 @returns the red packages to keep selected

 @example
 ```ts
 keptRedPackagesOf({ redPackages: ['package/a/core'], testable, graph });
 ```
 */
export function keptRedPackagesOf({
  redPackages,
  testable,
  graph,
}: {
  readonly redPackages: readonly string[];
  readonly testable: Pick<import('./ci-push-checks-package-tests-targets.ts').TestablePackages, 'present' | 'leftOut'>;
  readonly graph: DependencyGraph;
},): readonly string[] {
  /**
   The folders the commit still holds a package in.
   */
  const present = new Set([
    ...testable.present,
    ...graph.folderOfName
      .values(),
  ],);
  return redPackages.filter(function isKept(folder: string,): boolean {
    return present.has(folder,) && (!testable.leftOut
      .has(folder,));
  },);
}

/**
 The packages whose tests declare they read one of the changed paths.

 @param paths - the changed paths

 @param tested - the test targets

 @param named - whether a test's read must be named beyond the shared workspace-sources block

 @returns those packages

 @example
 ```ts
 readersOf({ paths: ['.github/workflows/push-checks.yml'], tested });
 ```
 */
export function readersOf({
  paths,
  tested,
  named = false,
}: {
  readonly paths: readonly string[];
  readonly tested: ReadonlyMap<string, PackageTestTarget>;
  readonly named?: boolean;
},): readonly string[] {
  return [...tested.values(),]
    .filter(function readsAChange(target: PackageTestTarget,): boolean {
      return paths.some(function isRead(path: string,): boolean {
        return anyPathMatches({
          path,
          patterns: named ? target.namedFileReads ?? target.outsideReads : target.outsideReads,
        },);
      },);
    },)
    .map(function folderOfTarget(target: PackageTestTarget,): string {
      return target.folder;
    },);
}
