// Controls of the pure rules in clang-resource-directory.ts, run by `mise run //package/terminal/app:test:bin`.

import assert from 'node:assert/strict';
import { test } from 'node:test';
import { clangResourceDirectory, clangResourceEnvironment } from './clang-resource-directory.ts';

const CLANG_HEADER_GLOB = '/usr/lib/clang/*/include/stdbool.h';
const ONE_DIGIT = '/usr/lib/clang/9/include/stdbool.h';
const TWO_DIGIT = '/usr/lib/clang/16/include/stdbool.h';
const TWO_DIGIT_DIRECTORY = '/usr/lib/clang/16';

test('picks the newest clang major numerically, not lexicographically', () => {
  assert.equal(clangResourceDirectory({ headerPaths: [ONE_DIGIT, TWO_DIGIT] }), TWO_DIGIT_DIRECTORY);
  assert.equal(clangResourceDirectory({ headerPaths: [TWO_DIGIT, ONE_DIGIT] }), TWO_DIGIT_DIRECTORY);
});

test('accepts a versioned directory with a minor version', () => {
  assert.equal(clangResourceDirectory({ headerPaths: ['/usr/lib/clang/17.0.6/include/stdbool.h'] }), '/usr/lib/clang/17.0.6');
});

test('fails clearly when no clang header matches the glob', () => {
  assert.throws(
    () => clangResourceDirectory({ headerPaths: [] }),
    (error: Error) => error.message.includes(CLANG_HEADER_GLOB) && error.message.includes('BINDGEN_EXTRA_CLANG_ARGS'),
  );
});

test('fails clearly when the matched paths are not versioned resource directories', () => {
  assert.throws(
    () => clangResourceDirectory({ headerPaths: ['/usr/lib/clang/intercept-cc/include/stdbool.h'] }),
    (error: Error) => error.message.includes('No versioned clang resource directory'),
  );
});

test('returns the bindgen resource-dir argument for the selected directory', () => {
  assert.deepEqual(clangResourceEnvironment({ headerPaths: [ONE_DIGIT, TWO_DIGIT] }), {
    BINDGEN_EXTRA_CLANG_ARGS: `-resource-dir=${TWO_DIGIT_DIRECTORY}`,
  });
});
