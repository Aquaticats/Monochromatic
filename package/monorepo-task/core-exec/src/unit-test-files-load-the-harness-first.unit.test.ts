/**
 Controls that the harness-first import-order check names a breaking unit test file of a throwaway package and leaves
 `node_modules`, `dist` and packages without the setting out.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { unitTestFilesViolatingTheHarnessFirstRuleIn, } from '../dist/final/node/testing-harness-first.mjs';

await describe({
  name: 'unit test files of an empty-home package load the harness first',
  concurrency: 1,
  children: [
    it({
      name: 'names a breaking file of a throwaway package and leaves node_modules, dist and packages without the setting out',
      fn: async () => {
        await using root = await mkdtempDisposable(join(scratchRoot(), 'harness-first-rule-',),);
        const optedIn = join(root.path, 'package', 'demo',);
        await mkdir(join(optedIn, 'src',), { recursive: true, },);
        await mkdir(join(optedIn, 'node_modules', 'dependency',), { recursive: true, },);
        await mkdir(join(optedIn, 'dist',), { recursive: true, },);
        const other = join(root.path, 'package', 'other',);
        await mkdir(join(other, 'src',), { recursive: true, },);
        await writeFile(
          join(optedIn, 'package.json',),
          JSON.stringify({
            name: 'demo',
            emptyHomeForTests: true,
          },),
        );
        await writeFile(
          join(other, 'package.json',),
          JSON.stringify({ name: 'other', },),
        );
        const imports = [
          "import type { Thing } from './thing.ts';",
          "import { join } from 'node:path';",
          "import { describe } from '@monochromatic-dev/test-harness-core/ts';",
          'void [null as Thing | null, join, describe];',
          '',
        ].join('\n',);
        const breaking = [
          "import { thing } from './package-code.ts';",
          "import { describe } from '@monochromatic-dev/test-harness-core/ts';",
          'void [thing, describe];',
          '',
        ].join('\n',);
        await writeFile(join(optedIn, 'src', 'allowed.unit.test.ts',), imports,);
        await writeFile(join(optedIn, 'src', 'breaking.unit.test.ts',), breaking,);
        await writeFile(join(optedIn, 'node_modules', 'dependency', 'breaking.unit.test.ts',), breaking,);
        await writeFile(join(optedIn, 'dist', 'breaking.unit.test.ts',), breaking,);
        await writeFile(join(other, 'src', 'breaking.unit.test.ts',), breaking,);
        expect(await unitTestFilesViolatingTheHarnessFirstRuleIn(root.path,),).toEqual([
          'package/demo: src/breaking.unit.test.ts reads ./package-code.ts first; import @monochromatic-dev/test-harness-core/ts before any other code of the package, because the empty home has to stand before that code loads.',
        ],);
      },
    },),
  ],
},);
