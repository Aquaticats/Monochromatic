// Controls of the pure rules in clang-resource-directory.ts, run by `pants --no-pantsd export-codegen //package/terminal/app:test.bin`.

/* oxlint-disable test-import/require-eventual-artifact -- package/terminal/app builds Rust binaries and runs its bin TypeScript as source under Node, so no JavaScript artifact exists to import; see doc/planning/oxlint-test-import-eventual-artifact.md, section "Packages that ship source". */

import assert from 'node:assert/strict';
import { test, } from 'node:test';
import { clangResourceDirectory, clangResourceEnvironment, } from './clang-resource-directory.ts';

const CLANG_HEADER_GLOB = '/usr/lib/clang/*/include/stdbool.h';
const ONE_DIGIT = '/usr/lib/clang/9/include/stdbool.h';
const TWO_DIGIT = '/usr/lib/clang/16/include/stdbool.h';
const TWO_DIGIT_DIRECTORY = '/usr/lib/clang/16';

function messageIncludesAll({ texts, }: { readonly texts: readonly string[]; },): (error: unknown,) => boolean {
  return function messageContainsAll(error: unknown,): boolean {
    return (Error.isError(error,)) && texts.every(function contains(text: string,): boolean {
      return error.message.includes(text,);
    },);
  };
}

await test('picks the newest clang major numerically, not lexicographically', function picksNewestMajor(): void {
  assert.equal(clangResourceDirectory({ headerPaths: [ONE_DIGIT, TWO_DIGIT,], },), TWO_DIGIT_DIRECTORY,);
  assert.equal(clangResourceDirectory({ headerPaths: [TWO_DIGIT, ONE_DIGIT,], },), TWO_DIGIT_DIRECTORY,);
},);

await test('accepts a versioned directory with a minor version', function acceptsMinorVersion(): void {
  assert.equal(
    clangResourceDirectory({ headerPaths: ['/usr/lib/clang/17.0.6/include/stdbool.h',], },),
    '/usr/lib/clang/17.0.6',
  );
},);

await test('fails clearly when no clang header matches the glob', function failsWithoutHeader(): void {
  assert.throws(
    function callsWithNoHeaders(): string {
      return clangResourceDirectory({ headerPaths: [], },);
    },
    messageIncludesAll({ texts: [CLANG_HEADER_GLOB, 'BINDGEN_EXTRA_CLANG_ARGS',], },),
  );
},);

await test('fails clearly when the matched paths are not versioned resource directories', function failsOnUnversionedPath(): void {
  assert.throws(
    function callsWithUnversionedPath(): string {
      return clangResourceDirectory({ headerPaths: ['/usr/lib/clang/intercept-cc/include/stdbool.h',], },);
    },
    messageIncludesAll({ texts: ['No versioned clang resource directory',], },),
  );
},);

await test('returns the bindgen resource-dir argument for the selected directory', function returnsResourceDirArgument(): void {
  assert.deepEqual(clangResourceEnvironment({ headerPaths: [ONE_DIGIT, TWO_DIGIT,], },), {
    BINDGEN_EXTRA_CLANG_ARGS: `-resource-dir=${TWO_DIGIT_DIRECTORY}`,
  },);
},);
