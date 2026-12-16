/**
 The dependency entries a lifted library's manifest writes by the program's package, or by a library the plan's order puts
 below the library's own, which is the fourth way round 5 counts a use of the program.

 A library's file may name the program without writing one path this reading can see: a line
 `extern crate monochromatic_git_policy_cli as program;` with `use program::a::B;`, a bare
 `use monochromatic_git_policy_cli;`, and a manifest that renames the dependency as
 `program = { package = "monochromatic-git-policy-cli" }` all leave the file writing `program::a::B`, which begins with no
 crate name the plan knows. Every one of those forms needs the same thing first, which is the library's manifest naming
 the program's package, so this reading asks the manifest and no file: whatever a file calls the crate, cargo builds the
 dependency the manifest's entry names.

 The entries come from `the-crate-split-rounds-left-manifest-dependency-lines.ts`, which owns what a dependency line is
 and answers the package of one, so this file adds no second reading of a manifest. A library is read only when its
 package stands, because a folder no manifest declares is compiled by nothing and names no dependency
 (`manifestStands`, as `the-crate-split-rounds-left-sources-of-the-lifted-libraries.ts` reads a package that is not
 there), and the libraries are the ones `layout-placement/the-libraries-the-split-lifts.json` names, never a list written
 here.

 A file of the program crate's own `src` needs none of this: there the program is `crate`, so `crate::` reaches it and no
 alias stands between.
 */
import {
  crateOfPackage,
  isAbove,
  isTheProgram,
} from './the-crate-split-rounds-left-library-uses.ts';
import { libraryManifestOf, } from './the-crate-split-rounds-left-library-and-folder-readings.ts';
import { nameInTree, } from './the-crate-split-rounds-left-lines.ts';
import {
  type DependencyEntry,
  dependencyLinesIn,
} from './the-crate-split-rounds-left-manifest-dependency-lines.ts';
import {
  manifestStands,
  readText,
} from './the-crate-split-rounds-left-sources.ts';

//region What one manifest entry is

/**
 One dependency entry of a lifted library's manifest, and the use it makes: the program's package, or a library the plan's
 order puts below the library's own.

 The entry is named by the manifest's path, the table it stands in and the key it is written under, so a reader finds the
 line in the file whatever the crate's name hides. `package` is the package the entry depends on, which is the name the
 entry may write under a key of its own.
 */
export type LibraryManifestUse = {
  /**
   Which use the entry makes: one of the two forbidden ones, or one this reading cannot place, because the entry opens
   an inline table it does not close on its line and so writes its `package` key where the reading cannot see it.
   */
  readonly use: 'program' | 'below' | 'unplaced';
  /**
   The manifest's path, as a line about the tree names it.
   */
  readonly manifest: string;
  /**
   The dependency table the entry stands in, as the manifest writes the table's own path.
   */
  readonly table: string;
  /**
   The key the entry is written under.
   */
  readonly key: string;
  /**
   The package the entry depends on.
   */
  readonly package: string;
};

/**
 What one dependency entry of a lifted library's manifest is: a use of the program, a use of a library below the library's
 own, a use of a library above it, a use of the library's own package, or a crate no library of the split is.

 A package the plan's data folds into the program is the program's, and the question is asked before the order is, as it
 is for a path a file writes: a folded crate is written in place of a program module, and counting it as a library below
 the library's own would call a use the plan allows a use that breaks step 5.

 @param packageName - the package the entry depends on, as the manifest writes it

 @param own - the library whose manifest the entry stands in

 @param order - the plan's order over the crates

 @param folded - the crate names whose files fold into the program

 @returns which of the five uses the entry makes

 @example
 ```ts
 const use = useOfPackage({ packageName: 'monochromatic-safe-file-saving', own: 'starting-and-watching-programs', order, folded });
 ```
 */
function useOfPackage({
  packageName,
  own,
  order,
  folded,
}: {
  readonly packageName: string;
  readonly own: string;
  readonly order: readonly string[];
  readonly folded: readonly string[];
},): 'program' | 'below' | 'above' | 'own' | 'other' {
  /**
   The crate name the plan's data gives the package.
   */
  const crate = crateOfPackage({ packageName, },);
  if (isTheProgram({
    crate,
    folded,
  },))
    return 'program';
  if (crate === own)
    return 'own';
  if (!order.includes(crate,))
    return 'other';
  return isAbove({
    order,
    user: own,
    named: crate,
  },)
    ? 'above'
    : 'below';
}

//endregion What one manifest entry is

//region Every lifted library's manifest

/**
 The forbidden uses one library's manifest makes, read from the entries `dependencyLinesIn` finds.

 An entry on a library the order puts above the library's own, on the library's own package, or on a crate no library of
 the split is is no use round 5 counts, as a path naming a library above the file's own is none.

 @param manifest - the manifest's path, as a line about the tree names it

 @param own - the library whose manifest it is

 @param entries - the manifest's dependency entries

 @param order - the plan's order over the crates

 @param folded - the crate names whose files fold into the program

 @returns each forbidden use the manifest makes, in the order the manifest writes them

 @example
 ```ts
 const uses = usesOfManifest({ manifest, own: 'safe-file-saving', entries, order, folded });
 ```
 */
function usesOfManifest({
  manifest,
  own,
  entries,
  order,
  folded,
}: {
  readonly manifest: string;
  readonly own: string;
  readonly entries: readonly DependencyEntry[];
  readonly order: readonly string[];
  readonly folded: readonly string[];
},): readonly LibraryManifestUse[] {
  /**
   The forbidden uses found so far.
   */
  const uses: LibraryManifestUse[] = [];
  for (const entry of entries) {
    // An entry whose inline table does not close on its line writes its `package` key where this reading cannot see it,
    // so it is a use that cannot be placed, counted and named like one the reading can place.
    if (entry.spansLines === true) {
      uses.push({
        use: 'unplaced',
        manifest,
        table: entry.table,
        key: entry.crate,
        package: entry.package,
      },);
      continue;
    }
    /**
     Which of the five uses this entry makes.
     */
    const use = useOfPackage({
      packageName: entry.package,
      own,
      order,
      folded,
    },);
    if ((use !== 'program') && (use !== 'below'))
      continue;
    uses.push({
      use,
      manifest,
      table: entry.table,
      key: entry.crate,
      package: entry.package,
    },);
  }
  return uses;
}

/**
 Every use a lifted library's manifest makes by the program's package or by a library below the library's own.

 The libraries are the ones the plan's decision names, in the order it lifts them, and a library whose package does not
 stand is read as a library that is not there: a folder with sources and no manifest names no dependency, because nothing
 compiles it. A manifest that is there and cannot be read is a failure of the reading and not a library that is absent,
 so it is thrown rather than answered as no use.

 @param root - repository root the manifests are read from

 @param lifted - the libraries the plan lifts, in the order it lifts them

 @param folded - the crate names whose files fold into the program

 @param order - the plan's order over the crates

 @returns each forbidden use of each standing library's manifest, in the order the libraries and their lines stand in

 @throws Error when a manifest that stands cannot be read

 @example
 ```ts
 const uses = await libraryManifestUsesOf({ root: '/repo', lifted, folded, order });
 ```
 */
export async function libraryManifestUsesOf({
  root,
  lifted,
  folded,
  order,
}: {
  readonly root: string;
  readonly lifted: readonly string[];
  readonly folded: readonly string[];
  readonly order: readonly string[];
},): Promise<readonly LibraryManifestUse[]> {
  /**
   Every library's forbidden uses, in the order the plan lifts them.
   */
  const byLibrary = await Promise.all(lifted.map(async function readOne(library) {
    /**
     The manifest this library's package publishes itself with.
     */
    const path = libraryManifestOf({
      root,
      library,
    },);
    if (!await manifestStands({ path, },))
      return [];
    /**
     The entries the manifest's dependency tables name.
     */
    const entries = dependencyLinesIn({ text: await readText({ path, },), },);
    return usesOfManifest({
      manifest: nameInTree({
        root,
        path,
      },),
      own: library,
      entries,
      order,
      folded,
    },);
  },),);
  return byLibrary.flat();
}

//endregion Every lifted library's manifest
