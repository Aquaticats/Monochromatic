/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// Checks of the microsecond count a log record states, read by the bundle check for its timing fields.
// What: the digits after `elapsed_us=`, the first field that states any, and the lines that state none.
// Why: the bundle checks print how long unpacking a parser took and compare it between starts, so a missing count
// must read as no measurement rather than as zero, and a later field must not replace the first.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  loggedElapsedMicroseconds,
  NO_ELAPSED
} from './logged-elapsed-time.ts';

void test('reads the microseconds a record states', () => {
  assert.equal(loggedElapsedMicroseconds('language parser unpacked into the private cache elapsed_us=1234'), 1_234);
  assert.equal(loggedElapsedMicroseconds('elapsed_us=7'), 7);
  assert.equal(loggedElapsedMicroseconds('elapsed_us=007'), 7);
  assert.equal(loggedElapsedMicroseconds('elapsed_us=0'), 0);
});

void test('reads the first field of a line that states more than one', () => {
  assert.equal(loggedElapsedMicroseconds('elapsed_us=12 elapsed_us=34'), 12);
  // A field written without digits after it states nothing, so the next field is the one read.
  assert.equal(loggedElapsedMicroseconds('elapsed_us= elapsed_us=34'), 34);
  assert.equal(loggedElapsedMicroseconds('elapsed_us=elapsed_us=elapsed_us=1'), 1);
});

void test('reads a field that stands inside a longer word', () => {
  assert.equal(loggedElapsedMicroseconds('recorded_elapsed_us=9'), 9);
  assert.equal(loggedElapsedMicroseconds('xelapsed_us=9 ; released'), 9);
});

void test('reads the digits as far as they run and no further', () => {
  assert.equal(loggedElapsedMicroseconds('elapsed_us=12abc'), 12);
  assert.equal(loggedElapsedMicroseconds('elapsed_us=12.5'), 12);
});

void test('reads no count from a line that states none', () => {
  assert.equal(loggedElapsedMicroseconds(''), NO_ELAPSED);
  assert.equal(loggedElapsedMicroseconds('language parser unpacked into the private cache'), NO_ELAPSED);
  assert.equal(loggedElapsedMicroseconds('elapsed=1234'), NO_ELAPSED);
  assert.equal(loggedElapsedMicroseconds('elapsed_us =1234'), NO_ELAPSED);
  assert.equal(loggedElapsedMicroseconds('elapsed_us='), NO_ELAPSED);
  assert.equal(loggedElapsedMicroseconds('elapsed_us= ms'), NO_ELAPSED);
});

void test('reads no count from digits of another script', () => {
  // An Arabic-Indic digit and a full-width digit each read as a number elsewhere and state nothing here.
  assert.equal(loggedElapsedMicroseconds('elapsed_us=\u0661\u0662'), NO_ELAPSED);
  assert.equal(loggedElapsedMicroseconds('elapsed_us=\uFF11\uFF12'), NO_ELAPSED);
});
/* oxlint-enable test-import/require-eventual-artifact */
