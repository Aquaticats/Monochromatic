/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// Checks of the process-number reader the two lifecycle inspection scripts keep the numeric `/proc` entries with.
// What: each expected value is what the anchored `^\d+$` pattern the reader replaced answered for the same name.
// Why: both scripts walk `/proc` looking for server processes, and an entry name read as a process number when it is
// not one makes a kernel view (`self`, `net`) a process, while a process number read as something else hides a
// server that outlived its session.
import assert from 'node:assert/strict';
import { test } from 'node:test';

import { isProcessNumberName } from './process-number-name.ts';

void test(
  'reads a process number',
  () => {
    assert.equal(isProcessNumberName('1'), true);
    assert.equal(isProcessNumberName('0'), true);
    assert.equal(isProcessNumberName('4194304'), true);
  }
);

void test(
  'reads the number of a live process',
  () => {
    assert.equal(isProcessNumberName(String(process.pid)), true);
  }
);

void test(
  'reads no number from an empty name',
  () => {
    assert.equal(isProcessNumberName(''), false);
  }
);

void test(
  'reads no number from a kernel view',
  () => {
    assert.equal(isProcessNumberName('self'), false);
    assert.equal(isProcessNumberName('net'), false);
    assert.equal(isProcessNumberName('sys'), false);
    assert.equal(isProcessNumberName('uptime'), false);
  }
);

void test(
  'reads no number from a name that holds a digit and something else',
  () => {
    assert.equal(isProcessNumberName('1a'), false);
    assert.equal(isProcessNumberName('a1'), false);
    assert.equal(isProcessNumberName('1_000'), false);
    assert.equal(isProcessNumberName('-1'), false);
    assert.equal(isProcessNumberName('1.0'), false);
  }
);

void test(
  'reads no number from a name with whitespace around it',
  () => {
    assert.equal(isProcessNumberName(' 1'), false);
    assert.equal(isProcessNumberName('1 '), false);
    assert.equal(isProcessNumberName('1\n'), false);
    assert.equal(isProcessNumberName('\t1'), false);
  }
);

void test(
  'reads no number from digits outside ASCII',
  () => {
    // `\d` without the `u` flag reaches the ten ASCII digits only, so the other decimal-digit scripts are other names.
    assert.equal(isProcessNumberName('\u0661\u0662'), false);
    assert.equal(isProcessNumberName('\uFF11\uFF12'), false);
    assert.equal(isProcessNumberName('\u0967'), false);
  }
);

void test(
  'reads no number from a name holding a zero-width joining character',
  () => {
    assert.equal(isProcessNumberName('1\u200B2'), false);
    assert.equal(isProcessNumberName('1\u200D'), false);
  }
);
/* oxlint-enable test-import/require-eventual-artifact */
