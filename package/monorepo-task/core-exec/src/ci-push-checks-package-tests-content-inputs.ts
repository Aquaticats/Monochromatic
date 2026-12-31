/**
 What the package tests check reads by its content in one range: `pnpm-lock.yaml`, `chromapm.lock.json`,
 `pnpm-workspace.yaml`, `sandbox-deps.json` and `unit_test_exempt_packages.json`.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import type { CommitTextReader, } from './ci-push-checks-package-tests-check.ts';
import {
  PNPM_WORKSPACE_PATH,
  SANDBOX_DEPS_PATH,
  UNIT_TEST_EXEMPT_PATH,
} from './ci-push-checks-package-tests-inputs.data.ts';
import {
  sandboxDepsImpactOf,
  unitTestExemptImpactOf,
  workspaceImpactOf,
} from './ci-push-checks-package-tests-per-entry-inputs.ts';
import type { EntryImpact, } from './ci-push-checks-package-tests-entry-impact.ts';
import { PNPM_LOCK_PATH, } from './ci-push-checks-package-tests-shared-inputs.ts';
import type { ChangedPaths, } from './ci-push-checks-types.ts';

//region Shapes

/**
 What the content-read inputs of one range reach: every package, with why, or the folders each input changed.
 */
export type ContentInputsImpact =
  | {
    /**
     Whether every package can have changed.
     */
    readonly all: true;
    /**
     Why, in words a reader of the run's log acts on.
     */
    readonly reason: string;
  }
    | {
    /**
     Whether every package can have changed.
     */
      readonly all: false;
    /**
     The folders whose change reaches their dependents too.
     */
      readonly reached: readonly string[];
    /**
     The folders whose own tests changed, without their dependents.
     */
      readonly listed: readonly string[];
    };

//endregion Shapes

//region Reading one range's content inputs

/**
 What the package tests check reads by its content in one range.

 @param changed - the range

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @param rootInputsShared - whether the root `BUILD`'s inputs select every package, which the browser tests check keeps and
   this check no longer does

 @returns every package with why, or the folders the content-read inputs changed

 @example
 ```ts
 await contentInputsImpactOfRange({ changed, headCommit, textAt, rootInputsShared: false });
 ```
 */
export async function contentInputsImpactOfRange({
  changed,
  headCommit,
  textAt,
  rootInputsShared,
}: {
  readonly changed: ChangedPaths;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly rootInputsShared: boolean;
},): Promise<ContentInputsImpact> {
  /**
   The changed paths, in the order the range listed them.
   */
  const paths = new Set(changed.paths,);
  /**
   The texts of one content-read input at the range's two commits.

   @param path - the input's repository-relative path

   @returns its text before and after

   @example
   ```ts
   await endsOf('sandbox-deps.json');
   ```
   */
  async function endsOf(path: string,): Promise<readonly string[]> {
    return await Promise.all([
      changed.start,
      headCommit,
    ].map(async function textOfEnd(commit: string,): Promise<string> {
      return await textAt({
        commit,
        path,
      },);
    },),);
  }
  /**
   Whether this check reads `sandbox-deps.json` by its entries in this range.
   */
  const readsSandboxDeps = (!rootInputsShared) && paths.has(SANDBOX_DEPS_PATH,);
  /**
   `sandbox-deps.json` at the range's two commits.
   */
  const sandboxEnds = readsSandboxDeps ? await endsOf(SANDBOX_DEPS_PATH,) : [];
  /**
   What a change of `sandbox-deps.json` reaches.
   */
  const sandboxDeps = readsSandboxDeps
    ? sandboxDepsImpactOf({
      before: sandboxEnds[0] ?? '',
      after: sandboxEnds[1] ?? '',
    },)
    : {
      all: false,
      folders: [],
    } as const;
  if (sandboxDeps.all) return {
    all: true,
    reason: sandboxDeps.reason,
  };
  /**
   What a change of `pnpm-workspace.yaml` reaches.
   */
  const workspace = (!rootInputsShared) && paths.has(PNPM_WORKSPACE_PATH,)
    ? (async function workspaceOfEnds(): Promise<EntryImpact> {
      /**
       The workspace file at each end.
       */
      const [before, after,] = await endsOf(PNPM_WORKSPACE_PATH,);
      return workspaceImpactOf({
        before: before ?? '',
        after: after ?? '',
        lockText: await textAt({
          commit: headCommit,
          path: PNPM_LOCK_PATH,
        },),
      },);
    })()
    : Promise.resolve({
      all: false,
      folders: [],
    } as const);
  /**
   The workspace's impact once read.
   */
  const workspaceImpact = await workspace;
  if (workspaceImpact.all) return {
    all: true,
    reason: workspaceImpact.reason,
  };
  /**
   Whether this check reads `unit_test_exempt_packages.json` by its entries in this range.
   */
  const readsExemptList = (!rootInputsShared) && paths.has(UNIT_TEST_EXEMPT_PATH,);
  /**
   `unit_test_exempt_packages.json` at the range's two commits.
   */
  const exemptEnds = readsExemptList ? await endsOf(UNIT_TEST_EXEMPT_PATH,) : [];
  /**
   What a change of `unit_test_exempt_packages.json` reaches.
   */
  const exempt = readsExemptList
    ? unitTestExemptImpactOf({
      before: exemptEnds[0] ?? '',
      after: exemptEnds[1] ?? '',
    },)
    : {
      all: false,
      folders: [],
    } as const;
  if (exempt.all) return {
    all: true,
    reason: exempt.reason,
  };
  return {
    all: false,
    reached: [
      ...sandboxDeps.folders,
      ...workspaceImpact.folders,
    ],
    listed: exempt.folders,
  };
}

//endregion Reading one range's content inputs
