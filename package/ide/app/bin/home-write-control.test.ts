/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// The guard-control check that proves the home snapshot comparator sees a write.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { homeWriteControl } from './home-write-control.ts';

const empty = { added: [], removed: [], changed: [] };
const probeSeen = { added: ['/.confinement-home-probe'], removed: [], changed: [] };

void test('a host without a cargo build-dir does not pass without a seen probe write', () => {
  const result = homeWriteControl({ buildDirInHome: false, homeDifference: empty, probeDifference: empty });
  assert.equal(result.passed, false);
  assert.equal(result.check, 'the home check can see a file written into the disposable home');
});

void test('a host without a cargo build-dir passes when the probe write is seen', () => {
  const result = homeWriteControl({ buildDirInHome: false, homeDifference: empty, probeDifference: probeSeen });
  assert.equal(result.passed, true);
});

void test('a host with a cargo build-dir requires cargo to show its home difference', () => {
  assert.equal(
    homeWriteControl({ buildDirInHome: true, homeDifference: empty, probeDifference: probeSeen }).passed,
    false,
  );
  assert.equal(
    homeWriteControl({ buildDirInHome: true, homeDifference: { added: ['/.cargo/build/x'], removed: [], changed: [] }, probeDifference: empty }).passed,
    true,
  );
});
/* oxlint-enable test-import/require-eventual-artifact */
