/**
 The facts of the script test files and of everything they import inside the repository.

 @module
 */

import { isScript, } from './package-test-kinds-test-files.ts';
import {
  textsOf,
  type CheckoutTree,
} from './package-test-kinds-tree.ts';
import {
  typeScriptFactsOf,
  type TypeScriptFacts,
} from './package-test-kinds-typescript.ts';

/**
 The facts of the script test files and of everything they import inside the repository.

 @param tree - the checkout

 @param roots - the test files

 @param resolve - names the file an import stands for

 @returns the facts by path

 @example
 ```ts
 await scriptFactsFrom({ tree, roots, resolve });
 ```
 */
export async function scriptFactsFrom({
  tree,
  roots,
  resolve,
}: {
  readonly tree: CheckoutTree;
  readonly roots: readonly string[];
  readonly resolve: (
    specifier: string,
    importer: string,
  ) => string;
},): Promise<ReadonlyMap<string, TypeScriptFacts>> {
  /**
   The facts read and the files still to read.
   */
  const state = {
    facts: new Map<string, TypeScriptFacts>(),
    queue: roots,
  };
  while (state.queue
    .length
    > 0) {
    /**
     The texts of this round's files.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- each round reads what the round before it named.
    const texts = await textsOf({
      tree,
      paths: state.queue,
    },);
    /**
     The files the round's imports name and no round has read.
     */
    const found = new Set<string>();
    for (const [path, text,] of texts) state.facts
      .set(
      path,
      typeScriptFactsOf({ sourceText: text, },),
      );
    for (const path of texts.keys()) {
      for (const specifier of state.facts
        .get(path,)
        ?.imports
        ?? []) {
        /**
         The imported file.
         */
        const imported = resolve(
          specifier,
          path,
        );
        if ((imported !== '') && isScript(imported,)
          && (!state.facts
            .has(imported,))) found.add(imported,);
      }
    }
    state.queue = [...found,];
  }
  return state.facts;
}
