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
    && (value.length === 3)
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
  const text: string = await readFile(
    path,
    'utf8',
  );
  const parsed: unknown = JSON.parse(text,);
  const after: unknown = (parsed as { readonly after_the_reformat?: unknown; }).after_the_reformat;
  if (((typeof after) !== 'object') || (after === null)) {
    throw new PlacementDataError(`The planning data '${path}' holds no 'after_the_reformat' section.`,);
  }
  const placements: unknown = (after as { readonly placements?: unknown; }).placements;
  const folderPlacement: unknown = (after as { readonly folder_placement?: unknown; }).folder_placement;
  const newTargetFolders: unknown = (after as { readonly new_target_folders?: unknown; }).new_target_folders;
  const goneRows: unknown = (after as { readonly rows_whose_file_is_gone?: unknown; }).rows_whose_file_is_gone;
  /**
   The single items the data places, each keyed `<module>::<item>`, which sit beside the `after_the_reformat` section.
   */
  const items: unknown = (parsed as { readonly items?: unknown; }).items;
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
