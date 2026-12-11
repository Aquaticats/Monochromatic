/**
 Which of a crate's files the plan's placement gives a library it lifts, read out of the placement data and the decision
 about the lifts.

 A file the placement gives a lifted library keeps its own copy of a one-line byte test, because after the lift it cannot
 call a file of the program, which is the plan's own sentence
 (`doc/planning/cli-git-source-layout-target-tree.md`, section "Round 8, the byte tests: three decisions taken ahead of its
 brief"). A crate the data folds into the program is the program, so its files stand outside this answer.

 The placing is the one rounds 5 and 7 ask (`placementsIn`), and the lift order is the decision rounds 10, 11 and 13 read,
 so a file is answered by the same readings those rounds use and never by a second idea of either.
 */
import {
  nameInTree,
} from './the-crate-split-rounds-left-lines.ts';
import { placementDataOf, } from './the-crate-split-rounds-left-placement-data.ts';
import {
  type Placements,
  placementTreeOf,
  placementsIn,
} from './the-crate-split-rounds-left-placements.ts';
import type { CrateSources, } from './the-crate-split-rounds-left-reading.ts';

/**
 The files the placement gives a library the plan lifts, and why none of them could be read.
 */
export type LiftedLibraryFiles = {
  /**
   The absolute paths of the files whose crate is one of the libraries the plan lifts.
   */
  readonly inLibraries: ReadonlySet<string>;
  /**
   Why no library's placement could be read, which is absent when the data answered.
   */
  readonly liftedProblem?: string;
};

/**
 Which of a crate's files the plan's placement gives a library it lifts.

 @param root - repository root the placement data is read from

 @param sources - the crate's sources, read once for every predicate

 @param sourceRoot - absolute path of the crate's `src` folder

 @param paths - the absolute paths of the files whose crate is wanted

 @returns the files the placement gives a lifted library, and why no library's placement could be read when none could

 @example
 ```ts
 const placed = await librariesOf({ root: '/repo', sources, sourceRoot: '/repo/package/git-policy/cli/src', paths });
 ```
 */
export async function librariesOf({
  root,
  sources,
  sourceRoot,
  paths,
}: {
  readonly root: string;
  readonly sources: CrateSources;
  readonly sourceRoot: string;
  readonly paths: readonly string[];
},): Promise<LiftedLibraryFiles> {
  if (paths.length === 0)
    return { inLibraries: new Set<string>(), };
  /**
   The plan's placement data, whose lifted libraries say which files may keep their own copy.
   */
  const data = await placementDataOf({ root, },);
  if (data.liftedLibrariesProblem !== undefined) {
    return {
      inLibraries: new Set<string>(),
      liftedProblem: data.liftedLibrariesProblem,
    };
  }
  /**
   The tree's facts about the crate, which the placing reads beside the data.
   */
  const placements: Placements = placementsIn({
    data,
    tree: placementTreeOf({
      sources,
      sourceRoot,
    },),
  },);
  return {
    inLibraries: new Set(paths.filter(function inALiftedLibrary(path) {
      /**
       The crate the placement gives this file.
       */
      const crate = placements.rowOf(nameInTree({
        root: sourceRoot,
        path,
      },),)
        .row
        ?.crate;
      return (crate !== undefined)
        && data.lifted
          .includes(crate,);
    },),),
  };
}
