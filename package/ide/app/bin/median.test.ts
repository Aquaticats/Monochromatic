/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// The median the watch-scope and idle-cost reports print for odd and even sample counts.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  median,
  medianOrZero,
  NO_MEDIAN
} from './median.ts';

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

void test('returns NO_MEDIAN for an empty list', () => {
  assert.equal(median([]), NO_MEDIAN);
  assert.equal(medianOrZero([]), 0);
  assert.equal(medianOrZero([2]), 2);
});
/* oxlint-enable test-import/require-eventual-artifact */
