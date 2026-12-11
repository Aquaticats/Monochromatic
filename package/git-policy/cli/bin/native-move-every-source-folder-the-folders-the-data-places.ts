/**
 The folders the placement data and the group file place: every folder a move may put a file in, and whether the data's
 own placements for one folder already stand where it sends them.

 A target the data names stands under the shelf the group file gives it, a shelf is a folder of its own, and a lifted
 library's folders stand under the library's spelled folder. The rows a round decided name their target folders too, and
 a folder only one of them names stands after the move with no planning row to name it. All of them are named, so a
 sweep that finds one standing is not hiding a folder nothing visits.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import { join, } from 'node:path';

import {
  type PlacementAnswer,
  targetFolderPath,
} from './native-source-folder-placement.ts';
import {
  type TheGroupOfEachTargetFolder,
  readGroupRecord,
} from './the-group-of-each-target-folder.ts';
import { underSourceRoot, } from './source-root-paths.ts';
import {
  isAbsence,
  standsAt,
} from './native-move-every-source-folder-what-stands-at-one-path.ts';

/**
 One reading of the group file.
 */
export type TheGroupFileReading =
  | {
    /**
     The record the file holds, which names each target folder's shelf.
     */
    readonly kind: 'read';
    readonly group: TheGroupOfEachTargetFolder;
  }
    | {
    /**
     The tree holds no group file, so every target folder is named as a folder of the source root.
     */
      readonly kind: 'none';
    };

/**
 Reads the group file's record.

 The walk over every folder works without it: a tree that has no group file names each target as a folder of the source
 root, and every other reading of the sweep is the same.

 @param path - the record's path

 @returns the record, or the news that no file stands there

 @throws TheGroupOfEachTargetFolderError when the file stands and is not the shape a move reads

 @example
 ```ts
 const reading = await groupRecordOrNothing({ path: 'layout-placement/the-group-of-each-target-folder.json' });
 ```
 */
export async function groupRecordOrNothing({ path, }: {
  readonly path: string;
},): Promise<TheGroupFileReading> {
  try {
    return {
      kind: 'read',
      group: await readGroupRecord({ path, },),
    };
  }
  catch (error) {
    if (!isAbsentFile({ error, })) throw error;
    return { kind: 'none', };
  }
}

/**
 Whether a caught value is the kernel's answer that no file stands at a path.

 The file's own reader is handed the text `readFile` answered, so an absent group file reaches this walk as that
 reader's error and not as a Node error: the sentence it carries is where the kernel's `ENOENT` survives.

 @param error - the caught value

 @returns whether the value says that the file is not there

 @example
 ```ts
 isAbsentFile({ error: Object.assign(new Error('ENOENT: no such file'), { code: 'ENOENT' }) }); // true
 ```
 */
function isAbsentFile({ error, }: {
  readonly error: unknown;
},): boolean {
  return isAbsence({ error, })
    || (Error.isError(error,)
      && error.message
        .includes('ENOENT',));
}

/**
 Whether every file the data places for one folder already stands at its target, which is what a second sweep of a
 folder an earlier sweep moved meets, and what a nested folder met after the move of the folder above it took its files
 away.

 A folder is at its target when each placement's own target path is its source path, or when the source path is gone and
 the target path holds a file: the first is the data placing a folder at the name it already has, the second a move that
 renamed its files. A folder whose sources are all gone is at its target too, and the sweep says so instead of moving it
 or refusing it: a walk of the folder above it reads every file under it, so the nested folder's own entry finds nothing
 left to place, and its targets stand where the folder above moved them.

 @param crateRoot - the crate's root, which the data's paths are read under

 @param answer - what the data places for the folder

 @returns whether the folder has nothing left to move

 @example
 ```ts
 await alreadyAtItsTarget({ crateRoot, answer });
 ```
 */
export async function alreadyAtItsTarget({
  crateRoot,
  answer,
}: {
  readonly crateRoot: string;
  readonly answer: PlacementAnswer;
},): Promise<boolean> {
  /**
   The files the data places for this folder.
   */
  const placed = answer.placements;
  // A folder whose sources are all gone: nothing of it is placed, nothing of it is refused, and its own index was neither
  // split nor removed, because no file of it stands to place.
  if (placed.length === 0) {
    return (answer.refused
      .length
      === 0)
      && (answer.splitIndexes
        .length
        === 0)
      && (answer.removedIndexes
        .length
        === 0);
  }
  if (answer.refused
    .length
    > 0) return false;
  /**
   Each placement read for whether its file already stands at its target.
   */
  const atTarget: readonly boolean[] = await Promise.all(placed.map(async function atItsTarget(placement): Promise<boolean> {
    if (placement.source === placement.target) return true;
    /**
     Whether the file still stands where the data read it.
     */
    const sourceStands: boolean = await standsAt({ path: join(
      crateRoot,
      'src',
      placement.source,
    ) },);
    if (sourceStands) return false;
    return await standsAt({ path: join(
      crateRoot,
      'src',
      placement.target,
    ) },);
  },),);
  return atTarget.every(function stands(one): boolean {
    return one;
  },);
}

/**
 Every folder a move may put a file in, as the whole path each stands at after the move.

 @param data - the data's placement rows and its folder table

 @param group - the group file's record, and no group at all when the tree holds none

 @param sourceRoot - the source root's path under `src/`

 @param decided - the rows a round decided, and no rows when the caller names none

 @returns each folder's path under `src/`, in code unit order

 @example
 ```ts
 namedFolders({ data, group, sourceRoot: 'native', decided });
 ```
 */
export function namedFolders({
  data,
  group,
  sourceRoot,
  decided,
}: {
  readonly data: {
    readonly placements: ReadonlyMap<string, {
      readonly crate: string;
      readonly folder: string
    }>;
    readonly folderPlacement: ReadonlyMap<string, readonly { readonly target: string; }[]>
  };
  readonly group?: TheGroupOfEachTargetFolder;
  readonly sourceRoot: string;
  readonly decided?: ReadonlyMap<string, {
    readonly crate: string;
    readonly folder: string
  }>;
},): readonly string[] {
  /**
   The record, or an empty one when the tree holds no group file: a walk with none names each target as a folder of the
   source root, which is the naming the rounds before the shelf level used.
   */
  const theGroup: TheGroupOfEachTargetFolder = group ?? {
    shelves: new Map(),
    libraries: new Map(),
    rows: new Map(),
  };
  /**
   Each `crate/folder` the data names, which the group file gives a path.
   */
  const targets = new Set<string>();
  for (const row of data.placements
    .values()) {
    if (row.folder !== '') targets.add(`${row.crate}/${row.folder}`,);
  }
  for (const list of data.folderPlacement
    .values())
    for (const target of list) targets.add(target.target,);
  for (const row of decided?.values() ?? []) {
    if (row.folder !== '') targets.add(`${row.crate}/${row.folder}`,);
  }
  /**
   The paths those targets stand at, plus each shelf's own folder and each lifted library's own folder.
   */
  const folders = new Set<string>();
  for (const key of targets) {
    /**
     Where the crate's own name ends and the folder's path begins.
     */
    const slash: number = key.indexOf('/',);
    if (slash <= 0) continue;
    /**
     Where the group file puts the target folder, and which of the two readings it had to leave out.
     */
    const path = targetFolderPath({
      group: theGroup,
      crate: key.slice(
        0,
        slash,
      ),
      folder: key.slice(slash + 1,),
      sourceFolder: sourceRoot,
    },);
    folders.add(path.missing === undefined
      ? path.path
      : underSourceRoot({
        sourceFolder: sourceRoot,
        path: key.slice(slash + 1,),
      },),);
  }
  for (const [name, shelf] of theGroup.shelves)
    if (shelf.kind === 'group') folders.add(underSourceRoot({
      sourceFolder: sourceRoot,
      path: name,
    },),);
  for (const library of theGroup.libraries
    .values())
    if (library.stands === 'lifted') folders.add(underSourceRoot({
      sourceFolder: sourceRoot,
      path: library.spelled_as,
    },),);
  return [...folders,].toSorted();
}

/**
 The folders the data's own rows place files in, each as a path under `src/`.

 A folder a row names is where a move puts a file, so it is no source folder a sweep visits and no folder the sweep
 counts as unnamed.

 @param data - the data's placement rows, each naming the folder it places a file in

 @param sourceRoot - the source root's path under `src/`

 @returns each row's folder as a path under `src/`, in code unit order

 @example
 ```ts
 rowFoldersOf({ data, sourceRoot: 'native' });
 ```
 */
export function rowFoldersOf({
  data,
  sourceRoot,
}: {
  readonly data: { readonly placements: ReadonlyMap<string, { readonly folder: string; }>; };
  readonly sourceRoot: string;
},): readonly string[] {
  /**
   Each row's folder, as the crate's own path.
   */
  const folders = new Set<string>();
  for (const row of data.placements
    .values()) folders.add(`${sourceRoot}/${row.folder}`,);
  return [...folders,].toSorted();
}

/**
 The folders a move puts files in, as the data's own targets name them, each as a path under `src/`.

 @param data - the data's folder table, each row naming the target its files move to

 @param sourceRoot - the source root's path under `src/`

 @returns each target folder's path under `src/`, in code unit order

 @example
 ```ts
 targetFoldersOf({ data, sourceRoot: 'native' });
 ```
 */
export function targetFoldersOf({
  data,
  sourceRoot,
}: {
  readonly data: { readonly folderPlacement: ReadonlyMap<string, readonly { readonly target: string; }[]>; };
  readonly sourceRoot: string;
},): readonly string[] {
  /**
   Each target folder, as the crate's own path.
   */
  const targets = new Set<string>();
  for (const list of data.folderPlacement
    .values())
    for (const target of list) {
      /**
       Where the crate's own name ends and the folder's path begins.
       */
      const slash: number = target.target
        .indexOf('/',);
      if (slash > 0) targets.add(`${sourceRoot}/${target.target
        .slice(slash + 1,)}`,);
    }
  return [...targets,].toSorted();
}
