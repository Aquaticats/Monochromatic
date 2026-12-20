/**
 Reading the daily update's own commits, locks and workspace graph, and selecting the checks to run.

 Let these select the update's own commits and not a neighbouring run's.
 The pure selection lives in `daily-update-check-selection-facts.ts`.

 @module
 */

import type { ManifestFile, } from './ci-push-checks-manifests.ts';
import { isPackageFolder, } from './ci-push-checks-oxlint-record-state.ts';
import type { CheckState, } from './daily-update-check-state.ts';
import { selectChecksFromFacts, } from './daily-update-check-selection-facts.ts';
import {
  type CheckSelection,
  fullPassSelection,
  type LockPair,
} from './daily-update-check-selection-types.ts';
import type {
  CheckEffects,
  PackageCheck,
} from './daily-update-package-check-types.ts';

export { selectChecksFromFacts, } from './daily-update-check-selection-facts.ts';
export {
  isTypeScriptCompilerName,
  type CheckSelection,
  type LockPair,
  type MovedPackage,
  type SelectionFacts,
} from './daily-update-check-selection-types.ts';

/**
 Reads the update's own commits, its changed locks and the workspace graph, and selects the checks to run.

 @param checks - every check the task listing discovered

 @param checkEffects - the outside world the checks read

 @param state - the state read before the update

 @param commits - the commit before the update and the last update commit

 @param nowIso - ISO 8601 wall-clock time of this run

 @returns the selection

 @example
 ```ts
 const selection = await selectChecksForUpdate({ checks, checkEffects, state, commits, nowIso, });
 ```
 */
export async function selectChecksForUpdate({
  checks,
  checkEffects,
  state,
  commits,
  nowIso,
}: {
  readonly checks: readonly PackageCheck[];
  readonly checkEffects: CheckEffects;
  readonly state: CheckState;
  readonly commits: {
    readonly before: string;
    readonly after: string;
  };
  readonly nowIso: string;
},): Promise<CheckSelection> {
  if (state.kind !== 'present') {
    /**
     Why every check runs once.
     */
    const reason = state.kind === 'missing'
      ? 'there is no list of failed packages yet, so every package check runs once to build it'
      : `the list of failed packages could not be read (${state.reason}), so every package check runs once to rebuild it`;
    return fullPassSelection({
      checks,
      fullPassReason: reason,
      nowIso,
      lastBefore: '',
    },);
  }
  try {
    /**
     Paths the update's own commits changed, empty when there is no commit to compare.
     */
    const changedPaths = commits.before === commits.after
      ? []
      : await checkEffects.changedPaths({
        before: commits.before,
        after: commits.after,
      },);
    /**
     Paths in the changed set, for deciding which locks to read.
     */
    const changed = new Set(changedPaths,);
    /**
     Manifests of the update's after commit, and the changed locks, read side by side.
     */
    const [
      manifests,
      pnpmLock,
      toolchainLock,
      cargoEntries,
    ] = await Promise.all([
      checkEffects.manifestsAt(commits.after,),
      changed.has('pnpm-lock.yaml',)
        ? readLockPair({
          checkEffects,
          path: 'pnpm-lock.yaml',
          commits,
        },)
        : Promise.resolve({
          before: '',
          after: '',
        },),
      changed.has('chromapm.lock.json',)
        ? readLockPair({
          checkEffects,
          path: 'chromapm.lock.json',
          commits,
        },)
        : Promise.resolve({
          before: '',
          after: '',
        },),
      Promise.all(changedPaths.filter(function isCargoLock(path,) {
        return path.endsWith('/Cargo.lock',);
      },)
        .map(async function readCargoLock(path,): Promise<readonly {
          readonly packageDirectory: string;
          readonly pair: LockPair;
        }[]> {
          /**
           Package folder the lock belongs to.
           */
          const packageDirectory = path.slice(
            0,
            -'/Cargo.lock'.length,
          );
          if (!isPackageFolder(packageDirectory,)) return [];
          return [{
            packageDirectory,
            pair: await readLockPair({
              checkEffects,
              path,
              commits,
            },),
          },];
        },),),
    ],);
    /**
     Each changed package lock by its package folder.
     */
    const cargoLocks = new Map<string, LockPair>();
    for (const entries of cargoEntries) {
      for (const entry of entries) {
        cargoLocks.set(
          entry.packageDirectory,
          entry.pair,
        );
      }
    }
    return selectChecksFromFacts({
      checks,
      state,
      nowIso,
      changedPaths,
      pnpmLock,
      toolchainLock,
      manifests,
      cargoLocks,
    },);
  }
  catch (error) {
    /**
     Why every check runs once.
     */
    const reason = `the update's locks or workspace dependency graph could not be read (${String(error,)}), so every package check runs once`;
    return fullPassSelection({
      checks,
      fullPassReason: reason,
      nowIso,
      lastBefore: state.lastFullRustPassAt,
    },);
  }
}

/**
 Reads one lock's text before and after the update.

 @param checkEffects - the outside world

 @param path - repository-relative lock path

 @param commits - the before and after commits

 @returns both texts

 @example
 ```ts
 const pair = await readLockPair({ checkEffects, path: 'pnpm-lock.yaml', commits });
 ```
 */
async function readLockPair({
  checkEffects,
  path,
  commits,
}: {
  readonly checkEffects: CheckEffects;
  readonly path: string;
  readonly commits: {
    readonly before: string;
    readonly after: string;
  };
},): Promise<LockPair> {
  /**
   Both texts, read side by side.
   */
  const [before, after,] = await Promise.all([
    checkEffects.fileAt({
      commit: commits.before,
      path,
    },),
    checkEffects.fileAt({
      commit: commits.after,
      path,
    },),
  ],);
  return {
    before,
    after,
  };
}
