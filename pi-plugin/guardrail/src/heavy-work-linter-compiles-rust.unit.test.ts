/**
 Controls which linter calls the note counts as heavy: `monochromatic-lint`
 over Rust sources, `cargo dylint`, and the package tasks that run them. The
 same linter over Markdown or TypeScript alone compiles nothing.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  readHeavyWork,
} from '../dist/final/node/index.mjs';
import { standInComputer, } from './fixture.stand-in-computer.ts';

/**
 Folder every case starts in: the top of the stand-in checkout.
 */
const CHECKOUT = '/repo';

/**
 Kinds of heavy work one command line starts.

 @param command - command line

 @returns the kinds in order

 @example
 ```ts
 await kindsOf('cargo dylint --all'); // ['build-or-test']
 ```
 */
async function kindsOf(command: string,): Promise<readonly string[]> {
  return (await readHeavyWork({
    command,
    cwd: CHECKOUT,
    files: standInComputer().sources.files,
  },)).map(function kindOf(work,) {
    return work.kind;
  },);
}

await describe({
  name: 'heavy linter work',
  children: [
    ...([
      ['cargo dylint --all', 'build-or-test',],
      ['cargo +nightly dylint --all', 'build-or-test',],
      ['monochromatic-lint src/a.rs', 'build-or-test',],
      ['monochromatic-lint package/crate', 'build-or-test',],
      ['monochromatic-lint package/crate/src', 'build-or-test',],
      ['monochromatic-lint .', 'build-or-test',],
      ['monochromatic-lint', 'build-or-test',],
      ['pants --no-pantsd export-codegen //package/crate:lint.monochromatic-lint', 'build-or-test',],
      ['pants --no-pantsd export-codegen //package/crate:lint', 'build-or-test',],
      ['pants --no-pantsd export-codegen //:lint', 'build-or-test',],
    ] as const).map(function heavyCase([command, kind,],) {
      return it({
        name: `reads ${command} as ${kind}`,
        fn: async function testHeavy() {
          expect(await kindsOf(command,),).toStrictEqual([kind,],);
        },
      },);
    },),
    ...([
      'monochromatic-lint README.md doc/a.mdx',
      'monochromatic-lint src/a.ts package/crate/src/b.tsx',
      'monochromatic-lint package/ts-only',
      'pants --no-pantsd export-codegen //package/ts-only:lint',
      'pants --no-pantsd export-codegen //package/x:lint.rustfmt',
      'cargo fmt',
    ]).map(function lightCase(command,) {
      return it({
        name: `reads no heavy work in ${command}`,
        fn: async function testLight() {
          expect(await kindsOf(command,),).toStrictEqual([],);
        },
      },);
    },),
  ],
},);
