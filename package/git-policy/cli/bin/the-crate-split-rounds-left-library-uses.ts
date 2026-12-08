/**
 The uses of one crate by another, as the crate split's round 5 counts them: the `crate::`, `super::` and `self::` paths
 one file writes, the module each path names, and the direction the plan's dependency order forbids.

 A path is counted however its beginning is written, because the plan's criterion is about the file a use reaches and not
 about the spelling that reaches it (`doc/planning/cli-git-source-layout-target-tree.md`, "with no use of a program file
 by a library file and no loop"). A `crate::` path names its module from the crate root, and a `super::` or `self::` path
 names its module from the module of the file that holds it, so the module of a path is read from the file's own place in
 the crate as well as from the path's own names.

 An entry of a brace list is a path of its own: `use super::{Alpha, bravo::Zulu}` writes two paths, each of which names a module
 the file may reach, and a reading that counted the list once would count the module before the brace and not the two the
 entries name. The reading of one text, which finds the paths and their names, is
 `the-crate-split-rounds-left-paths-in-a-text.ts`.

 The plan's own criterion is that a library file uses no program file and that the libraries' uses make no loop
 (`doc/planning/cli-git-source-layout-target-tree.md`,
 "with no use of a program file by a library file and no loop"), so a use of a library the order puts *above* the file's own
 is a dependency the plan lets a library have, and one the order puts *below* is the direction a loop is made of.
 */
import { CHAIN_SEPARATOR, } from './the-crate-split-rounds-left-path-characters.ts';
import type { PathInText, } from './the-crate-split-rounds-left-paths-in-a-text.ts';
import {
  PACKAGE_NAME_PREFIX,
  PROGRAM_CRATE,
  PROGRAM_PACKAGE,
} from './the-crate-split-rounds-left-reading.ts';

//region The order the crates stand in

/**
 The order the crates stand in for a use of one by another, read from the plan's own decision.

 A library the plan lifts stands at its place in the lift order, which is what
 `layout-placement/the-libraries-the-split-lifts.json` lists; every crate name that folds into the program stands with the
 program, because a file placed under a folded name becomes a folder of the program rather than a package of its own.

 @param lifted - the libraries the plan lifts, in the order it lifts them

 @param folded - the crate names whose files fold into the program

 @returns every crate, the program's own included, in the order a use may run

 @example
 ```ts
 const order = orderOf({ lifted: ['parallel-work-within-a-budget'], folded: ['safe-file-saving'] });
 ```
 */
export function orderOf({
  lifted,
  folded,
}: {
  readonly lifted: readonly string[];
  readonly folded: readonly string[];
},): readonly string[] {
  return [
    ...lifted,
    PROGRAM_CRATE,
    ...folded,
  ];
}

/**
 The name a Rust file writes one crate of the split by.

 A crate name is no name a Rust file may hold, because the names the plan's data gives carry hyphens, so a file writes the
 package's name with an underscore where a hyphen stands: `safe-file-saving` is written `monochromatic_safe_file_saving`,
 and the program's own crate is written `monochromatic_git_policy_cli`.

 @param crate - the crate name the plan's data gives

 @returns the name a path of a Rust file begins with

 @example
 ```ts
 const written = writtenNameOf({ crate: 'safe-file-saving' });
 ```
 */
export function writtenNameOf({ crate, }: {
  readonly crate: string;
},): string {
  /**
   The package the crate publishes itself as, which is the program's own for the crate the plan's data calls `cli` and
   the library's own for every other.
   */
  const name = crate === PROGRAM_CRATE ? PROGRAM_PACKAGE : `${PACKAGE_NAME_PREFIX}${crate}`;
  return name.split('-',)
    .join('_',);
}

/**
 The crate name of one package of this repository, which is the name the plan's data gives it.

 A manifest writes a dependency by its package's name, and every other reading of the split works from the crate name the
 plan's data gives: `monochromatic-safe-file-saving` is the crate `safe-file-saving`, and the program's own package is the
 crate `cli`. A package the plan does not name is answered as its own name, which no crate of the split is, so an order
 asked about it holds no place for it.

 @param packageName - the package a manifest depends on, as the manifest writes it

 @returns the crate name the plan's data gives that package, and the package's own name when the plan names no crate of
 it

 @example
 ```ts
 const crate = crateOfPackage({ packageName: 'monochromatic-safe-file-saving' });
 ```
 */
export function crateOfPackage({ packageName, }: {
  readonly packageName: string;
},): string {
  if (packageName === PROGRAM_PACKAGE)
    return PROGRAM_CRATE;
  if (!packageName.startsWith(PACKAGE_NAME_PREFIX,))
    return packageName;
  return packageName.slice(PACKAGE_NAME_PREFIX.length,);
}

/**
 Whether a crate name is the program's own, which a use of it counts as a use of the program.

 A crate the plan folds into the program is the program's by the plan's decision, so a file placed under that name is a
 program file and a library's use of it is the use round 5 exists to remove.

 @param crate - the crate name to ask about

 @param folded - the crate names whose files fold into the program

 @returns true when a use of that crate's files is a use of the program

 @example
 ```ts
 const isTheProgram = isTheProgram({ crate: 'safe-file-saving', folded: ['safe-file-saving'] });
 ```
 */
export function isTheProgram({
  crate,
  folded,
}: {
  readonly crate: string;
  readonly folded: readonly string[];
},): boolean {
  return (crate === PROGRAM_CRATE) || folded.includes(crate,);
}

/**
 Whether the order puts the named library above the file's own, which the plan lets a library use.

 @param order - the plan's dependency order over the crates

 @param user - the crate the using file stands in

 @param named - the crate the named file stands in

 @returns true when the named library stands before the user's in the order

 @example
 ```ts
 const above = isAbove({ order: DEPENDENCY_ORDER, user: 'starting-and-watching-programs', named: 'safe-file-saving' });
 ```
 */
export function isAbove({
  order,
  user,
  named,
}: {
  readonly order: readonly string[];
  readonly user: string;
  readonly named: string;
},): boolean {
  /**
   The user's place in the order, and the named crate's.
   */
  const places = {
    user: order.indexOf(user,),
    named: order.indexOf(named,),
  };
  if ((places.user === (-1)) || (places.named === (-1)))
    return false;
  return places.named < places.user;
}

//endregion The order the crates stand in


//region The module one path names

/**
 The module one `crate::` path names: the first name of it the plan places.

 `crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files` names the module `private_storage` in the folder `foundation`, and `crate::lock`
 names the folder's own module, so a path is read name by name and the first one the data knows is the module.

 @param segments - the path's names, in the order the text writes them

 @param chainsByName - each module the plan places, by its own name

 @returns the run of modules the named module stands inside, and nothing when no name is a module the plan places

 @example
 ```ts
 const module = namedFromTheCrateRoot({ segments: ['foundation', 'private_storage'], chainsByName });
 ```
 */
function namedFromTheCrateRoot({
  segments,
  chainsByName,
}: {
  readonly segments: readonly string[];
  readonly chainsByName: ReadonlyMap<string, readonly string[]>;
},): { readonly chain?: readonly string[] } {
  /**
   The first name the plan places, which is the module the path names.
   */
  const named = segments.find(function placed(segment) {
    return chainsByName.has(segment,);
  },);
  if (named === undefined)
    return {};
  return { chain: chainsByName.get(named,) ?? [], };
}

/**
 The module one `super::` or `self::` path names: the longest run of its names, after the module it is read from, that a
 file the plan places stands in.

 The path is resolved from the module of the file that holds it, one module up for each `super::` it writes, and its names
 are then read from there. The longest run the plan places is the module it names, and when no run is a module the plan
 places the path names an item of the module it started from: `super::A_NAME` reaches the file above the one that holds it.
 A path whose first name is a module the tree holds and the plan places nowhere is no item of that module but a module the
 reading cannot place, and a path never names the module above the one it is read from.

 @param path - the path a text writes

 @param ownChain - the modules the file that holds the path stands inside, its own last

 @param moduleChains - each module the plan places, by the run of names the file that declares it stands inside

 @param treeChains - every module the tree holds, placed or not, by the same run of names

 @returns the run of names that is the module, and nothing when the path names a module nothing places

 @example
 ```ts
 const module = namedFromThisModule({ path, ownChain, moduleChains, treeChains });
 ```
 */
function namedFromThisModule({
  path,
  ownChain,
  moduleChains,
  treeChains,
}: {
  readonly path: PathInText;
  readonly ownChain: readonly string[];
  readonly moduleChains: ReadonlyMap<string, string>;
  readonly treeChains: ReadonlySet<string>;
},): { readonly chain?: readonly string[] } {
  /**
   The modules the path's names are read from, which the file's own chain gives.
   */
  const base = ownChain.slice(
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
   The longest run of those names, below the module the path is read from, that the plan places.
   */
  for (let {length} = resolved; length > base.length; length -= 1) {
    /**
     The run of that length.
     */
    const chain = resolved.slice(
      0,
      length,
    );
    if (moduleChains.has(chain.join(CHAIN_SEPARATOR,),))
      return { chain, };
  }
  /**
   The first name the path writes, as the name of a module of the module it is read from.
   */
  const first = path.segments
    .at(0,);
  if (first === undefined)
    return moduleChains.has(base.join(CHAIN_SEPARATOR,),) ? { chain: base, } : {};
  if (treeChains.has([
    ...base,
    first,
  ].join(CHAIN_SEPARATOR,),))
    return {};
  if (moduleChains.has(base.join(CHAIN_SEPARATOR,),))
    return { chain: base, };
  return {};
}

/**
 The module one path names, read from the module of the file that holds it.

 A `crate::` path is read from the crate root, and a `super::` or `self::` path is read from the module of the file that
 holds it. Both answer the run of names the module stands under, which the reading of the file's placement turns into the
 crate the module is placed in.

 @param path - the path a text writes

 @param ownChain - the modules the file that holds the path stands inside, its own last

 @param chainsByName - each module the plan places, by its own name

 @param moduleChains - each module the plan places, by the run of names the file that declares it stands inside

 @param treeChains - every module the tree holds, placed or not, by the same run of names

 @returns the run of names that is the module, and nothing when the path names a module nothing places

 @example
 ```ts
 const module = moduleNamedByAPath({ path, ownChain, chainsByName, moduleChains, treeChains });
 ```
 */
export function moduleNamedByAPath({
  path,
  ownChain,
  chainsByName,
  moduleChains,
  treeChains,
}: {
  readonly path: PathInText;
  readonly ownChain: readonly string[];
  readonly chainsByName: ReadonlyMap<string, readonly string[]>;
  readonly moduleChains: ReadonlyMap<string, string>;
  readonly treeChains: ReadonlySet<string>;
},): { readonly chain?: readonly string[] } {
  if (path.beginning === 'crate') {
    return namedFromTheCrateRoot({
      segments: path.segments,
      chainsByName,
    },);
  }
  return namedFromThisModule({
    path,
    ownChain,
    moduleChains,
    treeChains,
  },);
}

//endregion The module one path names
