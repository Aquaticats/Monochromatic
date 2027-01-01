// Judges fake guard control output without starting a container.
// What: the protected verdict, a named disabled failure, and a variant missing from the named map.
// Why: an unknown variant that falls back to any-panic-failure weakens the proof without reporting it.
import assert from 'node:assert/strict';
import { test } from 'node:test';

import { judge } from './guard-verdict.ts';
import { ScannerVerificationError } from './scanner-run.ts';

void test('protected needs exactly three passing tests and the host hook output', () => {
  const base = { variant: 'protected', result: { status: 0, stdout: '', stderr: '' }, stderr: 'fixture-host-hook-called' };
  assert.equal(judge({ ...base, stdout: 'test result: ok. 3 passed; 0 failed;' }).expected, true);
  assert.equal(judge({ ...base, stdout: 'test result: ok. 13 passed; 0 failed;' }).expected, false);
  assert.equal(judge({ ...base, stdout: 'test result: ok. 3 passed; 0 failed;', stderr: '' }).expected, false);
});

void test('a disabled variant must show the text that names its guard', () => {
  const failed = 'test result: FAILED. 0 passed; 1 failed;';
  const result = { status: 101, stdout: 'FAILED', stderr: '' };
  assert.equal(judge({
    variant: 'without-output-hook',
    result,
    stdout: `${failed}\nSYNTHETIC_PRIVATE_STARTUP`,
    stderr: '',
  }).expected, true);
  assert.equal(judge({
    variant: 'without-output-hook',
    result,
    stdout: failed,
    stderr: '',
  }).expected, false);
});

void test('an unknown variant fails closed instead of weakening to any panic', () => {
  assert.throws(
    () => judge({
      variant: 'not-a-guard',
      result: { status: 101, stdout: 'FAILED\ntest result: FAILED. 0 passed; 1 failed;', stderr: '' },
      stdout: 'FAILED\ntest result: FAILED. 0 passed; 1 failed;',
      stderr: '',
    }),
    ScannerVerificationError,
  );
});
