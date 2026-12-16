/**
 The module tree of the wrapper's crate: the files its manifest starts from, the `mod` declarations each of them writes,
 the chain of module names every file is reached by, and whether only tests compile it.

 The compiler decides a file's module from the declarations that reach it, never from the file's own name, and a
 `#[path = "..."]` declaration names a file whose module name is the declared one. So this walk follows declarations
 (`checking_the_source_tree_against_the_rules/source_scan_declaration_tests.rs` and `checking_the_source_tree_against_the_rules/source_scan_tree_tests.rs` are the crate's own
 reading of the same rules) rather than guessing a file from a module name.

 A file a release path reaches and a test-only path reaches is release, because the build compiles it either way. A file
 only test-gated declarations reach is test-only. A `.rs` file no declaration reaches is named in
 {@link ModuleTree.unreached}, because a use that lands on it would otherwise look like a module of the crate.

 @module
 */

import type { CrateRoot, } from './the-crate-split-loops-crate-manifest.ts';
import { declarationsOf, } from './the-crate-split-loops-module-declarations.ts';
import { locate, } from './the-crate-split-loops-module-file-location.ts';

/**
 Where the module tree puts one file: the chain of module names the first declaration reaches it by, and its gate.
 */
export type TreePosition = {
  readonly chain: readonly string[];
  readonly testOnly: boolean;
};

/**
 The crate's module tree, as the uses of its sources are resolved against it.
 */
export type ModuleTree = {
  /**
   The file each module chain names, keyed by the chain's segments joined with `::`, and the crate root at `''`.
   */
  readonly fileOfChain: ReadonlyMap<string, string>;
  /**
   Where each reached file stands, keyed by its path under the crate's source folder.
   */
  readonly positionOfFile: ReadonlyMap<string, TreePosition>;
  /**
   Every `.rs` file of the source folder no `mod` declaration reaches.
   */
  readonly unreached: readonly string[];
};

/**
 Follow every `mod` declaration from the crate roots and hold the chain each file is reached by.

 The work list is read in the order the declarations are written, so which chain a file reached twice is known by is the
 same on every run.

 @param roots - the files the crate's manifest starts from

 @param files - every `.rs` file under the source folder, relative to it

 @param textOf - one file's text, by its path relative to the source folder

 @returns the module tree

 @example
 ```ts
 const tree = moduleTreeOf({ roots, files, textOf });
 ```
 */
export function moduleTreeOf({
  roots,
  files,
  textOf,
}: {
  readonly roots: readonly CrateRoot[];
  readonly files: readonly string[];
  readonly textOf: (file: string,) => string;
},): ModuleTree {
  /* The IIFE keeps the walk's cursors out of this function's own scope: a `let` at a function's root is what
     `no-function-root-let` refuses. */
  return (function walk(): ModuleTree {
    /**
     Every `.rs` file the walk found, which a declaration is placed against.
     */
    const known = new Set(files,);
    /**
     The file each chain names, and where each file stands.
     */
    const fileOfChain = new Map<string, string>();
      /**
     Where each reached file stands, keyed by its path under the source folder.
     */
    const positionOfFile = new Map<string, TreePosition>();
    /**
     The files still to read, in the order their declarations are written.
     */
    const pending: {
      readonly file: string;
      readonly chain: readonly string[];
      readonly testOnly: boolean;
      readonly ownsFolder: boolean
    }[] = roots.map(function rooted(root) {
      return {
        file: root.path,
        chain: [],
        testOnly: root.testOnly,
        ownsFolder: true,
      };
    },);
    /**
     Where in the work list the reader stands.
     */
    const cursor = { at: 0, };
    while (cursor.at < pending.length) {
      /**
       The file being read.
       */
      const one = pending[cursor.at];
      cursor.at += 1;
      if (one === undefined)
        continue;
      if (!known.has(one.file,))
        continue;
      /**
       The chain this file is already known by, when a declaration reached it before.
       */
      const earlier = positionOfFile.get(one.file,);
      if (earlier !== undefined) {
        if ((!earlier.testOnly) || one.testOnly)
          continue;
        positionOfFile.set(
          one.file,
          {
            chain: earlier.chain,
            testOnly: false,
          },
        );
      }
      else {
        positionOfFile.set(
          one.file,
          {
            chain: one.chain,
            testOnly: one.testOnly,
          },
        );
        fileOfChain.set(
          one.chain
            .join('::',),
          one.file,
        );
      }
      for (const declaration of declarationsOf({ text: textOf(one.file,), },)) {
        /**
         The file this declaration names, when it names one of the walk's files.
         */
        const child = locate({
          declaration,
          file: one.file,
          ownsFolder: one.ownsFolder,
          known,
        },);
        if (child.path === undefined)
          continue;
        pending.push({
          file: child.path,
          chain: [
            ...one.chain,
            declaration.name,
          ],
          testOnly: one.testOnly || declaration.testOnly,
          ownsFolder: child.ownsFolder,
        },);
      }
    }
    return {
      fileOfChain,
      positionOfFile,
      unreached: files.filter(function reached(file) {
        return !positionOfFile.has(file,);
      },),
    };
  })();
}
