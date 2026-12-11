/**
 The path one placed row takes under the crate's `src` folder, and the module path that names it after the move.

 A file of a group's folder takes the shelf's folder too, a file of an entry takes its own alone because its name is the
 shelf's, and a file of a lifted library takes the library's spelled folder. A crate name that neither the group file nor
 the libraries file holds, and a target folder no row gives a shelf, are refused by the sentence naming the file rather
 than written to a path nothing names.

 @module
 */

import type {
  PlacementRow,
  SourceFile,
  FilePlacement,
} from './native-source-folder-placement.ts';
import { underSourceRoot, } from './source-root-paths.ts';
import type { TheGroupOfEachTargetFolder, } from './the-group-of-each-target-folder.ts';

/**
 The path a placed file takes, under `src/`.

 A file of a group's folder takes the shelf's folder too, and a file of an entry or a crate root takes neither: the entry's
 name is the shelf's own.

 @param sourceFolder - the source root's path under `src/`

 @param shelf - the shelf's name, absent for an entry or a crate root

 @param folder - the target folder's name

 @param file - the new file name

 @returns the path under `src/`

 @example
 ```ts
 targetPath({ sourceFolder: 'native', folder: 'the_lock', file: 'index_lock' }); // 'native/the_lock/index_lock.rs'
 targetPath({ sourceFolder: 'native', shelf: 'a_group', folder: 'the_lock', file: 'index_lock' }); // 'native/a_group/the_lock/index_lock.rs'
 ```
 */
export function targetPath({
  sourceFolder,
  shelf,
  folder,
  file,
}: {
  readonly sourceFolder: string;
  readonly shelf?: string;
  readonly folder: string;
  readonly file: string;
},): string {
  return underSourceRoot({
    sourceFolder,
    path: shelf === undefined ? `${folder}/${file}.rs` : `${shelf}/${folder}/${file}.rs`,
  },);
}

/**
 The whole path of one row's file, and the shelf that path takes, or the sentence that refuses it.
 */
export type WholePath = {
  readonly path: string;
  readonly shelf?: string
} | { readonly refusal: string; };

/**
 The whole path one row gives a file: the source root, the shelf and the target folder for a folder of a group, the
 target folder alone for an entry, and the crate's own root for a row whose folder is empty.

 A crate name the lifts file and the group file both leave out is refused, and so is a target folder the group file has
 no row for: a move that wrote a path for either would put a file where no data says it stands.

 @param row - the row whose file's path is read

 @param group - the group file, which names each target folder's shelf

 @param programCrate - the program crate's name

 @param sourceFolder - the source root's path under `src/`

 @param source - the file's path, for the sentence that refuses the row

 @returns the file's path under `src/` and its shelf, or the refusal naming the file and what is missing

 @example
 ```ts
 wholePathOfRow({ row: { crate: 'cli', folder: 'the_lock', file: 'index_lock' }, group, programCrate: 'cli', sourceFolder: 'native', source: 'lock/index_lock.rs' });
 ```
 */
export function wholePathOfRow({
  row,
  group,
  programCrate,
  sourceFolder,
  source,
}: {
  readonly row: PlacementRow;
  readonly group: TheGroupOfEachTargetFolder;
  readonly programCrate: string;
  readonly sourceFolder: string;
  readonly source: string;
},): WholePath {
  /**
   The row's own key in the group file, which every target folder but a library's has.
   */
  const key: string = `${row.crate}/${row.folder}`;
  /**
   The crate's own row in the group file, or nothing when the file holds none for it.
   */
  const library = group.libraries
    .get(row.crate,);
  if ((row.crate !== programCrate) && (library === undefined)) {
    return {
      refusal: `'${source}' places into crate '${row.crate}', which neither layout-placement/the-libraries-the-split-lifts.json nor layout-placement/the-group-of-each-target-folder.json names: the data places no file under a crate name nothing holds`,
    };
  }
  if (row.folder === '') {
    if (row.crate !== programCrate) {
      return {
        refusal: `'${source}' places into the root of crate '${row.crate}', and this tool places only the program crate's root files: a library's root file follows its lift`,
      };
    }
    return {
      path: `${row.file}.rs`,
    };
  }
  /**
   The target folder's own path under `src/`, which is the file's path without the file's name.
   */
  const folderPath = targetFolderPath({
    group,
    crate: row.crate,
    folder: row.folder,
    sourceFolder,
  },);
  if (folderPath.missing !== undefined) {
    return {
      refusal: folderPath.missing === 'folder'
        ? `'${source}' places into '${key}', which layout-placement/the-group-of-each-target-folder.json does not hold as a target folder: the move writes no path for a folder the data gives no shelf`
        : `'${source}' places into '${key}', whose shelf '${folderPath.path}' neither the group file's shelves nor its libraries hold: the move writes no path for a level nothing names`,
    };
  }
  return {
    path: `${folderPath.path}/${row.file}.rs`,
    ...(folderPath.shelf === undefined ? {} : { shelf: folderPath.shelf, }),
  };
}

/**
 The path one target folder has after the move, under `src/`, and the shelf its files' module paths take.

 A folder of a group takes the shelf's folder and its own; an entry takes its own alone, because its name is the shelf's.
 A lifted library's folder takes the library's spelled folder, and a folded library's folder takes the shelf the group
 file's own row gives.

 @param group - the group file, which names each target folder's shelf

 @param crate - the crate the row names

 @param folder - the target folder the row names

 @param sourceFolder - the source root's path under `src/`

 @returns the folder's path, its shelf, and which of the two the group file leaves out when it holds no row for it

 @example
 ```ts
 targetFolderPath({ group, crate: 'cli', folder: 'the_lock', sourceFolder: 'native' });
 ```
 */
export function targetFolderPath({
  group,
  crate,
  folder,
  sourceFolder,
}: {
  readonly group: TheGroupOfEachTargetFolder;
  readonly crate: string;
  readonly folder: string;
  readonly sourceFolder: string;
},): {
  readonly path: string;
  readonly shelf?: string;
  readonly missing?: 'folder' | 'shelf'
} {
  /**
   The crate's own row in the group file, which says what its folders are.
   */
  const library = group.libraries
    .get(crate,);
  /**
   The shelf the path takes: a lifted library's own spelled folder, and otherwise the shelf the group file's row gives.
   */
  const lifted = (library !== undefined) && (library.stands === 'lifted') ? library.spelled_as : undefined;
  /**
   The shelf the target folder stands under, which a lifted library's own folder answers before the group file's row does.
   */
  const shelf = lifted
    ?? group.rows
      .get(`${crate}/${folder}`,)
      ?.stands_under;
  if (shelf === undefined) {
    return {
      path: '',
      missing: 'folder',
    };
  }
  if (lifted !== undefined) {
    return {
      path: underSourceRoot({
        sourceFolder,
        path: `${lifted}/${folder}`,
      },),
      shelf: lifted,
    };
  }
  /**
   The kind the shelf's own row gives, which decides whether the shelf is a folder of its own or the target folder alone.
   */
  const kind = group.shelves
    .get(shelf,)
    ?.kind;
  if (kind === undefined) {
    return {
      path: shelf,
      shelf,
      missing: 'shelf',
    };
  }
  return {
    path: underSourceRoot({
      sourceFolder,
      path: kind === 'entry' ? folder : `${shelf}/${folder}`,
    },),
    ...(kind === 'entry' ? {} : { shelf, }),
  };
}

/**
 One file's placement, built from the row that places it and the group file.

 @param file - the file the row places

 @param row - the row that places it

 @param rule - one sentence naming the rule that placed it

 @param group - the group file, which names each target folder's shelf

 @param programCrate - the program crate's name

 @param sourceFolder - the source root's path under `src/`

 @returns the file's placement, or the sentence that refuses the row's target

 @example
 ```ts
 targetOf({ file, row, rule, group, programCrate: 'cli', sourceFolder: 'native' });
 ```
 */
export function targetOf({
  file,
  row,
  rule,
  group,
  programCrate,
  sourceFolder,
}: {
  readonly file: SourceFile;
  readonly row: PlacementRow;
  readonly rule: string;
  readonly group: TheGroupOfEachTargetFolder;
  readonly programCrate: string;
  readonly sourceFolder: string;
},): FilePlacement | string {
  /**
   The path the row's file takes, or the refusal that names what the row leaves out.
   */
  const whole: WholePath = wholePathOfRow({
    row,
    group,
    programCrate,
    sourceFolder,
    source: file.path,
  },);
  if ('refusal' in whole) return whole.refusal;
  return {
    source: file.path,
    module: file.module,
    target: whole.path,
    targetModule: row.file,
    targetFolder: row.folder,
    modulePath: row.folder === '' ? '' : whole.shelf === undefined ? row.folder : `${whole.shelf}::${row.folder}`,
    ...(whole.shelf === undefined ? {} : { shelf: whole.shelf, }),
    crate: row.crate,
    rule,
  };
}
