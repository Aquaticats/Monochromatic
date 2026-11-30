/**
 The owner bits of a folder a removal could not enter, given back so the removal can go on.

 A container build was seen to leave its mount folder behind as a folder of mode `0o100` inside the run's scratch folder
 (`temporary-files-pi-wrote/buildah<number>/mnt`, issue 6331, three times over 2026-11-20 and 2026-11-21): this account may enter that
 folder and may read nothing of it, so a removal cannot list what it holds and stops with `EACCES: permission denied, scandir`, and a
 person's `rm -r` over the same folder stops with `Permission denied`
 (`doc/troubleshooting/a-container-build-leaves-a-folder-no-removal-can-enter.md` holds the captures).

 What is given back is this account's own three bits, read, write and enter, added to the mode the folder already carries: nothing is
 granted to the group or to another account, and nothing outside the folder the caller names is touched. A folder this account does
 not own keeps its mode, because a mode is its owner's to give back, and a folder on another filesystem keeps it too, so a mount
 inside the folder the caller owns never reaches the filesystem mounted there.

 @module
 */

import type {
  Dirent,
  Stats,
} from 'node:fs';
import {
  chmod,
  lstat,
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

//region Constants

/**
 The three bits a folder's owner needs to read what it holds, name a thing in it and enter it, which are what a removal needs of a
 folder it must empty.

 A folder of `0o100` carries the enter bit alone: it holds no read of what is inside it, and a removal cannot list it.
 */
const OWNER_BITS_OF_A_FOLDER = 0o700;

/**
 The bits of a mode that say what may be done with a path, without the bits above them that say what kind of path it is (`0o040000`
 for a folder).
 */
const MODE_BITS = 0o7777;

/**
 The base a mode is written in, which is what `stat` prints one as: a mode written in decimal reads as nothing a person recognises.
 */
const OCTAL_RADIX = 8;

//endregion Constants

//region Types

/**
 One folder given back its owner bits.

 The mode is kept as a number and as the octal text a reader checks with `stat`, because a mode written in decimal reads as nothing a
 person recognises.
 */
export type OwnerBitsGivenBack = {
  /**
   The folder the bits were given back to.
   */
  readonly folder: string;

  /**
   The mode the folder carried, without the bits that say it is a folder.
   */
  readonly was: number;

  /**
   The mode the folder carries now, which is {@link was} with {@link OWNER_BITS_OF_A_FOLDER} added.
   */
  readonly now: number;
};

/**
 What became of one folder's mode.
 */
export type BitsOfAFolder =
  | {
    /**
     The bits the folder was given.
     */
    readonly kind: 'given';

    /**
     The mode the folder carried and the mode it carries now.
     */
    readonly bits: OwnerBitsGivenBack;
  }
    | {
    /**
     The folder needed no bits of its own: it already carries them, or it is a file or a link a removal never reads the mode of.
     */
      readonly kind: 'settled';
    }
    | {
    /**
     Why the folder keeps its mode, naming the folder, in words a reader of the launcher's line acts on.
     */
      readonly kind: 'stands';

    /**
     The sentence that says why.
     */
      readonly stands: string;
    };

/**
 What became of the folders inside one entry: the bits given back, and a sentence for each folder that kept its mode.
 */
export type OwnerBitsInsideAnEntry = {
  /**
   Every folder given back its owner bits, in the order the walk reached them.
   */
  readonly given: readonly OwnerBitsGivenBack[];

  /**
   Why each folder that kept its mode keeps it, in words a reader of the launcher's line acts on.
   */
  readonly stands: readonly string[];
};

//endregion Types

//region Deciding

/**
 Writes a mode the way `stat` prints one, so a reader compares the line with what the folder carries now.

 @param mode - the mode's own bits

 @returns the mode in octal after `0o`

 @example
 ```ts
 const shown = modeShownAs({ mode: 0o100 });
 ```
 */
export function modeShownAs({ mode, }: { readonly mode: number },): string {
  return `0o${mode.toString(OCTAL_RADIX,)}`;
}

//endregion Deciding

//region Giving back

/**
 Gives one folder back its owner bits, when this account owns it on the filesystem it sits on and its mode lacks them.

 The folder is read without following anything, so a symbolic link is never made to stand for what it names: a removal takes a link
 as the link it is, and a link carries no mode a removal reads.

 @param folder - the folder the removal could not enter

 @param shown - what `lstat` read of the folder, which the caller has to hand already

 @param device - the filesystem the folder the caller owns is on, which a folder of another is a mount away from

 @param accountUid - the account's own number, which decides whether the mode is this account's to give back

 @returns the bits given back, whether the folder needed none, or the sentence that says why its mode stands, which the caller prints rather
  than reading an error's message apart

 @example
 ```ts
 const given = await giveBackOwnerBitsOf({ folder: '/home/a/temp/agent/a-scratch/build/mnt', shown, device: 2110, accountUid: 1000 });
 ```
 */
export async function giveBackOwnerBitsOf({
  folder,
  shown,
  device,
  accountUid,
}: {
  readonly folder: string;
  readonly shown: Stats;
  readonly device: number;
  readonly accountUid: number;
},): Promise<BitsOfAFolder> {
  if (!shown.isDirectory()) {
    return { kind: 'settled', };
  }
  /**
   The mode the folder carries, without the bits that say it is a folder.
   */
  const was = shown.mode & MODE_BITS;
  if ((was & OWNER_BITS_OF_A_FOLDER) === OWNER_BITS_OF_A_FOLDER) {
    return { kind: 'settled', };
  }
  if (shown.uid !== accountUid) {
    return {
      kind: 'stands',
      stands: `${folder} belongs to uid ${String(shown.uid,)} and this account is uid ${String(accountUid,)}, so its mode is not this account's to give back`,
    };
  }
  if (shown.dev !== device) {
    return {
      kind: 'stands',
      stands: `${folder} is on another filesystem, which a mount put there, so nothing of it was touched`,
    };
  }
  /**
   The mode the folder is given: its own, with this account's read, write and enter bits added.
   */
  const now = was | OWNER_BITS_OF_A_FOLDER;
  try {
    await chmod(
      folder,
      now,
    );
  }
  catch (error) {
    return {
      kind: 'stands',
      stands: `${folder} kept its mode ${modeShownAs({ mode: was, })}, which the operating system refused to change: ${caughtValueText(error,)}`,
    };
  }
  return {
    kind: 'given',
    bits: {
      folder,
      was,
      now,
    },
  };
}

/**
 Gives back the owner bits of every folder inside one entry that lacks them, so one more removal may take the entry.

 The walk starts at the entry itself and reaches everything a symbolic link does not stand in for: a removal unlinks a link without
 reading what it names, and what a link names is not this run's to change. A folder this account may not enter stops the walk down
 that branch and its sentence is kept, so the caller can say what still stands.

 The walk is a stack of folders still to read rather than a recursion, because a container build writes one folder per layer in the
 order it made them and nothing bounds how many.

 @param entry - the entry the removal could not take

 @param device - the filesystem of the folder the entry sits in, which a folder of another is a mount away from

 @param accountUid - the account's own number, which decides whose modes these are

 @returns the folders given back their owner bits, and a sentence for each folder that keeps its mode

 @example
 ```ts
 const fixed = await giveBackOwnerBitsInside({ entry: '/home/a/temp/agent/a-scratch/build', device: 2110, accountUid: 1000 });
 ```
 */
export async function giveBackOwnerBitsInside({
  entry,
  device,
  accountUid,
}: {
  readonly entry: string;
  readonly device: number;
  readonly accountUid: number;
},): Promise<OwnerBitsInsideAnEntry> {
  /**
   Every folder given back its owner bits, in the order the walk reached them.
   */
  const given: OwnerBitsGivenBack[] = [];
  /**
   Why each folder that keeps its mode keeps it.
   */
  const stands: string[] = [];
  /**
   The folders still to look at, the entry's own first.
   */
  const pending: string[] = [entry,];
  /* oxlint-disable eslint/no-await-in-loop -- one folder at a time is what a walk of a refused entry is: each folder is read, its
     mode given back, and what it holds listed before the next folder is taken, and a promise per folder would open every folder of a
     build at once. See doc/lint/sequential-awaits.md. */
  for (let folder = pending.pop(); folder !== undefined; folder = pending.pop()) {
    /**
     What this folder is and what it carries, read without following anything.
     */
    const read = await recordOf({ folder, },);
    if ('answered' in read) {
      stands.push(`${folder} could not be read: ${read.answered}`,);
      continue;
    }
    /**
     What the folder is.
     */
    const {shown} = read;
    // A file and a symbolic link hold nothing a removal must list, and a link carries no mode a removal reads.
    if (!shown.isDirectory()) {
      continue;
    }
    /**
     What became of this folder's mode.
     */
    const bits = await giveBackOwnerBitsOf({
      folder,
      shown,
      device,
      accountUid,
    },);
    if (bits.kind === 'stands') {
      // A folder whose mode this account may not give back is one the walk cannot read, so its own children are left for a person
      // rather than reported one by one.
      stands.push(bits.stands,);
      continue;
    }
    if (bits.kind === 'given') {
      given.push(bits.bits,);
    }
    /**
     What the folder holds.
     */
    const listing = await listingOf({ folder, },);
    if ('answered' in listing) {
      stands.push(`${folder} could not be listed: ${listing.answered}`,);
      continue;
    }
    for (const child of listing.children) {
      // A removal unlinks a link and a file by naming the folder they are in, so only folders are walked.
      if (child.isDirectory()) {
        pending.push(join(
          folder,
          child.name,
        ),);
      }
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return {
    given,
    stands,
  };
}

/**
 What reading one folder's own record answered: what it is, or the operating system's words for why it could not be read.
 */
type ReadOfAFolder =
  | {
    /**
     What the folder is and what it carries.
     */
    readonly shown: Stats;
  }
    | {
    /**
     What the operating system answered, in the words a reader acts on.
     */
      readonly answered: string;
    };

/**
 What listing one folder answered: what it holds, or the operating system's words for why it could not be listed.
 */
type ListingOfAFolder =
  | {
    /**
     The folder's own entries.
     */
    readonly children: readonly Dirent[];
  }
    | {
    /**
     What the operating system answered, in the words a reader acts on.
     */
      readonly answered: string;
    };

/**
 Reads what one folder is, without following anything it stands for.

 @param folder - the folder to read

 @returns what the folder is, or what the operating system answered

 @example
 ```ts
 const read = await recordOf({ folder: '/home/a/temp/agent/a-scratch/build' });
 ```
 */
async function recordOf({ folder, }: { readonly folder: string },): Promise<ReadOfAFolder> {
  try {
    return { shown: await lstat(folder,), };
  }
  catch (error) {
    return { answered: caughtValueText(error,), };
  }
}

/**
 Lists what one folder holds, saying what kind of path each entry is.

 @param folder - the folder to list

 @returns its own entries, or what the operating system answered

 @example
 ```ts
 const listing = await listingOf({ folder: '/home/a/temp/agent/a-scratch/build' });
 ```
 */
async function listingOf({ folder, }: { readonly folder: string },): Promise<ListingOfAFolder> {
  try {
    return {
      children: await readdir(
        folder,
        { withFileTypes: true, },
      ),
    };
  }
  catch (error) {
    return { answered: caughtValueText(error,), };
  }
}

//endregion Giving back
