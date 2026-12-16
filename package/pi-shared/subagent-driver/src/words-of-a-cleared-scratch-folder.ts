/**
 The words a reader acts on about one run's scratch folder once its run has ended, and the one read that has to succeed before any of
 them can be said.

 The launcher's line is the only record a coordinator has of what became of the folder, so every count here has its noun and every
 sentence says which folder, which entry or which mode it is about. A removal that went and gave back the owner bits of a folder inside
 it says so (`an-entry-the-operating-system-refused-to-remove.ts`), and an entry that stayed carries the command a person runs.

 @module
 */

import { readdir, } from 'node:fs/promises';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  type RemovalOfAnEntry,
  sentenceOfARemoval,
} from './an-entry-the-operating-system-refused-to-remove.ts';

//region Types

/**
 What listing one run's scratch folder answered: its entries, or the sentence saying why they could not be read.
 */
export type EntriesOfTheScratchFolder =
  | {
    /**
     The folder's own entries.
     */
    readonly entries: readonly string[];
  }
    | {
    /**
     Why the folder could not be read, in the words the launcher's line carries.
     */
      readonly answered: string;
    };

//endregion Types

//region Reading

/**
 Lists one run's scratch folder, saying in words a reader acts on why nothing may be read of it.

 @param folder - the run's scratch folder

 @param ownModeStands - why the folder's own mode stands as it is, which is empty when its mode was given back or needed nothing

 @returns the entries, or the sentence saying why the folder may not be read

 @example
 ```ts
 const listed = await entriesOrTheAnswer({ folder: '/home/a/temp/agent/a-scratch', ownModeStands: '' });
 ```
 */
export async function entriesOrTheAnswer({
  folder,
  ownModeStands,
}: {
  readonly folder: string;
  readonly ownModeStands: string;
},): Promise<EntriesOfTheScratchFolder> {
  try {
    return { entries: await readdir(folder,), };
  }
  catch (error) {
    return {
      answered: `it could not be read: ${caughtValueText(error,)}${(ownModeStands === '') ? '' : `, and ${ownModeStands}`}`,
    };
  }
}

//endregion Reading

//region Counting

/**
 Words a count of entries with its noun, so a line never reads `1 entries`.

 @param count - how many entries

 @returns the count and its noun

 @example
 ```ts
 const text = entriesTextOf({ count: 1 });
 ```
 */
export function entriesTextOf({ count, }: { readonly count: number },): string {
  return (count === 1) ? '1 entry' : `${String(count,)} entries`;
}

/**
 Reads what was removed beside `keep/`, in words for a reader.

 @param count - how many entries were removed

 @returns the clause the line carries

 @example
 ```ts
 const clause = removedClauseOf({ count: 0 });
 ```
 */
export function removedClauseOf({ count, }: { readonly count: number },): string {
  return (count === 0) ? 'nothing was removed' : `${entriesTextOf({ count, })} removed`;
}

/**
 Reads what the clearing kept for the run's report, in words for a reader: the files the report names that were moved into the folder
 that stays, which is the evidence a reader of the report was promised.

 @param count - how many files the report names were moved into the kept folder

 @returns the clause the line carries, which is empty text when it kept none

 @example
 ```ts
 const clause = keptClauseOf({ count: 1 });
 ```
 */
export function keptClauseOf({ count, }: { readonly count: number },): string {
  if (count === 0) {
    return '';
  }
  return (count === 1)
    ? ', and 1 file the report names was moved into the kept folder'
    : `, and ${String(count,)} files the report names were moved into the kept folder`;
}

//endregion Counting

//region What the line carries after its count

/**
 Reads the sentences the launcher's line carries after its count: the folder's own mode when it stands as it is, what a removal that
 went had given back, what was tried of each entry that stayed, and what became of every path the run's report names.

 @param ownModeStands - why the folder's own mode stands as it is, which is empty when it does not

 @param removals - what the removal of each entry came to, in the order the folder lists its entries

 @param reportSentences - what became of each path the report names, and why a report could not be read

 @returns the text that follows the count, which begins with a full stop or is empty when no entry needs a word

 @example
 ```ts
 const detail = detailOfTheLine({ ownModeStands: '', removals, reportSentences: [] });
 ```
 */
export function detailOfTheLine({
  ownModeStands,
  removals,
  reportSentences,
}: {
  readonly ownModeStands: string;
  readonly removals: readonly RemovalOfAnEntry[];
  readonly reportSentences: readonly string[];
},): string {
  /**
   The sentence of each removal, the folder's own mode when it stands, and what became of the paths the report names, in the order a
   reader needs them.
   */
  const sentences = [
    ...((ownModeStands === '') ? [] : [`the folder's own mode stands: ${ownModeStands}`,]),
    ...removals.flatMap(function sentenceOf(removal,) {
      return [sentenceOfARemoval({ removal, },),].filter(function isASentence(sentence,) {
        return sentence !== '';
      },);
    },),
    ...reportSentences,
  ];
  return (sentences.length === 0) ? '' : `. ${sentences.join('. ',)}`;
}

//endregion What the line carries after its count
