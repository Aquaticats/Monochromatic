/**
 Guards the scope-pattern source contract against its runtime shape.

 `appendUniqueMatches` returns a fresh array and `resolveModelPatterns`
 reassigns that result, so the TSDoc must say so and the helper must not be
 wrapped in a clear-and-repush loop, as issue 1511 asks.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region Fixture paths

/** Source module whose documented contract and accumulator update the tests read. */
const SOURCE_FILE = join(import.meta.dirname, 'scope-patterns.ts',);

//endregion Fixture paths

/**
 Extracts the TSDoc block immediately before one declaration.

 @param source - module source text

 @param declaration - declaration text whose preceding TSDoc is read

 @returns documented comment text including its delimiters

 @example
 ```ts
 docCommentBefore(source, 'function appendUniqueMatches');
 ```
 */
function docCommentBefore(source: string, declaration: string,): string {
  const declarationIndex = source.indexOf(declaration,);
  if (declarationIndex === (-1))
    throw new Error(`source does not declare ${declaration}`);
  const commentEnd = source.lastIndexOf('*/', declarationIndex,);
  if (commentEnd === (-1))
    throw new Error(`${declaration} carries no TSDoc comment`);
  const commentStart = source.lastIndexOf('/**', commentEnd,);
  if (commentStart === (-1))
    throw new Error(`${declaration} carries no TSDoc comment`);
  return source.slice(commentStart, commentEnd + 2,);
}

await describe({
  name: 'scope-patterns documented contract',
  children: [
    it({
      name: 'documents appendUniqueMatches as returning a new array',
      fn: async () => {
        const source = await readFile(SOURCE_FILE, 'utf8',);
        const doc = docCommentBefore(source, 'function appendUniqueMatches',);
        expect(doc,).toContain('new array',);
        expect(doc,).not.toContain('same accumulator',);
      },
    },),
    it({
      name: 'resolves patterns without clearing and re-pushing the accumulator',
      fn: async () => {
        const source = await readFile(SOURCE_FILE, 'utf8',);
        expect(source,).not.toContain('accumulator.length = 0',);
        expect(source,).not.toContain('accumulator.push(',);
      },
    },),
  ],
},);
