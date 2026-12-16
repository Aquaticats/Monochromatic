/**
 Where each target folder of the plan's data stands after the move, read from the file that names the shelf of every
 target folder.

 The plan's sentence is "One level of groups"
 (`doc/planning/cli-git-source-layout-target-tree.md`, section "One level of groups in the program"): a folder of the
 program sits inside a group folder, one level deep and no more, and an entry of one folder stands under its own name.
 `package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json` is that decision written as data, and
 `layout-placement/README.md`, section "How a path after the move is read", is how a path is read out of it:

 - a folder of a group stands at `src/<the shelf's name>/<the folder's name>/`;
 - an entry of one folder stands at `src/<the folder's name>/`, which is the same sentence with no shelf above it;
 - a folder of a library not yet lifted stands at `src/<the library's spelled folder>/<the folder's name>/`, so the
   lift of that library moves one folder;
 - a folder of a folded crate name stands where its row sends it, like any folder of the program, and no folder is named
   for the folded crate.

 A row of the file is keyed `crate/folder`, as the rows of the placement data write a target, and its `stands_under` is
 the shelf above it. The shelf of a one-folder entry is the folder's own name, so a row whose `stands_under` equals its
 folder stands directly under the crate's `src`.

 The file is a goal and never a status: it says where a finished move puts a folder, and no row of it says whether a file
 has moved. A target folder a row of the plan's data names and this file holds no row for has no place a reading can
 compare, which round 7's line names by the folder rather than inventing a shelf. A file that is missing, is not valid
 JSON, or lacks a key this reading needs answers a refusal that round 7's line prints as its own reason, and the command
 still prints all thirteen lines and exits nonzero.
 */
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  type PlacementRow,
  type TargetFolderStanding,
  type WhereEachTargetFolderStands,
  isAnObject,
  memberOf,
} from './the-crate-split-rounds-left-data-shapes.ts';
import { oneLine, } from './the-crate-split-rounds-left-lines.ts';
import type { ReadingContext, } from './the-crate-split-rounds-left-reading.ts';
import {
  exists,
  readText,
} from './the-crate-split-rounds-left-sources.ts';

//region Where the file stands, and what it names

/**
 The decision that names the shelf of each target folder, which the tool that moves folders and this reading both read.
 */
export const THE_GROUP_OF_EACH_TARGET_FOLDER: string
  = 'package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json';

/**
 The member that holds one row for each target folder, keyed `crate/folder`.
 */
const TARGET_FOLDERS = 'target_folders';

/**
 The member that holds one row for each crate name the rows place, keyed by that name.
 */
const LIBRARIES = 'libraries';

/**
 The member of a target folder's row that names the shelf the folder stands under.
 */
const STANDS_UNDER = 'stands_under';

/**
 The member of a library's row that names the folder its files stand under until its lift.
 */
const SPELLED_AS = 'spelled_as';

/**
 The member of a library's row that says whether the split lifts it or folds it into the program.
 */
const STANDS = 'stands';

/**
 The word that library row's member carries for a library the split lifts into a package of its own.
 */
const LIFTED = 'lifted';

/**
 The separator a path under the crate's `src` folder is written with.
 */
const SEPARATOR = '/';

//endregion Where the file stands, and what it names

//region What the reading answers

/**
 What the file itself holds, before a row of the plan's data is read against it.
 */
type ShelvesOfTargetFolders = {
  /**
   The shelf each target folder stands under, keyed `crate/folder` as the file keys its rows.
   */
  readonly shelfOf: ReadonlyMap<string, string>;
  /**
   The crate each spelled folder names, for the libraries the split lifts.
   */
  readonly crateOfSpelledFolder: ReadonlyMap<string, string>;
  /**
   The crate names the split lifts, whose files stand under their spelled folder until the lift.
   */
  readonly liftedCrates: ReadonlySet<string>;
};

//endregion What the reading answers

//region Reading one member of a row

/**
 One member of a row as a text, when the row holds it as one.

 @param holder - the row the member is read from

 @param name - the member's own name

 @returns the member's text, absent when the row holds no such member or holds one of another kind

 @example
 ```ts
 const { text: shelf } = textOf({ holder: { stands_under: 'a_shelf' }, name: 'stands_under' });
 ```
 */
function textOf({
  holder,
  name,
}: {
  readonly holder: unknown;
  readonly name: string;
},): { readonly text?: string } {
  if (!isAnObject(holder,))
    return {};
  /**
   The member's entry, when the row holds one of that name.
   */
  const held = Object.entries(holder,)
    .find(function named(entry) {
      return entry[0] === name;
    },);
  if (held === undefined)
    return {};
  /**
   The member's value, which a reading uses only when it is a text.
   */
  const value: unknown = held.at(1,);
  return (typeof value) === 'string' ? { text: value, } : {};
}

//endregion Reading one member of a row

//region Reading the file

/**
 The shelves the file holds, or the reason no shelf could be read out of it.

 Every key this reading needs is asked for, and a file that lacks one answers a refusal naming the row it lacks it from:
 a reading that filled the gap would compare a tree with a place no decision gives it.
 */
type ShelvesReading = {
  /**
   The shelves the file holds, absent when a key this reading needs is missing.
   */
  readonly shelves?: ShelvesOfTargetFolders;
  /**
   The first key the file lacks, named with the row it was read from, absent when it holds every one.
   */
  readonly problem?: string;
};

/**
 Read the shelf of each target folder, the spelled folder of each library, and the libraries the split lifts.

 @param written - the file as it parsed

 @returns the shelves, or the first key the file lacks, named with the row it was read from

 @example
 ```ts
 const reading = shelvesIn({ written: JSON.parse(text) });
 ```
 */
function shelvesIn({ written, }: {
  readonly written: object;
},): ShelvesReading {
  /**
   The rows of one target folder each, when the file holds them under the member this reading knows.
   */
  const { member: targetFolders, } = memberOf({
    holder: written,
    name: TARGET_FOLDERS,
  },);
  if (targetFolders === undefined) {
    return { problem: `${THE_GROUP_OF_EACH_TARGET_FOLDER} holds no ${TARGET_FOLDERS} object`, };
  }
  /**
   The rows of one crate name each, when the file holds them under the member this reading knows.
   */
  const { member: libraries, } = memberOf({
    holder: written,
    name: LIBRARIES,
  },);
  if (libraries === undefined) {
    return { problem: `${THE_GROUP_OF_EACH_TARGET_FOLDER} holds no ${LIBRARIES} object`, };
  }
  /**
   The shelf each target folder stands under.
   */
  const shelfOf = new Map<string, string>();
  for (const [key, row,] of Object.entries(targetFolders,)) {
    /**
     The shelf this row names.
     */
    const { text: shelf, } = textOf({
      holder: row,
      name: STANDS_UNDER,
    },);
    if (shelf === undefined) {
      return {
        problem: `the row '${key}' of ${THE_GROUP_OF_EACH_TARGET_FOLDER} holds no ${STANDS_UNDER} text`,
      };
    }
    shelfOf.set(
      key,
      shelf,
    );
  }
  /**
   The crate each spelled folder names, and the crate names the split lifts.
   */
  const crateOfSpelledFolder = new Map<string, string>();
  /**
   The crate names the split lifts into packages of their own, whose files stand under their spelled folder until the
   lift.
   */
  const liftedCrates = new Set<string>();
  for (const [crate, row,] of Object.entries(libraries,)) {
    /**
     The folder this crate's files stand under until its lift, and whether the split lifts it.
     */
    const { text: spelled, } = textOf({
      holder: row,
      name: SPELLED_AS,
    },);
    /**
     Whether the split lifts this crate into a package of its own.
     */
    const { text: stands, } = textOf({
      holder: row,
      name: STANDS,
    },);
    if ((spelled === undefined) || (stands === undefined)) {
      return {
        problem: `the library '${crate}' of ${THE_GROUP_OF_EACH_TARGET_FOLDER} holds no ${SPELLED_AS} or no ${
          STANDS
        } text`,
      };
    }
    if (stands !== LIFTED)
      continue;
    liftedCrates.add(crate,);
    crateOfSpelledFolder.set(
      spelled,
      crate,
    );
  }
  return {
    shelves: {
      shelfOf,
      crateOfSpelledFolder,
      liftedCrates,
    },
  };
}

/**
 Where one row's target folder stands inside its crate.

 A folder the split lifts stands under the library's spelled folder, which is that crate's own root, so the folder's
 path inside the crate is its own name. Every other folder stands under its shelf, and a shelf that is the folder's own
 name is no group above it.

 @param shelves - what the file holds

 @param row - the row whose target folder is read

 @returns the folder's path inside the crate, and the key the file holds no row for

 @example
 ```ts
 const standing = standingIn({ shelves, row: { crate: 'cli', folder: 'reading_a_command', file: 'one_module' } });
 ```
 */
function standingIn({
  shelves,
  row,
}: {
  readonly shelves: ShelvesOfTargetFolders;
  readonly row: PlacementRow;
},): TargetFolderStanding {
  if (row.folder === '')
    return { folder: '', };
  /**
   The key the file writes this target folder's row under.
   */
  const key = `${row.crate}${SEPARATOR}${row.folder}`;
  /**
   The shelf the file names for it.
   */
  const shelf = shelves.shelfOf
    .get(key,);
  if (shelf === undefined)
    return {
      folder: '',
      missing: key,
    };
  if (shelves.liftedCrates
    .has(row.crate,))
    return { folder: row.folder, };
  /**
   The shelf above the folder, and the empty text for an entry of one folder standing under its own name.
   */
  const above = shelf === row.folder ? '' : shelf;
  return {
    folder: above === ''
      ? row.folder
      : `${above}${SEPARATOR}${row.folder}`,
  };
}

//endregion Reading the file

/**
 Read where each target folder of the plan's data stands after the move.

 @param context - repository root the decision is read from

 @returns where each target folder stands, and the refusal when the file that names them could not be read

 @example
 ```ts
 const read = await whereEachTargetFolderStandsOf({ root: '/repo' });
 ```
 */
export async function whereEachTargetFolderStandsOf(context: ReadingContext,): Promise<{
  readonly stands?: WhereEachTargetFolderStands;
  readonly problem?: string;
}> {
  /**
   The decision's own path, which every refusal names.
   */
  const document = join(
    context.root,
    THE_GROUP_OF_EACH_TARGET_FOLDER,
  );
  if (!await exists({ path: document, },)) {
    return {
      problem: `no file names the shelf of each target folder at ${THE_GROUP_OF_EACH_TARGET_FOLDER}`,
    };
  }
  try {
    /**
     What the file parsed to.
     */
    const parsed: unknown = JSON.parse(await readText({ path: document, },),);
    if (!isAnObject(parsed,)) {
      return { problem: `${THE_GROUP_OF_EACH_TARGET_FOLDER} is not a JSON object`, };
    }
    /**
     The shelves it holds, or the first key it lacks.
     */
    const reading = shelvesIn({ written: parsed, },);
    /**
     The shelves it holds, and nothing when it lacks a key this reading needs.
     */
    const {
      shelves,
      problem,
    } = reading;
    if (shelves === undefined)
      return { problem: String(problem,), };
    return {
      stands: {
        standingOf: function standingOf(row): TargetFolderStanding {
          return standingIn({
            shelves,
            row,
          },);
        },
        crateOfSpelledFolder: shelves.crateOfSpelledFolder,
        rows: shelves.shelfOf
          .size,
      },
    };
  }
  catch (caught) {
    return {
      problem: `${THE_GROUP_OF_EACH_TARGET_FOLDER} is not valid JSON: ${
        oneLine({ text: caughtValueText(caught,), },)
      }`,
    };
  }
}
