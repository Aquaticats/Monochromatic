/**
 Controls that the check of the Rust test binaries names each file without the empty home in a throwaway repository.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { rustTestFilesWithoutTheEmptyHomeIn, } from '../dist/final/node/testing-harness-first.mjs';

/**
 A source that takes the empty home in.
 */
const WITH_THE_LINE = '#[cfg(test)]\nuse monochromatic_empty_home as _;\n';

/**
 A source that only speaks of it.
 */
const WITHOUT_THE_LINE = '//! `use monochromatic_empty_home as _;` is missing here.\n';

/**
 A manifest that names the crate.
 */
const TAKES_PART = '[dev-dependencies]\nmonochromatic-empty-home = { path = "../../test-harness/empty-home-rust" }\n';

/**
 Every file of the throwaway repository.
 */
const FILES: Readonly<Record<string, string>> = {
  'package/a/cli/Cargo.toml': TAKES_PART,
  'package/a/cli/src/lib.rs': WITH_THE_LINE,
  'package/a/cli/src/main.rs': WITHOUT_THE_LINE,
  'package/a/cli/src/bin/second.rs': WITHOUT_THE_LINE,
  'package/a/cli/src/module.rs': WITHOUT_THE_LINE,
  'package/a/cli/tests/with.rs': WITH_THE_LINE,
  'package/a/cli/tests/without.rs': WITHOUT_THE_LINE,
  'package/a/cli/tests/shared/mod.rs': WITHOUT_THE_LINE,
  'package/a/other/Cargo.toml': '[package]\nname = "monochromatic-empty-home"\n',
  'package/a/other/tests/without.rs': WITHOUT_THE_LINE,
};

await describe({
  name: rustTestFilesWithoutTheEmptyHomeIn.name,
  children: [
    it({
      name: 'names the library, the programs and the test files without the line, and nothing else',
      fn: async () => {
        await using root = await usingTempDirectory({ prefix: 'rust-empty-home-rule-', },);
        await Promise.all(Object.entries(FILES,).map(async function writeOne([path, text,],) {
          await mkdir(dirname(join(root.path, path,),), { recursive: true, },);
          await writeFile(join(root.path, path,), text,);
        },),);
        expect((await rustTestFilesWithoutTheEmptyHomeIn(root.path,)).map(function fileOf(finding,) {
          return finding.split(' ',)[0];
        },),).toEqual([
          'package/a/cli/src/bin/second.rs',
          'package/a/cli/src/main.rs',
          'package/a/cli/tests/without.rs',
        ],);
      },
    },),
  ],
},);
