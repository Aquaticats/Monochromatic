import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { selectTests, } from '../../dist/final/node/index.mjs';

await describe({
  name: '',
  children: [
    describe({
      name: selectTests.name,
      children: [
        it({
          name: 'strips only the trailing .ts suffix when deriving the source stem',
          fn: async () => {
            /**
             Throwaway package root holding the fixture sources and tests.
             */
            const packageRoot = await mkdtemp(join(
              scratchRoot(),
              'mutation-selection-',
            ),);
            await using _cleanup = {
              [Symbol.asyncDispose](): Promise<void> {
                return rm(
                  packageRoot,
                  {
                    force: true,
                    recursive: true,
                  },
                );
              },
            };
            await mkdir(
              join(
                packageRoot,
                'src',
              ),
              { recursive: true, },
            );
            await Promise.all([
              'a.ts.b.ts',
              'a.ts.b.unit.test.ts',
              'a.ts.b.regression.unit.test.ts',
              'plain.ts',
              'plain.unit.test.ts',
            ].map(function writeFixture(file,): Promise<void> {
              return writeFile(
                join(
                  packageRoot,
                  'src',
                  file,
                ),
                '',
              );
            },),);

            expect(await selectTests({
              packageRoot,
              sourceFile: 'src/a.ts.b.ts',
              fullSuite: false,
            },),).toEqual([
              'src/a.ts.b.regression.unit.test.ts',
              'src/a.ts.b.unit.test.ts',
            ],);
            expect(await selectTests({
              packageRoot,
              sourceFile: 'src/plain.ts',
              fullSuite: false,
            },),).toEqual(['src/plain.unit.test.ts',],);
          },
        },),
      ],
    },),
  ],
},);
