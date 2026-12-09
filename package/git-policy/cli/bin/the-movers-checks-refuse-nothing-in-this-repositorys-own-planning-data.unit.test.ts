/**
 The mover's checks refuse nothing in this repository's own planning data and source tree.

 On 2026-12-08 `main` held two rows of the planning data's `items` map that named items a merged round had moved into
 another file, and `refuseRowsThatPlaceNothing` refused the whole every-folder run from the merge `13b567d2aa` to the
 mend `4674672d9a`: the mover read 0 folders and refused all 70, and nothing was red, because the mover's own tests hand
 it a crate of the test's own and only a real sweep met the real rows.

 So this file reads the repository it runs in, the way
 `the-two-readers-of-the-placement-data-place-every-file-alike.unit.test.ts` reads it: the data at
 `doc/planning/cli-git-source-layout-groups.json`, the rows under `layout-placement/decided/`, the group file and the
 crate's own sources. Every check is the mover's own function, called in the order the every-folder run calls it before
 its first move (`bin/native-move-every-source-folder.ts`), and no case restates what one of them looks at. A refusal
 reaches this file as the mover's own sentence, so a red run names the row, the module and the item, or the two files
 that would end at one target name.

 What no case here covers, and why: `refuseDirtyTree` reads Git's record of the worktree rather than the data or the
 source text, and it is the one refusal before a move that this file leaves out; a row or a file that places nothing but
 is printed rather than refused (a `refused` file of a placement, a data folder this crate does not hold) ends no run, so
 no case refuses one either.
 */
import { dirname, join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  foldersHoldingPlacedRust,
  foldersNamed,
  foldersPlaced,
  foldersStanding,
  namedFolders,
  resolvedSourceFolders,
  unnamedFolders,
} from './native-move-every-source-folder.ts';
import {
  type PlacementAnswer,
  readEveryDecidedRow,
  readPlacementData,
} from './native-source-folder-placement.ts';
import {
  readLayout,
  readPlacement,
} from './native-source-folder-move.ts';
import {
  PACKAGE_FOLDER,
  PLACEMENT_DATA,
} from './the-crate-split-rounds-left-reading.ts';
import { readGroupRecord, } from './the-group-of-each-target-folder.ts';

//region The repository this file reads

/**
 The repository this checkout is, read from the folder this file stands in: `bin` is four folders below its top.
 */
const REPOSITORY = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);

/**
 The four paths one reading of a repository takes, each resolved the way the every-folder run resolves it from its own
 folder: the crate's root, the planning data, the rows a round decided and the group file.
 */
type ThePaths = {
  readonly crateRoot: string;
  readonly dataPath: string;
  readonly decidedPath: string;
  readonly groupPath: string;
};

/**
 The paths one reading of a repository takes, from the repository's root.

 @param repository - the repository's root

 @returns the crate's root, the data, the decided rows and the group file

 @example
 ```ts
 const paths = pathsOf({ repository: '/repo' });
 ```
 */
function pathsOf({ repository, }: {
  readonly repository: string;
},): ThePaths {
  /**
   The crate's root, which is the folder the mover's own `bin/` sits in.
   */
  const crateRoot: string = join(
    repository,
    PACKAGE_FOLDER,
  );
  return {
    crateRoot,
    dataPath: join(
      repository,
      PLACEMENT_DATA,
    ),
    decidedPath: join(
      crateRoot,
      'layout-placement',
      'decided',
    ),
    groupPath: join(
      crateRoot,
      'layout-placement',
      'the-group-of-each-target-folder.json',
    ),
  };
}

//endregion The repository this file reads

//region The reading the every-folder run makes before its first move

/**
 What one reading of this repository answered: the folders the every-folder run visits, what their placements reached,
 and the folders the order never names.
 */
type TheReading = {
  /**
   Every source folder the every-folder run attempts, in the order the plan gives.

   The order is the run's own: `namedFolders`, `foldersStanding`, `resolvedSourceFolders`, `foldersHoldingPlacedRust`,
   `foldersPlaced` and the folders the decided rows place a file of, as its `main` builds them.
   */
  readonly folders: readonly string[];
  /**
   How many files those folders' placements send to a target, which says the reading reached the tree rather than
   passing by reading nothing.
   */
  readonly placements: number;
  /**
   The folders standing under the source root that the order never names, each of which ends the run with a status
   that is not 0 while it stands.
   */
  readonly unnamed: readonly string[];
  /**
   How many rows the data's `items` map holds, each of which `refuseRowsThatPlaceNothing` looks an item up for.
   */
  readonly itemRows: number;
  /**
   How many rows the folders under `layout-placement/decided/` hold, which the mover must read as the shape it needs.
   */
  readonly decidedRows: number;
};

/**
 Reads this repository the way the every-folder run reads it before its first folder moves.

 Every `readPlacement` call is the run's own, so the two refusals of a folder's data reach the caller from the mover
 itself: a row that places nothing, and two files that would end at one target name. Nothing here is caught, so a
 refusal is the reading's own answer.

 @param repository - the repository's root, whose own `doc/planning` and crate this reads

 @returns the folders the run visits, what their placements reached, the folders it never names and the counts of what
 the reading found

 @throws SourceFolderMoveRefusal when a row of the data places nothing, or two files would end at one target name
 @throws PlacementDataError when the data or a decided row is not the shape the mover reads
 @throws TheGroupOfEachTargetFolderError when the group file is not the shape the mover reads
 */
async function readTheRepository({ repository, }: {
  readonly repository: string;
},): Promise<TheReading> {
  /**
   The crate's root and the four paths a move reads, as the run resolves them from its own folder.
   */
  const { crateRoot, dataPath, decidedPath, groupPath }: ThePaths = pathsOf({ repository, },);
  /**
   The layout, the data's rows, the group file and the rows a round decided, each read as the move's own shape.
   */
  const layout = await readLayout({
    crateRoot,
    dataPath,
  },);
  const data = await readPlacementData({ path: dataPath, },);
  const group = await readGroupRecord({ path: groupPath, },);
  const decided = await readEveryDecidedRow({ path: decidedPath, },);
  /**
   Every folder a move may put a file in, and every folder standing under the source root.
   */
  const named: readonly string[] = namedFolders({
    data,
    group,
    sourceRoot: layout.sourceFolder,
  },);
  const standing: readonly string[] = await foldersStanding({
    crateRoot,
    sourceRoot: layout.sourceFolder,
  },);
  /**
   The folders the data's own table names, and the folders a decided row places a file of, each as the folder stands in
   this tree.
   */
  const resolved: { readonly folders: readonly string[]; readonly missing: readonly string[]; } = resolvedSourceFolders({
    keys: [...data.folderPlacement.keys(),],
    standing,
  },);
  const decidedFolders: readonly string[] = resolvedSourceFolders({
    keys: [...new Set([...decided.keys(),].map(function folderOf(key): string {
      return dirname(key,);
    },),),],
    standing,
  },).folders;
  /**
   The folders the order visits.
   */
  const queued: readonly string[] = foldersPlaced({
    folders: resolved.folders,
    sourceFolders: [
      ...await foldersHoldingPlacedRust({
        crateRoot,
        sourceRoot: layout.sourceFolder,
        placements: data.placements,
      },),
      ...decidedFolders,
    ],
    targetFolders: named,
  },);
  /**
   How many files the folders' placements send to a target, which every folder is asked for in turn.
   */
  let placements = 0;
  for (const folder of queued) {
    // oxlint-disable-next-line no-await-in-loop -- the run asks one folder's placement at a time, and so does this reading
    const answer: PlacementAnswer = await readPlacement({
      crateRoot,
      sourceFolder: folder,
      dataPath,
      decidedPath,
    },);
    placements += answer.placements.length;
  }
  return {
    folders: queued,
    placements,
    unnamed: unnamedFolders({
      standing,
      named: foldersNamed({
        queued,
        targets: named,
        rows: [],
      },),
    },),
    itemRows: data.itemPlacements.size,
    decidedRows: decided.size,
  };
}

/**
 The one reading of this repository, made the first time a case asks for it and awaited by every case after: placing
 every folder reads the whole crate's sources, and no case pays for that twice.
 */
let theRepositoryReading: Promise<TheReading> | undefined;

/**
 This repository, read once for the whole file.

 @returns the reading every case asserts on

 @throws the mover's own refusal, unchanged, when a check of its data refuses this repository
 */
function readThisRepositoryOnce(): Promise<TheReading> {
  theRepositoryReading ??= readTheRepository({ repository: REPOSITORY, },);
  return theRepositoryReading;
}

//endregion The reading the every-folder run makes before its first move

await describe({
  name: 'the mover\'s checks refuse nothing in this repository\'s own planning data',
  children: [
    it({
      name: 'the data, the group file and the rows a round decided read as the shapes a move needs',
      async fn() {
        /**
         What this repository's own data and sources answered.
         */
        const reading: TheReading = await readThisRepositoryOnce();
        expect(reading.itemRows,).toBeGreaterThan(0,);
        expect(reading.decidedRows,).toBeGreaterThan(0,);
        expect(reading.folders.length,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'readPlacement refuses no folder of the order: no row places nothing and no two files end at one target',
      async fn() {
        /**
         What this repository's own data and sources answered, which no refusal interrupted.
         */
        const reading: TheReading = await readThisRepositoryOnce();
        expect(reading.placements,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'the order names every folder standing under the source root, so no folder is left unvisited',
      async fn() {
        /**
         What this repository's own data and sources answered.
         */
        const reading: TheReading = await readThisRepositoryOnce();
        expect(reading.unnamed,).toEqual([],);
      },
    },),
  ],
},);
