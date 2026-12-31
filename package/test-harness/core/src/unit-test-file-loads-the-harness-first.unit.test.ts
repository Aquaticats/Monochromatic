/**
 Controls that every unit test file of a package whose manifest sets
 `"emptyHomeForTests": true` loads `@monochromatic-dev/test-harness-core` as
 its first runtime import, so the harness sets the empty home before any code
 of the package loads.

 A file that imports `node:` modules or only types first still passes; its
 first runtime import must be the harness.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core';

import { scratchRoot, } from '../dist/final/node/scratch-root.mjs';
import { unitTestFilesViolatingTheHarnessFirstRuleIn, } from './unit-test-files-violating-the-harness-first-rule.ts';

/**
 Repository root whose opted-in packages this check reads.
 */
const REPOSITORY_ROOT = resolve(fileURLToPath(new URL('../../../../', import.meta.url,),),);

await describe({
  name: 'unit test files of an empty-home package load the harness first',
  concurrency: 1,
  children: [
    it({
      name: 'names no file of an opted-in package whose first runtime import is not the harness',
      fn: async () => {
        expect(await unitTestFilesViolatingTheHarnessFirstRuleIn(REPOSITORY_ROOT,),).toEqual([],);
      },
    },),
    it({
      name: 'names a breaking file of a throwaway package and leaves node_modules, dist and packages without the setting out',
      fn: async () => {
        await using root = await mkdtempDisposable(join(
          scratchRoot(),
          'harness-first-rule-',
        ),);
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
          'package/demo: src/breaking.unit.test.ts: ./package-code.ts',
        ],);
      },
    },),
  ],
},);
