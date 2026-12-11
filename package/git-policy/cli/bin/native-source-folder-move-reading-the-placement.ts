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
  SourceFolderMoveRefusal,
} from './native-source-folder-move-types.ts';

/**
 Reads one source folder's placement, with the two collisions a move refuses.

 A dry run answers the same placements and refusals a real run does, so a person reads the whole move before any file
 moves: every file with the rule that placed it, and every file nothing places.

 @param options - the crate's root, the folder's path under `src/`, and the data and decided rows

 @returns the placements, the refusals and the target folders

 @throws PlacementDataError when the planning data cannot be read
 
 @throws SourceFolderMoveRefusal when two files would end at one target name, or a target path already holds a file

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
  readonly liftsPath?: string | undefined;
  readonly groupPath?: string | undefined;
},): Promise<PlacementAnswer> {
  const layout: SourceLayout = await readLayout({
    crateRoot,
    dataPath,
    liftsPath,
  },);
  return readPlacementWith({
    crateRoot,
    sourceFolder,
    dataPath,
    decidedPath,
    layout,
    group: await readGroup({
      crateRoot,
      groupPath,
    },),
  },);
}

/**
 Reads the record of the group file, from the path a caller names or the one beside the crate's placement rows.

 @param options - the crate's root and, or nothing for the file beside the crate's rows, the record's path

 @returns the shelves, the rows and the libraries the record holds

 @throws TheGroupOfEachTargetFolderError when the record cannot be read or breaks the shape a reading needs

 @example
 ```ts
 const group = await readGroup({ crateRoot: '/repo/package/git-policy/cli' });
 ```
 */
export async function readGroup({
  crateRoot,
  groupPath,
}: {
  readonly crateRoot: string;
  readonly groupPath?: string | undefined;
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

 @param options - the crate's root, the folder's path under `src/`, the data and decided rows, and the layout

 @returns the placements, the refusals and the target folders

 @throws PlacementDataError when the planning data cannot be read
 
 @throws SourceFolderMoveRefusal when two files would end at one target name, or a target path already holds a file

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
  const data = await readPlacementData({ path: dataPath, },);
  const decided = await readEveryDecidedRow({ path: decidedPath, },);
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
  refuseCollisions({
    crateRoot,
    answer,
  },);
  const standing: string | undefined = await aRetiredIndexWhoseChildStillStands({
    crateRoot,
    answer,
  },);
  if (standing !== undefined) throw new SourceFolderMoveRefusal(standing,);
  return answer;
}

/**
 Every source file of one crate under `src/`, as a path under the crate's root.

 A move changes the tree, and a sweep is one process that moves folder after folder: the walk is made at every reading, so
 a row proved after one move is proved against the files where the tree holds them then, never against the tree the sweep
 met.

 @param options - the crate's root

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

 @param options - the crate's root, the data and the source root's path under `src/`

 @throws SourceFolderMoveRefusal when a single-item row names an item no file of its module declares, naming each row and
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
  for (const [key,] of data.itemPlacements) {
    /**
     Where the key names one item of a module, and the item it names.
     */
    const singleItem: RegExpExecArray | null = /^(?<module>[^:]+)::(?<item>[A-Za-z_][A-Za-z0-9_]*)$/u.exec(key,);
    if (singleItem === null) continue;
    /**
     The module the key names, and the item.
     */
    const module: string = singleItem.groups
      ?.module
      ?? '';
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
    const declaresItem: RegExp = new RegExp(
      `\\b(?:fn|struct|enum|trait|type|const|static|union|mod)\\s+${item}\\b`,
      'u',
    );
    /**
     The file the row was looked for in, and whether it declares the item.
     */
    let found = false;
    let looked = '';
    for (const path of candidates) {
      looked = path;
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
  throw new SourceFolderMoveRefusal(findings.join('\n',),);
}

/**
 Reads the program crate's name, the crate's source root and its edition, from the data, the libraries file and the
 crate's own manifest.

 @param options - the crate's root, the planning data's file and the libraries file, or nothing for the one beside the
 crate's placement rows

 @returns the two names the move must not type, and the edition it formats with

 @example
 ```ts
 const layout = await readLayout({ crateRoot, dataPath });
 ```
 */
export async function readLayout({
  crateRoot,
  dataPath,
  liftsPath,
}: {
  readonly crateRoot: string;
  readonly dataPath: string;
  readonly liftsPath?: string | undefined;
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
