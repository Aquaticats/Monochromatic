/**
 Which files a crate compiles, for the package test kinds check.

 A test file that no crate root reaches through `mod`, `#[path]` or `include!` is never compiled, so no task runs it.

 @module
 */

import { posix, } from 'node:path';

import type { RustFacts, } from './package-test-kinds-rust.ts';

//region The files a crate compiles

/**
 Every file the crate roots reach.

 @param roots - the crate roots compiled

 @param factsOf - the facts of each Rust file of the tree, by path; a path it does not hold is no file

 @returns the roots and every file they reach

 @example
 ```ts
 compiledRustFiles({ roots: ['package/a/b/src/lib.rs'], factsOf });
 ```
 */
export function compiledRustFiles({
  roots,
  factsOf,
}: {
  readonly roots: readonly string[];
  readonly factsOf: ReadonlyMap<string, RustFacts>;
},): ReadonlySet<string> {
  /**
   The files reached, and those still to read, each with whether its children stand beside it.
   */
  const state = {
    reached: new Set<string>(),
    queue: roots.map(function asRoot(path,): {
      readonly path: string;
      readonly childrenBeside: boolean;
    } {
      return {
        path,
        childrenBeside: true,
      };
    },),
  };
  while (state.queue
    .length
    > 0) {
    /**
     The next file.
     */
    const next = state.queue
      .pop();
    if (next === undefined) break;
    /**
     Its facts, when it is a file of the tree.
     */
    const facts = factsOf.get(next.path,);
    if ((facts === undefined)
      || state.reached
        .has(next.path,)) continue;
    state.reached
      .add(next.path,);
    /**
     The folder of the file.
     */
    const folder = posix.dirname(next.path,);
    /**
     The folder its child modules stand in.
     */
    const childFolder = next.childrenBeside
      ? folder
      : posix.join(
        folder,
        posix.basename(
          next.path,
          '.rs',
        ),
      );
    for (const module of facts.modules) {
      /**
       The folder the declaration's inline modules lead to.
       */
      const base = posix.join(
        childFolder,
        ...module.within,
      );
      if (module.path !== '') {
        state.queue
          .push({
            path: posix.join(
              module.within
                .length
                === 0
                ? folder
                : base,
              module.path,
            ),
            childrenBeside: true,
          },);
      }
      else {
        state.queue
          .push(
          {
            path: posix.join(
              base,
              `${module.name}.rs`,
            ),
            childrenBeside: false,
          },
          {
            path: posix.join(
              base,
              module.name,
              'mod.rs',
            ),
            childrenBeside: true,
          },
          );
      }
    }
    state.queue
      .push(...facts.includes
        .map(function included(path,): {
          readonly path: string;
          readonly childrenBeside: boolean;
        } {
          return {
            path: posix.join(
              folder,
              path,
            ),
            childrenBeside: false,
          };
        },),);
  }
  return state.reached;
}

//endregion The files a crate compiles
