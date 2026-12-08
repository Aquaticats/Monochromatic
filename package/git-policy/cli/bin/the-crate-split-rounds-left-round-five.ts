/**
 Round 5 of the crate split, read out of the plan's placement data: which files go into which crate, and which of them
 name each other through `crate::`.

 Step 5's subject is that a library stands alone. The plan's own criterion is that a library file uses no program file and
 that the libraries' uses make no loop
 (`doc/planning/cli-git-source-layout-target-tree.md`,
 "with no use of a program file by a library file and no loop"),
 so this reading counts, in a file the plan places in a library:

 - each `crate::` path that names a file the plan places in the program;
 - each `crate::` path that names a file the plan places in a library the plan's dependency order puts below the file's own
   library, which is the direction that order forbids and the one a loop is made of.

 A path this reading cannot place is counted apart, and the line reads not done while any of them stands: a use nothing can
 place is a use nothing can prove safe. The line also prints the uses that run the other way, into a library the order puts
 above the file's own, because the plan lets a library use those.

 The plan's dependency order is the one its section "Next" states for the lifts: the test-folders library first, then
 `text-time-and-log-line-formats`, `dependent-version-bump-check` and `talking-to-the-systemd-user-manager`, then
 `parallel-work-within-a-budget`, then `safe-file-saving`, then `starting-and-watching-programs`, then
 `linux-file-and-disk-calls`, then `fix-packages-after-copying-a-folder`, and the program last.
 */
import {
  firstFew,
  nameInTree,
} from './the-crate-split-rounds-left-lines.ts';
import {
  cratePath,
  cratePathsIn,
  isAbove,
  isTheProgram,
  moduleNamedBy,
  orderOf,
} from './the-crate-split-rounds-left-library-uses.ts';
import {
  type Placements,
  placementTreeOf,
  placementsIn,
} from './the-crate-split-rounds-left-placements.ts';
import {
  isPlacedByItsOwnRow,
  moduleOf,
} from './the-crate-split-rounds-left-source-paths.ts';
import { placementDataOf, } from './the-crate-split-rounds-left-placement-data.ts';
import type {
  CrateSources,
  ReadingContext,
  RoundReading,
} from './the-crate-split-rounds-left-reading.ts';
import { sourceRootOf, } from './the-crate-split-rounds-left-sources.ts';

/**
 Round 5, `refactor/git-policy-cli-split-libraries-stand-alone`: step 5's changes, which remove the uses that keep a
 library from standing alone.

 The program a library may not use is the program crate and every crate name the plan folds into it, and the order a
 library's uses must follow is the plan's own lift order, read from
 `layout-placement/the-libraries-the-split-lifts.json`.

 @param root - repository root the plan's data is read from

 @param sources - the crate's sources, read once for every predicate

 @returns the reading, done when no library file names the program or a library below it, and every path can be placed

 @example
 ```ts
 const reading = await roundFive({ root: '/repo', sources });
 ```
 */
export async function roundFive({
  root,
  sources,
}: ReadingContext & {
  readonly sources: CrateSources;
},): Promise<RoundReading> {
  /**
   The plan's placement data.
   */
  const data = await placementDataOf({ root, },);
  if (data.liftedLibrariesProblem !== undefined) {
    /**
     The order the crates stand in cannot be read, so no file can be counted in a library and no use of one can be ranked:
     the line names the list that refused, as rounds 10, 11 and 13 name it, rather than only that the predicate threw.
     */
    return {
      number: 5,
      round: 'split-libraries-stand-alone',
      done: false,
      read: {
        count: 0,
        noun: 'library files',
      },
      reason: `no library file can be counted, because the order the libraries stand in could not be read: ${
        data.liftedLibrariesProblem
      }`,
    };
  }
  /**
   The folder the crate's sources sit in, which is where every path starts.
   */
  const sourceRoot = sourceRootOf({ root, },);
  /**
   The placing of one file, in the order the placement README gives, told what stands in each source folder and what each
   sidecar follows: the plan's data keys a row by a module's own name, so the folder a module stands in is the tree's fact
   (`AGENTS.md` rule `PLK`; `layout-placement/README.md`, "Where a file's placement comes from").
   */
  const placements: Placements = placementsIn(
    data,
    placementTreeOf({
      sources,
      sourceRoot,
    },),
  );
  /**
   The order the crates stand in for a use of one by another, which the plan's own lift order fixes.
   */
  const order = orderOf({
    lifted: data.lifted,
    folded: data.folded,
  },);
  /**
   Each file of the crate, by the crate the plan places it in, and each module the plan places, by its crate.
   */
  const known = {
    files: [] as {
      readonly under: string;
      readonly absolute: string;
      readonly crate: string
    }[],
    moduleCrates: new Map<string, string>(),
  };
  for (const file of sources.sources) {
    /**
     This file's path under the crate's `src` folder.
     */
    const under = nameInTree({
      root: sourceRoot,
      path: file,
    },);
    /**
     Where the plan puts this file.
     */
    const { row, } = placements.rowOf(under,);
    if (row === undefined)
      continue;
    known.files
      .push({
        under,
        absolute: file,
        crate: row.crate,
      },);
    if (isPlacedByItsOwnRow({ pathUnderSource: under, },) && (!known.moduleCrates
      .has(moduleOf({ pathUnderSource: under, },),)))
      known.moduleCrates
        .set(
        moduleOf({ pathUnderSource: under, },),
        row.crate,
        );
  }
  /**
   What the reading found: the uses it counts, the uses the plan lets stand, and the paths it cannot place.
   */
  const found = {
    program: [] as string[],
    below: [] as string[],
    above: { count: 0, },
    unplaced: [] as string[],
    libraryFiles: [] as string[],
  };
  for (const file of known.files) {
    if (isTheProgram({
      crate: file.crate,
      folded: data.folded,
    },))
      continue;
    found.libraryFiles
      .push(file.under,);
    /**
     This file's text.
     */
    const text = sources.texts
      .get(file.absolute,)
      ?? '';
    for (const segments of cratePathsIn({ text, },)) {
      /**
       The module this path names.
       */
      const { module, } = moduleNamedBy({
        segments,
        moduleCrates: known.moduleCrates,
      },);
      /**
       The crate that module's file is placed in.
       */
      const crate = module === undefined ? undefined : known.moduleCrates
        .get(module,);
      if (crate === undefined) {
        found.unplaced
          .push(`${file.under}: ${cratePath({ segments, },)}`,);
        continue;
      }
      if (crate === file.crate)
        continue;
      if (isTheProgram({
        crate,
        folded: data.folded,
      },)) {
        found.program
          .push(`${file.under}: ${cratePath({ segments, },)}`,);
        continue;
      }
      if (isAbove({
        order,
        user: file.crate,
        named: crate,
      },)) {
        found.above
          .count += 1;
        continue;
      }
      found.below
        .push(`${file.under}: ${cratePath({ segments, },)}`,);
    }
  }
  return {
    number: 5,
    round: 'split-libraries-stand-alone',
    done: (found.libraryFiles
      .length
      > 0)
      && (found.program
        .length
        === 0)
      && (found.below
        .length
        === 0)
      && (found.unplaced
        .length
        === 0),
    read: {
      count: found.libraryFiles
        .length,
      noun: 'library files',
    },
    reason: found.libraryFiles
      .length
      === 0
      ? 'no file of the crate is placed in a library, so no use of a library file was counted'
      : `${String(found.program
        .length,)} paths in library files name the program, ${
        String(found.below
          .length,)
      } name a library the order puts below their own, and ${String(found.unplaced
        .length,)} cannot be placed; ${
        String(found.above
          .count,)
      } name a library the order puts above their own, which the plan lets a library use${
        (found.program
          .length
          + found.below
            .length
          + found.unplaced
            .length) === 0
          ? ''
          : `; first: ${
            firstFew([
              ...found.program,
              ...found.below,
              ...found.unplaced,
            ],)
          }`
      }`,
  };
}
