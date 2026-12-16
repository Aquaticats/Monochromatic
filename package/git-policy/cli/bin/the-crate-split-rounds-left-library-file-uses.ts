/**
 The uses a library file writes, counted: every path one file of a library writes, the beginning each path carries, and
 the use each one makes.

 This is the half of round 5 that answers what one file says. The round itself, which reads the two places a library file
 may stand in and prints one line about them, is `the-crate-split-rounds-left-round-five.ts`; the reading of one path and
 of a brace list is `the-crate-split-rounds-left-paths-in-a-text.ts`, and the paths a lifted library's file writes by
 another crate's name are `the-crate-split-rounds-left-crate-names-in-a-text.ts`.

 A path of a file standing in the program crate and a path of a file standing in a lifted library's package are counted
 differently, because a `crate::` path names a module of the crate the file belongs to: in the crate it names a module of
 the program's own tree, and in a library's package it names one of that library's own modules and so keeps the library
 standing alone. The two counts differ in that and in nothing else, so the printing of them is one set of helpers.
 */
import {
  isAbove,
  isTheProgram,
  moduleNamedByAPath,
} from './the-crate-split-rounds-left-library-uses.ts';
import {
  beginningText,
  PATH_BEGINNINGS,
  type PathBeginning,
  type PathInText,
  pathText,
  pathsIn,
} from './the-crate-split-rounds-left-paths-in-a-text.ts';
import { cratePathsIn, } from './the-crate-split-rounds-left-crate-names-in-a-text.ts';
import { CHAIN_SEPARATOR, } from './the-crate-split-rounds-left-path-characters.ts';

/**
 What one reading found a path it counted to be: a use of the program, a use of a library below the file's own, a use of a
 library above it, a use of the file's own crate, or a path it cannot place.
 */
export type Use = 'program' | 'below' | 'above' | 'own' | 'unplaced';

/**
 The beginning a use of the program by a library carries: one of the three words a path reaches a module of the file's own
 crate by, a crate's own name, which is how a file standing in a lifted library's package reaches another crate, or an
 entry of the library's manifest, which names a dependency no line of any file has to write.

 A file standing in the program crate writes no crate name: the crates the crate holds are its own modules, so a path
 from there begins `crate::`, `super::` or `self::`. A file standing in a lifted library's package writes its own crate's
 modules the same way, and writes every other crate of the split by that crate's name. A manifest entry is neither: it is
 the dependency cargo builds, whatever the files of the crate call it
 (`the-crate-split-rounds-left-library-manifest-uses.ts`).
 */
export type LibraryPathBeginning = PathBeginning | 'crateName' | 'manifestEntry';

/**
 Every beginning a use of the program by a library may carry, in the order a line about them names them.
 */
export const LIBRARY_PATH_BEGINNINGS: readonly LibraryPathBeginning[] = [
  ...PATH_BEGINNINGS,
  'crateName',
  'manifestEntry',
];

/**
 The word a line names a path that begins with a crate's own name by, which is no one crate's name: the crate the path
 names stands after the count in the same line.

 A path of this beginning is a path a lifted library's file writes, and the count beside it says how many of them the line
 counted.
 */
const CRATE_NAME_BEGINNING = 'a crate name::';

/**
 The word a line names one entry of a library's manifest by, which is no path of any file: the entry names a dependency
 cargo builds, and the line names the manifest, the table and the key beside the count.

 The word ends in the separator the other beginnings end in, so one count reads the same way whatever it counts.
 */
const MANIFEST_ENTRY_BEGINNING = 'a manifest entry::';

/**
 The word a line names one beginning by, which is the text every path of that beginning follows.

 @param beginning - the word the paths begin with, or the crate's own name they begin with

 @returns the beginning as a line about a count of those paths writes it

 @example
 ```ts
 const named = beginningLabelOf({ beginning: 'crateName' });
 ```
 */
export function beginningLabelOf({ beginning, }: {
  readonly beginning: LibraryPathBeginning;
},): string {
  if (beginning === 'crateName')
    return CRATE_NAME_BEGINNING;
  if (beginning === 'manifestEntry')
    return MANIFEST_ENTRY_BEGINNING;
  return beginningText({ beginning, },);
}

/**
 How many paths of each beginning were counted for one use.

 Every count of this reading is printed per beginning, so a reader sees which spellings a count covers and which it does
 not: a count that rose when a reading began to read `super::` paths says so in the line.
 */
export type CountsByBeginning = Record<LibraryPathBeginning, number>;

/**
 A set of counts that stand at nothing yet.

 @returns one count of zero for each beginning a path may carry

 @example
 ```ts
 const counts = noPathsCounted();
 ```
 */
export function noPathsCounted(): CountsByBeginning {
  return {
    crate: 0,
    crateName: 0,
    manifestEntry: 0,
    self: 0,
    super: 0,
  };
}

/**
 Every count one reading of round 5 prints, and the names it prints them under.

 The names a use is counted under: the five uses one use may make, how many paths were read at all, and how many of them
 were written as an entry of a brace list. A manifest entry is counted under the use it makes and under no path's count,
 so a line about the paths a library's files write reads the same whatever a manifest stands beside them.
 */
export type FoundPaths = Record<Use | 'brace' | 'all', CountsByBeginning>;

/**
 A set of counts that stand at nothing yet, for every use one reading names.

 @returns the counts one reading adds up as it walks the library files

 @example
 ```ts
 const found = noUsesFound();
 ```
 */
export function noUsesFound(): FoundPaths {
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
export function countedBy({ counts, }: {
  readonly counts: CountsByBeginning;
},): string {
  return LIBRARY_PATH_BEGINNINGS
    .filter(function printed(beginning) {
      /**
       A manifest entry is no path, so a line prints its count only when the reading counted one: a tree whose lifted
       packages hold no manifest names the four beginnings a path may carry and no other.
       */
      return (beginning !== 'manifestEntry') || (counts[beginning] !== 0);
    },)
    .map(function named(beginning) {
      return `${beginningLabelOf({ beginning, },)}${String(counts[beginning],)}`;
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
export function totalOf({ counts, }: {
  readonly counts: CountsByBeginning;
},): number {
  /**
   The count of every beginning added together.
   */
  let total = 0;
  for (const beginning of LIBRARY_PATH_BEGINNINGS)
    total += counts[beginning];
  return total;
}

/**
 One path a library file writes, as a reading counts it: the use it makes, the beginning it carries, whether it is an
 entry of a brace list, and the path as the file wrote it.
 */
type CountedPath = {
  readonly use: Use;
  readonly beginning: LibraryPathBeginning;
  readonly written: string;
  readonly inBraceList: boolean;
};

/**
 The paths one file of the program crate writes, each with the use it makes.

 A `crate::` path is read from the crate root, and a `super::` or `self::` path from the module of the file that holds it,
 so the file's own place is part of the reading, and a library's file standing here is read as the program file it still
 is.

 @param text - the file's whole text

 @param ownChain - the modules the file stands inside, its own last

 @param chainsByName - each module the plan places, by its own name

 @param moduleChains - each module the plan places, by the run of names the file that declares it stands inside

 @param treeChains - every module the tree holds, placed or not, by the same run of names

 @param own - the crate the placing gives the file

 @param order - the plan's order over the crates

 @param folded - the crate names whose files fold into the program

 @returns every path the file writes, with the use each one makes

 @example
 ```ts
 const paths = countedPathsOfACrateFile({ text, ownChain, chainsByName, moduleChains, treeChains, own, order, folded });
 ```
 */
export function countedPathsOfACrateFile({
  text,
  ownChain,
  chainsByName,
  moduleChains,
  treeChains,
  own,
  order,
  folded,
}: {
  readonly text: string;
  readonly ownChain: readonly string[];
  readonly chainsByName: ReadonlyMap<string, readonly string[]>;
  readonly moduleChains: ReadonlyMap<string, string>;
  readonly treeChains: ReadonlySet<string>;
  readonly own: string;
  readonly order: readonly string[];
  readonly folded: readonly string[];
},): readonly CountedPath[] {
  return pathsIn({ text, },)
    .map(function counted(path) {
      return {
        use: useOfPath({
          path,
          ownChain,
          chainsByName,
          moduleChains,
          treeChains,
          own,
          order,
          folded,
        },),
        beginning: path.beginning,
        written: pathText({ path, },),
        inBraceList: path.inBraceList,
      };
    },);
}

/**
 A lifted library's own crate, as a path of one of its files is resolved against it: the modules and the items its own
 files declare, and the names a path names a module of the program's crate by at that crate's root.

 A path of a lifted file is resolved and never taken on its word. The plan's criterion is about the file a use reaches
 (`doc/planning/cli-git-source-layout-target-tree.md`,
 "with no use of a program file by a library file and no loop"), so a `crate::` path a lift carried over from the program
 has to be answered by the library's own tree: a path whose first module the library does not hold names something the
 library cannot reach, and when the program's crate holds that name at its root it is the program the file still names.
 */
export type LiftedCrate = {
  /**
   Every module chain the library's own files declare, each joined with the chain separator.
   */
  readonly chains: ReadonlySet<string>;
  /**
   Every item name the library's own files declare.
   */
  readonly items: ReadonlySet<string>;
  /**
   The names a path names a module of the program's crate by when it begins at that crate's root.
   */
  readonly programRoots: ReadonlySet<string>;
};

/**
 What one path of a lifted library's file names, read against the library's own crate.

 A path is the library's own when a module it names stands in the library or when its first name is an item the library's
 files declare. It names the program when neither holds and the program's crate holds the first name as a module of its
 root. Anything else is a path nothing places, which the line counts apart and reads not done on.

 @param path - the path the file writes

 @param ownChain - the modules the file that holds the path stands inside, its own last

 @param crate - the library's own crate, as its files declare it

 @returns which of the two uses the path makes, or that no reading can place it

 @example
 ```ts
 const use = useOfAnOwnCratePath({ path, ownChain, crate });
 ```
 */
function useOfAnOwnCratePath({
  path,
  ownChain,
  crate,
}: {
  readonly path: PathInText;
  readonly ownChain: readonly string[];
  readonly crate: LiftedCrate;
},): Use {
  /**
   The modules the path's names are read from: the crate's root for a `crate::` path, and the module of the file that
   holds it less one for each `super::` it writes.
   */
  const base = path.beginning === 'crate'
    ? []
    : ownChain.slice(
      0,
      ownChain.length - path.upSteps,
    );
  /**
   The names the path resolves to, from the module it is read from to the last name it writes.
   */
  const resolved = [
    ...base,
    ...path.segments,
  ];
  /**
   Whether a module of the library stands on the way the path takes, which is the reading that keeps the library standing
   alone.
   */
  for (let {length} = resolved; length > base.length; length -= 1) {
    /**
     The run of names of that length, joined as a module chain is written.
     */
    const run = resolved.slice(
      0,
      length,
    );
    /**
     The module chains the library's own crate holds.
     */
    const { chains } = crate;
    if (chains.has(run.join(CHAIN_SEPARATOR,),))
      return 'own';
  }
  /**
   The first name the path writes, which is an item of the module it is read from when no module of the library stands on
   its way.
   */
  /**
   The names the path writes, which its first name is read from.
   */
  const { segments } = path;
  /**
   The first name the path writes.
   */
  const first = segments.at(0,);
  if (first === undefined)
    return 'own';
  /**
   The item names the library's own files declare.
   */
  const { items } = crate;
  if (items.has(first,))
    return 'own';
  /**
   The names a path names a module of the program's crate by.
   */
  const { programRoots } = crate;
  if (programRoots.has(first,))
    return 'program';
  return 'unplaced';
}

/**
 The paths one file of a lifted library's package writes, each with the use it makes.

The file belongs to its library's crate, so a `crate::`, `super::` or `self::` path is resolved against the library's own
modules and items, and the crate it names by a crate's own name is the program's or another library's. A crate name the
plan folds into the program is the program's, so a folded name is never counted as a library (`isTheProgram`).

 @param text - the file's whole text

 @param ownChain - the modules the file stands inside, its own last

 @param crate - the library's own crate, as its files declare it

 @param own - the library whose package the file stands in

 @param order - the plan's order over the crates

 @param folded - the crate names whose files fold into the program

 @returns every path the file writes that this reading counts, with the use each one makes

 @example
 ```ts
 const paths = countedPathsOfALiftedFile({ text, ownChain, crate, own: 'parallel-work-within-a-budget', order, folded });
 ```
 */
export function countedPathsOfALiftedFile({
  text,
  ownChain,
  crate,
  own,
  order,
  folded,
}: {
  readonly text: string;
  readonly ownChain: readonly string[];
  readonly crate: LiftedCrate;
  readonly own: string;
  readonly order: readonly string[];
  readonly folded: readonly string[];
},): readonly CountedPath[] {
  /**
   The paths the file writes of its own crate, each resolved against the library's own modules and items.
   */
  const ownCrate: CountedPath[] = pathsIn({ text, },)
    .map(function counted(path) {
      return {
        use: useOfAnOwnCratePath({
          path,
          ownChain,
          crate,
        },),
        beginning: path.beginning,
        written: pathText({ path, },),
        inBraceList: path.inBraceList,
      };
    },);
  /**
   The paths the file writes by another crate's name, which are the only paths a file of this place reaches another crate
   by.
   */
  const namedCrates: CountedPath[] = cratePathsIn({
    text,
    crates: order,
  },)
    .map(function counted(path) {
      return {
        use: useOfNamedCrate({
          crate: path.crate,
          own,
          order,
          folded,
        },),
        beginning: 'crateName',
        written: path.written,
        inBraceList: path.inBraceList,
      };
    },);
  return [
    ...ownCrate,
    ...namedCrates,
  ];
}

/**
 What a path that begins with a crate's own name is: a use of the program, of a library below the file's own, of a library
 above it, or of the file's own crate.

 A crate the plan folds into the program is the program's own by the plan's decision, so the question is asked before the
 order is: a folded name is written in place of a program module, and counting it as a library below the file's own would
 call a use the plan allows a use that breaks step 5.

 @param crate - the crate the path begins with, as the plan's data names it

 @param own - the library whose package the file stands in

 @param order - the plan's order over the crates

 @param folded - the crate names whose files fold into the program

 @returns which of the five uses the path makes

 @example
 ```ts
 const use = useOfNamedCrate({ crate: 'safe-file-saving', own: 'starting-and-watching-programs', order, folded });
 ```
 */
function useOfNamedCrate({
  crate,
  own,
  order,
  folded,
}: {
  readonly crate: string;
  readonly own: string;
  readonly order: readonly string[];
  readonly folded: readonly string[];
},): Use {
  if (isTheProgram({
    crate,
    folded,
  },))
    return 'program';
  if (crate === own)
    return 'own';
  return isAbove({
    order,
    user: own,
    named: crate,
  },)
    ? 'above'
    : 'below';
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
