/**
 The crate each lifted library's own package holds, as its files declare it: the module chains those files stand in and every
 item name they declare.

 Round 5 resolves a `crate::`, `super::` or `self::` path of a lifted file against its library's own crate, because a path a
 lift carried over from the program names a module the library does not hold
 (`doc/planning/cli-git-source-layout-target-tree.md`, "with no use of a program file by a library file and no loop"). The
 facts a resolution needs are read here, once per package, and the reading that asks them is
 `the-crate-split-rounds-left-round-five.ts`.
 */
import { textOutsideItsCommentsAndLiterals, } from './the-crate-split-rounds-left-code-scans.ts';
import { declaredItemsIn, } from './the-crate-split-rounds-left-declarations-in-a-text.ts';
import type { LiftedCrate, } from './the-crate-split-rounds-left-library-file-uses.ts';
import { nameInTree, } from './the-crate-split-rounds-left-lines.ts';
import { CHAIN_SEPARATOR, } from './the-crate-split-rounds-left-path-characters.ts';
import { placementTreeOf, } from './the-crate-split-rounds-left-placements.ts';
import type { LiftedLibrarySources, } from './the-crate-split-rounds-left-sources-of-the-lifted-libraries.ts';
import { moduleChainOf, } from './the-crate-split-rounds-left-source-paths.ts';

/**
 Each lifted library's own crate, and the modules each of its files stands inside.

 @param libraries - each lifted library's sources, from `readLiftedLibrarySources`

 @param programRoots - the names a path names a module of the program's crate by at that crate's root

 @returns one crate per library by the library's job name, and the chain of modules each package file stands in by its
 absolute path

 @example
 ```ts
 const held = liftedCratesOf({ libraries, programRoots: new Set() });
 ```
 */
export function liftedCratesOf({
  libraries,
  programRoots,
}: {
  readonly libraries: readonly LiftedLibrarySources[];
  readonly programRoots: ReadonlySet<string>;
},): {
  readonly crates: ReadonlyMap<string, LiftedCrate>;
  readonly chainsOfFiles: ReadonlyMap<string, readonly string[]>;
} {
  /**
   One crate per library, by the library's job name.
   */
  const crates = new Map<string, LiftedCrate>();
  /**
   The modules each package file stands inside, its own last, by the file's absolute path.
   */
  const chainsOfFiles = new Map<string, readonly string[]>();
  for (const one of libraries) {
    /**
     The files this library's own files declare, which is where a file of a package stands in its crate's tree.
     */
    const placed = placementTreeOf({
      sources: one,
      sourceRoot: one.sourceFolder,
    },);
    /**
     The file that declares each module of the package, which a file's chain is read from.
     */
    const { subjects } = placed;
    /**
     The module chains its files stand in.
     */
    const chains = new Set<string>();
    /**
     The item names its files declare, which a path through its own crate reaches.
     */
    const items = new Set<string>();
    for (const file of one.sources) {
      /**
       The file's path under its package's `src` folder.
       */
      const under = nameInTree({
        root: one.sourceFolder,
        path: file,
      },);
      /**
       The modules the file stands inside, its own module last.
       */
      const chain = moduleChainOf({
        pathUnderSource: under,
        subjects,
      },);
      chainsOfFiles.set(
        file,
        chain,
      );
      chains.add(chain.join(CHAIN_SEPARATOR,),);
      /**
       The files' texts, by each file's absolute path.
       */
      const { texts } = one;
      for (const name of declaredItemsIn({
        code: textOutsideItsCommentsAndLiterals({
          text: texts.get(file,)
            ?? '',
        },),
      },)) {
        items.add(name,);
      }
    }
    crates.set(
      one.library,
      {
        chains,
        items,
        programRoots,
      },
    );
  }
  return {
    crates,
    chainsOfFiles,
  };
}
