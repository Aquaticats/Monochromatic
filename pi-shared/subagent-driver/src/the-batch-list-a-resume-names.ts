/**
 The batch list one pass of the resume loop starts: the list the resume command named, found by the name it printed, and how many
 rounds it holds before and after the pace command keeps it.

 A list is `batch-of-<day>-<batch>.json`, and the day says only when the list was written, so a pass that typed a day into the name
 would miss the list of a batch written on another day. One batch name names one list: a name no list carries, and a name two lists
 carry, each keep the pass from starting anything rather than start the wrong rounds.

 @module
 */

import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { batchEntriesIn, } from './batch-list.ts';
import { batchListsCarrying, } from './name-of-a-batch-list.ts';
import { readOrdinaryFile, } from './read-ordinary-file.ts';
import { entriesOrNothingIn, } from './newest-finished-run-of-a-name.ts';

//region What a batch list comes to

/**
 How many rounds one batch list holds, or what reading it met.
 */
export type RoundsInAList = {
  /**
   How many entries the list holds.
   */
  readonly rounds?: number;

  /**
   What reading it met, when it could not be read as a list of entries.
   */
  readonly said?: string;
};

/**
 The batch list one name carries, or what kept it from being found.
 */
export type BatchListOf = {
  /**
   The list's path.
   */
  readonly file?: string;

  /**
   What kept it from being found, when no one list carries the name.
   */
  readonly said?: string;
};

//endregion What a batch list comes to

//region Reading the list

/**
 Reads how many rounds a batch list holds.

 @param file - the batch list's path

 @returns how many entries it holds, or what reading it met

 @example
 ```ts
 const { rounds } = await roundsInAList({ file: '/runs/batch-of-2026-12-07-a.json' },);
 ```
 */
export async function roundsInAList({ file, }: { readonly file: string },): Promise<RoundsInAList> {
  try {
    /**
     The entries the list holds.
     */
    const entries = batchEntriesIn({
      shown: await readOrdinaryFile(file,),
      listFile: file,
    },);
    return { rounds: entries.length, };
  }
  catch (error) {
    return { said: caughtValueText(error,), };
  }
}

/**
 Reads the batch list the resume command named, by the name it printed, whatever day the list's own name holds.

 @param runsFolder - the folder the lists live in

 @param batch - the batch list's name

 @returns the list's path, or what kept it from being found

 @example
 ```ts
 const { file } = await batchFileOf({ runsFolder: '/runs', batch: 'rounds-resumed-at-175045' },);
 ```
 */
export async function batchFileOf({
  runsFolder,
  batch,
}: {
  readonly runsFolder: string;
  readonly batch: string;
},): Promise<BatchListOf> {
  try {
    /**
     The lists of the runs folder that carry that name.
     */
    const found = batchListsCarrying({
      entries: await entriesOrNothingIn(runsFolder,),
      batch,
    },);
    if (found.length > 1) {
      return { said: `${found.join(' and ',)} all carry the name ${batch}, and one batch name names one list`, };
    }
    /**
     The one list, when one carries the name.
     */
    const carried = found.at(0,);
    if (carried === undefined) {
      return { said: `no batch list in ${runsFolder} carries the name ${batch}`, };
    }
    return {
      file: join(
        runsFolder,
        carried,
      ),
    };
  }
  catch (error) {
    return { said: `the runs folder ${runsFolder} could not be read (${caughtValueText(error,)})`, };
  }
}

//endregion Reading the list
