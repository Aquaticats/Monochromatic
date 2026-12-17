/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// The median the watch-scope and idle-cost reports print for odd and even sample counts.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { median } from './median.ts';

void test('returns the middle sample of an odd-length list without sorting the caller list', () => {
  const values = [3, 1, 2];
  assert.equal(median(values), 2);
  assert.deepEqual(values, [3, 1, 2]);
});

void test('averages the two middle samples of an even-length list', () => {
  assert.equal(median([1, 2]), 1.5);
  assert.equal(median([4, 1, 3, 2]), 2.5);
  assert.equal(median([10, 10, 20, 30]), 15);
});

void test('returns undefined for an empty list', () => {
  assert.equal(median([]), undefined);
});
/* oxlint-enable test-import/require-eventual-artifact */
