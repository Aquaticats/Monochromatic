/**
 Every test that starts `mvm` starts the program {@link MVM_UNDER_TEST} names, so the same tests check another
 program that answers the same command lines (`doc/planning/mvm-in-rust.md`).

 @module
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import {
  join,
  relative,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CLI_PATH,
  mvmUnderTest,
} from './fixture.cli-harness.ts';

/**
 Files that start Node with the built `mvm` on purpose: what they check is Node starting it.
 */
const STARTS_NODE_ON_PURPOSE: ReadonlySet<string> = new Set([
  'a-command-loads-only-its-backend.unit.test.ts',
  'an-update-renews-the-cachyos-images.unit.test.ts',
  'cli.unit.test.ts',
  'the-mvm-command-runs-the-source-beside-it.unit.test.ts',
],);

/**
 Node started with the built `mvm`, written as an argument list.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- One bounded pattern over trusted source files; an index scan would repeat it in more lines.
const NODE_STARTS_THE_BUILT_MVM = /process\.execPath,\s*\[[^\]]{0,400}?(?:CLI_PATH|cli\.mjs)/v;

await describe({
  name: 'the program the tests start as mvm',
  children: [
    it({
      name: 'is the built mvm under this Node when none is named',
      fn: async () => {
        expect(mvmUnderTest({},),).toEqual({
          program: process.execPath,
          words: [CLI_PATH,],
        },);
      },
    },),
    it({
      name: 'is the named program by itself',
      fn: async () => {
        expect(mvmUnderTest({ named: '/work/mvm', },),).toEqual({
          program: '/work/mvm',
          words: [],
        },);
      },
    },),
    it({
      name: 'is started nowhere by a path of its own',
      fn: async () => {
        const folder = import.meta.dirname;
        const entries = await readdir(
          folder,
          {
            recursive: true,
            withFileTypes: true,
          },
        );
        const tests = entries
          .filter(entry => entry.isFile() && entry.name.endsWith('.ts',) && (entry.name.includes('unit.test',) || entry.name.startsWith('fixture.',)))
          .map(entry => join(
            entry.parentPath,
            entry.name,
          ));
        const found = await Promise.all(tests.map(async path => ({
          path: relative(
            folder,
            path,
          ),
          startsNode: NODE_STARTS_THE_BUILT_MVM.test(await readFile(
            path,
            'utf8',
          ),),
        })),);
        expect(tests.length,).toBeGreaterThan(STARTS_NODE_ON_PURPOSE.size,);
        expect(found
          .filter(({ path, startsNode, },) => startsNode && (!STARTS_NODE_ON_PURPOSE.has(path,)))
          .map(({ path, },) => path),).toEqual([],);
      },
    },),
  ],
},);
