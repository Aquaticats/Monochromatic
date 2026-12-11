/**
 The every-folder command itself: the words a run reads, the readings before its first folder, the walk over the
 folders in the order the plan gives, and what the run prints and ends with.

 One folder's move is whole or undone, so this command ends at the first refusal or failed check, having moved and
 committed nothing after it, and leaves every folder it had finished committed and every folder it had not started
 untouched. A dry run lists every folder with its files, targets and refusals and writes nothing.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import { optionsOf, } from './native-move-every-source-folder-the-words-a-run-reads.ts';
import { readTheSweep, } from './native-move-every-source-folder-reading-the-sweep.ts';
import { walkTheFolders, } from './native-move-every-source-folder-walking-the-folders.ts';
import {
  printSweep,
  printTheStops,
  theRunFailed,
} from './native-move-every-source-folder-printing-the-sweep.ts';
import { refusalOf, } from './native-move-every-source-folder-a-refusal-this-walk-records.ts';

/**
 Moves every folder, in the order the plan gives, and prints what it did.

 @param crateRoot - the crate's root, which this command's `bin/` sits in

 @param repositoryRoot - the repository's root, three folders above the crate's own

 @example
 ```ts
 await main({ crateRoot, repositoryRoot });
 ```
 */
export async function main({
  crateRoot,
  repositoryRoot,
}: {
  readonly crateRoot: string;
  readonly repositoryRoot: string;
},): Promise<void> {
  /**
   The words this run reads.
   */
  const options = optionsOf({
    crateRoot,
    repositoryRoot,
  },)
    .values;
  try {
    /**
     What the data and the tree say about the folders of this run, read before its first folder moves.
     */
    const sweep = await readTheSweep({ options, },);
    /**
     What the walk over the folders moved, refused, left and stopped at.
     */
    const walk = await walkTheFolders({
      options,
      layout: sweep.layout,
      ordered: sweep.ordered,
    },);
    printSweep({
      attempted: walk.attempted,
      missing: [
        ...walk.missing,
        ...sweep.missingDataKeys,
      ],
      unnamed: sweep.unnamed,
      left: walk.left,
      stops: walk.stops,
      refusedFolders: walk.refusedFolders,
      already: walk.already,
      dryRun: options['dry-run'],
    },);
    printTheStops({ stops: walk.stops, },);
    if (theRunFailed({
      stops: walk.stops,
      refusedFolders: walk.refusedFolders,
      unnamed: sweep.unnamed,
    },)) process.exitCode = 1;
  }
  catch (error) {
    /**
     The refusal this command records, or the news that the value is another caller's to answer.
     */
    const refusal = refusalOf({ error, },);
    if (refusal.kind === 'not-a-refusal') throw error;
    console.error(`native-move-every-source-folder: ${refusal.message}`,);
    process.exitCode = 1;
  }
}
