/**
 Which machine a leg of the package tests check takes: how the check chooser splits a selection by whether a Namespace
 machine can meet its packages' needs, and how a leg reads the machine group its matrix carries.

 Imports only sibling modules that import `node:` builtins, because the plan and the job's steps run with the runner's
 own Node.

 @module
 */

import type { PackageRunnerNeed, } from './ci-push-checks-package-tests-runner-needs.ts';
import type { PackageTestWork, } from './ci-push-checks-package-test-parts-of-packages.ts';
import { namespaceCanMeetNeedsOf, } from './ci-push-checks-where-the-typescript-jobs-run.ts';

//region The machine group of one leg

/**
 Which machine a matrix leg of the package tests check takes: all packages when the check chooser did not split the
 selection, or one of the two groups it splits them into.
 */
export type PackageTestLegGroup = 'all' | 'github' | 'namespace';

/**
 The machine group one `GROUP` environment value names, `all` when the leg is not split by machine.

 @param text - the `GROUP` value, empty when the leg carries all packages

 @returns the group

 @throws {@link Error} When the value names no group

 @example
 ```ts
 packageTestLegGroupOf({ text: 'namespace' }); // 'namespace'
 ```
 */
export function packageTestLegGroupOf({ text, }: { readonly text: string; },): PackageTestLegGroup {
  /**
   The value without surrounding whitespace.
   */
  const trimmed = text.trim();
  if (trimmed === '') return 'all';
  if (trimmed === 'github') return 'github';
  if (trimmed === 'namespace') return 'namespace';
  if (trimmed === 'all') return 'all';
  throw new Error(`GROUP takes all, github or namespace, not ${JSON.stringify(trimmed,)}`,);
}

/**
 The work items of one selection split by whether a Namespace machine can meet their packages' needs.

 @param works - every work item of the selection

 @param needs - the runner needs data

 @returns the work items of GitHub-only packages and those of Namespace-capable packages

 @example
 ```ts
 worksByMachineOf({ works: [], needs: [] }); // { github: [], namespace: [] }
 ```
 */
export function worksByMachineOf({
  works,
  needs,
}: {
  readonly works: readonly PackageTestWork[];
  readonly needs: readonly PackageRunnerNeed[];
},): {
  readonly github: readonly PackageTestWork[];
  readonly namespace: readonly PackageTestWork[];
} {
  /**
   Whether each package folder can run on a Namespace machine, read once per folder.
   */
  const takesNamespaceByFolder = new Map<string, boolean>();
  /**
   The work items of packages a Namespace machine cannot meet.
   */
  const github: PackageTestWork[] = [];
  /**
   The work items of packages a Namespace machine can meet.
   */
  const namespace: PackageTestWork[] = [];
  for (const work of works) {
    /**
     Whether this package folder can run on a Namespace machine.
     */
    let takesNamespace = takesNamespaceByFolder.get(work.folder,);
    if (takesNamespace === undefined) {
      takesNamespace = namespaceCanMeetNeedsOf({
        folders: [work.folder,],
        needs,
      },);
      takesNamespaceByFolder.set(
        work.folder,
        takesNamespace,
      );
    }
    (takesNamespace ? namespace : github).push(work,);
  }
  return {
    github,
    namespace,
  };
}

//endregion The machine group of one leg
