/**
 What the Oxlint package check can lint, the red packages its selection keeps, and the mark that names every package.

 @module
 */

import { orderedFoldersOf, } from './ci-push-checks-per-package-selection.ts';
import { OXLINT_ALL_PACKAGES, } from './ci-push-checks-oxlint-record-state.ts';
import { OXLINT_ROOT_FOLDER, } from './ci-push-checks-oxlint-root-files.ts';
import type { SampleProfile, } from './ci-push-checks-package-tests-sample.ts';

//region The folders and kept red packages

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
  readonly sample?: SampleProfile;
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
export function keptRedPackagesOf({
  redPackages,
  lintable,
}: {
  readonly redPackages: readonly string[];
  readonly lintable?: LintableFolders;
},): readonly string[] {
  if (lintable === undefined) return redPackages;
  return redPackages.filter(function isHeld(folder: string,): boolean {
    return (folder === OXLINT_ROOT_FOLDER)
      || lintable.present
        .has(folder,);
  },);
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
export function everyLintedPackage({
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

//endregion The folders and kept red packages
