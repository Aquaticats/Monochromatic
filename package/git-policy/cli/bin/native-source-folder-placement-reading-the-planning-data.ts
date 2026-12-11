/**
 The planning data's `after_the_reformat` section, and the `crate/folder` one target entry names.

 The data is `doc/planning/cli-git-source-layout-groups.json`: its `placements` map holds one row for each module it
 knows, its `folder_placement` map gives each source folder the targets its files go to, its `new_target_folders` map gives
 each target folder its job sentence, and its `items` map places one item of a module. Every field is narrowed from
 `unknown` before a caller reads it, so a data file of another shape is refused by name rather than read as an empty one.

 @module
 */

import { readFile, } from 'node:fs/promises';

import { PlacementDataError, } from './native-source-folder-placement-placement-data-error.ts';
import { isAJsonObject, } from './native-source-folder-placement-reading-a-json-object.ts';
import type {
  PlacementRow,
  FolderTarget,
  PlacementData,
} from './native-source-folder-placement.ts';

/**
 The crate and target a `folder_placement` entry names, split at its one slash.

 @param target - the entry's target, as in `cli/the_lock`

 @returns the crate's name and the target folder

 @throws PlacementDataError when the entry does not name a crate and a folder

 @example
 ```ts
 folderNamed({ target: 'cli/the_lock' }); // { crate: 'cli', folder: 'the_lock' }
 ```
 */
export function folderNamed({ target, }: {
  readonly target: string;
},): {
  readonly crate: string;
  readonly folder: string;
} {
  /**
   Where the crate's name ends and the target folder's begins.
   */
  const slash: number = target.indexOf('/',);
  if ((slash <= 0) || (slash === (target.length
    - 1))) {
    throw new PlacementDataError(
      `The planning data's target '${target}' is not '<crate>/<folder>'.`,
    );
  }
  return {
    crate: target.slice(
      0,
      slash,
    ),
    folder: target.slice(slash + 1,),
  };
}

/**
 The texts one placement row holds: the crate, the target folder and the new file name of one module.
 */
const THE_TEXTS_OF_A_PLACEMENT_ROW = 3;

/**
 Whether a value is the three strings a placement row holds.

 @param value - the value read from the data file

 @returns whether the value is one row

 @example
 ```ts
 isPlacementRow(['cli', 'the_lock', 'the_lock']); // true
 ```
 */
function isPlacementRow(value: unknown,): value is readonly [
  string,
  string,
  string,
] {
  return Array.isArray(value,)
    && (value.length === THE_TEXTS_OF_A_PLACEMENT_ROW)
    && value.every(function isText(part: unknown): boolean {
      return (typeof part) === 'string';
    },);
}

/**
 Whether a value is one folder's list of targets.

 @param value - the value read from the data file

 @returns whether the value is a list of `{ target, files }` records

 @example
 ```ts
 isFolderTargets([{ target: 'cli/the_lock', files: 2 }]); // true
 ```
 */
function isFolderTargets(value: unknown,): value is readonly {
  readonly target: string;
  readonly files: number
}[] {
  return Array.isArray(value,)
    && value.every(function isTarget(entry: unknown): boolean {
      return ((typeof entry) === 'object')
        && (entry !== null)
        && ((typeof (entry as { readonly target?: unknown; }).target) === 'string')
        && ((typeof (entry as { readonly files?: unknown; }).files) === 'number');
    },);
}

/**
 Reads the planning data's `after_the_reformat` section.

 @param path - the data file, which is `doc/planning/cli-git-source-layout-groups.json`

 @returns the rows, the folder targets, the folders' job sentences and the rows whose file is gone

 @throws PlacementDataError when the file cannot be read, is not JSON, or lacks a section this reading needs

 @example
 ```ts
 const data = await readPlacementData({ path: 'doc/planning/cli-git-source-layout-groups.json' });
 ```
 */
export async function readPlacementData({ path, }: {
  readonly path: string;
},): Promise<PlacementData> {
  /**
   The data file's whole text.
   */
  const text: string = await readFile(
    path,
    'utf8',
  );
  /**
   The file read as JSON, which is no object this reading can use until the shape check below says so.
   */
  const parsed: unknown = JSON.parse(text,);
  /**
   The section this reading places every file by, and none when the file holds no JSON object at all.
   */
  const after = isAJsonObject(parsed,) ? parsed.after_the_reformat : undefined;
  if (!isAJsonObject(after,)) {
    throw new PlacementDataError(`The planning data '${path}' holds no 'after_the_reformat' section.`,);
  }
  /**
   The rows, one for each module the data knows.
   */
  const placements: unknown = after.placements;
  /**
   The targets each source folder's files go to.
   */
  const folderPlacement: unknown = after.folder_placement;
  /**
   The job sentence of each target folder.
   */
  const newTargetFolders: unknown = after.new_target_folders;
  /**
   The rows whose file the tree no longer holds, which the data records rather than places.
   */
  const goneRows: unknown = after.rows_whose_file_is_gone;
  /**
   The single items the data places, each keyed `<module>::<item>`, which sit beside the `after_the_reformat` section.
   */
  const items: unknown = isAJsonObject(parsed,) ? parsed.items : undefined;
  if (((typeof placements) !== 'object') || (placements === null)) {
    throw new PlacementDataError(`The planning data '${path}' holds no 'placements' map.`,);
  }
  /**
   The rows, each read as the three strings the data writes.
   */
  const rows = new Map<string, PlacementRow>();
  for (const [module, value] of Object.entries(placements,)) {
    if (!isPlacementRow(value,)) {
      throw new PlacementDataError(
        `The planning data's row for '${module}' is not [crate, folder, file].`,
      );
    }
    rows.set(
      module,
      {
        crate: value[0],
        folder: value[1],
        file: value[2],
      },
    );
  }
  /**
   The targets of each source folder, read as the data writes them.
   */
  const folders = new Map<string, readonly FolderTarget[]>();
  if (((typeof folderPlacement) !== 'object') || (folderPlacement === null)) {
    throw new PlacementDataError(`The planning data '${path}' holds no 'folder_placement' map.`,);
  }
  for (const [folder, value] of Object.entries(folderPlacement,)) {
    if (!isFolderTargets(value,)) {
      throw new PlacementDataError(
        `The planning data's folder row for '${folder}' is not a list of targets.`,
      );
    }
    folders.set(
      folder,
      value.map(function one(target): FolderTarget {
        return {
          target: target.target,
          files: target.files,
        };
      },),
    );
  }
  /**
   The job sentence of each target folder, which the rows of the target tree also carry.
   */
  const sentences = new Map<string, string>();
  if (((typeof newTargetFolders) === 'object') && (newTargetFolders !== null)) {
    for (const [name, value] of Object.entries(newTargetFolders,)) {
      if ((typeof value) === 'string') sentences.set(
        name,
        value,
      );
    }
  }
  /**
   The target folder of each single item, keyed as the data writes the row.
   */
  const itemTargets = new Map<string, string>();
  if (((typeof items) === 'object') && (items !== null)) {
    for (const [key, value] of Object.entries(items,)) {
      if ((typeof value) !== 'string') {
        throw new PlacementDataError(`The planning data's row for the item '${key}' is not a target folder's name.`,);
      }
      itemTargets.set(
        key,
        value,
      );
    }
  }
  return {
    placements: rows,
    folderPlacement: folders,
    newTargetFolders: sentences,
    rowsWhoseFileIsGone: Array.isArray(goneRows,)
      ? goneRows.filter(function isText(name: unknown): name is string {
        return (typeof name) === 'string';
      },)
      : [],
    itemPlacements: itemTargets,
  };
}
