/**
 Classifies Git administrative entries that must not survive a finished run
 (`SPEC.md` "Transaction directory and journal"):
 lock files and lock directories,
 client scratch directories of the commit service route,
 published or staging transaction directories under `cli-git-transactions/`,
 the legacy single `cli-git-transaction` directory,
 shadow repositories under `monochromatic-git-policy-cli/shadow/` (or `cli-git/shadow/` from a program before the rename),
 and capture-store entries other than the worktree identity, the sequence, and the landed-record directory,
 including every landed-capture record (`SPEC.md` "Capture order"),
 which the last transaction to finish prunes.
 The persistent `cli-git-transactions/`, `monochromatic-git-policy-cli/shadow/`, and `cli-git-captures/` roots themselves are not leftovers.

 @module
 */

import {
  lstat,
  readdir,
  utimes,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setInterval as ticks, } from 'node:timers/promises';

//region Classification

/**
 Capture-store entries that persist between transactions.
 */
const PERSISTENT_CAPTURE_ENTRIES: ReadonlySet<string> = new Set([
  'worktree-id',
  'sequence',
  'landed',
],);

/**
 Name prefix of the commit's scratch directory (`monochromatic-git-policy-cli-service-<id>-<attempt>`),
 under the repository scratch directory or at an earlier release's location.
 A client killed before its landing leaves one until the age sweep collects it,
 so a finished run's leftover check reports it wherever it stands.
 */
const CLIENT_SCRATCH_PREFIX = 'monochromatic-git-policy-cli-service-';

/**
 Name prefix of the scratch directory a commit client of a program before the rename prepared in.
 */
const EARLIER_CLIENT_SCRATCH_PREFIX = 'cli-git-service-';

/**
 Returns the leftover root an entry belongs to.

 @param entry - path relative to the Git common directory, `/`-separated

 @returns the leftover root path, or nothing when the entry is not leftover state

 @example
 ```ts
 leftoverRoot('cli-git-transactions/0a1b/owner.json'); // => ['cli-git-transactions/0a1b']
 ```
 */
function leftoverRoot(entry: string,): readonly string[] {
  /**
   Path segments.
   */
  const segments = entry.split('/',);
  if (segments[0] === 'objects')
    return [];
  /**
   First segment that roots leftover state, with the segment count the root spans.
   */
  const rootEnd = segments.findIndex(function rootsLeftover(
    segment,
    index,
  ) {
    return segment.endsWith('.lock',)
      || segment.startsWith(CLIENT_SCRATCH_PREFIX,)
      || segment.startsWith(EARLIER_CLIENT_SCRATCH_PREFIX,)
      || (segment === 'cli-git-transaction')
      || (segments[index - 1] === 'cli-git-transactions')
      || ((segments[index - 1] === 'shadow') && ((segments[index - 2] === 'monochromatic-git-policy-cli') || (segments[index - 2] === 'cli-git')))
      || ((segments[index - 1] === 'cli-git-captures') && (!PERSISTENT_CAPTURE_ENTRIES.has(segment,)))
      || ((segments[index - 1] === 'landed') && (segments[index - 2] === 'cli-git-captures'));
  },);
  return rootEnd === (-1) ? [] : [segments.slice(
    0,
    rootEnd + 1,
  )
    .join('/',),];
}

/**
 Reduces a recursive listing of the Git common directory to distinct leftover roots.

 @param entries - paths relative to the common directory

 @returns sorted distinct leftover roots

 @example
 ```ts
 classifyLeftovers(['index.lock', 'cli-git-transactions', 'objects/pack/x.lock']); // => ['index.lock']
 ```
 */
export function classifyLeftovers(entries: readonly string[],): readonly string[] {
  return [
    ...new Set(entries.flatMap(leftoverRoot,),),
  ].toSorted(function byPath(
    left,
    right,
  ) {
    return left.localeCompare(right,);
  },);
}

//endregion Classification

//region Scratch tree age

/**
 Minutes in one hour.
 */
const MINUTES_PER_HOUR = 60;

/**
 Seconds in one minute.
 */
const SECONDS_PER_MINUTE = 60;

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The abandonment age in hours.
 */
const SCRATCH_TREE_ABANDONED_AFTER_HOURS = 2;

/**
 How long a commit scratch tree stays before the repository sweep may remove it, in milliseconds.
 Mirrors `SCRATCH_TREE_ABANDONED_AFTER` in
 `src/waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file/`
 `a_private_scratch_folder_and_the_stale_entries_a_sweep_removes.rs`.
 */
export const SCRATCH_TREE_ABANDONED_AFTER_MS: number = SCRATCH_TREE_ABANDONED_AFTER_HOURS
  * MINUTES_PER_HOUR
  * SECONDS_PER_MINUTE
  * MILLISECONDS_PER_SECOND;

/**
 Margin past the abandonment age so a sweep's strict comparison sees the tree as abandoned.
 */
const ABANDONED_AGE_MARGIN_MS = MILLISECONDS_PER_SECOND * MINUTES_PER_HOUR;

/**
 Pause between looks for the collection of abandoned scratch trees, in milliseconds.
 */
const SCRATCH_COLLECTION_POLL_MS = 25;

/**
 How long a scenario waits for the service to sweep an aged scratch tree, in milliseconds.
 */
const SCRATCH_COLLECTION_DEADLINE_MS = 5_000;

/**
 Whether one entry name in a repository scratch directory is a commit's scratch tree.

 @param name - one entry name

 @returns true for a current or earlier release's commit scratch tree name
 */
function isCommitScratchTree(name: string,): boolean {
  return name.startsWith(CLIENT_SCRATCH_PREFIX,) || name.startsWith(EARLIER_CLIENT_SCRATCH_PREFIX,);
}

/**
 Whether an error says a listed entry is gone.

 @param error - the caught value

 @returns true for the system's missing-entry error
 */
function isMissing(error: unknown,): boolean {
  return Error.isError(error,)
    && ('code' in error)
    && (error.code === 'ENOENT');
}

/**
 The current and earlier repository scratch directories of one common Git directory.

 @param commonDir - the repository's common Git directory

 @returns the two scratch directory paths
 */
function scratchRootsIn(commonDir: string,): readonly string[] {
  return [
    join(
      commonDir,
      'monochromatic-git-policy-cli-scratch',
    ),
    join(
      commonDir,
      'cli-git-scratch',
    ),
  ];
}

/**
 Entry names in one scratch directory, none when the directory does not exist.

 @param root - the scratch directory

 @returns its entry names
 */
async function namesInScratchRoot(root: string,): Promise<readonly string[]> {
  try {
    return await readdir(root,);
  }
  catch (error: unknown) {
    if (isMissing(error,))
      return [];
    throw error;
  }
}

/**
 Lists the commit scratch trees still in the repository scratch directory and an earlier release's folder.

 @param commonDir - the repository's common Git directory

 @returns entry names found
 */
async function scratchTreesIn(commonDir: string,): Promise<readonly string[]> {
  /**
   Entry names of both directories.
   */
  const found = await Promise.all(scratchRootsIn(commonDir,)
    .map(namesInScratchRoot,),);
  return found.flat()
    .filter(isCommitScratchTree,);
}

/**
 Ages the abandoned commit scratch trees a killed commit left so the repository sweep collects them.

 A tree no request names, and a tree a dropped request leaves to its client, stays until it has not been
 written for `SCRATCH_TREE_ABANDONED_AFTER`. A scenario that killed its only writer therefore models the
 passage of that age before its next commit starts the sweep.

 @param repository - scenario repository whose common Git directory holds the scratch trees

 @example
 ```ts
 await ageAbandonedScratchTrees(repository);
 ```
 */
export async function ageAbandonedScratchTrees(repository: Readonly<{ commonDir: string; }>,): Promise<void> {
  /**
   The time every abandoned tree is dated to.
   */
  const aged = new Date(
    Date.now()
      - SCRATCH_TREE_ABANDONED_AFTER_MS
      - ABANDONED_AGE_MARGIN_MS,
  );
  await Promise.all(scratchRootsIn(repository.commonDir,)
    .map(async function ageRoot(root,) {
      /**
       Entries of this scratch directory.
       */
      const names = await namesInScratchRoot(root,);
      await Promise.all(names.filter(isCommitScratchTree,)
        .map(async function ageTree(name,) {
          /**
           The entry's path.
           */
          const path = join(
            root,
            name,
          );
          try {
            /**
             The entry's own metadata, without following a link.
             */
            const info = await lstat(path,);
            if (info.isDirectory()) {
              await utimes(
                path,
                aged,
                aged,
              );
            }
          }
          catch (error: unknown) {
            if (!isMissing(error,))
              throw error;
          }
        },),);
    },),);
}

/**
 Waits until the repository scratch directory and an earlier release's folder hold no commit scratch tree.

 @param repository - scenario repository whose common Git directory holds the scratch trees

 @returns the trees still there after the deadline, empty when the sweep collected them

 @example
 ```ts
 await waitForScratchTreesCollected(repository);
 ```
 */
export async function waitForScratchTreesCollected(repository: Readonly<{ commonDir: string; }>,): Promise<readonly string[]> {
  /**
   When the wait ends.
   */
  const deadline = Date.now() + SCRATCH_COLLECTION_DEADLINE_MS;
  for await (const _tick of ticks(SCRATCH_COLLECTION_POLL_MS,)) {
    /**
     Trees still in the scratch directories.
     */
    const trees = await scratchTreesIn(repository.commonDir,);
    if ((trees.length === 0) || (Date.now() >= deadline))
      return trees;
  }
  return [];
}

//endregion Scratch tree age
