/**
 Checks that the type matrix copies every local module its selected type-level files import.

 A copy that leaves a relative specifier pointing at a source file outside the copy set makes every cell report a
 missing module, so the control run can never be clean.
 */

import {
  mkdtempDisposable,
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { copySidecar, } from './surface-type-matrix.ts';

/**
 Relative module specifiers one copied source file imports.

 @param text - contents of a copied source file

 @returns each specifier after `from './`, in file order

 @example
 ```ts
 localImportSpecifiers("import { x, } from './x.js';"); // ['x.js']
 ```
 */
function localImportSpecifiers(text: string,): readonly string[] {
  /**
   Specifiers found in file order.
   */
  const specifiers: string[] = [];
  /**
   Text that opens every relative import specifier.
   */
  const marker = "from './";
  /**
   Scan position in this file's text.
   */
  const scan = { from: 0, };
  for (;;) {
    /**
     Where the next relative import specifier starts, or -1 when none remains.
     */
    const start = text.indexOf(marker, scan.from,);
    if (start === (-1))
      return specifiers;
    /**
     First character after the opening quote of the specifier.
     */
    const valueStart = start + marker.length;
    /**
     Closing quote of the specifier, or -1 when the file has none.
     */
    const end = text.indexOf("'", valueStart,);
    if (end === (-1))
      return specifiers;
    if (end > valueStart)
      specifiers.push(text.slice(
        valueStart,
        end,
      ),);
    scan.from = end + 1;
  }
}

await describe({
  name: copySidecar.name,
  children: [
    it({
      name: 'copies every local module the copied type-level files import',
      fn: async () => {
        await using scratch = await mkdtempDisposable(join(scratchRoot(), 'surface-type-matrix-copy-',),);
        await copySidecar(scratch.path,);
        const sidecar = join(scratch.path, 'sidecar',);
        const copied = new Set(await readdir(sidecar,),);
        const unresolved: string[] = [];
        const texts = await Promise.all(copied.values()
          .filter(function isTypeScript(file: string,): boolean {
            return file.endsWith('.ts',);
          },)
          .map(async function readCopied(file: string,) {
            return [
              file,
              await readFile(join(sidecar, file,), 'utf8',),
            ] as const;
          },),);
        for (const [file, text,] of texts) {
          for (const specifier of localImportSpecifiers(text,)) {
            const sourceName = specifier.endsWith('.js',)
              ? `${specifier.slice(0, -'.js'.length,)}.ts`
              : specifier;
            if ((!copied.has(specifier,)) && (!copied.has(sourceName,)))
              unresolved.push(`${file}: ${specifier}`,);
          }
        }
        expect(unresolved,).toEqual([],);
      },
    },),
  ],
},);
