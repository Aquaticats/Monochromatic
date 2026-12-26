/**
 The packages a package-by-package test selection adds beside the folders a change reaches: red packages that must stay
 selected, and packages whose tests declare they read a changed path.

 @module
 */

import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import { anyPathMatches, } from './ci-push-checks-paths.ts';
import type {
  PackageTestTarget,
  TestablePackages,
} from './ci-push-checks-package-tests-targets.ts';

//region Selecting the kept and reading packages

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
  readonly testable: Pick<TestablePackages, 'present' | 'leftOut'>;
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

 @returns those packages

 @example
 ```ts
 readersOf({ paths: ['.github/workflows/push-checks.yml'], tested });
 ```
 */
export function readersOf({
  paths,
  tested,
}: {
  readonly paths: readonly string[];
  readonly tested: ReadonlyMap<string, PackageTestTarget>;
},): readonly string[] {
  return [...tested.values(),]
    .filter(function readsAChange(target: PackageTestTarget,): boolean {
      return paths.some(function isRead(path: string,): boolean {
        return anyPathMatches({
          path,
          patterns: target.outsideReads,
        },);
      },);
    },)
    .map(function folderOfTarget(target: PackageTestTarget,): string {
      return target.folder;
    },);
}

//endregion Selecting the kept and reading packages
