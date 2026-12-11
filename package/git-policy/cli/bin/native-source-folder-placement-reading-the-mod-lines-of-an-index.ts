/**
 The `mod` lines one index file's text declares, split into the names it declares beside itself and the names only a body
 of its own text declares.

 Only a line at the index's own level declares a file of its folder: one inside a body the index opens, as
 `mod tests { ... }` does, names a file of that body. The text is read with `codeIn` first, so a `mod` line a comment or a
 text literal holds names nothing, and the plan and this package's docs may quote the declaration in prose.

 @module
 */

import { codeIn, } from './the-crate-split-rounds-left-byte-test-declarations.ts';
import {
  linesOf,
  wordsOf,
} from './the-crate-split-rounds-left-lines.ts';

/**
 The module name one line of an index file declares, when the line is a `mod` declaration.

 A declaration ends with `;`, so a `mod` block (`mod a { ... }`) declares a module of the file itself and no file of the
 folder beside it. A line that is a comment is skipped, because the plan and this package's docs quote the declaration in
 prose.

 @param line - one line of the index file's text, without its indentation

 @returns the name its `mod` word declares, and an object with no `name` when the line declares no module

 @example
 ```ts
 moduleNameOf({ line: 'pub(crate) mod a_control_tests;' }); // { name: 'a_control_tests' }
 ```
 */
function moduleNameOf({ line, }: {
  readonly line: string;
},): { readonly name?: string } {
  if (!line.endsWith(';',)) return {};
  /**
   The names the line spells, of which `mod` stands second to last in a declaration.
   */
  const words: readonly string[] = wordsOf({ line, },);
  if (words.at(-2,) !== 'mod') return {};
  /**
   The module's own name, which the last name the line spells is.
   */
  const name: unknown = words.at(-1,);
  if ((typeof name) !== 'string') return {};
  return { name, };
}

/**
 The module names one index file's text names beside it, and the ones it names only inside a body.

 Only an index file's `mod` line names a file of its own folder: a `mod` line of any other file names a file of the folder
 below it, which is no sidecar of that file. The text is read with `codeIn`, which the package already has for it, so a
 `mod` line a comment or a text literal holds names nothing: the plan and this package's docs quote the declaration in
 prose. A `mod` line inside a body the index's own text opens, as `mod tests { ... }` does, names a file of that body and
 never a file beside the index, so it is counted apart and refused with that reason. Only the lines at the index's own
 level, where no brace is open, declare a file beside it.

 @param text - the index file's whole text

 @returns the names its `mod` lines declare beside it, and the names only a body of its own text declares

 @example
 ```ts
 const { declared } = modLinesOfAnIndex({ text: '#[cfg(test)]\nmod a_control_tests;\n' }); // new Set(['a_control_tests'])
 ```
 */
export function modLinesOfAnIndex({ text, }: {
  readonly text: string;
},): {
  readonly declared: ReadonlySet<string>;
  readonly insideABody: ReadonlySet<string>;
} {
  /**
   The names declared beside the index.
   */
  const declared = new Set<string>();
  /**
   The names only a body of the index's own text declares.
   */
  const insideABody = new Set<string>();
  /**
   The index's code, one line at a time, which leaves every comment and every text literal out.
   */
  const lines: readonly string[] = linesOf({ text: codeIn({ text, },), },);
  lines.reduce(
    function readAtItsLevel(
      bracesOpen: number,
      line: string,
    ): number {
      /**
       The line without its indentation, which is how a declaration is read here.
       */
      const trimmed: string = line.trim();
      /**
       The module's own name, when the line declares one.
       */
      const { name, } = moduleNameOf({ line: trimmed, },);
      if (name !== undefined) {
        if (bracesOpen === 0) declared.add(name,);
        else insideABody.add(name,);
      }
      return bracesOpen + bracesOpenedLessClosedBy({ line: trimmed, },);
    },
    0,
  );
  return {
    declared,
    insideABody,
  };
}

/**
 How many more `{` than `}` one line of an index file holds, which the reading of its bodies counts.

 @param line - one line of the index file's code, without its indentation

 @returns the braces the line opens less the braces it closes

 @example
 ```ts
 bracesOpenedLessClosedBy({ line: 'mod tests {' }); // 1
 ```
 */
function bracesOpenedLessClosedBy({ line, }: {
  readonly line: string;
},): number {
  /**
   The runs the line's opening braces cut it into, one more than its opening braces.
   */
  const atOpeningBraces: readonly string[] = line.split('{',);
  /**
   The runs the line's closing braces cut it into, one more than its closing braces.
   */
  const atClosingBraces: readonly string[] = line.split('}',);
  return atOpeningBraces.length - atClosingBraces.length;
}
