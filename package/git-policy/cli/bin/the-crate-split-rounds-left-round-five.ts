/**
 Round 5 of the crate split, read out of the plan's placement data: which files go into which crate, and which of them
 name each other through the crate's own paths.

 Step 5's subject is that a library stands alone. The plan's own criterion is that a library file uses no program file and
 that the libraries' uses make no loop
 (`doc/planning/cli-git-source-layout-target-tree.md`,
 "with no use of a program file by a library file and no loop"),
 so this reading counts, in a file the plan places in a library, every path the file writes, however its beginning is
 written and however many entries a brace list it writes holds:

 - each path that names a file the plan places in the program, which the criterion forbids;
 - each path that names a file the plan places in a library the plan's dependency order puts below the file's own library,
   which is the direction that order forbids and the one a loop is made of.

 A path that begins `crate::` is read from the crate root, and one that begins `super::` or `self::` is read from the
 module of the file that holds it, which is why a reading of one file needs the place that file stands in. The plan's
 criterion is about the file a use reaches, so a `super::` path that reaches the program breaks it as a `crate::` path
 does.

 A path this reading cannot place is counted apart, and the line reads not done while any of them stands: a use nothing
 can place is a use nothing can prove safe. The line also prints the uses that name a library the order puts above the
 file's own, which the plan lets a library have, and the uses that name the file's own crate, which keep a library
 standing alone. Every count is printed for each beginning a path may carry, so a reader sees what the count covers.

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
  beginningText,
  CHAIN_SEPARATOR,
  isAbove,
  isTheProgram,
  moduleNamedByAPath,
  orderOf,
  PATH_BEGINNINGS,
  type PathBeginning,
  type PathInText,
  pathText,
  pathsIn,
} from './the-crate-split-rounds-left-library-uses.ts';
import {
  type Placements,
  placementsIn,
} from './the-crate-split-rounds-left-placements.ts';
import {
  isPlacedByItsOwnRow,
  moduleChainOf,
  moduleOf,
} from './the-crate-split-rounds-left-source-paths.ts';
import { placementDataOf, } from './the-crate-split-rounds-left-placement-data.ts';
import { subjectsOfSidecars, } from './the-crate-split-rounds-left-subjects-of-sidecars.ts';
import type {
  CrateSources,
  ReadingContext,
  RoundReading,
} from './the-crate-split-rounds-left-reading.ts';
import { sourceRootOf, } from './the-crate-split-rounds-left-sources.ts';

/**
 What one reading found a path it counted to be: a use of the program, a use of a library below the file's own, a use of a
 library above it, a use of the file's own crate, or a path it cannot place.
 */
type Use = 'program' | 'below' | 'above' | 'own' | 'unplaced';

/**
 How many paths of each beginning were counted for one use.

 Every count of this reading is printed per beginning, so a reader sees which spellings a count covers and which it does
 not: a count that rose when a reading began to read `super::` paths says so in the line.
 */
type CountsByBeginning = Record<PathBeginning, number>;

/**
 A set of counts that stand at nothing yet.

 @returns one count of zero for each beginning a path may carry

 @example
 ```ts
 const counts = noPathsCounted();
 ```
 */
function noPathsCounted(): CountsByBeginning {
  return {
    crate: 0,
    self: 0,
    super: 0,
  };
}

/**
 Every count one reading of round 5 prints, and the names it prints them under.

 The names a path is counted under: the five uses one path may make, how many paths were read at all, and how many of them
 were written as an entry of a brace list.
 */
type FoundPaths = Record<Use | 'brace' | 'all', CountsByBeginning>;

/**
 A set of counts that stand at nothing yet, for every use one reading names.

 @returns the counts one reading adds up as it walks the library files

 @example
 ```ts
 const found = noUsesFound();
 ```
 */
function noUsesFound(): FoundPaths {
  return {
    program: noPathsCounted(),
    below: noPathsCounted(),
    above: noPathsCounted(),
    own: noPathsCounted(),
    unplaced: noPathsCounted(),
    brace: noPathsCounted(),
    all: noPathsCounted(),
  };
}

/**
 One count per beginning, as a line prints it, so a reader sees what a count covers.

 @param counts - how many paths of each beginning were counted

 @returns the count of each beginning, each named by the word its paths begin with

 @example
 ```ts
 const written = countedBy({ counts: noPathsCounted() });
 ```
 */
function countedBy({ counts, }: {
  readonly counts: CountsByBeginning;
},): string {
  return PATH_BEGINNINGS.map(function named(beginning) {
    return `${beginningText({ beginning, },)}${String(counts[beginning],)}`;
  },)
    .join(', ',);
}

/**
 How many paths were counted for each use, added up over every beginning a path may carry.

 @param counts - the counts of one use, by beginning

 @returns the count of that use over every beginning

 @example
 ```ts
 const total = totalOf({ counts: noPathsCounted() });
 ```
 */
function totalOf({ counts, }: {
  readonly counts: CountsByBeginning;
},): number {
  /**
   The count of every beginning added together.
   */
  let total = 0;
  for (const beginning of PATH_BEGINNINGS)
    total += counts[beginning];
  return total;
}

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
    return {
      number: 5,
      round: 'split-libraries-stand-alone',
      done: false,
      read: {
        count: 1,
        noun: 'entry',
      },
      reason: `the order a library's uses must follow is unknown, so no use of a library file was counted: ${
        data.liftedLibrariesProblem
      }`,
    };
  }
  /**
   The placing of one file, in the order the placement README gives.
   */
  const placements: Placements = placementsIn(data,);
  /**
   The order the crates stand in for a use of one by another, which the plan's own lift order fixes.
   */
  const order = orderOf({
    lifted: data.lifted,
    folded: data.folded,
  },);
  /**
   The folder the crate's sources sit in, which is where every path starts.
   */
  const sourceRoot = sourceRootOf({ root, },);
  /**
   Each source's path under the crate's `src` folder, which a reading of a sidecar's subject asks.
   */
  const underOf = new Map(sources.sources.map(function underOfASource(source) {
    return [
      source,
      nameInTree({
        root: sourceRoot,
        path: source,
      },),
    ] as const;
  },),);
  /**
   The subject each sidecar of the crate follows, which the `#[path]` and `mod` lines of the tree name.
   */
  const subjects = subjectsOfSidecars({
    sources,
    underOf,
  },);
  /**
   Each file of the crate, by the crate the plan places it in, and each module the plan places: by the run of modules the
   file that declares it stands inside, from which a path read from that file names it, and by its own name, from which a
   path read from the crate root names it.
   */
  const known = {
    files: [] as {
      readonly under: string;
      readonly absolute: string;
      readonly crate: string
    }[],
    moduleChains: new Map<string, string>(),
    chainsByName: new Map<string, readonly string[]>(),
    treeChains: new Set<string>(),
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
     The modules this file stands inside, which its own row places when it has one and which the tree holds either way.
     */
    const chain = moduleChainOf({
      pathUnderSource: under,
      subjectUnderSource: subjectUnderOf({
        subjects,
        underOf,
        source: file,
      },),
    },);
    known.treeChains
      .add(chain.join(CHAIN_SEPARATOR,),);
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
    if (!isPlacedByItsOwnRow({ pathUnderSource: under, },))
      continue;
    known.moduleChains
      .set(
      chain.join(CHAIN_SEPARATOR,),
      row.crate,
      );
    /**
     The name this file's module is read by, which the reading keeps the first answer for, as it always has: two files of
     two folders may declare one module name, and a `crate::` path names the first of them the walk reaches.
     */
    if (!known.chainsByName
      .has(moduleOf({ pathUnderSource: under, },),))
      known.chainsByName
        .set(
        moduleOf({ pathUnderSource: under, },),
        chain,
        );
  }
  /**
   What the reading found: the uses it counts, the uses the plan lets stand, and the paths it cannot place, each counted for
   every beginning a path may carry.
   */
  const found = {
    uses: noUsesFound(),
    program: [] as string[],
    below: [] as string[],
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
    /**
     The modules this file stands inside, which a `super::` or `self::` path is read from, and the subject the tree names
     for it when a file of its folder declares it.
     */
    const ownChain = moduleChainOf({
      pathUnderSource: file.under,
      subjectUnderSource: subjectUnderOf({
        subjects,
        underOf,
        source: file.absolute,
      },),
    },);
    for (const path of pathsIn({ text, },)) {
      /**
       The use this path makes, which one of the counts above answers.
       */
      const use = useOfPath({
        path,
        ownChain,
        chainsByName: known.chainsByName,
        moduleChains: known.moduleChains,
        treeChains: known.treeChains,
        own: file.crate,
        order,
        folded: data.folded,
      },);
      found.uses.all[path.beginning] += 1;
      found.uses[use][path.beginning] += 1;
      if (path.inBraceList)
        found.uses.brace[path.beginning] += 1;
      if (use === 'program')
        found.program
          .push(`${file.under}: ${pathText({ path, },)}`,);
      if (use === 'below')
        found.below
          .push(`${file.under}: ${pathText({ path, },)}`,);
      if (use === 'unplaced')
        found.unplaced
          .push(`${file.under}: ${pathText({ path, },)}`,);
    }
  }
  /**
   How many paths of each use were counted, over every beginning.
   */
  const totals = {
    program: totalOf({ counts: found.uses.program, },),
    below: totalOf({ counts: found.uses.below, },),
    above: totalOf({ counts: found.uses.above, },),
    own: totalOf({ counts: found.uses.own, },),
    unplaced: totalOf({ counts: found.uses.unplaced, },),
    brace: totalOf({ counts: found.uses.brace, },),
    all: totalOf({ counts: found.uses.all, },),
  };
  /**
   The uses the plan's criterion forbids, and the paths the reading cannot place, which a line names first.
   */
  const forbidden = [
    ...found.program,
    ...found.below,
    ...found.unplaced,
  ];
  return {
    number: 5,
    round: 'split-libraries-stand-alone',
    done: (found.libraryFiles
      .length
      > 0)
      && (forbidden.length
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
      : `${String(totals.all,)} paths in library files (${
        countedBy({ counts: found.uses.all, },)
      }), of which ${String(totals.brace,)} are entries of a brace list: ${String(totals.program,)} name the program (${
        countedBy({ counts: found.uses.program, },)
      }), ${String(totals.below,)} name a library the order puts below their own (${
        countedBy({ counts: found.uses.below, },)
      }), and ${String(totals.unplaced,)} cannot be placed (${
        countedBy({ counts: found.uses.unplaced, },)
      }); ${String(totals.above,)} name a library the order puts above their own, which the plan lets a library use (${
        countedBy({ counts: found.uses.above, },)
      }), and ${String(totals.own,)} name the file's own crate, which is not counted (${
        countedBy({ counts: found.uses.own, },)
      })${forbidden.length === 0 ? '' : `; first: ${firstFew(forbidden,)}`}`,
  };
}

/**
 The path under the crate's `src` folder of the subject a file of the folder declares for one sidecar.

 @param subjects - each sidecar's subject, by the sidecar's absolute path

 @param underOf - each source's path under the crate's `src` folder, by its absolute path

 @param source - the sidecar's absolute path

 @returns the subject's path under `src`, and nothing when no file of the folder declares one

 @example
 ```ts
 const under = subjectUnderOf({ subjects, underOf, source: '/repo/package/git-policy/cli/src/native/testing/a_tests.rs' });
 ```
 */
function subjectUnderOf({
  subjects,
  underOf,
  source,
}: {
  readonly subjects: ReadonlyMap<string, string>;
  readonly underOf: ReadonlyMap<string, string>;
  readonly source: string;
},): string | undefined {
  /**
   The file that declares this sidecar, when one does.
   */
  const subject = subjects.get(source,);
  return subject === undefined ? undefined : underOf.get(subject,);
}

/**
 What one path of a library file is: a use of the program, a use of a library below the file's own, a use of a library
 above it, a use of the file's own crate, or a path the reading cannot place.

 A path whose module is the file's own crate keeps that library standing alone, whatever else the path names, so it is
 read before the order is asked anything: a library's own files are the ones it is allowed to reach.

 @param path - the path the file writes

 @param ownChain - the modules the file that holds the path stands inside, its own last

 @param chainsByName - each module the plan places, by its own name

 @param own - the crate the plan places the file in

 @param order - the plan's dependency order over the crates

 @param folded - the crate names whose files fold into the program

 @returns which of the five uses the path makes

 @example
 ```ts
 const use = useOfPath({ path, ownChain, chainsByName, moduleChains, treeChains, own, order, folded });
 ```
 */
function useOfPath({
  path,
  ownChain,
  chainsByName,
  moduleChains,
  treeChains,
  own,
  order,
  folded,
}: {
  readonly path: PathInText;
  readonly ownChain: readonly string[];
  readonly chainsByName: ReadonlyMap<string, readonly string[]>;
  readonly moduleChains: ReadonlyMap<string, string>;
  readonly treeChains: ReadonlySet<string>;
  readonly own: string;
  readonly order: readonly string[];
  readonly folded: readonly string[];
},): Use {
  /**
   The module this path names, as the run of names it stands under.
   */
  const { chain, } = moduleNamedByAPath({
    path,
    ownChain,
    chainsByName,
    moduleChains,
    treeChains,
  },);
  /**
   The crate that module's file is placed in, which the run of names answers for a module of a folder as well as for one
   at the top of the crate.
   */
  const crate = chain === undefined ? undefined : moduleChains
    .get(chain.join(CHAIN_SEPARATOR,),);
  if (crate === undefined)
    return 'unplaced';
  if (crate === own)
    return 'own';
  if (isTheProgram({
    crate,
    folded,
  },))
    return 'program';
  if (isAbove({
    order,
    user: own,
    named: crate,
  },))
    return 'above';
  return 'below';
}
