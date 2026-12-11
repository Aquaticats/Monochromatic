/**
 The placement of one source folder, read from the planning data, the decided rows, the library list and the target tree's
 records, with every file nothing places refused by name.
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
  relative,
} from 'node:path';
import {
  type PlacementAnswer,
  type PlacementData,
  type SourceFile,
  placeSourceFiles,
  readEveryDecidedRow,
  readPlacementData,
  readSourceFiles,
} from './native-source-folder-placement.ts';
import {
  type SourceLayout,
  readSourceLayout,
} from './native-source-layout.ts';
import {
  type TheGroupOfEachTargetFolder,
  readGroupRecord,
} from './the-group-of-each-target-folder.ts';
import {
  sourceTreeFiles,
} from './source-tree-files.ts';
import {
  refuseCollisions,
  aRetiredIndexWhoseChildStillStands,
} from './native-source-folder-move-refusing-a-taken-target.ts';
import {
  SourceFolderMoveRefusalError,
  THE_REMOVED_ITEM_MARKER,
} from './native-source-folder-move-types.ts';

/**
 Reads one source folder's placement, with the two collisions a move refuses.

 A dry run answers the same placements and refusals a real run does, so a person reads the whole move before any file
 moves: every file with the rule that placed it, and every file nothing places.

 @param crateRoot - the crate's root

 @param sourceFolder - the source folder's path under `src/`

 @param dataPath - the planning data's file

 @param decidedPath - the folder of decided rows

 @param liftsPath - the file naming the crates the split lifts and the ones that fold in

 @param groupPath - the file naming the shelf each target folder stands under

 @returns the placements, the refusals and the target folders

 @throws PlacementDataError when the planning data cannot be read
 
 @throws SourceFolderMoveRefusalError when two files would end at one target name, or a target path already holds a file

 @example
 ```ts
 const answer = await readPlacement({ crateRoot: '/repo/package/git-policy/cli', sourceFolder: 'lock', dataPath, decidedPath });
 ```
 */
export async function readPlacement({
  crateRoot,
  sourceFolder,
  dataPath,
  decidedPath,
  liftsPath,
  groupPath,
}: {
  readonly crateRoot: string;
  readonly sourceFolder: string;
  readonly dataPath: string;
  readonly decidedPath: string;
  readonly liftsPath?: string;
  readonly groupPath?: string;
},): Promise<PlacementAnswer> {
  /**
   The crate's own source layout, read from its manifest and the libraries file.
   */
  const layout: SourceLayout = await readLayout({
    crateRoot,
    dataPath,
    ...(liftsPath === undefined ? {} : { liftsPath, }),
  },);
  return readPlacementWith({
    crateRoot,
    sourceFolder,
    dataPath,
    decidedPath,
    layout,
    group: await readGroup({
      crateRoot,
      ...(groupPath === undefined ? {} : { groupPath, }),
    },),
  },);
}

/**
 Reads the record of the group file, from the path a caller names or the one beside the crate's placement rows.

 @param crateRoot - the crate's root

 @param groupPath - the file naming the shelf each target folder stands under

 @returns the shelves, the rows and the libraries the record holds

 @throws TheGroupOfEachTargetFolderError when the record cannot be read or breaks the shape a reading needs

 @example
 ```ts
 const group = await readGroup({ crateRoot: '/repo/package/git-policy/cli' });
 ```
 */
export function readGroup({
  crateRoot,
  groupPath,
}: {
  readonly crateRoot: string;
  readonly groupPath?: string;
},): Promise<TheGroupOfEachTargetFolder> {
  return readGroupRecord({
    path: groupPath ?? join(
      crateRoot,
      'layout-placement',
      'the-group-of-each-target-folder.json',
    ),
  },);
}

/**
 Reads one source folder's placement with the two names the move must not type already read.

 @param crateRoot - the crate's root

 @param sourceFolder - the source folder's path under `src/`

 @param dataPath - the planning data's file

 @param decidedPath - the folder of decided rows

 @param layout - the crate's own source layout, read from its manifest

 @param group - the shelf each target folder stands under

 @returns the placements, the refusals and the target folders

 @throws PlacementDataError when the planning data cannot be read
 
 @throws SourceFolderMoveRefusalError when two files would end at one target name, or a target path already holds a file

 @example
 ```ts
 const answer = await readPlacementWith({ crateRoot, sourceFolder: 'lock', dataPath, decidedPath, layout });
 ```
 */
export async function readPlacementWith({
  crateRoot,
  sourceFolder,
  dataPath,
  decidedPath,
  layout,
  group,
}: {
  readonly crateRoot: string;
  readonly sourceFolder: string;
  readonly dataPath: string;
  readonly decidedPath: string;
  readonly layout: SourceLayout;
  readonly group: TheGroupOfEachTargetFolder;
},): Promise<PlacementAnswer> {
  /**
   The planning data, which places every file of the folder.
   */
  const data = await readPlacementData({ path: dataPath, },);
  /**
   Every decided row of the placement records, which a placement reads beside the data.
   */
  const decided = await readEveryDecidedRow({ path: decidedPath, },);
  /**
   The folder's own files and the declarations they hold.
   */
  const read: {
    readonly files: readonly SourceFile[];
    readonly declarations: ReadonlyMap<string, string>
  } = await readSourceFiles({
    crateRoot,
    folder: sourceFolder,
  },);
  await refuseRowsThatPlaceNothing({
    crateRoot,
    data,
    sourceRoot: layout.sourceFolder,
  },);
  /**
   What the data places the folder's files as, before any collision is refused.
   */
  const answer: PlacementAnswer = placeSourceFiles({
    data,
    decided,
    folder: sourceFolder,
    files: read.files,
    declarations: read.declarations,
    group,
    programCrate: layout.programCrate,
    sourceFolder: layout.sourceFolder,
  },);
  await refuseCollisions({
    crateRoot,
    answer,
  },);
  /**
   The refusal an index the move retires still owes a child folder, and nothing when it owes none.
   */
  const standing = await aRetiredIndexWhoseChildStillStands({
    crateRoot,
    answer,
  },);
  if (standing !== '') throw new SourceFolderMoveRefusalError(standing,);
  return answer;
}

/**
 Every source file of one crate under `src/`, as a path under the crate's root.

 A move changes the tree, and a sweep is one process that moves folder after folder: the walk is made at every reading, so
 a row proved after one move is proved against the files where the tree holds them then, never against the tree the sweep
 met.

 @param crateRoot - the crate's root

 @returns each `.rs` file's path under the crate's root, in code unit order

 @example
 ```ts
 const files = await sourceFilesOf({ crateRoot: '/repo/package/git-policy/cli' });
 ```
 */
async function sourceFilesOf({ crateRoot, }: {
  readonly crateRoot: string;
},): Promise<readonly string[]> {
  /**
   Each source file's path under the crate's root.
   */
  const files: string[] = [];
  for (const path of await sourceTreeFiles({ root: join(
    crateRoot,
    'src',
  ), },)) {
    if (!path.endsWith('.rs',)) continue;
    files.push(`src/${relative(
      join(
        crateRoot,
        'src',
      ),
      path,
    )}`,);
  }
  return files;
}

/**
 Refuses a row of the planning data that names one item of a module the crate no longer declares it in.

 A row keyed `<module>::<item>` places one item of a file rather than a file, and a round that moves the item into a file
 of its own leaves the row naming a module that declares nothing of that name. Such a row places nothing, and a tool that
 read it silently would report a folder moved while one item's row said nothing about where it went.

 @param crateRoot - the crate's root

 @param data - the planning data, which places every file this move reads

 @param sourceRoot - the crate's source root under `src/`

 @throws SourceFolderMoveRefusalError when a single-item row names an item no file of its module declares, naming each row and
 the file it looked in

 @example
 ```ts
 await refuseRowsThatPlaceNothing({ crateRoot: '/repo/package/git-policy/cli', data, sourceRoot: 'native' });
 ```
 */
export async function refuseRowsThatPlaceNothing({
  crateRoot,
  data,
  sourceRoot,
}: {
  readonly crateRoot: string;
  readonly data: PlacementData;
  readonly sourceRoot: string;
}): Promise<void> {
  /**
   Every source file of the crate, which a single-item row's module is looked for among.
   */
  const files: readonly string[] = await sourceFilesOf({ crateRoot, },);
  /**
   Each row that places nothing, in the data's own key order.
   */
  const findings: string[] = [];
  for (const [key, target,] of data.itemPlacements) {
    /**
     A row the data marks as one a change takes away, which places nothing by its own record.
     */
    if (target === THE_REMOVED_ITEM_MARKER) continue;
    /**
     Where the key names one item of a module, and the item it names.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: a key is two identifiers around `::`, and splitting on `::` would read a key of three segments as one row; input: one key of a decided row, which the planning data holds; backtracking: `[^:]+` and the identifier class are single greedy classes with no quantifier over a group, so no repetition can nest
    const singleItem = /^(?<module>[^:]+)::(?<item>[A-Za-z_][A-Za-z0-9_]*)$/u.exec(key,);
    if (singleItem === null) continue;
    /**
     The module the key names, and the item.
     */
    const module: string = singleItem.groups
      ?.module
      ?? '';
    /**
     The item the key names after the module.
     */
    const item: string = singleItem.groups
      ?.item
      ?? '';
    /**
     The files the module could stand in: its own file and its own index, wherever they stand under the source root.
     */
    const candidates: readonly string[] = files.filter(function isThatModule(path): boolean {
      return path.endsWith(`/${module}.rs`,) || path.endsWith(`/${module}/mod.rs`,)
        || (path === `src/${sourceRoot === '' ? '' : `${sourceRoot}/`}${module}.rs`);
    },);
    if (candidates.length === 0) {
      findings.push(`'${key}' names the module '${module}', and this crate holds no file of that module: the row places nothing`,);
      continue;
    }
    /**
     The declaration, as one of the item kinds a row can name.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the item's own name is a pattern after any of nine declaration keywords, which no string API reads alone; input: one Rust source file's text; backtracking: the keyword group is one bounded alternative and both boundaries are one character each, so no repetition can nest
    const declaresItem: RegExp = new RegExp(
      `\\b(?:fn|struct|enum|trait|type|const|static|union|mod)\\s+${item}\\b`,
      'u',
    );
    /**
     The file the row was looked for in, and whether it declares the item.
     */
    let found = false;
    /**
     The path the row was looked for in, which the refusal names.
     */
    let looked = '';
    for (const path of candidates) {
      looked = path;
      // oxlint-disable-next-line eslint/no-await-in-loop -- each candidate's own text is read before the next
      if (declaresItem.test(await readFile(
        join(
          crateRoot,
          path,
        ),
        'utf8',
      ),)) {
        found = true;
        break;
      }
    }
    if (!found) {
      findings.push(`'${key}' names '${item}' in the module '${module}', and '${looked}' declares no such item: the row places nothing`,);
    }
  }
  if (findings.length === 0) return;
  throw new SourceFolderMoveRefusalError(findings.join('\n',),);
}

/**
 Reads the program crate's name, the crate's source root and its edition, from the data, the libraries file and the
 crate's own manifest.

 @param crateRoot - the crate's root

 @param dataPath - the planning data's file

 @param liftsPath - the file naming the crates the split lifts and the ones that fold in

 @returns the two names the move must not type, and the edition it formats with

 @example
 ```ts
 const layout = await readLayout({ crateRoot, dataPath });
 ```
 */
export function readLayout({
  crateRoot,
  dataPath,
  liftsPath,
}: {
  readonly crateRoot: string;
  readonly dataPath: string;
  readonly liftsPath?: string;
},): Promise<SourceLayout> {
  return readSourceLayout({
    crateRoot,
    dataPath,
    liftsPath: liftsPath ?? join(
      crateRoot,
      'layout-placement',
      'the-libraries-the-split-lifts.json',
    ),
  },);
}
