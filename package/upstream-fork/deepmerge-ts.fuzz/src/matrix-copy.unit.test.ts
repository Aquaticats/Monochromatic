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
        for (const file of copied) {
          if (!file.endsWith('.ts',)) continue;
          const text = await readFile(join(sidecar, file,), 'utf8',);
          for (const match of text.matchAll(/from '\.\/([^']+)'/g)) {
            const specifier = match[1]!;
            const sourceName = specifier.endsWith('.js',)
              ? `${specifier.slice(0, -'.js'.length,)}.ts`
              : specifier;
            if (!copied.has(specifier,) && !copied.has(sourceName,))
              unresolved.push(`${file}: ${specifier}`,);
          }
        }
        expect(unresolved,).toEqual([],);
      },
    },),
  ],
},);
