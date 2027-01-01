/**
 The modules a program loads when it runs, which are those its source imports without the imports of types alone.

 Node drops an `import type` or `export type` statement before it runs a program, so a change to the file such a statement
 names cannot change what the program does. An `import { type A, }` still loads its file, for what loading it does.

 Imports only sibling modules that import `node:` builtins at most, because the check chooser runs with the runner's own Node.

 @module
 */

import { importSpecifiersOf, } from './ci-push-checks-oxlint-import-specifiers.ts';
import { importedSpecifiers, } from './import-specifiers-in-source.ts';

/**
 How often each text stands in a list.

 @param texts - the texts

 @returns the number for each text

 @example
 ```ts
 countsOf(['a', 'b', 'a']).get('a'); // 2
 ```
 */
function countsOf(texts: readonly string[],): ReadonlyMap<string, number> {
  /**
   The number for each text so far.
   */
  const counts = new Map<string, number>();
  for (const text of texts) {
    counts.set(
      text,
      (counts.get(text,) ?? 0) + 1,
    );
  }
  return counts;
}

/**
 What a program's source imports and the program loads.

 Two readers of imports look at the source. A specifier is left out only when the second one takes each place the first one
 found it for an import of types, so an import that one of them misreads counts for too much and never for nothing.

 @param text - the program's text

 @returns each specifier once, in source order

 @example
 ```ts
 specifiersAProgramLoads("import { a, } from './a.ts';\nimport type { B, } from './b.ts';"); // ['./a.ts']
 ```
 */
export function specifiersAProgramLoads(text: string,): readonly string[] {
  /**
   Every specifier, once for each place it stands.
   */
  const found = importSpecifiersOf({ text, },);
  /**
   How often each specifier stands in the source.
   */
  const places = countsOf(found,);
  /**
   How often each specifier stands in an import of types.
   */
  const placesOfTypes = countsOf(importedSpecifiers({ sourceText: text, },)
    .filter(function isOfTypes(imported,): boolean {
      return imported.typeOnly;
    },)
    .map(function specifierOf(imported,): string {
      return imported.specifier;
    },),);
  return [...places.keys(),].filter(function isLoaded(specifier,): boolean {
    return placesOfTypes.get(specifier,) !== places.get(specifier,);
  },);
}
