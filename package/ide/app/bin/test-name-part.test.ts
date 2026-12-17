/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// Checks of the test-name filter the refresh-latency measurement accepts before it starts a container.
// What: which filter words hold only lowercase ASCII letters and underscores, and which are refused.
// Why: the measurement passes the filter to a test-name match, and a refused word must stop the script before it
// copies the package and builds one; each expected value is what the anchored `^[a-z_]+$` pattern answered for it.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { isLowercaseTestNamePart } from './test-name-part.ts';

void test('reads a filter word of lowercase letters and underscores', () => {
  for (const word of ['a', 'z', '_', 'refresh_latency', '__', 'write_wait_pause']) {
    assert.equal(isLowercaseTestNamePart(word), true, word);
  }
});

void test('refuses a word the filter pattern never reached', () => {
  for (const word of ['', 'Refresh', 'a1', 'a-b', 'a b', 'a\nb', '\u00E9', 'a.b', ' a']) {
    assert.equal(isLowercaseTestNamePart(word), false, JSON.stringify(word));
  }
});
/* oxlint-enable test-import/require-eventual-artifact */
