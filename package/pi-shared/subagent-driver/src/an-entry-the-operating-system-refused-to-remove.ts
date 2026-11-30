/**
 The removal of one entry of a run's scratch folder: what it came to, and the sentence a person reads about it.

 A removal is tried once. An entry the operating system refused is tried once more after the owner bits of the folders inside it are
 given back (`giving-back-the-owner-bits-of-a-refused-folder.ts`), which is what lets the folder of a container build go: a folder of
 mode `0o100` holds no read of what is inside it, so the removal cannot list it and stops on `EACCES: permission denied, scandir`
 (issue 6331, and `doc/troubleshooting/a-container-build-leaves-a-folder-no-removal-can-enter.md` holds the captures).

 The walk says which folders of the entry kept their modes and why, so a refusal no mode lifts, such as a folder of another account or a
 folder a mount put there, is named in the line as it stands, together with the command a person runs to remove what stayed.

 @module
 */

import { rm, } from 'node:fs/promises';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  type OwnerBitsGivenBack,
  type OwnerBitsInsideAnEntry,
  giveBackOwnerBitsInside,
  modeShownAs,
} from './giving-back-the-owner-bits-of-a-refused-folder.ts';
import { shellWordOf, } from './shell-word-of-a-path.ts';

//region Types

/**
 An entry the removal took, and the owner bits that were given back before it went.
 */
export type EntryTheRemovalTook = {
  /**
   The entry as the folder names it, which is what the line names.
   */
  readonly entry: string;

  /**
   The entry's whole path, which the removal named and the command carries.
   */
  readonly path: string;

  /**
   That the removal took it.
   */
  readonly went: true;

  /**
   Every folder inside it given back its owner bits before it went, which is empty for an entry that went at once.
   */
  readonly givenBack: readonly OwnerBitsGivenBack[];
};

/**
 An entry the removal did not take, and what was tried of it.
 */
export type AnEntryThatStayed = {
  /**
   The entry as the folder names it, which is what the line names.
   */
  readonly entry: string;

  /**
   The entry's whole path, which the removal named and the command carries.
   */
  readonly path: string;

  /**
   That the removal did not take it.
   */
  readonly went: false;

  /**
   What the operating system answered the last removal tried of it.
   */
  readonly answer: string;

  /**
   What giving back the owner bits of the folders inside it found, whether or not one of them could be given them back.
   */
  readonly repair: OwnerBitsInsideAnEntry;
};

/**
 What the removal of one entry came to.
 */
export type RemovalOfAnEntry = EntryTheRemovalTook | AnEntryThatStayed;

//endregion Types

//region Removing

/**
 Removes one entry of a run's scratch folder, giving back the owner bits of what it holds when a mode of this account's own could
 lift the operating system's refusal.

 @param entry - the entry as the folder names it

 @param path - the entry's whole path

 @param device - the filesystem of the folder the entry sits in, which a folder of another is a mount away from

 @param accountUid - the account's own number, which decides whose modes may be given back

 @returns what the removal came to, in the words the launcher's line carries

 @example
 ```ts
 const removal = await removeAnEntry({ entry: 'build', path: '/home/a/temp/agent/a-scratch/build', device: 2110, accountUid: 1000 });
 ```
 */
export async function removeAnEntry({
  entry,
  path,
  device,
  accountUid,
}: {
  readonly entry: string;
  readonly path: string;
  readonly device: number;
  readonly accountUid: number;
},): Promise<RemovalOfAnEntry> {
  /**
   What the first removal answered, or nothing when the entry went.
   */
  const first = await answerOfARemoval({ path, },);
  if (first === undefined) {
    return {
      entry,
      path,
      went: true,
      givenBack: [],
    };
  }
  /**
   What giving back the owner bits of the folders inside the entry found. The walk runs for every refusal, because the entry says
   whether its folders are this account's to give back and which filesystem they are on, and a refusal a mode cannot lift is one whose
   folders the walk leaves as they are, with the sentence that says why.
   */
  const repair = await giveBackOwnerBitsInside({
    entry: path,
    device,
    accountUid,
  },);
  /**
   What the second removal answered, or nothing when it took the entry.
   */
  const second = await answerOfARemoval({ path, },);
  if (second === undefined) {
    return {
      entry,
      path,
      went: true,
      givenBack: repair.given,
    };
  }
  return {
    entry,
    path,
    went: false,
    answer: second,
    repair,
  };
}

/**
 Removes one path, saying what the operating system answered when it did not go.

 @param path - the entry's whole path

 @returns what the operating system answered, or nothing when the removal took the entry

 @example
 ```ts
 const answer = await answerOfARemoval({ path: '/home/a/temp/agent/a-scratch/build' });
 ```
 */
async function answerOfARemoval({ path, }: { readonly path: string },): Promise<string | undefined> {
  try {
    await rm(
      path,
      {
        recursive: true,
        force: true,
      },
    );
    return undefined;
  }
  catch (error) {
    return caughtValueText(error,);
  }
}

//endregion Removing

//region What a person reads

/**
 Words a count of folders with its noun, so a line never reads `1 folders`.

 @param count - how many folders

 @returns the count and its noun, or `no folder` for none

 @example
 ```ts
 const text = foldersTextOf({ count: 2 });
 ```
 */
export function foldersTextOf({ count, }: { readonly count: number },): string {
  if (count === 0) {
    return 'no folder';
  }
  return (count === 1) ? '1 folder' : `${String(count,)} folders`;
}

/**
 Reads the owner bits given back into one clause: how many folders were given them, and, for one folder, its mode before and after.

 @param given - every folder given back its owner bits

 @returns the clause the line carries

 @example
 ```ts
 const clause = givenBackClauseOf({ given });
 ```
 */
function givenBackClauseOf({ given, }: { readonly given: readonly OwnerBitsGivenBack[] },): string {
  /**
   The one folder given back its bits, when the walk found one.
   */
  const [only,] = given;
  if ((given.length === 1) && (only !== undefined)) {
    return `the owner's read, write and enter bits were given back to 1 folder inside it (${only.folder}, ${modeShownAs({ mode: only.was, })} became ${modeShownAs({ mode: only.now, })})`;
  }
  return `the owner's read, write and enter bits were given back to ${foldersTextOf({ count: given.length, })} inside it`;
}

/**
 The sentence the launcher's line carries for one entry of a run's scratch folder: what was tried, and, for an entry that stayed, the
 exact command a person runs to remove it.

 An entry that went without anything being given back carries no sentence, because the line's count of removed entries already says
 it went.

 @param removal - what the removal of the entry came to

 @returns the sentence, or nothing for an entry that went at once

 @example
 ```ts
 const sentence = sentenceOfARemoval({ removal });
 ```
 */
export function sentenceOfARemoval({ removal, }: { readonly removal: RemovalOfAnEntry },): string | undefined {
  if (removal.went) {
    return (removal.givenBack.length === 0)
      ? undefined
      : `${removal.entry} went only after ${givenBackClauseOf({ given: removal.givenBack, })}`;
  }
  /**
   The entry's whole path as a shell reads it, so a person who copies the command gets the path the line named and no other.
   */
  const path = shellWordOf({ word: removal.path, },);
  /**
   The folders inside it that keep their modes, when one does.
   */
  const { repair, } = removal;
  const left = (repair.stands.length === 0) ? '' : `, and left as they are: ${repair.stands.join('; ',)}`;
  return `${removal.entry}: a removal was refused, and a second removal was refused too (${removal.answer}) after ${
    givenBackClauseOf({ given: repair.given, })
  }${left}; to remove it, run: chmod --recursive u+rwX -- ${path} && rm --recursive --force -- ${path}`;
}

//endregion What a person reads
