/**
 Round 7's two kinds of file that the move does not place by a row of its own: a sidecar, which follows its subject, and
 an old folder index file, which the plan's new index files replace.

 A sidecar's subject is read in `the-crate-split-rounds-left-subjects-of-sidecars.ts`, whose doc quotes the plan's
 sentence about the `#[path]` line. This file asks where that subject's placement puts the sidecar, and counts the two
 kinds, which is what round 7's line prints.

 An old index file is replaced rather than moved, so it is left behind when the folder it indexes holds no file that
 stands in place. The plan's own sentence is
 "The old folder `mod.rs` files and the old `lib.rs` are replaced by the new index files." A folder that still holds a
 file in place holds the index file the move wrote there, and a folder the move has emptied holds one it left behind.

 A file a row places is compared with the whole path that row and the project's own file give it, whether or not the
 program's manifest names the file's root as a test target. The manifest decides only for a file no row places: it names
 where such a target stands, so a target root no row places stands where the manifest says, and a sidecar of it stands
 beside it. A target root a row places stands where that row sends it, and so do the sidecars that follow it.

 ## The files of this module

 This file is the module's public surface: the header above, the shape the reading answers with, and the re-exports of
 the code below. The code stands in the files beneath it, in the order they are read, and no two of them import each
 other:

 1. `the-crate-split-rounds-left-sidecars-and-old-index-files-the-folders-the-rows-name.ts`: the folders the plan's rows
    and source folders name as targets, which tell an index the move wrote from one a source folder left behind.
 2. this file: where a sidecar's subject puts it, and the count of both kinds.

 Unapproved and non-final: the owner declares completion.
 */
import type {
  PlacementData,
  PlacementRow,
  WhereEachTargetFolderStands,
} from './the-crate-split-rounds-left-data-shapes.ts';
import {
  type Placements,
  crateOfRow,
  targetPathOf,
} from './the-crate-split-rounds-left-placements.ts';
import {
  PROGRAM_CRATE,
  type CrateSources,
} from './the-crate-split-rounds-left-reading.ts';
import {
  crateAndPathOf,
  folderOf,
  isOldIndexFile,
  isSidecar,
  type Declaration,
} from './the-crate-split-rounds-left-source-paths.ts';
import {
  MOST_SUBJECTS_IN_A_CHAIN,
  subjectsOfSidecars,
  testTargetsOf,
} from './the-crate-split-rounds-left-subjects-of-sidecars.ts';
import {
  targetFoldersOf,
} from './the-crate-split-rounds-left-sidecars-and-old-index-files-the-folders-the-rows-name.ts';

export {
  targetFoldersOf,
} from './the-crate-split-rounds-left-sidecars-and-old-index-files-the-folders-the-rows-name.ts';

/**
 What the reading of the two kinds found.

 Every name is a file's path under the crate's `src` folder, so a line prints the path a reader opens from the package
 folder and never an absolute path of the machine the reading ran on.
 */
export type LeftoversReading = {
  /**
   Every sidecar the crate holds, which is every file whose name ends in `_tests.rs`.
   */
  readonly sidecars: number;
  /**
   The sidecars whose placement the reading found and which stand at another folder than the one it names: the placement
   of a subject, or the row that places the sidecar itself.
   */
  readonly sidecarsElsewhere: readonly string[];
  /**
   The sidecars whose subject no file of their folder names.
   */
  readonly sidecarsWithoutSubject: readonly string[];
  /**
   The sidecars whose subject the reading found and cannot follow to a place, such as a subject no source of the
   placement data places.
   */
  readonly sidecarsUnfollowed: readonly string[];
  /**
   The sidecars the program's manifest names as a test target, whose own subject is the manifest's path.
   */
  readonly testTargets: number;
  /**
   Every old folder index file the crate holds.
   */
  readonly oldIndexFiles: number;
  /**
   The old index files whose folder holds no file that stands in place, which the move left behind.
   */
  readonly oldIndexFilesLeftBehind: readonly string[];
};

/**
 One file's place inside its crate: the crate's own name and the path the file has below that crate's `src`.
 */
type Place = {
  readonly crate: string;
  readonly path: string;
};

/**
 What a sidecar's place is read from, which a chain of sidecars passes on unchanged.
 */
type SidecarPlaces = {
  readonly data: PlacementData;
  readonly placements: Placements;
  readonly stands: WhereEachTargetFolderStands;
  readonly folded: ReadonlySet<string>;
  readonly subjects: ReadonlyMap<string, Declaration>;
  readonly underOf: ReadonlyMap<string, string>;
  readonly foldersInPlace: ReadonlySet<string>;
  readonly targetFolders: ReadonlySet<string>;
  readonly testTargets: ReadonlySet<string>;
};

/**
 Where a sidecar's subject puts it, or why the reading cannot say.

 The subject is the file a sidecar follows. Its placement decides the crate and the folder the sidecar must stand in:

 - a release file, by the row that places it, with the shelf the project's own file gives its folder;
 - an old index file, by the file that stands in its folder, because the plan's new index file is the one the move wrote
   there and a folder with no file in place is one the move has emptied;
 - a test target root a row places, by that row, like any other file the move places;
 - a test target root no row places, by the path the program's manifest names it at, which is where it stands;
 - another sidecar, by that sidecar's own subject, which the chain follows.

 @param places - what the reading found, and the maps a chain is followed through

 @param sidecar - the sidecar's own place inside its crate, which the subject's placement is compared with

 @param subject - the subject's absolute path

 @param chain - the subjects this sidecar's chain has followed, which a circle would repeat

 @returns whether the sidecar stands where its subject's placement names, or why no subject places it

 @example
 ```ts
 const placed = placeOfSidecar({ places, sidecar: { crate: 'cli', path: 'a/b_tests.rs' }, subject, chain });
 ```
 */
function placeOfSidecar({
  places,
  sidecar,
  subject,
  chain,
}: {
  readonly places: SidecarPlaces;
  readonly sidecar: Place;
  readonly subject: string;
  readonly chain: ReadonlySet<string>;
},): {
  readonly inPlace?: boolean;
  readonly countedApart?: string
} {
  /**
   The subject's path under the crate's `src` folder.
   */
  const under = places.underOf
    .get(subject,)
    ?? '';
  /**
   The subject's own place inside its crate.
   */
  const own = crateAndPathOf({
    pathUnderSource: under,
    crateOfSpelledFolder: places.stands
      .crateOfSpelledFolder,
  },);
  /**
   The folder the subject's placement names, inside the subject's own crate.
   */
  const folder = folderOf({ pathUnderSource: own.path, },);
  /**
   The row that places the subject standing where it stands, whatever its name ends in.
   */
  const { row: itsRow, } = places.placements
    .rowOfTheFileStandingHere(under,);
  if (itsRow !== undefined) {
    return {
      inPlace: standsAtRow({
        own: sidecar,
        row: itsRow,
        stands: places.stands,
        folded: places.folded,
      },),
    };
  }
  if (isOldIndexFile({ pathUnderSource: under, },)) {
    return {
      inPlace: (sidecar.crate === PROGRAM_CRATE)
        && (sidecar.crate === own.crate)
        && (places.foldersInPlace
          .has(folder,)
          || places.targetFolders
            .has(folder,)),
    };
  }
  if (places.testTargets
    .has(under,)) {
    return {
      inPlace: (sidecar.crate === PROGRAM_CRATE)
        && (folderOf({ pathUnderSource: sidecar.path, },) === folder),
    };
  }
  if (isSidecar({ pathUnderSource: under, },))
    return placeOfSidecarChain({
      places,
      sidecar,
      subject,
      chain,
    },);
  return { countedApart: 'its subject stands where no source of the placement data places a file', };
}

/**
 Whether a file or a sidecar stands where the row that places its subject puts the whole path.

 @param own - the file's or sidecar's own place inside its crate

 @param row - the row that places it, or the sidecar's subject

 @param stands - where each target folder of the plan's data stands after the move

 @param folded - the crate names the plan folds into the program

 @returns true when the file's crate is the crate the row's file belongs to after the move and its folder is the row's
 target folder

 @example
 ```ts
 const stands = standsAtRow({ own: { crate: 'cli', path: 'a/b_tests.rs' }, row: { crate: 'cli', folder: 'a', file: 'b' }, stands, folded });
 ```
 */
function standsAtRow({
  own,
  row,
  stands,
  folded,
}: {
  readonly own: Place;
  readonly row: PlacementRow;
  readonly stands: WhereEachTargetFolderStands;
  readonly folded: ReadonlySet<string>;
},): boolean {
  /**
   The folder and file name the placement names, and the folder's key when the project's own file holds no row for it.
   */
  const target = targetPathOf({
    row,
    stands,
  },);
  if (target.missing !== undefined)
    return false;
  return (own.crate === crateOfRow({
    row,
    folded,
  },))
    && (folderOf({ pathUnderSource: own.path, },) === target.folder);
}

/**
 Where a sidecar whose subject is another sidecar stands.

 @param places - what the reading found, and the maps a chain is followed through

 @param sidecar - the sidecar's own place inside its crate

 @param subject - the absolute path of the sidecar whose subject is followed next

 @param chain - the subjects this sidecar's chain has followed

 @returns whether the sidecar stands where the end of the chain puts it, or why the chain cannot be followed

 @example
 ```ts
 const placed = placeOfSidecarChain({ places, sidecar, subject, chain });
 ```
 */
function placeOfSidecarChain({
  places,
  sidecar,
  subject,
  chain,
}: {
  readonly places: SidecarPlaces;
  readonly sidecar: Place;
  readonly subject: string;
  readonly chain: ReadonlySet<string>;
},): {
  readonly inPlace?: boolean;
  readonly countedApart?: string
} {
  if (chain.size >= MOST_SUBJECTS_IN_A_CHAIN)
    return { countedApart: 'its chain of subjects is longer than the reading follows', };
  /**
   The subject of that sidecar, which is the next file of the chain.
   */
  const next = places.subjects
    .get(subject,)
    ?.declaringFile;
  if (next === undefined)
    return { countedApart: 'the subject it follows has no subject of its own', };
  if (chain.has(next,))
    return { countedApart: 'its chain of subjects runs in a circle', };
  return placeOfSidecar({
    places,
    sidecar,
    subject: next,
    chain: new Set([
      ...chain,
      next,
    ],),
  },);
}

/**
 Read the two kinds of file the move does not place by a row of its own.

 @param root - repository root the program manifest is read from

 @param sources - the crate's sources, read once for every predicate

 @param data - the plan's placement data

 @param placements - the placing of one file, in the order the placement README gives

 @param stands - where each target folder of the plan's data stands after the move

 @param folded - the crate names the plan folds into the program

 @param underOf - each source's path under the crate's `src` folder

 @param inPlace - the release files that stand at their placement, as paths under the crate's `src` folder

 @returns the sidecars and old index files read, and those of them that do not stand where their subject's placement puts
 them

 @example
 ```ts
 const leftovers = await leftoversRead({ root: '/repo', sources, data, placements, stands, folded, underOf, inPlace });
 ```
 */
export async function leftoversRead({
  root,
  sources,
  data,
  placements,
  stands,
  folded,
  underOf,
  inPlace,
}: {
  readonly root: string;
  readonly sources: CrateSources;
  readonly data: PlacementData;
  readonly placements: Placements;
  readonly stands: WhereEachTargetFolderStands;
  readonly folded: ReadonlySet<string>;
  readonly underOf: ReadonlyMap<string, string>;
  readonly inPlace: ReadonlySet<string>;
},): Promise<LeftoversReading> {
  /**
   The test target roots the program's manifest names.
   */
  const testTargets = await testTargetsOf({ root, },);
  /**
   Everything a sidecar's place is read from, which a chain passes on unchanged.
   */
  const places: SidecarPlaces = {
    data,
    placements,
    stands,
    folded,
    subjects: subjectsOfSidecars({
      sources,
      underOf,
    },),
    underOf,
    foldersInPlace: new Set([...inPlace,].map(function folderOfPlaced(placed) {
      return folderOf({ pathUnderSource: placed, },);
    },),),
    targetFolders: targetFoldersOf({
      data,
      stands,
    },),
    testTargets,
  };
  /**
   What the reading found.
   */
  const found = {
    sidecars: 0,
    sidecarsElsewhere: [] as string[],
    sidecarsWithoutSubject: [] as string[],
    sidecarsUnfollowed: [] as string[],
    testTargets: 0,
    oldIndexFiles: 0,
    oldIndexFilesLeftBehind: [] as string[],
  };
  for (const file of sources.sources) {
    /**
     This file's path under the crate's `src` folder.
     */
    const under = underOf.get(file,)
      ?? '';
    if (isOldIndexFile({ pathUnderSource: under, },)) {
      found.oldIndexFiles += 1;
      if ((!places.foldersInPlace
        .has(folderOf({ pathUnderSource: under, },),))
        && (!places.targetFolders
          .has(folderOf({ pathUnderSource: under, },),)))
        found.oldIndexFilesLeftBehind
          .push(under,);
      continue;
    }
    if (!isSidecar({ pathUnderSource: under, },))
      continue;
    found.sidecars += 1;
    /**
     The row that places this sidecar standing where it stands, when one does: a file a row places is compared with that
     row whether or not the manifest names its root as a test target.
     */
    const { row: itsOwnRow, } = placements.rowOfTheFileStandingHere(under,);
    if (itsOwnRow !== undefined) {
      /**
       Whether the sidecar stands at the whole path its row names.
       */
      const atItsRow = standsAtRow({
        own: crateAndPathOf({
          pathUnderSource: under,
          crateOfSpelledFolder: stands.crateOfSpelledFolder,
        },),
        row: itsOwnRow,
        stands,
        folded,
      },);
      if (!atItsRow)
        found.sidecarsElsewhere
          .push(under,);
      continue;
    }
    if (testTargets.has(under,)) {
      /**
       A test target root no row places is read where the program's manifest names it, which is its own path, and the
       sidecars that follow it are read beside it.
       */
      found.testTargets += 1;
      continue;
    }
    /**
     The subject this sidecar's own folder names, and nothing when no file of the folder names one.
     */
    const subject = places.subjects
      .get(file,)
      ?.declaringFile;
    if (subject === undefined) {
      found.sidecarsWithoutSubject
        .push(under,);
      continue;
    }
    /**
     Where that subject puts the sidecar.
     */
    const placed = placeOfSidecar({
      places,
      sidecar: crateAndPathOf({
        pathUnderSource: under,
        crateOfSpelledFolder: stands.crateOfSpelledFolder,
      },),
      subject,
      chain: new Set([subject,],),
    },);
    if (placed.inPlace === true)
      continue;
    if (placed.countedApart === undefined) {
      found.sidecarsElsewhere
        .push(under,);
      continue;
    }
    found.sidecarsUnfollowed
      .push(under,);
  }
  return found;
}
