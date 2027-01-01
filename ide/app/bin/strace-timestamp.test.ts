/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// Checks of the timestamp column of one strace line, read for the inotify watch measurement.
// What: which leading timestamp a line states, with the optional process-number prefix strace prints under
// `--follow-forks`, and the shapes that state none.
// Why: the watch-limit measurement counts the watch calls before and after a key from their timestamps, so a line
// whose leading digits are not a timestamp must not be timed; each expected value is what the anchored
// `^(?:\d+\s+)?(\d+\.\d+)` pattern the reader replaced answered for the same line.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { straceLineMilliseconds } from './strace-timestamp.ts';

void test('reads a timestamp from a line with no process number', () => {
  assert.equal(straceLineMilliseconds('1.5 inotify_add_watch(4, "x") = 1'), 1_500);
  assert.equal(straceLineMilliseconds('12.345 inotify_add_watch(4, "x") = 1'), 12_345);
  assert.equal(straceLineMilliseconds('01.20 x'), 1_200);
});

void test('reads the timestamp after the process number strace prints under follow-forks', () => {
  assert.equal(straceLineMilliseconds('1234 1.5 inotify_add_watch(4, "x") = 1'), 1_500);
  assert.equal(straceLineMilliseconds('7 \t 1.5 x'), 1_500);
});

void test('reads the timestamp a line starts with when no number and whitespace open it', () => {
  assert.equal(straceLineMilliseconds('1.5.6 x'), 1_500);
});

void test('states no timestamp when no digits and fraction open the line', () => {
  assert.equal(Number.isNaN(straceLineMilliseconds('')), true);
  assert.equal(Number.isNaN(straceLineMilliseconds('x 1.5')), true);
  assert.equal(Number.isNaN(straceLineMilliseconds(' 1.5 x')), true);
  assert.equal(Number.isNaN(straceLineMilliseconds('1. x')), true);
  assert.equal(Number.isNaN(straceLineMilliseconds('.5 x')), true);
  assert.equal(Number.isNaN(straceLineMilliseconds('12 34 56.7 x')), true);
});

void test('reads nothing outside ASCII digits for either field', () => {
  assert.equal(Number.isNaN(straceLineMilliseconds('\u0661.\u0662 x')), true);
  assert.equal(Number.isNaN(straceLineMilliseconds('1.\u0662 x')), true);
  assert.equal(Number.isNaN(straceLineMilliseconds('\u0661 1.5 x')), true);
});
/* oxlint-enable test-import/require-eventual-artifact */
