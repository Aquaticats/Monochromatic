// Checks that a Rust test binary's pass count is matched as the whole number.
// What: whether a report of 1 passed or 3 passed rejects a report whose count merely ends in that digit.
// Why: substring checks match 11 passed and 13 passed too, so a guard whose suite count drifted would pass.
import assert from 'node:assert/strict';
import { test } from 'node:test';

import { reportsPassedCount } from './rust-test-output.ts';

void test('a pass count matches its own number and not a longer one', () => {
  assert.equal(reportsPassedCount({ stdout: 'test result: ok. 1 passed; 0 failed;', count: 1 }), true);
  assert.equal(reportsPassedCount({ stdout: 'test result: ok. 3 passed; 0 failed;', count: 3 }), true);
  for (const drift of ['11 passed', '21 passed', '31 passed']) {
    assert.equal(reportsPassedCount({ stdout: `test result: ok. ${drift}; 0 failed;`, count: 1 }), false);
  }
  for (const drift of ['13 passed', '23 passed']) {
    assert.equal(reportsPassedCount({ stdout: `test result: ok. ${drift}; 0 failed;`, count: 3 }), false);
  }
});
